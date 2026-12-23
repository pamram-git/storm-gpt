## 6.2 Range and Range Circles

A STORM weapon does not have one range, but three:

- the **published range**, database data fixed by target domain (anti-air, anti-ship, anti-ground, anti-submarine), along with its **minimum range**;
- the **kinematic range** of a missile, recalculated at the moment of firing based on the altitudes and speeds of the shooter and the target: what the missile can actually fly here and now;
- the **firing distance**, the portion of the range your units agree upon before opening fire on their own, governed by doctrine.

What the interface displays (unit data card, circles on the map, firing menus) is always the published range. What the unit uses to decide to fire independently is the shortest of the three. This subsection explains how they combine, then what the range circles represent.

### 6.2.1 Published Range and Minimum Range

:::fiche Weapon Published Envelope
**Trigger**: any fire, ordered or automatic.
**What the unit does**: It measures the horizontal distance between itself and the aimed point (the contact's position in its side's tactical picture), ignoring altitude differences. The weapon must reach the target's domain (a zero range against that domain excludes it), the target must be within the launcher's engaging sector, and the distance must fall between the weapon's minimum and maximum range against that domain.
**Values**: max and min range per domain: database data. A weapon can reach far against a ship but not at all against an aircraft, or vice versa.
**Adjustment**: automatic.
**AI**: identical.
**Log**: a fire outside the envelope is refused and shown in the Engagement Log: “{0}: fire from {1} at {2} impossible, target at {3} km below minimum range of {4} km” or “{0}: fire from {1} at {2} impossible, target at {3} km beyond range of {4} km”.
**Limits**: the published range describes firing under ideal conditions; it says nothing about what a missile can fly from a different altitude or against an escaping target (6.2.2). Mines have no firing range: they are deployed in a zone.
:::

In the “Attack with…” menu of a contact, a weapon unable to target it remains in the list grayed out with its reason: “below minimum range ({0} km)” or “out of range (target at {0} km)”. In the “Fire: {0}” window opened by the “Fire” button on a weapon from the unit data card, contacts beyond the published range are marked “out of range”, and the window displays “No contact in range for this weapon.” if there are none.

### 6.2.2 Kinematic Range of Missiles

A STORM missile flies according to an energy model: thrust during burn, then drag, stronger in dense air and during turns. This model is calibrated so the missile recovers its published range during a **reference shot**, unique to its family; fired under other conditions, it reaches further or shorter.

| Family | Reference Shot (STORM assumptions from database) |
|---|---|
| Air-to-Air Missile | head-on encounter at 10,000 m, shooter at 300 m/s, target at 10,000 m approaching at 300 m/s |
| Surface-to-Air Missile | ground launch (10 m), stationary, pitch 1.2 rad (~69°), fixed target at 5,000 m |
| Air-to-Surface Missile | fired at 5,000 m and 250 m/s toward a fixed target at sea level |
| Surface-to-Surface Missile | launched from sea-level launcher (10 m), pitch 0.2 rad (~11°), fixed target at sea level |
| Glide Bomb | released level at 250 m/s, at its max release altitude (database data) or, failing that, at 10,000 m |
| Unpowered Guided Bomb | released level at its max release altitude and speed (database data) or, failing that, at 5,000 m and 300 m/s |

When a cruise or anti-ship missile does not publish its flight altitudes, the database assigns a standard profile (STORM assumptions): 50 m cruise for a strike missile, 15 m for anti-ship, followed by a terminal phase ≤10 m over the last 10 km.

:::fiche Kinematic Range
**Trigger**: whenever a unit considers self-firing a missile, glide bomb, or other munition with a flight model.
**What the unit does**: It calculates the distance the munition can actually travel from four parameters:

| Parameter | Origin | Effect |
|---|---|---|
| Shooter altitude | shooter position (min 10 m) | higher = less dense air = missile flies farther |
| Shooter speed | aircraft speed; zero for ships, batteries, vehicles | fast aircraft gives initial momentum to missile |
| Target altitude | tactical picture | against aircraft, missile flies at target's altitude |
| Closing speed | contact speed and heading projected on line-of-sight | positive if approaching, negative if retreating |

Against aircraft, kinematic range is the distance the missile travels at target altitude until it can no longer maneuver, plus/minus the path the target makes toward or away from it. Against ships or ground targets, the missile follows its flight profile (cruise altitude, then terminal altitude on the final leg); kinematic range is the longest firing distance at which it still reaches the target.
**Values**:

| Quantity | Game Value |
|---|---|
| Launch from surface (ship, battery, vehicle) | zero initial speed, climb at 0.6 rad (~34°) vs aircraft, 0.3 rad (~17°) vs surface/ground |
| Launch from aircraft | at aircraft speed, level flight |
| Altitude rounding (shooter & target) | in 500 m increments |
| Speed rounding (shooter & closing) | in 25 m/s increments |
| End of flight, rocket motor missile | below minimum maneuver speed after burnout |
| End of flight, air-breathing missile | fuel exhausted & speed below 85% of cruise, or below minimum |
| End of flight, all missiles | surface contact, or max flight duration (20 h) |

Cruise altitude, terminal altitude, minimum speed, and speed tables: database data.
**Adjustment**: automatic.
**AI**: identical.
**Log**: none specific. A missile running out of energy before reaching its target finishes “out of energy” in the Engagement Log.
**Limits**: target is assumed to maintain its instantaneous closing speed; a target turning back after firing lengthens the path and may deplete the missile. Rounding makes the calculation approximate within one increment.
:::

Flight tendencies, all derived from the flight model, summarize as follows:

- a missile launched low and slowly carries much shorter than its published range: dense air brakes the missile throughout flight;
- against a retreating target, range collapses: the missile must chase instead of intercept;
- against an approaching target, range extends by the path the target covers;
- air-breathing missiles (ramjet, turbojet) fly farther at high altitude than low.

Example: The AIM-120C AMRAAM has a published range of 90 km (database data), calibrated to the reference air-air shot. A fighter at 10,000 m and 300 m/s, facing an aircraft approaching at the same level and speed, reproduces these conditions: its kinematic range is ~90 km; an aircraft firing at an aircraft takes 45% of this reach (2.8.1): it autonomously fires at ~40 km. A surface-to-air battery firing the same missile, with the default firing distance of 85% (6.2.3), would engage at ~76 km. The same fighter, lower/slower, or vs a retreating aircraft, must wait much closer, even though its range circle still shows 90 km.

:::attention
The published range always bounds automatic fire: even if the calculated kinematic range exceeds it (very high launch, rapidly approaching target), the unit will not fire beyond the published range.
:::

### 6.2.3 Firing Distance

:::fiche Automatic Firing Distance
**Trigger**: a unit fires autonomously, using free weapons against the contact's domain (under weapons tight, at a contact identified or judged hostile by the IFF), or on a contact ordered to engage.
**What the unit does**: It only fires if the distance to the contact is ≤ its firing limit, then selects among ready launchers the weapon with the highest published range. The firing limit depends on weapon type:

| Weapon | Firing Limit |
|---|---|
| Missile, glide or guided bomb (flight-model munition) | shortest of: published range, firing distance × kinematic range |
| Wire-guided torpedo & other non-flight-model weapons | firing distance × published range |
| Wireless torpedo | published range × min(firing distance, 33%) |
| Air-to-air missile fired by an aircraft at an aircraft | shortest of published range and kinematic range, × 45% on a closing target, × 25% on an opening one (2.8.1) |

It never fires below minimum range.
**Values**: default firing distance (STORM assumption): 85% vs aircraft (which can still evade), 90% vs ship, ground target, or submarine; an aircraft firing at an aircraft follows its own shares, 45% and 25% (2.8.1). Adjustable 30–100%; against air, the value set also replaces an aircraft's 45%.
**Adjustment**: Doctrine & ROE window, “Weapon Employment” section, row “Firing Distance (% of range)” per target domain; scenario table `[[weapon_doctrine]]` (keys `side`, optional `unit`, `domain`, `rounds`, `range_pct`), unit setting overriding faction setting.
**AI**: identical, same defaults.
**Log**: Unit Reasoning window, e.g., “Free weapons: engages {0} contact(s) in range.”.
**Limitations**: wireless torpedo heads to where the target was at firing time; thus launched close so its seeker can find it there.
:::

“Per target domain: engagements fired at a contact and firing distance (% of weapon range). Default: 2 rounds vs aircraft at 85%, 4-round salvo vs ship, 1 round otherwise at 90%.”

Two special cases follow their own rules:

:::fiche Anti-Munition Defense
**Trigger**: a ship or ground unit detects an incoming enemy munition targeting a surface or ground target.
**What the unit does**: Engages the closest munition with a missile or cannon. Distance is measured in 3D (munitions altitude included).
**Values**: firing limit at 90% of range (kinematic and published, as above), regardless of doctrine. vs ballistic missile: 40% of published range and 40% of kinematic range (STORM assumptions), since long-range shots at targets falling at multiple km/s miss.
**Adjustment**: automatic.
**AI**: identical.
**Log**: Engagement Log (unit fire, with targeted munition).
**Limitations**: artillery shells and unguided indirect fire are not engaged.
:::

:::fiche Unpowered Bomb Release
**Trigger**: an aircraft must release an unpowered bomb onto a point.
**What the unit does**: Salvo waits until the bomb's trajectory, calculated from aircraft altitude and speed to the target ground, hits the aimed point. Bomb range therefore depends entirely on the releasing aircraft.
**Values**: N/A (drop calculation each tick).
**Adjustment**: aircraft altitude and speed (flight plan, unit data card).
**AI**: identical.
**Log**: none specific.
**Limitations**: a low/slow release falls short: aircraft must get closer.
:::

### 6.2.4 Ordered Fire vs Automatic Fire

The two paths use different range checks:

| Path | Range Verified |
|---|---|
| Automatic fire (free or tight weapons) | firing limit: firing distance & kinematic range (6.2.3) |
| Attack order (contact menu, “Attack with selected ({0})”) | acceptance based on published range; subsequent fire based on firing limit |
| Direct fire (“Fire” window, “Attack with…” menu) | published range & minimum range only |

An attack order is accepted by a unit possessing a weapon reaching the contact's domain; otherwise: “No unit in selection has a weapon that reaches C{0}”. The Unit Reasoning window then compares distance to the longest published range of remaining weapons: “Attack C{0}: in range ({1} km), fires when weapon ready.” or “Attack C{0}: out of range ({1} km for {2} km), closing.”. A unit displaying “in range” may still hold fire: it waits for the contact to enter its firing limit.

:::attention
Direct fire does not calculate kinematic range. A missile you manually fire at the edge of its published range, from low altitude or vs a retreating target, may run out of energy before impact. Automatic fire will not waste ammunition this way.
:::

:::conseil
To extend air-to-air missile range, fire high and fast at an approaching target. Conversely, to evade an enemy missile, descend and turn away: its kinematic range collapses (see also evasion and beam riding, 2.5).
:::

### 6.2.5 Range Circles on the Map

:::fiche Selected Unit Range Circles
**Trigger**: “Ranges” toolbar button pressed, and a living unit selected on the map.
**What the interface does**: Draws a circle around the unit per weapon and sensor type, each at its longest range, with a label on the circle; circles update every second and track the unit. A box, bottom-right above distance scale, lists all circles with color and line style, readable even when off-screen.

| Line Style | Represents | Label |
|---|---|---|
| Solid, red or pink | longest published range per weapon type (missile, cannon, rocket, bomb, torpedo), all domains combined | weapon type, range, then in parentheses domains where it hits max, e.g., “missile 150 km (air, surface)”; distance uses your measurement units |
| Thin dotted, same color | practical range of a direct-fire vehicle weapon when shorter than max | “{0}: fire {1}” |
| Dashed | range of each active sensor type (radar, ESM, visual, IR, sonar) | “(5 m², 50 %)” for radar with reference range, “(max.)” otherwise |

**Values**: weapon ranges are published ranges (database data); practical range is the longest distance a stationary crew automatically opens fire on a frontal tank with ≥15% hit probability (STORM assumption, see 4.3). Radar range is detection range for 5 m² target with 50% probability per sweep (see 5.1).
**Adjustment**:
- “Ranges” toolbar button (“Selected unit sensor and weapon ranges”), or Display menu › “Ranges of selected unit”; choice persists across sessions;
- Options › Display › “Displayed ranges”: “weapons & sensors” (default), “weapons”, or “sensors”.

**AI**: N/A (display aid).
**Log**: when circles active, map legend reminds “Selected unit range circles: see bottom-right box.”.
**Limitations**:
- weapon circles show published range, not kinematic or firing distance (6.2.2 & 6.2.3): enemy aircraft in a missile circle isn't necessarily reachable, especially if low or retreating;
- only one circle per weapon type: the longest-range weapon; ranges vs other domains and minimum ranges are not drawn (check database data card below);
- circle drawn while launcher exists on data card, even empty or destroyed; decoys and mines have no circle;
- turned-off sensors have no circle; sensor circle ignores terrain, horizon, and actual target signature;
- one unit at a time: the selected unit.
:::

The same ranges appear elsewhere in the interface:

- the **unit data card**, “Armament” section: hovering a weapon shows its longest published range; hovering a sensor shows its range;
- the **database data card** (link from weapon/sensor/platform name): a “Ranges” block draws concentric circles per range, with its domain (“anti-aircraft”, “anti-ship”, “anti-ground”, “anti-submarine”), “minimum range” dashed, and for sensors “maximum range” and “detection of 5 m² target”. For platforms, title becomes “Ranges · longest range per weapon and sensor”. When ranges vary too greatly, drawing switches to logarithmic scale: “Logarithmic scale (ranges too different for linear): each gray circle equals ten times the previous.”;
- the **scenario editor**: “Ranges” checkbox draws “Detection circles (thin line) and weapon ranges (dashed) of selected units, or all if none selected” (see volume 4).

:::conseil
Before engaging, select your unit and set displayed ranges to “weapons”. A contact in the circle is merely a candidate: if it flies low or retreats, close in, or let the unit fire autonomously; it will wait for the optimal distance instead of wasting a missile.
:::
