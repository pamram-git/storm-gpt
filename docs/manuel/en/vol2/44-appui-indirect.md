## 4.4 Indirect support

Indirect fire covers artillery shells, artillery rockets and ballistic missiles: munitions fired on a curved trajectory at a **point on the ground**, without the firer seeing the target. STORM follows each round in flight, bursts it around the aim point with its dispersion, then computes what the blast and fragments do to each land unit nearby, whatever its side.

### 4.4.1 Weapons and their accuracy

Each indirect fire weapon has, in the database, a maximum range against land (and often a minimum range), an explosive mass and an **accuracy** expressed as circular error probable (CEP: half the rounds fall within this radius):

- an **unguided** munition (conventional shell, unguided rocket) has a CEP proportional to the firing distance;
- a **guided** munition (guided shell, guided rocket, ballistic missile) has a constant CEP, whatever the distance. If its navigation depends on satellites, GNSS jamming degrades it.

This distinction matters throughout this sub-chapter: only **unguided** fire is conducted in salvoes and fire missions, and only unguided fire escapes all interception.

### 4.4.2 Initiating fire

Indirect fire is initiated in three ways:

| Origin | What is fired |
|---|---|
| Automatic engagement | a unit under **weapons free** against land fires at confirmed land contacts of its side's picture that it knows (seen by itself or received over the tactical link) |
| Attack order | the designated contact, whatever the rules of engagement; a piece out of range **sets off** towards the target until within 80 % of its range (4.2.4) |
| Fire order | a salvo from a chosen launcher at a contact of the picture |

:::fiche Automatic indirect fire
**Trigger**: every second, a unit with an indirect fire weapon, under weapons free against land (or with an attack order), and a confirmed land contact within its range.
**What the unit does**: it fires if the contact is beyond its minimum range, within its firing sectors, and within a share of its maximum range (90 % by default). An **unguided** weapon fires a **salvo of 6 rounds** per contact; a guided weapon fires the number of rounds per target of the weapon employment doctrine (1 against land by default). Rounds already in flight or ordered by the side against the same contact are deducted.
**Values**: salvo of 6 rounds, 90 % of range by default (STORM assumptions).
**Setting**: rules of engagement against land; weapon employment doctrine (rounds per target from 1 to 8, firing distance from 30 to 100 % of range), by side or by unit, in the Doctrine and ROE window.
**AI**: identical; the AI also conducts its artillery with attack orders (4.6.5).
**Log**: Engagement log, departure of rounds; “{0} → {1}: {2} (burst at {3} m)” on arrival.
**Limits**: the fire aims at the contact as the picture places it at the moment of departure: a poorly located contact receives its shells off target. Automatic fire does not check the proximity of your own units (see the box below).
:::

:::fiche Fire mission and damage assessment
**Trigger**: **unguided** fire from a side at the same enemy unit.
**What the unit does**: the side fires at most **18 rounds** (three salvoes) at the same enemy unit in 5 min; then the pieces wait for the damage assessment, until the oldest of these rounds leaves the 5 min window. A destroyed enemy unit receives no more shells: the observer reports it. Two contacts of the same unit share the same mission.
**Values**: 18 rounds in 300 s per side and per enemy unit (STORM assumptions).
**Setting**: automatic.
**AI**: identical.
**Log**: none of its own; departures and bursts appear in the Engagement log.
**Limits**: the mission counts the rounds of the entire side, all pieces combined. There is no adjustment of fire by an observer: each salvo is fired at the contact's position at the moment of departure.
:::

### 4.4.3 Flight and arrival

:::fiche Trajectory of an indirect round
**Trigger**: departure of a round.
**What the unit does**: the round follows a ballistic trajectory to the aim point, fixed at departure. The initial velocity is the one that gives the published maximum range at an angle of 45°; at shorter distances, the low angle is used. Air drag is included in this equivalent velocity.
**Values**: a 155 mm shell fired at 30 km flies about 78 s (estimate, accurate to within 20 %); at half range, at the low angle, it takes only a little more than a third of the time of flight at maximum range.
**Setting**: automatic.
**AI**: identical.
**Log**: none before arrival.
**Limits**: the apex of the trajectory is a little high for missiles, whose real trajectory is flatter. A target driving at 30 km/h covers more than 600 m during the flight of a long-range shell: unguided indirect fire is poorly suited against a moving column.
:::

:::fiche Burst and dispersion
**Trigger**: arrival of a round at the aim point.
**What the unit does**: the burst point is drawn around the aim point according to a circular normal distribution of the munition's CEP (at the firing distance for an unguided munition). The blast and fragments reach **all land units** within range of the burst, **friendly and enemy alike**.
**Values**: CEP, database value.
**Setting**: automatic.
**AI**: identical.
**Log**: “{0} → {1}: {2} (burst at {3} m)” for each unit reached; a round that reaches nobody is “missed”.
**Limits**: no smoke, illumination or cluster shells, nor scatterable mines. Installations (buildings, runways, depots) are subject to their own damage rules.
:::

:::attention
Indirect fire makes no distinction between friend and foe. The automatic fire of your pieces, like the AI's, spares a contact within 400 m of one of your land units or ships. An attack order goes whatever the distance: that is your choice.
:::

### 4.4.4 Effects of blast and fragments

:::fiche Effect of a burst on an armoured vehicle
**Trigger**: a burst within range of a tank or of a combat or transport vehicle.
**What the unit does**: only two cases have an effect:
- burst **on** the vehicle (within half its length, at least 2 m): the shell strikes the **roof** with its full equivalent penetration;
- **close** burst (within the lethal radius of the blast): it strikes the **hull flank**, with an equivalent penetration that decreases as the inverse of the distance.
The effect then follows the penetration margin, as for a direct hit (4.3.8). Beyond the lethal radius, nothing.
**Values**: equivalent penetration of 33 mm per cube root of the explosive mass in kg; lethal radius of 4 m per cube root (estimates). For a 155 mm shell with 6.6 kg of explosive: 62 mm and 7.5 m.
**Setting**: automatic.
**AI**: identical.
**Log**: “{0} → {1}: {2} (burst at {3} m)”, with {2} “no effect”, “damaged”, “destroyed” or “destroyed, ammunition cook-off”.
**Limits**: a modern tank, whose roof exceeds 60 mm, has little to fear except a direct hit from a large calibre; fragments do not put its optics or external equipment out of action.
:::

:::fiche Effect of a burst on a light vehicle or a system
**Trigger**: a burst within range of an unarmoured vehicle, a launcher, a radar or a site.
**What the unit does**: the probability of putting it out of action is computed by a physical model of blast and fragments: certain if the overpressure exceeds 100 kPa; otherwise, a function of the number of still-lethal fragments that reach it. A second draw, with the same probability, may damage it: a vehicle is immobilised, another unit has its maximum speed halved.
**Values**: overpressure according to the Kinney and Graham law; steel casing of a quarter of the explosive mass, 10 g fragments projected at the Gurney velocity (about 1,100 m/s) and slowed by the air, lethal above 500 m/s; presented area of 4 m² (estimates). For a 155 mm shell with 6.6 kg: certain destruction at 6 m (blast), an even chance at around 16 m, no effect beyond about 110 m.
**Setting**: automatic.
**AI**: identical.
**Log**: as above.
**Limits**: terrain, woods and buildings do not protect from fragments; a vehicle in a covered position is as exposed as in open ground.
:::

### 4.4.5 Counter-battery

A **weapon-locating radar** (counter-battery radar) switched on sees shells, rockets and missiles in flight and locates their firing point: the battery becomes a classified contact at the estimated place, which the AI takes as a counter-battery target. Without such a radar, the departure of rounds does not locate the battery at a distance. A land piece that fires (artillery, rockets, missiles) is, however, like a vehicle in direct fire, twice as easy to see for 10 s after each round (flash, smoke and dust of the launch). To retaliate, your sensors (drones, reconnaissance aircraft, satellites, units in contact) must **detect and identify** the enemy artillery; it then becomes a contact like any other, which you attack with an attack order or with automatic fire.

:::fiche Launch point of a ballistic missile
**Trigger**: a ballistic missile (of the Iskander, ATACMS type) is fired while your side has an early warning satellite above the horizon of the launch point (space active).
**What the unit does**: 30 s after launch, your side is alerted; the launch point becomes a **contact** of your picture, located with an error of about 2 km, which you can strike.
**Values**: alert 30 s after launch; error of 1 km per axis (about 2 km at two standard deviations) (STORM assumptions).
**Setting**: Options › Realism › Space; automatic stop “Ballistic launch detected”.
**AI**: the AI strikes this point with its nearest free land unit that can reach it (4.6.5).
**Log**: “Early warning: ballistic missile launch, contact {0}”.
**Limits**: only ballistic missiles are seen; rockets, even guided, and shells are not. A launcher that moves after firing has left the point.
:::

:::fiche Setting up and "shoot and scoot"
**Trigger**: any field artillery piece or rocket launcher (indirect-fire weapon reaching 100 km at most); "Shoot and scoot" option of the side or the unit.
**What the unit does**: it does not fire on the move. After any move it sets up before firing: a salvo ordered meanwhile waits. A piece that has not moved since the start is set up. With "shoot and scoot", as soon as a fire mission is over (no salvo under way), or 2 min after its first round, the battery leaves its position for another 0.5 to 2 km away, in a direction turned away from its target, then sets up again. The enemy counter-battery radar locates it a few seconds after its first round (4.4.5): gone before the counter-fire arrives, it is no longer there.
**Values**: setting up 1 min (self-propelled), 30 s (rocket launcher), 3 min for towed guns (not simulated); displacement 0.5 to 2 km; at most 2 min of fire from one position (STORM assumptions). A rocket launcher is recognised by its launcher holding several rounds ready.
**Setting**: Doctrine window › Artillery (side); unit card › Artillery (unit: inherit, on, off). Off by default.
**AI**: the NATO doctrine switches "shoot and scoot" on, the Russian doctrine does not (massed fires from positions held).
**Log**: "Battery {0}: shoot and scoot, moves to a new position ({1} km) after {2} s of fire."
**Limits**: the move is cross-country, in a straight line; a move order of the player interrupts it; the attack order under way stays and resumes once the battery is set up again.
:::

### 4.4.6 Defence against indirect fire

**Unguided** shells and rockets are never intercepted: there is no counter-rocket, artillery and mortar defence. Guided indirect fire munitions, in particular ballistic missiles, can be engaged by surface-to-air defences like any missile (anti-missile systems fire on early warning before their radar sees the missile).

### 4.4.7 Limits

- No separate infantry mortars nor scheduled harassing or interdiction fire; no fire plan.
- No forward observer nor adjustment of fire: each salvo is fired at the position the tactical picture gives the contact.
- No special munitions (smoke, illumination, submunitions, mines, top-attack guided anti-tank munitions in indirect fire).
- Towed guns are not simulated: their setting-up time (3 min) is in the model but not used.
- Automatic indirect fire respects the authorised escalation level when geopolitics is active (9.0); an attack order does not.
