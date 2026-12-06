## 5.5 Emission control

Anything that radiates gives itself away: a radar switched on is heard well beyond its own range (5.2), it attracts anti-radiation missiles, and a radio that transmits gets a bearing taken on it. But a side that keeps silent is blind. STORM lets you set this trade-off unit by unit, by formation, by mission or for the whole side, and provides a few automatic behaviours.

### 5.5.1 The four emission postures

| Posture (card button) | What may emit | Use |
|---|---|---|
| **silent** (“Silent”) | nothing | submarine, ambush, unit in hiding |
| **navigation** (“Nav.”) | navigation radars only (surface radars of 60 km at most, blind to aircraft) | ship keeping a low profile without giving up safety of navigation |
| **radars** (“Radars”) | all radars; active sonars off | normal watch of a ship, an aircraft or a surface-to-air battery |
| **all active** (“All active”) | everything, active sonars included | active anti-submarine hunting |

**Passive sensors** (emission detectors, optics, infrared, passive sonars) work in every posture: the posture only switches off what radiates.

The posture concerns neither **jammers** (“Jamming” button on the card, 8.2) nor the **radio** (“Radio silence” button, 8.0.6), which are set separately.

**Starting posture.** Without an indication in the scenario (key `emcon` of a unit or a formation: `silence`, `navigation`, `radars`, `actif`):

| Unit | Starting posture |
|---|---|
| Submarine | silent |
| Land unit without an air surveillance radar | silent |
| All others (ships, aircraft, surface-to-air batteries, land radars) | radars |

### 5.5.2 Setting emissions

**Unit by unit.** “Emissions” line of the unit card, four buttons. The order is transmitted like other orders, with order delays (8.1).

**By level.** In the “Doctrine and ROE” window, you set a posture for the side, a mission or a formation. The setting is applied **at once** to all units of the level (it is staff work, with no order delay); a unit that later joins a mission with a posture takes it on arrival. The nearest level wins: formation, then mission, then side. The unit card recalls the posture in force: “posture: {posture} ({level})”.

:::attention
A level posture is applied **at the moment you set it** (and on arrival in a mission). A unit that you then set individually keeps its setting until the next change at level. Removing the posture from a mission or a formation does not return its units to their previous state.
:::

:::fiche Emission posture
**Trigger**: player order, level setting, arrival in a mission, or automatic behaviour (5.5.3).
**What the unit does**: it switches each of its emitting sensors on or off according to the posture: a navigation radar stays on in “navigation”; every radar in “radars”; active sonars only in “all active”.
**Values**: definition of a navigation radar: surface radar, 60 km at most, not seeing aircraft.
**Setting**: unit card (“Emissions”); “Doctrine and ROE” window; scenario key `emcon`.
**AI**: the AI's units keep the scenario's starting posture; its aircraft apply silence under threat (5.5.3) and its land units fall silent when enemy satellites pass (5.5.4).
**Log**: no line for a manual order.
**Limits**: no sensor-by-sensor setting in the interface; no emission sector (a radar switched on radiates over its whole sector); no radar in intermittent emission.
:::

### 5.5.3 Switching off according to the threat

**Aircraft** fitted with an air radar can switch their radars off on their own when they know they are within a threat (known surface-to-air defence, enemy fighters within 150 km, enemy radar detector) and switch them back on to fire. This behaviour, “Silence under threat”, is described in detail in chapter 2.5.6 with its thresholds and log lines. It is set in the “Doctrine and ROE” window › Air tactics.

Ships and land units have no equivalent automatic behaviour: their posture changes only by your orders (or those of the AI).

### 5.5.4 Falling silent when satellites pass (AI)

When the space domain is enabled, the AI knows the passes of the enemy imaging and listening satellites. One minute before a pass, its **land units** without a mission, without an attack order and without an enemy contact within 15 km **stop and fall silent**: “silent” posture and radio silence. They resume their route and their emissions 30 s after the end of the pass, or earlier if they receive a mission or come into contact.

| Difficulty | Concealment during a pass |
|---|---|
| Expert | at every pass |
| Veteran | one pass in two |
| Recruit | never |

Decision log: “Enemy imaging satellite passing: {n} ground units stop and fall silent (about {min} min)”, then “Pass over: {n} units take their route and emissions back”.

### 5.5.5 Consequences of an emission

| What emits | Consequence |
|---|---|
| Radar on | picked up by all enemy emission detectors out to the horizon (5.2), and identified by precise detectors; a possible target for **anti-radiation** missiles, which lock only onto a radar that is on; it makes enemy aircraft that know it is within range switch their radars off (2.5.6) |
| Radar off | no radar detection; a surface-to-air battery with **no** air surveillance radar on no longer has fire-control channels: its semi-active or command-guided missiles can no longer be launched (infrared homing or active radar missiles remain usable) |
| Active sonar (“all active”) | position of ships and submarines instead of a bearing (3.3); it **is not intercepted** by the enemy |
| Jammer on | heard as an emitter by emission detectors; a target for missiles that home on the jammer (8.2) |
| Radio transmitting | heard for 10 s by detectors able to listen to communications (5.2.2) |

An **anti-radiation missile** fired at a radar that switches off loses its target: its seeker no longer finds an emitter.

**Ship without power.** A ship whose damage cuts its power switches off its radars and active sonars; it switches them back on if power returns (3.2).

:::conseil
**Switch on late, switch off early.** A frigate in “navigation” posture stays invisible to detectors looking for its surveillance radars, while itself hearing enemy radars. Keep a radar picket (airborne early warning aircraft, forward ship) emitting for the whole group, and let the others listen: the tactical picture is shared (8.0.8). Switch to “radars” when the threat is confirmed; a surface-to-air battery can fire its semi-active missiles only with its radar on.
:::

:::fiche Radio silence
**Trigger**: “Radio silence” button on the unit card (“Transmit” to lift it); AI: enemy satellite passes.
**What the unit does**: it still receives orders and its side's picture, but no longer transmits its detections and no longer relays for others. Enemy detectors able to listen to communications no longer hear it (unless one of its jammers is on). Its own detections remain in its local memory (30 s).
**Values**: not applicable.
**Setting**: unit card; the network is recomputed within the second.
**AI**: see 5.5.4.
**Log**: none; “Network” line of the card: “radio silence”.
**Limits**: a unit in radio silence that was a relay cuts off the units that went through it (8.0.5); there is no intermediate discipline (grouped reports, brief transmissions).
:::

### 5.5.6 Limits

- No low probability of intercept for radars; a radar emission is heard in full or not at all.
- No interception of active sonars.
- No sensor-by-sensor setting; a posture concerns all of the unit's emitters.
- Ships and land units do not adapt their posture to the threat on their own.
