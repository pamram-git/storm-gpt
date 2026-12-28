## 5.2 Passive detection of emissions

A radar that emits carries much further than it sees: its signal, which only has to make the outward trip, is heard by a passive receiver at distances where its own echo would be imperceptible. STORM simulates these **emission detectors** (called ESM in the interface: aircraft radar warning receivers, ships' intercept suites, land direction finders) with a one-way link budget. They only give a **direction**; the position comes from the tactical picture's target motion analysis.

### 5.2.1 What a detector hears

| Source | Who hears it |
|---|---|
| Radar on (ship, aircraft in flight, ground unit) | any emission detector |
| Radar jammer on | any emission detector |
| Radio or data link that has just transmitted | only detectors capable of intercepting communications |
| Communications jammer, GNSS jammer on | only detectors capable of intercepting communications |
| Fibre-optic link, active sonar | nobody |

A detector **capable of intercepting communications** is a detector whose published band goes down to 500 MHz or lower (ships' intercept suites, communications direction finders). Aircraft radar warning receivers, which start higher, only hear radars and radar jammers.

The detector sees the air, surface and land domains; it is subject to the horizon and to terrain like radar (5.1.4, 5.1.5). A submarine keeps it at any depth (3.3.7).

### 5.2.2 The link budget

For each emitter of the target, the engine computes the received power (in dBm):

P received = peak P (dBm) + gain of the transmitting antenna in the direction of the receiver + 20 log(λ / 4πR)

and retains the strongest emitter. The **margin** is the difference between this power and the detector's sensitivity (database value, otherwise −65 dBm, the typical maximum sensitivity of a radar warning receiver according to the US Navy's electronic warfare handbook, NAWCWD TP 8347). The probability of intercept per sweep rises linearly from 0 to 1 between a margin of −3 dB and a margin of +3 dB.

**The main lobe.** A rotating antenna sweeps the whole horizon: its main lobe passes over the receiver at each turn, and it is its gain that counts. An airborne fire control radar only sweeps a sector of ±60° ahead of the aircraft; a receiver outside this sector only receives the sidelobes, 30 dB lower.

| Emitter parameter | Origin |
|---|---|
| Peak power | database value, otherwise template by role (10 kW for an airborne radar, 100 kW for a surveillance radar, 1 MW for a long-range early warning radar) |
| Antenna gain | computed from the published beamwidths or diameter (efficiency 0.6), otherwise 30 dBi raised with frequency |
| Frequency | database value, otherwise X band for an airborne radar, S band for the others |
| Radar jammer | its power and gain, in X band, radiating over the whole horizon |
| Radio | assumed power (STORM assumption): 50 W for a tactical radio, 200 W for a data link, 400 W for an HF set, 1 W for the control radio of an FPV drone; omnidirectional antenna; −20 dB for a low probability of intercept system |

**Orders of magnitude.** A 100 kW, 33 dBi surveillance radar in S band gives −38.5 dBm at 300 km: a detector with a sensitivity of −65 dBm hears it with certainty at any distance up to the horizon. In practice, **the interception of a radar is limited only by the horizon and by the detector's maximum range**. A 50 W radio in low VHF (60 MHz) is heard at about 50 km with the same sensitivity; a 400 W HF set, up to the horizon.

:::fiche Intercepting a radar
**Trigger**: at each sweep of an emission detector, against each enemy unit with a radar or radar jammer on, within the detector's maximum range and above the horizon.
**What the unit does**: it computes the margin of the strongest emitter, draws at random, and obtains a **bearing** on the target if terrain does not mask it. If the detector identifies emitters precisely (database value), the target is **identified** (its type is known); otherwise it is **classified**.
**Values**: sensitivity (database value, otherwise −65 dBm); certainty at +3 dB, nothing below −3 dB (STORM assumption); sidelobes −30 dB (STORM assumption); bearing accuracy: database value, at least 1°.
**Setting**: none. A passive detector is never switched off by the emission posture.
**AI**: identical.
**Log**: no line; the contact appears with “ESM” in the Sensors column, first as a bearing.
**Limits**: no pulse analysis nor threat library: a “precise” detector recognises any emitter; no interception of active sonars; a detector does not distinguish two emitters on the same bearing; heard in two clearly different directions, they make two contacts.
:::

:::fiche Intercepting communications
**Trigger**: at each sweep of a detector capable of intercepting communications, against each enemy unit that has transmitted on the radio in the **last 10 seconds**, or whose communications or GNSS jammer is on.
**What the unit does**: it computes the margin of the best emitter whose band overlaps its own, draws at random and obtains a bearing. A radio is recognised as a radio: the contact stays at the “detected” level by this route (if the same unit is also heard on radar, the classification level comes from the radar).
**Values**: assumed powers from the table above; 10 s transmission window (STORM assumption).
**Setting**: realism setting “Command networks”: only in “full” mode (8.0.7).
**AI**: identical.
**Log**: none.
**Limits**: the content of messages is not exploited; HF interception obeys the horizon like the other bands (no ionospheric propagation for interception).
:::

**Who transmits on the radio?** A unit connected to its side's network transmits each time it **passes a detection** to its side and each time it **relays** for another unit. A unit that sees the enemy and reports it therefore makes itself heard. Only **radio silence** (8.0.6) makes it mute: it receives, but neither transmits nor relays.

### 5.2.3 The bearing

A passive detection gives the **direction** of the target from the sensor's position, affected by a random error (standard deviation: the sensor's accuracy). It gives neither distance nor altitude.

To smooth the noise, the tactical picture groups the successive bearings of the **same observer**: those taken less than 200 m and less than 15 s from the previous one are averaged into a single one, whose error decreases as the square root of the number of bearings averaged (a bearing tracker). A contact keeps at most 80 averaged bearings, over 20 minutes at most.

As long as the position is not resolved:

- the contact is placed **on its last bearing**, at half the sensor's range (at most 100 km), with an uncertainty area as large as this assumed distance;
- it is an **estimated position**: the label and the Error column of the Contacts window say so (“estimated position”), and the speed is not displayed;
- the tooltip shows “estimated position (bearing {0}°), not measured; an aircraft can be shot at with an air-to-air missile only once its position is measured”;
- the map draws the last bearing as a **sector** as wide as its uncertainty (two standard deviations each side, from 0.5° to 15°), which fades with distance, and up to three older bearings, taken a minute apart, as thin dotted lines (legend “Passive bearing (direction only)”).

An aircraft does not fire an air-to-air missile at a contact whose position is not measured, even on an attack order (2.8).

### 5.2.4 Target motion analysis

STORM computes the position of a passive contact by **target motion analysis** on the bearings kept (pseudo-linear least squares, then maximum likelihood fitting). Two models are tried at each new bearing; the better one is retained.

| Model | Conditions | Typical use |
|---|---|---|
| **Fixed target** (cross-fix) | bearings from the last 10 seconds, taken from at least two points more than 1 km apart | two aircraft or two ships hearing the same radar |
| **Constant-velocity target** | at least 6 bearings covering at least 3 minutes, and observers that deviate by at least 300 m from a straight course at constant speed | a single ship or aircraft that manoeuvres |

A solution is only accepted if it is consistent:

- the bearings fit the solution (mean deviation of the order of their accuracy);
- the target is ahead along the last bearing, within 1.5 times the sensor's range;
- its speed is below 400 m/s;
- its error (two standard deviations, taken from the solution's covariance) is less than 30 % of its distance.

**The error reflects the geometry.** A straight leg does not fix the distance of a moving target: it could be anywhere along the line of sight, with the appropriate speed. That is why the manoeuvre rule exists, and why the error stays large as long as the geometry is poor. Two well-spaced sensors fix a target in a few seconds.

Once the position is resolved, a single bearing **corrects** the position across the line of sight as long as the contact has had a measured position (radar, optics, active sonar) in the last 2 minutes; beyond that, target motion analysis decides again.

:::fiche Passive target motion analysis
**Trigger**: at each new bearing of a contact without a recent measured position.
**What the unit does**: nothing: it is the side's staff that computes. The contact changes from “bearing only” to a position with an uncertainty area as soon as a solution is accepted; its speed and heading become visible.
**Values**: see the two tables above (STORM assumptions); a measured position held for 2 min (STORM assumption).
**Setting**: through your manoeuvres. To fix an emitter with a single platform, make it leave its course: a change of heading of 30 to 60°, held for a few minutes, is generally enough.
**AI**: identical: the AI's picture is computed in the same way, but its units do not manoeuvre on purpose to resolve a passive contact.
**Log**: none.
**Limits**: the target is assumed fixed or at constant velocity: a manoeuvring emitter skews the solution until the old bearings leave the window; no estimation of altitude from bearings (a purely passive air contact is placed at altitude 0).
:::

:::conseil
**Hunting in silence.** Two fighters with radars off, 20 to 30 km apart, that hear the radar of an airborne early warning aircraft or a frigate obtain a position on it in a few seconds by cross-fix. The contact “identified” by a precise detector can be attacked without ever switching on a radar, if the weapon allows it (anti-radiation missile, or active-seeker missile fired at the estimated position).
:::

### 5.2.5 Limits

- A detector measures only direction; no range measurement by amplitude, no geolocation by time difference of arrival.
- No threat library nor classification error: classification depends solely on the detector's accuracy level.
- An active sonar is never intercepted (3.3).
- Radio interception assumes that radios transmit at every report: there is no emission discipline finer than radio silence.
- The default sensitivity (−65 dBm) is generous: virtually all radars are heard up to the horizon.
