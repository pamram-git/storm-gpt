## 6.4 Automatic Defense and Saturation

A ship or ground unit that detects an incoming missile, guided bomb, or loitering munition defends itself automatically: it fires its surface-to-air missiles and guns at the threat without waiting for your orders and regardless of its rules of engagement. This subsection describes how this defense perceives threats, selects weapons, fires, succeeds or fails, and what limits it: attacking beyond these limits is what **saturates** a defense.

The rules are identical for all factions. Aircraft in flight also engage slow, low munitions, cruise missiles and attack drones (2.8.4); against the others, an aircraft evades and decoys (2.5). Active protection systems for armored vehicles are covered in Chapter 4.3.6.

### 6.4.1 Who Defends Against What

| | Automatic Anti-Munition Defense |
|---|---|
| Defending units | Surface ships and ground units (batteries, vehicles, facilities) equipped with missiles or cannons effective against aircraft; aircraft in flight armed with an air-to-air missile or a gun, against slow, low munitions only (2.8.4) |
| Non-defending units | Helicopters, aircraft against fast or high munitions (evasion & decoys, 2.5), submarines |
| Engaged munitions | Missiles (including ballistic), bombs, non-indirect-fire rockets, loitering munitions, guided munitions from indirect fire or other factions flying toward a surface, ground, or submarine target |
| Never engaged munitions | Air-to-air and surface-to-air missiles (target aircraft), interceptors, artillery shells, unguided indirect-fire mortar rounds, torpedoes |
| Rules of Engagement | Irrelevant: defense fires even if weapons are held |
| Escalation (9.0) | Irrelevant: defending against in-flight munitions is always permitted and uncapped |
| Player orders | None: you cannot designate a specific munition to defend against, nor forbid defense |

A unit does not just defend itself: it fires at **any** enemy munition its faction sees and can reach with its weapons, regardless of what it is targeting. An air-defense frigate therefore protects the carrier it escorts, and a battery protects the city behind it.

### 6.4.2 Seeing the Threat

:::fiche Detection of In-Flight Munitions
**Trigger**: Every second, for every turned-on radar capable of detecting aircraft, on a ship, vehicle, facility, or aircraft.
**What the unit does**: The radar searches for hostile munitions in flight over water or land within its range and below its horizon. Each present munition presents its radar cross-section (RCS); the chance to detect it follows the radar's detection law (5.1), including jamming. A detected munition becomes a **threat known to the entire faction**, usable by all its units for 3 seconds after the last detection; beyond that, it is forgotten until next detection.
**Values**:

| Quantity | Value |
|---|---|
| Radar cross-section of munition | Body cross-section (database data), 0.1 m² default (STORM assumption) |
| Ship antenna height | 15 m above sea level (STORM assumption) |
| Ground unit antenna height | 3 m (STORM assumption) |
| Aircraft antenna height | Its altitude |
| Radar horizon | 4.12 km × (√h₁ + √h₂), h in meters |
| Threat memory | 3 s (STORM assumption) |

**Adjustment**: Automatic; only turned-on radars matter (emission posture, 5.5).
**AI**: Identical.
**Log**: None specific.
**Limits**: Only radars see munitions: passive sensors, optics, and infrared do not produce engaging threats (exception: early warning against ballistic missiles, 7.3). Terrain is ignored, only the geometric horizon applies. A seen threat is instantly known to the whole faction with no network delay.
:::

The horizon is the primary limiting factor for defenses against sea-skimming missiles. With database cruise altitudes:

| Munition (cruise altitude, database data) | Seen by a ship (antenna at 15 m) at | Time to impact |
|---|---|---|
| Exocet MM40 Block 3 (15 m, 316 m/s) | 31.9 km | ~100 s |
| P-800 Oniks (10 m, 750 m/s) | 29.0 km | ~39 s |
| 3M-54 Kalibr anti-ship (5 m, 240 m/s) | 25.2 km | ~105 s |

A ground unit, with a 3 m antenna, sees a 15 m missile only at 23.1 km, and a 50 m cruise missile only at 36.3 km. Beyond that, the munition may be within interceptor range but unseen: it will not be engaged.

:::conseil
An airborne early warning aircraft or radar helicopter detects sea-skimming missiles well beyond your ships' radar horizon. Everything it sees, your entire faction can engage: position it on the threat's axis and you gain dozens of seconds of firing time.
:::

### 6.4.3 Automatic Engagement

:::fiche Anti-Munition Defense
**Trigger**: Every second, for each living ship or ground unit, as soon as its faction knows an engagable munition (6.4.1 & 6.4.2).
**What the unit does**: It sorts known munitions from closest to furthest (3D distance, including munition altitude) and, in that order, searches its arsenal for an interceptor that covers each one (6.4.4). If found, it fires **one** interceptor at that munition, then moves to the next. It skips any munition that already has two interceptors in flight or queued by its faction (only one if the doctrine of the side or the unit sets one round per air target, see Adjustment). During flight, the interceptor guides on the munition's position as long as the faction sees it; if lost, it flies to the last known position.
**Values**:

| Quantity | Value |
|---|---|
| Decision cycle | Once per second |
| Interceptors per munition | Max 2 simultaneously faction-wide; 1 if the air “Rounds per target” is 1 (game rule) |
| Interceptors fired per weapon per decision | 1 |
| % of range used | 90% (40% vs ballistic missile), STORM assumptions |

**Adjustment**: Automatic. The air-domain “Rounds per target” list (6.1.5), when you set it for the side, or the `rounds` key of `[[weapon_doctrine]]` for the side or the unit, also sets the cap of interceptors per munition: “1 round(s)” brings it down to one, any higher value leaves it at two. On “default”, it stays at two.
**AI**: Identical.
**Log**: Engagement Log: “{0} fires {1} at {2}”, where {2} is “an incoming munition”; then “{0} from {1} kills {2} (pass {3} m)” or “{0} from {1} misses {2} (pass {3} m)”, where {0} is the interceptor, {1} the launching unit, and {2} the targeted munition. Unit Reasoning window: “Last shot: {0}, {1} s ago.”
**Limits**: The two-interceptor cap is faction-wide: two neighboring ships will not both fire two missiles at the same munition. It applies continuously: if an interceptor misses, another can launch if time allows.
:::

The only exception to the faction-wide cap: a SAM battery whose command post is destroyed selects targets independently (6.4.7); it counts its two interceptors separately, allowing multiple batteries to engage the same munition.

### 6.4.4 Interceptor Selection: Layered Defense

:::fiche Interceptor Choice
**Trigger**: A munition to engage (6.4.3).
**What the unit does**: It considers only missiles and cannons, excluding decoys, rockets, torpedoes, and tank machine guns. A weapon is eligible if:
- It is effective against aircraft (non-zero published range vs aircraft);
- The munition is beyond its minimum range vs aircraft;
- The munition is within the launcher's engagement sector;
- The launcher is ready (at least one round loaded and no pending shots);
- Distance does not exceed firing limit: for missiles, 90% of the shorter of published range and kinematic range (6.2.2), calculated for munition altitude and closing speed; for guns, 90% of published range;
- For missiles requiring fire control (semi-active or command-guided), a fire control channel is free (6.4.7, 6.4.8);
- For an infrared-seeker missile, the munition is not too small: its catalogue area reaches 0.05 m² (an anti-tank missile or a rocket stays below); an infrared interceptor of a ground unit, of at most 20 km air range, accepts a slow one-way munition (propeller attack drone) from 0.02 m²;
- The ammunition economy, if on, does not set it aside (next card).

Among eligible weapons, it selects the one with the **longest** published range vs aircraft.
**Values**: ranges, minimums, sectors: database data; 90% and 40%: STORM assumptions; 0.05 m² and 0.02 m²: game rules.
**Adjustment**: Automatic.
**AI**: Identical.
**Log**: None specific (see 6.4.3).
**Limits**: Units do not reserve long-range missiles for distant threats: against a close munition, they still fire their longest ready weapon if it exceeds minimum range. Only the ammunition economy, against cheap targets, holds expensive missiles back.
:::

:::fiche Ammunition economy
**Trigger**: choice of the interceptor (or of the weapon of an automatic shot) of a unit for which the rule is on, against a **cheap target**: a slow one-way munition (attack drone: under 100 m/s in flight and in the catalogue), or an aircraft of the database class “decoy drone” (the Gerbera, for instance).
**What the unit does**: it sets aside its **expensive missiles** (guided missiles of more than 100 kg at launch, or of more than 20 km range against aircraft), unless the target is a **close threat**: within 5 km, slant distance, of the shooter or of a live unit covered by a “protect” objective of its side. Its other weapons remain available: gun, light missile. A unit that has only expensive missiles waits until the target becomes a close threat.
**Values**: 100 kg; 20 km; 5 km; 100 m/s (game rule, STORM assumptions, with no equipment prices).
**Adjustment**: off by default. Doctrine and ROE window, “Ammunition economy” part (side, then unit setting, which wins); scenario table `[[ammo_economy]]` (volume 4, 7.9).
**AI**: the AI does not switch it on by itself; a scenario may switch it on for its side.
**Log**: none specific.
**Limits**: your attack orders with a chosen weapon are not affected; an “Attack” order without a chosen weapon is (volume 1, 8.3.1).
:::

This rule produces layered defense. Against a distant munition, only the long-range missile fits. When its launcher is busy (pending shot), or when the munition drops below minimum range, short-range missiles take over, followed by guns in the final kilometers.

Example: A Horizon-class frigate carries, per database: 32 Aster 30 (range 120 km, min 3 km), 16 Aster 15 (30 km, min 1.7 km), a 76 mm gun (8 km), and a 20 mm CIWS turret (1.5 km). An Exocet sighted at 31 km receives an Aster 30. The second Exocet in the salvo, evaluated in the same second, finds the Aster 30 launcher occupied and takes an Aster 15 if <27 km away (90% of 30 km) and within kinematic range. Below 3 km, Aster 30 can no longer shoot; below 1.7 km, neither can Aster 15; only guns remain.

### 6.4.5 Interception Outcome

:::fiche Missile Interception
**Trigger**: A missile interceptor arrives at its closest pass to the targeted munition.
**What the unit does**: Miss distance combines geometric offset and randomized tracking error. Error depends on interceptor seeker and munition maneuvering at 3 g, compared to interceptor's remaining maneuverability at its altitude and speed. Destruction probability is `exp(-(pass / R)²)`, where R is the interceptor warhead's lethal radius.
**Values**:

| Quantity | Value |
|---|---|
| Munition maneuver | 3 g (STORM assumption) |
| Seeker error (std dev per axis) | active radar 4 m, semi-active 6 m, IR/optical 2 m, command-guided 8 m (or derived from published kill prob), direct hit 0.7 m (STORM assumptions) |
| Lethal radius | 4 m × ∛(explosive mass in kg) (database data); 3 m for direct-hit interceptors |

As long as the interceptor retains ≥9 g maneuver, munition evasive action adds ~3.3 m error (¼ for direct-hit). Below that, error grows as the square of (9 g / remaining g).
**Adjustment**: Automatic.
**AI**: Identical.
**Log**: “{0} from {1} kills {2} (pass {3} m)” or “{0} from {1} misses {2} (pass {3} m)”; for the losing faction: “{0} from {1} shot down”. Interceptor arriving at already destroyed munition: “{0} from {1}: target gone”.
**Limits**: Munitions do not perform dedicated evasion: their effort is summarized by 3 g. Interceptors cannot be decoyed.
:::

Calculating per these rules for zero geometric miss and full interceptor maneuverability (average probability = `1 / (1 + 2σ² / R²)`, σ = total error):

| Interceptor (database data) | Explosive | Lethal Radius | Total Error | Prob Destroy per Shot |
|---|---|---|---|---|
| Aster 30 B1, active radar | 23.2 kg | 11.4 m | 7.3 m | ~0.55 |
| Aster 15, active radar | 6.2 kg | 7.3 m | 7.3 m | ~0.33 |
| 9M96 (Redut), semi-active | 9.9 kg | 8.6 m | 9.3 m | ~0.30 |
| Direct-hit interceptor | — | 3 m | 1.5 m | ~0.66 |

Two Aster 30s in flight against the same Exocet thus destroy it ~80% of the time (`1 − 0.45²`).

:::fiche Gun Interception
**Trigger**: A cannon round hits its closest pass to the munition.
**What the unit does**: Fire follows the burst model (common aiming error, per-round dispersion, unexpected munition maneuver during flight time) against a target-sized projectile. Number of hits is rolled; each hit destroys the munition once every three times.
**Values**: Munition presented area 0.5 m²; maneuver 3 g; 1/3 chance per hit (STORM assumptions). Each shot at a munition is a single round, max one shot per second (6.4.3), regardless of published cyclic rate.
**Adjustment**: Automatic.
**AI**: Identical.
**Log**: Same as missile.
**Limits**: At 1 km, dispersion and munition maneuver vastly exceed target size: a single shot has very low hit chance. As-is, CIWS add little to defense against fast missiles: rely on your missiles. Against slow drones, see the next card.
:::

:::fiche Ground anti-aircraft gun against a slow, low target
**Trigger**: The burst of a gun of a ground unit (self-propelled anti-aircraft gun, defence site, gun-missile system) reaches an air target, drone, decoy, loitering munition or aircraft, flying under 100 m/s and below 1,000 m.
**What the unit does**: The burst shoots the target down with a flat chance, instead of the burst model: 10% up to 1.5 km slant distance, then that chance multiplied by the square of 1.5 km divided by the distance. There is no night penalty: these guns aim by radar or thermal camera.
**Values**: 10% up to 1.5 km; 2.5% at 3 km; thresholds of 100 m/s and 1,000 m (game rule, STORM assumption: the burst model yields only about 1.4% per burst against these drones).
**Adjustment**: Automatic.
**AI**: Identical.
**Log**: As for a gun; the bursts of one shooter at the same target are folded into one row (volume 1, 8.2).
**Limits**: Gameplay simplification, modelling no real gun. Tank machine guns keep their own rule; fast or high targets stay with the burst model.
:::

The ground air-defence gun checks slant range again before each burst. Its effective game range is the shorter of the database range and 3 km. The pause between bursts is at least five seconds. This also applies to ground guns engaging faster or higher aerial targets.

### 6.4.6 Naval Decoys

:::fiche Chaff Deployment
**Trigger**: A radar-seeker missile has locked onto the ship and will impact in ≤30 s (distance / speed).
**What the unit does**: Deploys one chaff cartridge per launcher cycle as long as cartridges remain and the threat persists. Cloud remains where deployed, expands over 10 s. While inside seeker FOV, it can lure: missile switches to tracking the cloud.
**Values**:

| Quantity | Value |
|---|---|
| Deployment window | 30 s before impact (STORM assumption) |
| Expansion time | 10 s |
| Duration | 240 s, weakening in second half |
| Power | 3,000 m² RCS equivalent (absolute, STORM assumption) |
| Launcher cycle | Database rate, default 2 s |
| Cartridges | Database data (24 on Horizon, Type 45, Admiral Gorshkov) |

Probability a cartridge lures a missile: `S_decoy / (S_decoy + D × S_ship)`, with discrimination power D=3 for active radar seekers, D=2 for semi-active (same as aircraft, 2.5.2). Roll performed once per missile-cartridge pair.
**Adjustment**: Automatic (requires carrying chaff).
**AI**: Identical.
**Log**: “{0} deploys chaff”; “{0} from {1} diverted by decoy”; missile lost as “decoyed”.
**Limits**: Chaff provides absolute surface area, less effective against large ships. A Horizon presents 53,300 m² (database): vs active radar, each cartridge only lures ~2% of attempts (`3,000 / (3,000 + 3 × 53,300)`). Useless vs IR seekers (NSM, etc.).
:::

### 6.4.7 Ground Batteries and Sites

Ground units follow identical rules to ships, with three differences.

:::fiche SAM Battery Defense
**Trigger**: A munition in range of a battery-linked launcher.
**What the unit does**: Launchers, radars, and command post fight as a single entity. Command-guided/semi-active missiles share battery channels: sum of living members' channels as long as one keeps an AA radar on, else none. As long as CP lives (or if none exists), faction distributes munitions across all units (max 2 interceptors/munition); once CP destroyed, each battery acts independently and counts interceptors separately.
**Values**: Channels: database data; 2 interceptors/munition (STORM assumption). vs ballistic missile, fire at 40% published/kinematic range (STORM assumption, see 7.3.2).
**Adjustment**: Battery composition in scenario (Vol 4).
**AI**: Identical.
**Log**: Same as 6.4.3.
**Limits**: Ground antenna at 3 m: without taller radars in faction (AWACS, EW bird), sees low-altitude cruise missiles late.
:::

A facility (airfield, depot, factory) has no self-defense unless armed: defended by surrounding batteries and vehicles firing at any known hostile munition in range.

### 6.4.8 Saturation

A defense is saturated when munitions arrive with no interceptors available to fire, or too late. Eight simulation rules govern this:

| Limit | Effect | Origin |
|---|---|---|
| Horizon & Detection | Unseen munition not engaged; firing clock starts at detection | 6.4.2 |
| One interceptor per weapon per second | Each weapon engages one munition per decision; a unit with two AA weapons engages max two new munitions/sec | STORM assumption |
| Launcher rate | Missile launchers fire at database rate, default 1 missile/2 s (per missile type, regardless of tube count) | Database, 2 s: STORM assumption |
| Two interceptors per munition | Faction never doubles beyond (only one with “1 round(s)” per air target); late missed interceptors don't get third chance | STORM assumption, game rule |
| Fire control channels | Semi-active/command missiles only fire if channel free, occupying it until end-of-flight; default 2/channel/unit | Database, 2: STORM assumption |
| Closest first | Distant munitions wait while closest are serviced | STORM assumption |
| Minimum range | Below missile minimums, only guns fire | Database |
| Ammo stock | Fired interceptor consumed; empty launcher stops firing | Database, Scenario |

Against a well-defended ship, a single munition therefore has little chance of getting through. By default, a unit firing on its own sends only one round per target: to saturate, set “Rounds per target” against surface to 4 or more (6.1.5, Doctrine & ROE window, “Weapon Employment” tab).

Example, calculated per rules. An Admiral Gorshkov frigate doesn't publish FC channels: defaults to 2 (STORM assumption). Its 9M96s are semi-active: max two in flight regardless of incoming volume. vs four simultaneous missiles, two wait for an open FC channel; each shot kills target only ~30% of the time. A Horizon, with active-radar Asters, lacks this bottleneck: up to eight interceptors in flight against same salvo, but its two launchers fire only one missile every 2 s each. vs a P-800 Oniks salvo, sighted at 29 km, 39 s from impact, each launcher fires ~20 times total across salvo; last launches too late; max two interceptors per missile at any time.

:::attention
Unit Reasoning warns “Its {1} fire control channels already guiding munitions ({0} in flight): next shot waits for channel release.” or “Its missiles require guidance (illumination) and no channel available (FC radar off/destroyed).” only when contacts are within weapon range, not for munitions. Thus, a FC-channel-saturated defense won't always report it: monitor the Engagement Log.
:::

:::conseil
To defend a naval force, multiply units rather than packing one ship with missiles: each platform brings its own weapons, launchers, and FC channels, distributing the 2-interceptor/munition cap. Place escorts between threat and high-value units: munitions are serviced closest-first.
:::

:::conseil
To saturate enemy defense, arrive simultaneously (time on target, 2.3) rather than staggered, prefer sea-skimming (late sight) and fast (shorter reaction time) missiles, and prioritize FC radars first: without channels, semi-active missiles cannot launch (3.2, CIC).
:::

### 6.4.9 Limitations

:::fiche Automatic Defense Limits
**Trigger**: N/A.
**What the unit does**: N/A.
**Values**: N/A.
**Adjustment**: N/A.
**AI**: Same limits apply to AI.
**Log**: None.
**Limitations**:
- No defense against unguided artillery, rockets, mortars, or torpedoes;
- No fire assessment: unit does not check if first interceptor hit before launching second (within 2-cap);
- No target priority: munition targeting tanker treated same as carrier, sorted by distance;
- Few adjustments: you cannot disable a unit's defense, and the fire reserve (volume 1, 6.2.4) does not hold it back; the air “Rounds per target” doctrine brings the cap down to one interceptor per munition, and the ammunition economy (6.4.4) holds expensive missiles back against slow drones.
:::
