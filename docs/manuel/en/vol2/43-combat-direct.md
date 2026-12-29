## 4.3 Direct combat and protection

Combat between vehicles follows the physical chain of direct fire: **see** the target, **hit** it (weapon dispersion, ranging error, aim correction on a moving target, silhouette presented), **penetrate** the armour of the face struck at its obliquity, after reactive armour and active protection, then produce an **effect** behind the armour. Each step is drawn at random by a draw specific to the shot: the result does not depend on the order in which the engine examines the vehicles.

Direct fire concerns **combat vehicles** with a land kit in the database: tanks, infantry fighting vehicles, troop carriers, light vehicles, air defence systems and artillery pieces (as targets). Its weapons are the tank gun, the automatic cannon, the anti-tank missile, the machine gun and unguided rockets. A vehicle's other weapons (surface-to-air missiles, artillery) fall under the general munitions model (4.4).

### 4.3.1 Seeing before firing

:::fiche Sights of a vehicle
**Trigger**: permanent; the sights observe like any optical sensor.
**What the unit does**: each crew sees with the naked eye; a vehicle armed with a gun or a missile also has a day sight; if it has a thermal camera, it also sees at night. Magnification lengthens the target's reference ranges by its square root.
**Values**:

| Sight | Magnification (detection / identification) | Maximum range |
|---|---|---|
| Naked eye | ×1 / ×1 | 6 km |
| Day sight | ×8 / ×12 | 8 km |
| Thermal camera, 1st generation | ×6 / ×10 | 10 km |
| Thermal camera, 2nd generation | ×8 / ×14 | 10 km |
| Thermal camera, 3rd generation | ×10 / ×18 | 10 km |

The camera generation and the presence of a laser rangefinder are database values; the magnifications by generation are STORM assumptions.
**Setting**: automatic.
**AI**: identical.
**Log**: unit card, “Direct fire” section (“thermal sight”, “laser rangefinder”…).
**Limits**: no separate image-intensifying night vision goggles: a vehicle without a thermal camera is subject to ambient light.
:::

The **signature** of a ground vehicle is deduced from its size class: it is seen with the naked eye, by day and in clear weather, at 600 m per size class (a tank, of size 4, at 2.4 km; about 6.8 km in a ×8 day sight), and identified at 30 % of that distance; the infrared signature is 1.3 times the visual signature (STORM assumptions). This signature varies:

| Target situation | Factor |
|---|---|
| Moving (more than 1 m/s) | ×1.5 |
| Stopped under trees or in a built-up area | ×0.6 |
| Has fired in the last 10 seconds | ×2 (in addition to the previous factor) |

Light only matters for vision: full above 10,000 lux, about a third at sunset, a sixth under a full moon, a twentieth on a dark night; a thermal camera does not depend on light. Weather visibility bounds the ranges; a thermal camera sees one and a half times further in haze, but no better in rain or snow.

:::fiche Line of sight between ground units
**Trigger**: any detection and any shot between two land units.
**What the unit does**: the line starts from the firer's sights, 2.5 m above its ground, and aims at the top of the target (hull height plus turret, 2.2 m by default). It is followed every 30 m, over the terrain raised by the height of what covers it (4.1.2), with the curvature of the Earth. Terrain and buildings stop it. A wood lets it through for **100 m** of cumulative depth; beyond that, it is cut. The first and last 40 metres do not count: a vehicle at the edge of a wood sees out of the wood and is seen there. A smoke cloud cuts it.
**Values**: eye at 2.5 m, 30 m step, 40 m edges, 100 m of wood passable (STORM assumptions).
**Setting**: automatic.
**AI**: identical.
**Log**: none; a shot refused for lack of sight is not fired.
**Limits**: the height of obstacles is an average per class (forest 15 m, built-up 10 m): no clearings, hedges or isolated buildings smaller than the grid cell.
:::

:::fiche Hull-down
**Trigger**: the line of sight reaches the target's turret but not the lower 80 % of its hull.
**What the unit does**: the target is **hull-down**: only its turret is presented to the firer, who must aim at a lower silhouette, and any hit strikes the turret.
**Values**: hull masked over 80 % of its height.
**Setting**: automatic (depending on the terrain).
**AI**: identical.
**Log**: none of its own.
**Limits**: the vehicle does not seek a hull-down position by itself; it benefits from one when the terrain gives it. A vehicle without a turret cannot be hull-down.
:::

### 4.3.2 Probability of hit

:::fiche Probability of hit of a gun round
**Trigger**: every round from a gun, automatic cannon, machine gun or rocket.
**What the unit does**: the probability is that of a shot dispersed according to a normal distribution falling within the silhouette presented. The errors add up:
- weapon **dispersion**: 0.2 mrad (6 mrad for an unguided rocket);
- fire control **aiming error**: from 0 (perfect fire control) to 0.9 mrad (none), depending on the quality of the fire control (database value); optics out of action bring it down to “none”;
- **moving firer**: +0.3 mrad with a stabilised gun, +2 mrad otherwise;
- **fixed error** of 0.57 m at the target (aim point, gun jump, ammunition lot);
- **range error**, translated into a height error by the curvature of the trajectory: 5 m with a laser rangefinder, 10 % of the distance with an optical rangefinder, 20 % with a simple sight, 25 % without a rangefinder;
- **aim correction** on a target crossing laterally: the error is between 5 % and 20 % (depending on the fire control) of the target's movement during the time of flight.

The silhouette presented depends on the angle at which the target is seen (frontal width or flank length) and on its height (turret alone when hull-down).
**Values**: mean projectile velocities (STORM assumptions):

| Projectile | Mean velocity |
|---|---|
| Tank APFSDS round | 1,650 m/s |
| Tank HEAT round | 950 m/s |
| Other tank round | 850 m/s |
| Automatic cannon, armour-piercing / high-explosive | 1,100 / 1,000 m/s |
| Machine gun | 800 m/s |
| Rocket | 600 m/s |
| Anti-tank missile | 200 m/s |

An automatic cannon burst counts 3 rounds, a machine gun burst 5, each with this probability. The model is calibrated so that a modern tank (laser rangefinder, good fire control, stabilised gun) hits a stationary tank seen from the front 9 times out of 10 at 1 km, 7 at 2 km, 5 at 3 km (STORM assumptions).
**Setting**: automatic.
**AI**: identical.
**Log**: “{0} fires {1} ({2}) at {3} — {4} % to hit”.
**Limits**: night, battlefield smoke and dust do not affect the accuracy of a shot once the target is seen. No differentiated firing on the move at high speed: a firer driving at 5 km/h or at 50 km/h suffers the same penalty.
:::

The projectile flies for its time of flight (1.2 s for an APFSDS round at 2 km); the shot is resolved on arrival.

### 4.3.3 Automatic engagement

:::fiche Automatic direct fire
**Trigger**: once per second, for each armed vehicle whose weapons are not out of action, according to its rule of engagement against **land** contacts: weapons free, any enemy contact; weapons tight, **identified** contacts; weapons hold, none, except the contact of an attack order.
**What the unit does**:
1. it retains the enemy vehicles of the tactical picture that it has seen itself or received over its side's link, within range of its weapons;
2. it gives an explicit attack order priority. Otherwise, it ranks tanks first, combat vehicles and troop carriers next, and light vehicles last. It chooses the nearest target within each group;
3. it moves on if a friendly direct-fire missile is already on its way to that target or two friendly shooters have rounds in flight towards it. An explicit attack order still takes priority;
4. it fires **one main weapon** (gun, missile or rockets) per second, plus its automatic cannons and machine guns, each at a target it can see, reach and damage;
5. it tries the ammunition types in the order below and picks the first available round that reaches at least 60% of the presented armour for guns, missiles or rockets, or 80% for automatic cannons or machine guns. The chance to hit must be at least **15%**.
**Values**:

| Target | Order of choice of a gun's ammunition |
|---|---|
| Tank | APFSDS, HEAT, armour-piercing, high-explosive |
| Other armoured vehicle (30 mm or more frontal) | armour-piercing, APFSDS, HEAT, high-explosive |
| Unarmoured vehicle | high-explosive, HEAT, armour-piercing, APFSDS |

A missile is never fired at a light vehicle, nor at a target that the main gun can deal with (range and penetration): it is kept for what the gun cannot do. The database supplies the firing cycle and load. A ground automatic direct-fire weapon waits at least 15 seconds after each automatic burst (P47 game rule, at most four bursts per minute per weapon).
**Setting**: rules of engagement (unit card, formation, mission, side, Doctrine and ROE window); attack order.
**AI**: identical; the AI switches its side to weapons free on taking command, except with the cautious profile.
**Log**: “{0} fires {1} ({2}) at {3} — {4} % to hit”, then “{0} from {1} → {2}: {3}”.
**Limits**: direct fire only targets land vehicles; a helicopter is not its target. A vehicle seen as two contacts counts only once.
:::

:::attention
“Weapons tight” allows automatic fire at **identified** contacts, for direct fire as for missiles, artillery and the other weapons of the general model (which also fire at an air contact judged hostile by the IFF). An armoured formation under weapons tight therefore opens fire by itself on an identified enemy tank, and a surface-to-air battery on a hostile aircraft.
:::

:::fiche Stopping to fire (unstabilised gun)
**Trigger**: a vehicle whose gun is not stabilised has a target to engage.
**What the unit does**: it stops (braking at 4 m/s²) for 10 s, renewed as long as it is engaging; it does not fire while moving at more than 1 m/s.
**Values**: 10 s stop (STORM assumption).
**Setting**: automatic.
**AI**: identical.
**Log**: none.
**Limits**: the vehicle resumes its movement as soon as the stop ends, without seeking cover.
:::

The **practical range** of a weapon, displayed on the unit card, is the greatest distance at which the crew, stationary, would open fire by itself on a stationary tank seen from the front (probability of hit of at least 15 %), or its maximum range if that is shorter.

### 4.3.4 Anti-tank missiles

:::fiche Anti-tank missile
**Trigger**: firing of an anti-tank missile by automatic engagement or an attack order.
**What the unit does**: the missile flies at 200 m/s. Its probability of hit does not depend on the distance: it is that of its guidance. A missile **guided by the firer until impact** (wire, radio command, laser beam) requires the firer to stay alive and keep the target in sight (terrain, woods, smoke) until arrival; otherwise it is lost. A shooter can guide only one direct-fire missile at a time and waits until its flight ends before launching another, even when the launcher is ready. A “fire and forget” missile guides itself. A **top-attack** missile strikes the roof.
**Values**:

| Situation | Probability of hit |
|---|---|
| Firer stationary, or “fire and forget” missile | 0.9 |
| Missile guided by the firer, firer moving with stabilisation | 0.5 |
| Missile guided by the firer, firer moving without stabilisation | no fire |

“Fire and forget”: Javelin, Spike, MMP, Akeron, NLAW, Brimstone; the other anti-tank missiles are guided by the firer (STORM assumptions).
**Setting**: automatic.
**AI**: identical.
**Log**: “guidance lost” in the result line when the firer loses the target or is killed.
**Limits**: a missile at 4 km flies for 20 s: the target has time to pass behind a crest. No jamming of optically commanded missiles nor laser decoy, apart from active protection.
:::

### 4.3.5 Penetration and armour by face

:::fiche Face struck and obliquity
**Trigger**: every hit.
**What the unit does**: the face struck depends on the angle between the target's axis and the direction of the firer: **front** up to 45° from the axis, **flank** from 45° to 135°, **rear** beyond. The round strikes the turret (if the target has one) with a probability equal to the turret's share of the vehicle's height, and always when hull-down. Within the face, the obliquity is the deviation from the perpendicular: the armour encountered is that of the face divided by the cosine of this deviation, at most doubled.
**Values**: seven faces, each with two armour values (database values): against kinetic projectiles (and high-explosive) and against shaped charges:

| Face | Log abbreviation |
|---|---|
| Hull front, flank, rear | hull fr., hull side, hull rear |
| Turret front, flank, rear | turr. fr., turr. side, turr. rear |
| Roof | roof |

**Setting**: automatic.
**AI**: identical.
**Log**: “{0} ({1}: {2} mm against {3} mm)”, with {0} the effect, {1} the face, {2} the penetration and {3} the armour encountered.
**Limits**: no weak spots (mantlet, turret ring, floor) nor dispersion of the impact point within the face; no ricochet.
:::

Example: a firer placed 30° from a tank's axis hits it on the front face at 30° obliquity; 600 mm of armour there is worth 600 / cos 30° ≈ 690 mm. At 60° from the axis, it is the flank that is hit, also at 30°.

:::fiche Penetration by ammunition and distance
**Trigger**: every hit.
**What the unit does**: the penetration is compared with the armour of the face, kinetic or shaped-charge depending on the ammunition.
**Values**:

| Ammunition | Penetration |
|---|---|
| APFSDS round | published penetration at its reference distance, decreasing by 4 % per km beyond |
| Automatic cannon armour-piercing | published penetration, decreasing by 8 % per km |
| Full-calibre armour-piercing from a tank gun | 60 % of that of the APFSDS round |
| Shaped charge, missile, shaped-charge rocket | published penetration, constant with distance |
| High-explosive, machine gun bullet | penetration equivalent of the weapon (database value), against kinetic armour |

The decreases are STORM assumptions.
**Setting**: automatic.
**AI**: identical.
**Log**: the penetration is the third number in the result line.
**Limits**: no loss of accuracy or penetration for old or defective ammunition.
:::

### 4.3.6 Protection: reactive armour, active protection, smoke

:::fiche Reactive armour
**Trigger**: an APFSDS round, a shaped charge or a missile strikes a face carrying reactive bricks.
**What the unit does**: the brick is present with a probability equal to the remaining coverage of the face; it is then consumed and adds its effect to the armour. An **anti-reactive** munition suffers only half of it against kinetic; a **tandem charge** cancels it against shaped charge. When the database armour value already includes the reactive armour, a round that falls outside the bricks meets this armour reduced by the effect of the reactive armour (never less than 30 %).
**Values**: added effect (mm RHA), published values by family:

| Family | Against APFSDS | Against shaped charge |
|---|---|---|
| Light (Kontakt-1) | 0 | 240 |
| Heavy (Kontakt-5) | 200 | 600 |
| Relikt | 250 | 600 |

**Setting**: automatic.
**AI**: identical.
**Log**: “{0}, reactive armour” in place of the face, when a brick has functioned.
**Limits**: the full-calibre armour-piercing round and the high-explosive round do not set off a brick. A face that has lost its bricks stays bare until the end of the simulation.
:::

:::fiche Active protection
**Trigger**: a missile arrives on a vehicle carrying active protection that still has rounds.
**What the unit does**: a **hard-kill** system (Trophy, Arena…) tries to shoot down any missile; a **jamming** system only deceives missiles guided by the firer. Each attempt consumes a round.
**Values**:

| System | Against direct missile | Against top attack | Against missile guided by the firer |
|---|---|---|---|
| Hard-kill | 0.8 | 0.5 | 0.8 |
| Jamming | 0 | 0 | 0.5 |

STORM assumptions; the number of rounds is a database value.
**Setting**: automatic.
**AI**: identical.
**Log**: “destroyed by active protection”.
**Limits**: active protection acts neither on gun rounds nor on unguided rockets.
:::

:::fiche Smoke
**Trigger**: “Smoke” order (vehicle or formation), or reflex: a guided missile tracked in flight, heading towards the vehicle, comes within 3 km.
**What the unit does**: it fires a salvo from its dischargers: a cloud of 60 m radius forms 50 m in front of it and drifts with the wind for 2 min. While it lasts, it cuts the line of sight between ground units passing through it, for detection, fire and the guidance of a missile by its firer.
**Values**: radius 60 m, 50 m ahead, duration 120 s (STORM assumptions); number of salvoes: database value.
**Setting**: “Smoke” button of the unit card or of the formation; reflex: Options › Realism › Reflexes of my units.
**AI**: identical.
**Log**: none of its own; unit card “Smoke” (remaining salvoes).
**Limits**: the cloud is laid in front of the vehicle, whatever the direction of the threat. The reflex reacts to missiles of the general model (air-to-surface missiles, guided munitions) as to **anti-tank missiles fired in direct fire**: the smoke goes when the missile comes within 3 km, or at its launch when fired from closer; a missile guided by its gunner then loses its guidance. Smoke does not cut the view of an aircraft.
:::

### 4.3.7 Facing the threat

:::fiche Facing the threat
**Trigger**: once per second, a stationary vehicle without orders, when its side's tactical picture shows a located enemy land track less than 6 km away.
**What the unit does**: it turns its hull towards the nearest track, to present its front face, the best armoured.
**Values**: 6 km, beyond the practical range of tank guns and of most anti-tank missiles; rotation of 20°/s for a tracked vehicle (pivot), 10°/s for a wheeled vehicle (STORM assumptions).
**Setting**: Options › Realism › Reflexes of my units.
**AI**: identical.
**Log**: none.
**Limits**: facing two enemies coming from different directions, the vehicle faces only the nearest. A fixed installation (without road speed) does not turn.
:::

### 4.3.8 Effects behind the armour

:::fiche Effect of a hit
**Trigger**: a round that hits, after active protection and reactive armour.
**What the unit does**: the effect is drawn according to the **margin**, the ratio of penetration to the armour encountered:
- margin below 0.8: no penetration; 5 % chance of putting the optics out of action;
- from 0.8 to 1: marginal penetration; 30 % chance of damage, equally distributed between immobilisation, weapons out of action, optics out of action and loss of a crew member;
- 1 or more: penetration. A carousel-loader tank (T-64, T-72, T-80, T-90 family) penetrated in the hull flank explodes in 70 % of cases. Otherwise, the vehicle is destroyed with the probability of its class; if it survives, it may be immobilised (30 %), lose its weapons (30 %), its optics (20 %), and loses a crew member (two if the margin exceeds 1.5). Without crew, it is destroyed.
**Values**: probability of destruction after penetration (STORM assumptions), which increases with the margin up to a margin of 2:

| Class | Destruction |
|---|---|
| Tank | 0.4 to 0.7 |
| Combat or transport vehicle | 0.6 to 0.9 |
| Light vehicle | 0.9 |

**Setting**: automatic.
**AI**: identical.
**Log**: “no penetration”, “damaged”, “destroyed”, “destroyed, ammunition cook-off”; unit card “immobilised”, “weapons out of action”, “optics out of action”.
**Limits**: an immobilised vehicle keeps its turret and still fires; a vehicle whose optics are out of action fires as if without fire control. No damage is repaired (4.5). No progressive fire nor crew evacuation.
:::

### 4.3.9 Limits

- No dismounted anti-tank infantry, man-portable rocket launchers or anti-tank mines.
- No indirect fire with the tank gun, nor demolition fire on buildings in direct fire.
- The decision to fire is taken per vehicle, without platoon fire or target designation by the leader.
- Night and battlefield smoke only act on detection and line of sight, not on dispersion.
