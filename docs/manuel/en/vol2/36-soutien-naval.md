## 3.6 Naval support and missions

This chapter brings together what makes a naval force last and what organises it: replenishment at sea, tankers, surface and anti-submarine patrol missions, dipping-sonar helicopters, escort of transports and, as seen from the ship, the operation of a flight deck.

### 3.6.1 Replenishment at sea

A **tanker**, in STORM's sense, is any ship of your side that carries a **fuel cargo** (database value: the vessel's cargo bunkers). Its card shows “Fuel cargo: {0} t”.

:::fiche Replenishment alongside
**Trigger**: select the ships to be replenished, then right-click on the tanker: “Replenish {0} ship(s) alongside”. The notification confirms “{0} ship(s) will replenish from {1}”. Only the surface ships in the selection are sent. The same order is offered on a supply ship carrying munitions only; its card then shows “Munitions for others: {0} round(s)”.
**What the unit does**:
1. **Joining**: it aims for a station 60 m off the tanker's starboard beam (the second receiver to port; the next ones wait their turn in line 800 m astern). Far from the station (more than 1.5 km), or if the tanker is almost stopped (less than 2 kt), it steers straight for the station at full speed and slows down on approach. Near the station and with the tanker under way, it settles on the station line and matches its speed to the tanker's, more or less depending on whether it is ahead or astern.
2. **Transfer**: as soon as it is within 120 m of the tanker and the tanker is making 15 kt at most, fuel passes at 70 kg/s (about 250 t/h, one replenishment station).
3. **End**: when it is full or the cargo is empty, it breaks away, keeping the tanker's course and speed.
**Values**:

| Quantity | Value |
|---|---|
| Station | 60 m off the starboard beam |
| Transfer distance | 120 m |
| Maximum tanker speed | 15 kt |
| Tanker considered stopped | less than 2 kt |
| Rate | 70 kg/s |

STORM assumptions.
**Setting**: radial menu on the tanker; the tanker itself keeps its orders (you can have it steam in a straight line at 12 kt during the transfer).
**AI**: the AI replenishes its surface ships below 40 % fuel and keeps a tanker behind each patrol (3.6.2, 3.7).
**Munitions**: a supply ship may also carry munitions for the others (scenario: `supply = [{ weapon = "…", count = … }]` on the unit). Alongside, a surface receiver refills, launcher by launcher, those of a weapon the supply ship carries (compatible ships: same weapon), up to their capacity; one launcher's load crosses in one go every (mass of the rounds ÷ 8 kg/s) seconds (about 30 t/h, STORM assumption). A ship with no fuel to take replenishes munitions only; the replenishment ends when fuel and munitions are both done. Log: “{0} took {1} {2} from {3}”. The AI also sends alongside a ship with an empty launcher of a weapon a supply ship of its side carries.
**Log**: “{0} took {1} t of fuel from {2}”.
**Limits**: no provisions, and mounts' reserves and magazines are not refilled (launchers only); one station per side (two receivers at a time, the others waiting astern); no effect of sea state on the transfer. Replenishment stops if either ship is lost or if the receiving ship receives a movement order (including automatic torpedo evasion).
:::

:::conseil
**Example.** A frigate with 500 t of fuel that has fallen to 35 % must take on 325 t: at 70 kg/s, it needs about 77 minutes alongside. Have the tanker steam in a straight line at 10–12 kt, away from threats, and give the frigate no other movement order during that time.
:::

:::attention
Several ships sent to the same tanker sort themselves out: two alongside, the others in line astern.
:::

### 3.6.2 Surface and anti-submarine patrols

Two naval missions are created in the “Missions” window or by right-clicking on the map (“New mission here”): **surface patrol** and **anti-submarine patrol**.

:::fiche Naval patrol
**Trigger**: an active surface or anti-submarine patrol mission, with ships assigned.
**What the unit does**: it goes from point to point in the mission zone: four points at 60 % of the radius, north, east, south and west of the centre (or, for a zone drawn as a polygon, a point 60 % of the way between the centre and each vertex). A point is reached within 3 km (or 30 % of the radius if the zone is small).
**Values**:

| Mission | Speed |
|---|---|
| Surface patrol | 9 m/s (≈ 17.5 kt), at most the maximum speed |
| Anti-submarine patrol | 5 m/s (≈ 9.7 kt), to limit the self-noise of hull sonars |

STORM assumptions.
**Setting**: “Missions” window (zone, units); rules of engagement and emissions through the “Doctrine and ROE” window (an anti-submarine patrol does not switch on its active sonars by itself: set it to “all active” if you wish).
**AI**: the AI creates its own patrols; it adds a tanker on station and, for anti-submarine patrols, dipping-sonar helicopters (3.7). It assigns neither tankers nor unarmed ships to them.
**Log**: no line of its own.
**Limits**: no anti-submarine protective formation (screen) and no zigzag; each ship follows the same points.
:::

### 3.6.3 Dipping-sonar helicopters

The operation of the dipping sonar is described in 3.3.6. In practice:

- give the order “Dip the sonar here” at the desired point; the helicopter stops there and descends to 30 m;
- it detects nothing in transit: the sonar works only in a low hover;
- move it from station to station (a new “Dip the sonar here” order each time) to cover a zone;
- watch its fuel: hovering has no specific automatic return, it is the aircraft's return threshold (bingo) that brings it back.

:::conseil
Around a group, a ring of stations at 15 km held by two diametrically opposed helicopters, changing station every ten minutes, is the conduct the AI follows. It covers the zone where a submarine would position itself to fire on the group.
:::

### 3.6.4 Escort of transports and convoys

You escort a transport by giving your escorts route orders that precede it, or through a patrol along its route. More simply, give the group a **convoy mission**. The AI, for its part, has an automatic escort behaviour (3.7): it places its escorts 3 km ahead of the transport, spread across its bow, choosing anti-submarine vessels first if enemy submarines are known.

:::fiche Convoy mission
**Trigger**: Missions window, type "convoy" (speed and loss threshold adjustable): press at the gathering point, then click the destination; in the scenario file, start and arrival points and, if needed, the points of the itinerary. Assign the convoy's ships and their escorts to it.
**What the units do**:
- **Roles**: the escorts are those the scenario names; failing that, the armed ships (weapons against surface or submarine targets) carrying no cargo for the others. The other ships form the convoy. A group of ships that are all armed forms the convoy without escort.
- **Gathering**: each convoy ship joins its place in the formation at the first point; once they all are there, the convoy leaves.
- **Route**: the formation (rows of three ships abreast, 1 km apart) goes from point to point to the destination, at the mission's speed, or at the slowest ship's if lower.
- **Screen**: the escorts hold stations evenly spread on a circle around the convoy's centre (the first dead ahead), 4 km beyond the formation; far from their station they go there at full speed, otherwise at the convoy's speed plus 2 kt.
**Values**:

| Quantity | Value |
|---|---|
| Common speed | 1 to 40 kt (10 kt by default) |
| Loss threshold | 0 to 100 % (50 % by default) |
| Spacing in the formation | 1 km, three ships abreast |
| Gathering reached at | 1.5 km from its place |
| Screen radius | 4 km beyond the formation |

STORM assumptions.
**End**: succeeds once every convoy ship still afloat has arrived; fails as soon as the share of convoy ships lost exceeds the threshold (with 50 %, losing one ship of two is not enough, losing two of three is).
**Log**: "Mission {0}: convoy arrived, {1} ship(s) at the destination, {2} lost of {3}" or "Mission {0} failed: convoy lost beyond its threshold (…)". The map draws the itinerary dashed; the Missions window shows "3/4 ships, 1 lost".
**AI**: with the doctrine option `naval_missions`, the AI puts its transports under way in a convoy mission with their escorts (3.7).
**Limits**: no zigzag nor change of route in front of a threat; a convoy ship that leaves the mission does not count as lost; the escorts do not hunt a contact on their own (their rules of engagement apply).
:::

### 3.6.5 The flight deck as seen from the ship

A ship with a flight deck described in the database (aircraft carrier, amphibious assault ship) is a **moving base**. The rules for employing embarked aircraft are in the air chapter; here is what depends on the ship.

:::fiche Flight deck operations
**Trigger**: permanent for a flight-deck ship carrying aircraft.
**What the ship does**:
- **Mobile base**: the base of its aircraft is its current position, at deck height; aircraft on the deck move with it.
- **Catapult launch**: a fixed-wing aircraft takes off only when the catapults are free, one every N seconds (the ship's launch interval, database value: 30 s for the Charles de Gaulle). Helicopters take off from their spots without waiting.
- **Deck landing**: a returning aircraft flies the pattern around the ship (within 10 km, at holding speed) and lands when the deck is free, the one lowest on fuel first, one every 45 s, within 3 km of the ship. Launches and recoveries never overlap. Helicopters land on their spots.
- **Deck closed**: ship sunk, out of action, or having lost half its damage points. Nothing takes off; returning aircraft head for another deck of their side, otherwise for the nearest runway in service, otherwise they circle above the ship until exhaustion. Aircraft on the deck of a sinking ship are lost with it.
- **Sea state**: no catapult launch or deck landing of aircraft above sea 6, nor of helicopters above sea 5 (at the ship). Returning aircraft wait above the ship for the sea to calm down, or divert.
- **Magazine**: the ship can carry a stock of munitions (declared in the scenario); its aircraft rearm from it on the deck as at an air base.
**Values**:

| Quantity | Value |
|---|---|
| Launch interval | database value |
| Recovery interval | 45 s (published US Navy order of magnitude) |
| Deck height | 20 m |
| Pattern / landing radius | 10 km / 3 km |
| Deck closure | half the damage points lost |
| Maximum sea state | 6 (aircraft), 5 (helicopters) |

STORM assumptions except the launch interval.
**Setting**: automatic; the ship's speed and heading are free.
**AI**: identical for its aircraft carriers.
**Log**: see the air chapter.
**Limits**: wind over the deck is not modelled (the ship does not need to turn into the wind); no speed or heading limit during operations; without a catapult (ski-jump or flat deck), take-offs are further apart and the take-off mass is limited (2.2.5).
:::

:::attention
An aircraft carrier that has lost half its damage points closes its deck, even if it remains fast and afloat. Its aircraft in flight must find another deck or a runway: keep a diversion base within reach of your embarked air groups.
:::

### 3.6.6 Limits

- Munitions at sea: launchers only (not reserves or magazines); no replenishment in port.
- No astern refuelling, nor refuelling by helicopter.
- Patrols have neither an anti-submarine screen nor a zigzag; a convoy has a screen but does not zigzag.
- Wind over the deck and the ship's heading during air operations are not modelled.
