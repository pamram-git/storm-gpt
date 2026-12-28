## 2.5 Crew tactics and reflexes

Crews act on their own, without waiting for your orders, in two families of behaviour:

- **reflexes** (missile evasion, decoys, return when out of weapons), common to all domains;
- **air tactics** (shoot and crank, beaming, emissions according to the threat, attack profile), specific to aircraft.

Two **air game rules**, off by default, complete these tactics (2.5.9).

They apply to the units of all sides, yours as well as the AI's, and rely on what the side knows (its tactical picture), except for the warning from the radar warning receiver and the missile approach warner, which informs the targeted crew directly.

### 2.5.1 Settings

| Setting | Where | Scope |
|---|---|---|
| Reflexes of my units | Options › Realism (fixed when the simulation starts) | all reflexes of your side; no effect on the air tactics |
| Side air tactics | Doctrine and ROE window, “Air tactics” section: on, off, default (on) | each tactic, for the whole side |
| Tactics of an aircraft | unit card, “Air tactics” section: inherited, on, off | each tactic, for this aircraft; takes precedence over the side setting |
| Air game rules | Doctrine and ROE window, “Air tactics” section (under the note on game rules), and unit card: on, off, default (off) | each rule, for the side or the aircraft (2.5.9) |
| Scenario | table `[[air_tactics]]`: `side`, `unit` (optional), `crank`, `notch`, `emcon`, `profile`, `radar_battery`, `plan_first` | the same |

“Behaviours of the side's crews, on by default; an aircraft's own setting (unit card) wins over the side's. Independent of the option "Reflexes of my units".”

:::attention
Reflexes and air tactics are two separate settings. Disabling reflexes in the realism options switches off missile evasion, going home without rounds, turning away from a torpedo and smoke, but not the four air tactics: these follow only their side and aircraft settings.
:::

### 2.5.2 Evasion and decoys

:::fiche Missile evasion
**Trigger**: a missile is heading towards the aircraft (it has locked on to it, or it is aimed at the contact that represents it) and enters the warning range: 25 km for a radar-guided missile (radar warning receiver), 8 km for an infrared or optical missile (missile approach warner).
**What the unit does**: hard turn to put the missile on its beam (on the side closest to its heading), at the structural load factor, at full afterburner; against a radar missile, it also dives by 2,000 m (not below 300 m). After 60 s or as soon as the missile has disappeared, it climbs back to its previous altitude and resumes its patrol or transit; if it is then at bingo, it goes home. An evasion is completed before the bingo.
**Values**:

| Quantity | Value |
|---|---|
| Radar missile warning | 25 km |
| Infrared or optical missile warning | 8 km |
| Dive against a radar missile | 2,000 m, floor 300 m |
| Duration | 60 s or end of the missile |
| Power | afterburner; military power only if fuel is below 1.5 times the bingo |

**Setting**: Options › Realism › Reflexes of my units.
**AI**: identical.
**Log**: task “evading a missile”; Unit reasoning “Evading a missile: hard turn at full speed.”
**Limits**: the evasion does not choose between several missiles: it responds to the first. Its turns are bounded by lift and structure, not by thrust: the aircraft loses speed and altitude in them.
:::

Example: an F-16 at 6,000 m and 250 m/s, warned of a radar missile at 22 km, turns at 9 g (about 20°/s) to put it on its beam, lights the afterburner and dives towards 4,000 m. The missile, which has just lost it in the Doppler notch if it is looking down, must still find it again; a minute later, the F-16 climbs back to 6,000 m and resumes its route.

:::fiche Automatic decoys
**Trigger**: a missile with a seeker has locked on to the aircraft. A radar seeker is always heard by the radar warning receiver; an infrared seeker is reported only at 5 km.
**What the unit does**: it deploys its towed decoy as soon as a radar locks on (once), then releases chaff (against a radar) or flares (against an infrared seeker) when the missile is less than 6 s away, at the rate of its dispenser and as long as some remain. Each decoy in the seeker's field of view can seduce it.
**Values**: air decoys (STORM assumptions):

| Decoy | Rise time | Duration | Strength |
|---|---|---|---|
| Chaff | 1 s | 20 s | 50 m² of radar cross-section (absolute value) |
| Flare | 0.3 s | 5 s (it falls at 15 m/s) | 3 times the aircraft's signature |
| Towed decoy | immediate | the whole flight, 100 m behind the aircraft | 4 times the aircraft's signature |

Probability that a decoy seduces the seeker: S_decoy / (S_decoy + D × S_target), with a discrimination power D of 3 for an active radar seeker, 2 for a semi-active or an infrared one. A decoy weakens over the second half of its life.
**Setting**: automatic (the aircraft must carry decoys).
**AI**: identical.
**Log**: “{0} releases chaff”, “{0} releases flares”, “{0} releases its towed decoy”; “{0} from {1} seduced by a decoy”; loss of the missile “decoyed”.
**Limits**: the Doppler, kinematic or two-colour rejection of modern seekers is not modelled one by one: it is summed up by the discrimination power. A missile seduced by the towed decoy can still kill the aircraft, 100 m further on, if its warhead is powerful enough (lethal radius of about 4 m per cube root of the explosive mass in kg: 10.5 m for 18 kg).
:::

Example: a Rafale seen from the front presents 2.45 m² (database value). Against an active radar seeker, a burst of chaff at full strength wins with a probability of 50 / (50 + 3 × 2.45) ≈ 0.87. Since chaff is an absolute surface, it protects all the better when the aircraft is stealthy. A flare, at 3 times the signature against a discrimination of 2, wins with 3 / 5 = 0.6.

:::fiche Return when out of weapons (Winchester)
**Trigger**: an aircraft on patrol, sweep or escort that was carrying air-to-air weapons has none left.
**What the unit does**: it goes home to its base.
**Values**: not applicable.
**Setting**: Options › Realism › Reflexes of my units.
**AI**: identical.
**Log**: task “returning to base”.
**Limits**: a strike likewise goes home when it has no weapons left against its domains (2.3.2).
:::

### 2.5.3 Air-to-air missile guidance and the Doppler notch

Two physical rules, common to all sides, give the crank and the notch their meaning.

:::attention
An air-to-air missile fired by an aircraft at a contact, and a radar-guided surface-to-air or ship-to-air missile fired at an air contact, follow the **flat rule** (2.8.2): steered to the aircraft behind the contact, they are neither decoyed nor lost in the Doppler notch, and their outcome is drawn in one go. The detailed rules of this sub-chapter (decoys, Doppler notch, support by the shooter's radar) apply to the other shots. Crank, notch and evasion remain useful: they change the geometry of the shot and the energy the missile has left.
:::

:::fiche Support of a missile by the shooter's radar
**Trigger**: an aircraft has fired an air-to-air missile that still needs it: semi-active until impact, active until its seeker locks on, command-guided always.
**What the unit does**: the missile receives its updates (and a semi-active missile its illumination) only as long as the shooter's air radar is on, keeps the target within its antenna limit and within its range, and — for a Doppler radar looking down — does not lose it in the Doppler notch. Otherwise, the missile flies towards the last point received and its seeker searches there.
**Values**: antenna limit ±60° from the aircraft's axis (STORM assumption).
**Setting**: automatic.
**AI**: identical.
**Log**: none of its own; see crank.
**Limits**: a shooter that is not an aircraft (ship, battery) always supports its missiles.
:::

:::fiche Doppler notch
**Trigger**: a Doppler radar (airborne fire-control radars) or a radar seeker is looking down (more than 300 m above its target).
**What the unit does**: a target whose radial speed (towards the radar or moving away) is below 25 m/s merges with the ground return: the radar does not see it. A radar seeker cannot lock on to it, and loses a lock with a 90 % chance per second.
**Values**: threshold 25 m/s; at 250 m/s, the target must present a heading within 5.7° of the exact beam; at 150 m/s, within 9.6°.
**Setting**: automatic.
**AI**: identical.
**Log**: none of its own; the missile that misses its target appears as “missed” in the Engagement log.
**Limits**: a radar without Doppler processing has no notch, but suffers from sea clutter below 100 m (1.5 dB per degree of sea state) and from ground clutter.
:::

### 2.5.4 Shoot and turn away (crank)

:::fiche Crank
**Trigger**: the aircraft has just fired a radar-guided missile that still needs it.
**What the unit does**: it puts the target 50° off its nose, on the side closest to its heading, and holds it there as long as the missile needs it: it closes on the enemy and its missiles less quickly (the closing speed is multiplied by cos 50° ≈ 0.64), while keeping the target within its antenna limit. If its emission control had switched its radar off, it switches it back on. Once the missile is autonomous or gone, it resumes its task, which it had not left (only its heading was replaced).
**Values**: 50° (10° inside the 60° antenna limit); turn at 4 g within the aircraft's limit.
**Setting**: Doctrine and ROE window › Air tactics › “Crank”; unit card; key `crank`.
**AI**: on.
**Log**: “Aircraft {0}: shoot and crank, target held {2}° off the nose to guide missile {1}.”, then “Aircraft {0}: crank over, missile {1} autonomous (seeker locked).” or “… missile {1} lost or arrived.”; “Aircraft {0}: radar switched back on to guide missile {1}.”
**Limits**: a radar you have switched off yourself stays off, and the missile then loses its guidance. An evasion, a return to base or an air-to-air refuelling take precedence over the crank.
:::

### 2.5.5 Beaming (notch)

:::fiche Notch
**Trigger**: a radar-guided missile is heading towards the aircraft, beyond evasion range (25 km).
**What the unit does**: it puts on its beam the radar guiding the missile (the shooter's while the missile depends on it, the missile itself once its seeker has locked on), and, if the side's picture knows the carrier of that radar, descends 1,000 m below it, without going below 1,000 m. A Doppler radar looking down then loses it in its notch. The heading is chosen once and for all (the aircraft does not switch from one beam to the other); the altitude follows the radar. At 25 km, the evasion takes over.
**Values**: 1,000 m below the guiding radar, floor 1,000 m; turn at 4 g.
**Setting**: Doctrine and ROE window › Air tactics › “Notch”; unit card; key `notch`.
**AI**: on.
**Log**: “Aircraft {0}: beaming (heading {2}°) the radar guiding missile {1}.”, then “Aircraft {0}: beaming over (missile {1}, lost or arrived).” or “(missile {1}, short-range evasion taking over).”
**Limits**: against a radar on the ground or at lower altitude, the descent does not make the radar look down: the beaming then acts only on the shooter's antenna.
:::

:::conseil
The notch and the crank work against each other: the shooter who cranks at 50° keeps the radial speed of its target; the target that notches brings it below 25 m/s. Whoever is higher has the advantage: a notch only fools a radar that is looking down. Have your fighters patrol higher than the expected enemy.
:::

### 2.5.6 Emissions according to the threat

:::fiche Silence under threat
**Trigger**: every second, for an aircraft with an air radar that it does not need for its task, when the side's picture places it within a threat: an enemy air or surface defence (range of its type if it is identified, otherwise 40 km for a surface unit and 8 km for a land unit, plus a 20 km margin), an enemy aircraft within 150 km, or an enemy unit whose type carries a radar warning receiver, within 300 km and below its horizon.
**What the unit does**: it switches off its radars and flies on its passive sensors and on the picture shared by its side. It switches them back on to fire, when a hostile air contact enters 115 % of its air-to-air firing distance (45 % of the reach of its missiles, 2.8.1), weapons free against air or on an attack order, and keeps them on while a target stays within one and a half times that distance; it also switches them on to guide a missile (crank). Out of the threat, it returns to its previous posture. It keeps in memory the threat it no longer sees: 15 min for a defence or a radar warning receiver, 10 min for an aircraft, as long as it has not moved 30 km farther away than the distance that silenced it.
**Values**:

| Threat | Radius |
|---|---|
| Identified defence | air range of its type + 20 km |
| Unidentified defence at sea | 40 km + 20 km |
| Unidentified defence on land | 8 km + 20 km |
| Enemy aircraft | 150 km |
| Enemy radar warning receiver | 300 km and radio horizon |

Never need to switch off: combat air patrol, route patrol, reconnaissance, airborne early warning, and any aircraft whose radar reaches 250 km or more.
**Setting**: Doctrine and ROE window › Air tactics › “Silence under threat”; unit card; key `emcon`.
**AI**: on.
**Log**: “Aircraft {0}: radars off, {1} (contact {2}); flying on passive sensors and the shared picture.” with {1} = “known air defence within reach”, “enemy fighters within 150 km” or “enemy passive receivers within reach”; “Aircraft {0}: radar switched on to fire at contact {1}.”; “Aircraft {0}: emission posture restored (out of the threat).” (or “behaviour switched off”, “radar needed by the mission”).
**Limits**: an aircraft you have made silent is never switched back on. The threat is the one the side knows: an undetected defence does not silence your radars. A battery of which only the radar or the command post is identified counts only with the game rule “Batteries known by their radar” (2.5.9); the same holds for the attack profile.
:::

### 2.5.7 Aircraft signatures as seen by the enemy

:::fiche Infrared signature
**Trigger**: permanent.
**What the unit does**: the infrared detection ranges of the aircraft vary with its throttle setting and the viewing angle: the hot parts and the plume go from 750 K at idle to 1,200 K at military power and 1,900 K with afterburner (the plume is then larger); the skin heats up with Mach number. Seen from behind, the hot parts account for 90 % of the signature; seen from the front, 30 %.
**Values**: with afterburner, the detection range from behind is multiplied by 2.85 (OLS-35 against an F-16: 85 to 100 km with afterburner, 30 to 35 km at military power, published source). The throttle setting is estimated by the square of the ratio between the speed and the military-power speed.
**Setting**: via speed (card, flight plan).
**AI**: identical.
**Log**: none.
**Limits**: no heat shield or reduced-signature nozzles specific to a type.
:::

:::fiche Radar signature and detection
**Trigger**: permanent.
**What the unit does**: the radar cross-section of the aircraft depends on the angle at which the radar sees it (front, side, rear, top; database values when they exist, 5 m² otherwise). Detection range varies as the fourth root of this surface. Below 3,000 m, terrain and vegetation can mask the aircraft; the radar horizon is about 4.1 km × (√h₁ + √h₂), h in metres.
**Values**: an aircraft at 100 m is seen by a radar at 20 m at about 60 km at most (horizon); at 9,000 m, at more than 400 km.
**Setting**: altitude, heading.
**AI**: identical.
**Log**: none.
**Limits**: the weapons carried do not change the radar cross-section.
:::

### 2.5.8 Attack profiles

:::fiche Attack profile: routing around defences
**Trigger**: an aircraft of a strike or a suppression is on its way to its zone or in the zone, and a known defence bubble (range + 20 km) lies on its path without covering its target.
**What the unit does**: it goes around the bubble on the shorter side that does not lead into another bubble, following the tangent to the bubble enlarged by 10 %, if the detour adds less than 50 % to the direct route. The target is the nearest known contact in the zone, failing that the centre of the zone. If it is already inside the range itself, it carries straight on.
**Values**: margin 20 km; detour accepted up to 1.5 times the direct route; tangent at 1.1 times the radius.
**Setting**: Doctrine and ROE window › Air tactics › “Attack profile”; unit card; key `profile`.
**AI**: on.
**Log**: “Aircraft {0}: approach route around the known air defence (contact {1}).”
**Limits**: only one bubble is routed around at a time (the first on the path); the profile applies neither to patrols nor to escorts. Medium-altitude long-endurance drones (database class “male-drone”) get the profile switched off at loading: they keep their mission altitude (“Drone {0} — mission altitude retained, low attack profile disabled.”).
:::

:::fiche Attack profile: low-altitude penetration
**Trigger**: same aircraft, less than 40 km from the edge of a known bubble.
**What the unit does**: it descends to 100 m above the ground, terrain following (the terrain is read under the aircraft, 2 km and 5 km ahead of it; it flies above the highest). It keeps this height during a crank.
**Values**: 100 m above ground (STORM assumption, automatic terrain following at 200 to 500 ft); 40 km before the bubble.
**Setting**: as above.
**AI**: on.
**Log**: “Aircraft {0}: down to {3} m above the ground, known air defence (contact {1}) at {2} km.”
**Limits**: fuel consumption at low altitude is much higher; a short-range aircraft may reach its bingo before the target.
:::

:::fiche Attack profile: pop-up and release altitude
**Trigger**: an aircraft on a low penetration with only free-fall or gliding bombs left for its targets, within their published range plus the distance to climb to the mission altitude, plus 3 km.
**What the unit does**: it climbs back to the mission altitude (pop-up) and releases its bombs only at 90% of that altitude at least; while it climbs, it flies on to the target without releasing.
**Values**: STORM assumptions: climb at 60 m/s, turned into a distance at the aircraft's speed (200 m/s at least); 3 km margin; release at 90% of the mission altitude.
**Setting**: as above. The release threshold also applies when the attack profile is off, to any aircraft of a strike or suppression mission.
**AI**: on.
**Log**: “Aircraft {0}: pop-up to release its bombs, target at {1} km.” For a pending fire order: “Aircraft {0}: waiting for its bomb release altitude.” At the end: “Aircraft {0}: end of the attack profile (out of the threat).” or “(end of the attack leg).”
**Limits**: an evasion interrupts the profile, which resumes afterward. Returning to base ends it.
:::

:::fiche Attack profile: low-observable aircraft
**Trigger**: an aircraft of a strike or suppression mission whose frontal radar cross-section (E to M bands) is under 0.01 m² (F-35, F-22, Su-57, B-2…).
**What the unit does**: it never goes down to low altitude: it keeps its mission altitude to the release and only steers around the known bubbles.
**Values**: 0.01 m² threshold (STORM assumption).
**Setting**: as above.
**AI**: on.
**Log**: “Aircraft {0}: low observable, keeps its mission altitude to the release.”
**Limits**: the rule only looks at the frontal signature; a stealth aircraft carrying external stores is still treated as stealthy.
:::

:::conseil
The attack profile knows only the defences in your tactical picture. A reconnaissance or electronic intelligence gathering before the strike gives it something to route around; without them, your aircraft fly straight to the zone at the mission altitude.
:::

### 2.5.9 Air game rules

Two game rules complete the tactics. They are **off by default**: without them, aircraft behave as before the rules existed. They are set like the tactics, for the side (Doctrine and ROE window) or for an aircraft (unit card), and in the scenario (keys `radar_battery` and `plan_first` of `[[air_tactics]]`). The AI does not switch them on by itself.

:::fiche Batteries known by their radar
**Trigger**: permanent, for an aircraft with the rule on.
**What the unit does**: a surface-to-air battery whose radar or command post your side has identified, but none of its launchers, counts as a known air defence for silence under threat (2.5.6) and for the attack profile (2.5.8): radars off, low flight, detour. Its bubble is centred on the identified unit, with the air reach of the battery's launchers (the largest of their types). As soon as a launcher of the battery is identified, only its own bubble counts.
**Values**: launcher reach: database data; threat margin 20 km, as for the other defences.
**Setting**: “Battery known by its radar”; key `radar_battery`.
**AI**: off, unless set by the scenario.
**Log**: that of silence under threat and of the attack profile.
**Limits**: without the rule, these batteries count only for escort jamming (2.4.6), which always takes them into account.
:::

:::fiche Flight plan before the release line
**Trigger**: aircraft of a stand-off strike (2.3.7) whose mission has an edited flight plan (2.4.3), with the rule on.
**What the unit does**: it flies the flight plan up to the release line; the plan's points inside the line are ignored. On the line, the stand-off release applies: firing window, then return. The departure time is computed on the duration of the plan up to the line.
**Values**: not applicable.
**Setting**: “Flight plan before the release line”; key `plan_first`.
**AI**: the AI does not create stand-off strikes.
**Log**: that of the stand-off release (2.3.7).
**Limits**: without the rule, the line comes before the plan: the aircraft fly straight towards the centre of the zone and ignore the edited plan.
:::
