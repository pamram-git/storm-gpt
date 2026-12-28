## 5.4 The tactical picture

The tactical picture is what your side believes it knows about the enemy: a list of **contacts**, each with an estimated position, an area of uncertainty, a speed, a heading and a level of knowledge. It is built once per second from detections alone, without ever consulting the true position of the units. It is on this picture that you give your orders, that your units fire on their own initiative and that the AI plans.

### 5.4.1 One picture per side

Each side has **a single picture**, fed by all its units. A unit's detection enters it:

- **immediately**, if the side has no means of communication in the scenario, or if the “Command networks” setting is on “off” (perfect sharing);
- otherwise, **after the transmission delay** of the path from the unit to the root of its side's network, with a widened error (8.0.8);
- **never**, if the unit is outside the network (isolated, in radio silence, or without any means of communication): it keeps what it has seen in its **local memory** for 30 s, for its own use (fire, reflexes), but nothing reaches the side's picture.

Contact numbers (“C12”) are specific to each side and say nothing about the real object. A contact gets its number only once confirmed (5.4.2): the numbers shown follow one another, one per contact you could see. Reports of an object destroyed in the meantime, delayed by the networks, are left out.

### 5.4.2 Birth of a contact

Once per second, the detections of that second are first grouped: the side correlates its own sensors within the second, and the measured positions of the same object are averaged, each weighted by the inverse of its variance (the most precise counts the most). Bearings are kept separate.

Each group is then **associated** with the nearest contact, measured in units of its **gate**:

- the gate is 4 standard deviations of the measurement and the contact combined (a correct measurement falls outside it roughly once in three thousand);
- only contacts of a compatible domain are candidates (an air return is never associated with a surface contact);
- a confirmed contact is preferred to a tentative contact;
- sensor continuity is respected: the contact fed by the same object in the last half-minute (2 minutes for an aircraft), whether it names that object or counts it among the objects merged into it (a column seen by radar), is taken up automatically if the measurement falls well inside its gate;
- if the measurement of an object falls **outside the gate** of the contact that object was feeding, and nothing else feeds that contact in the second, the contact takes it all the same and starts again from it (position reset to the measurement, velocity kept; for a bearing, a contact located less than 2 minutes ago is not moved, any other starts again from that bearing): the sensor was still tracking the object, only the estimate had lost it (a fighter evading between two radar sweeps keeps its number). Two emitters heard in distinct directions remain two contacts;
- objects seen separately in the same second (located aircraft, vehicles seen by sights) share the contacts in a single assignment: the pairs (object, contact within its gate) are taken by number of aircraft, most first, then by distance, nearest first; an object that loses its nearest contact takes the next one within its gate, and opens its own only if none is left.

No contact within the gate: a **new contact** is opened. It is **tentative** until it has been seen **three times**; a tentative contact is shown neither to you nor to the AI, has no number yet, and disappears if it is not seen again within 30 s (it was noise or a duplicate). At the third detection, it is **confirmed**, receives the next number and appears.

### 5.4.3 Filtering

A confirmed contact is tracked by a **Kalman filter** (position and velocity on each axis):

- every second, it is **predicted** according to its estimated velocity, and its error grows according to the assumed manoeuvre acceleration of its domain;
- each measured position **corrects** it, all the more as the measurement is precise relative to the estimate;
- a bearing alone corrects it across the line of sight as long as it has a measured position less than 2 minutes old; otherwise target motion analysis takes over (5.2.4).

| Domain | Assumed manoeuvre acceleration | Maximum speed allowed |
|---|---|---|
| Air | 15 m/s² | 650 m/s |
| Land | 1.5 m/s² | 30 m/s |
| Surface and subsurface | 0.3 m/s² | 20 m/s |

The estimated speed is capped by the domain's maximum speed allowed: a wrong association cannot send a contact off at an absurd speed.

**The displayed error.** The Error column and the tooltip (“error ± …”) give the **radius of the area of uncertainty**, i.e. about two standard deviations: the target is within this circle about nine times out of ten.

### 5.4.4 Merging and duplicates

**Raids.** Aircraft closer together than the sensors can tell apart form a single contact, a **raid**, which carries the number of aircraft in it (volume 1, 7.1.9). Two aircraft located by the side in the same second are measured as one when less than 1.5 km apart, or less than 3 km if they were already in the same contact: a pair at the limit does not split and join every second. The raid's position is the mean of theirs, weighted by their accuracy; its classification level, the best of theirs. When an aircraft leaves the raid, the larger group keeps the number, and the aircraft that left opens a new contact.

**Air contact and covered aircraft.** A located air contact with an error below 5 km follows only the aircraft or raid it covers; it passes to another aircraft only if that one is within its gate (3 km at least). A less accurate contact is shared, as before, by the aircraft that fall within its gate. A bearing from an emitter the contact does not cover neither moves it nor gives it its object.

**Fast aircraft.** The contact of a fast aircraft allows twice the domain's usual acceleration above 400 m/s (progressively from 200 m/s): a fighter turning at 1,500 km/h between two radar looks keeps its contact.

**Continuity of air surveillance radars.** An air surveillance radar keeps its own track of an aircraft over 2 minutes of missed sweeps (half a minute in the other domains): an aircraft at the edge of range keeps its number.

**Ground vehicles.** Optical and thermal sights separate each vehicle (5.3.6): when two vehicles seen by them in the same second would choose the same contact, the nearest keeps it and the other takes the next contact within its gate, or opens its own if there is none. A radar, on the other hand, may merge a column into a single contact; each vehicle then goes back to the contact it was last measured into.

**Contact lost then found.** A contact no longer fed drifts on its last estimate, with a growing error. When a new contact appears where the old one would have got to had it kept its heading and speed (within two standard deviations, the old one's error up to 60 km), the two are merged: the object found takes back its old number. The missiles fired at the dropped contact pass to the one kept.

**Duplicates.** A measurement that falls just outside a contact's gate opens a second one on the same object. STORM merges every second two located contacts that clearly describe the same object:

| Rule | Value |
|---|---|
| Two contacts both recently fed | merged if they are less than 2 standard deviations apart |
| One of the two has not been fed for 30 s (it is drifting) | merged within the association gate (4 standard deviations) |
| Speeds | difference less than 10 m/s or 25 % of the higher speed |
| Two land contacts both fed | never merged (two vehicles side by side) |
| Number kept | the one with the most detections (the lowest number in a tie) |
| Position kept | that of the most recently fed contact |
| Level kept | the better of the two |

:::fiche Contact merging
**Trigger**: every second, for each side.
**What the unit does**: nothing: the side's staff groups, associates, filters and merges.
**Values**: association gate 4 standard deviations; confirmation at 3 detections; a tentative contact dropped after 30 s; merging at 2 standard deviations (4 for a drifting contact); speed thresholds above. All are STORM assumptions.
**Setting**: none.
**AI**: identical: the AI's picture is built in the same way.
**Log**: none; a merged duplicate disappears from the Contacts window.
**Limits**: no multi-hypothesis association; two ships side by side with small errors remain distinct, a close formation of aircraft makes a raid.
:::

### 5.4.5 Classification and identification

A contact has one of three levels, displayed in the Class column:

| Level | What the side knows | How it is reached |
|---|---|---|
| **detected** | that there is something | any detection |
| **classified** | its domain (air, surface, subsurface, land) | three detections by any sensor over at least 20 s, or an optical look beyond the classification range, or a non-precise emission detector |
| **identified** | its exact type (name of the platform) | an optical look within the classification range, a precise emission detector, an NCTR radar within its conditions (5.1.8) |

A contact never goes down a level, except in one case: when its object is destroyed and the contact is taken over by another object of another type (5.4.6).

:::attention
A contact is shown after three detections and classified once these detections span at least 20 s: a new contact therefore stays “detected” for a few seconds to a few tens of seconds, depending on the rate of its sensors, unless an emission detector or an optical look classifies it at once. The Type column then shows the domain (“air”, “surface”…) for a classified contact, the name of the platform for an identified contact, and “unknown” otherwise.
:::

**Rules of engagement and classification.** Under “tight” rules, an automatic shot requires an **identified** contact, or an air contact judged **hostile by IFF** (5.1.8). An attack order overrides this (see the chapter on weapons and rules of engagement).

### 5.4.6 Lost contacts

A contact that no sensor sees any more lives on:

- for 30 s, it is predicted at its estimated velocity;
- beyond that, it **drifts**: its speed decays by 2 % per second (it is halved in about half a minute) and its error keeps growing;
- it is **dropped** after **30 minutes** without detection, or as soon as its uncertainty radius exceeds **100 km**.

The Contacts window greys out contacts seen more than 60 s ago; their Age column goes from “live” (less than 5 s) to seconds, then to minutes. The Sensors column indicates the sensors of the **last** sweep that saw it; the tooltip shows “no sensor at the moment” when none sees it at present.

**Object destroyed.** A contact keeps the objects whose latest detection by the side it received (up to 32): a ground radar image, for example, groups a column of vehicles into one contact. When the object tracked by a contact is destroyed, the contact first passes to the one nearest its estimate among the other living objects it keeps that are not already the object of another confirmed contact: the contact stays on the column. If it keeps none, a located contact passes to the nearest other living object of the contact's domain that lies within its gate and is not already the object of another confirmed contact: two nearby vehicles or two nearby aircraft made only one contact, and the survivor keeps it (number, number of detections, estimate). Either way, its identification remains only if the new object is of the same type; otherwise the contact reverts to “detected”. Without a candidate, the contact disappears. A contact without a position (bearing only) that keeps no other living object disappears with its object.

:::fiche Contact ageing
**Trigger**: every second, for each contact not seen.
**What the unit does**: nothing: the contact is predicted, then drifts, then is dropped.
**Values**: 30 s of full prediction; decay of 2 % per second afterwards; dropped at 30 min or 100 km of error; 30 s for a tentative contact (STORM assumptions).
**Setting**: none.
**AI**: identical; the AI also keeps its own memory of enemy forces (30 min for an aircraft, 6 h for the rest) in its situation picture, distinct from the tactical picture.
**Log**: none.
**Limits**: a lost contact is not searched for automatically; drift takes no account of roads or terrain.
:::

### 5.4.7 Planned targets

A fixed installation that your intelligence located before the start of the scenario is a **planned target**: an identified contact, with an error of 50 m, which does not move, never ages and is known to all units of the side, with no need for a link. It disappears only when the installation is destroyed. It keeps its surveyed position and its object: bearings of other emitters, cross-fixed near it, neither move it nor rename it. Strikes aim at it before the other contacts of their zone (2.3.6).

### 5.4.8 What the AI sees

The AI reads **the same confirmed contacts** as you, with the same estimated positions and the same errors. It knows the type of a contact only if it is identified. It reacts with a **delay** that depends on its difficulty: a new contact enters its situation only after 90 s (recruit), 30 s (veteran) or 5 s (expert) on average, each delay being drawn between half and one and a half times this value. The AI's decision log writes at each cycle: “{n} new contact(s) taken into account in the situation (average reaction delay {s} s, level {level}).”

The AI's units engage on their own initiative under the same rules as yours: a unit fires at what it has seen itself in the last 30 seconds, or at a contact it receives over a link of at least “tactical picture” quality (8.0.5).

### 5.4.9 Limits

- No multi-hypothesis association or group tracking: a close formation makes one contact.
- No false tracks: each contact corresponds to a real object (or to a destroyed object, briefly).
- The altitude of a purely passive contact is not estimated.
- The picture does not distinguish what each unit knows: you see the whole side's picture, even when an isolated unit does not receive it (8.0.8).
- Space intelligence products do not enter the tactical picture.
