## 9.1 Cyber operations

STORM's cyber operations are **abstract simulation rules**: a team prepares an operation against an enemy unit known to your side, the operation succeeds or fails, its effect lasts a given time, and the opponent may detect it and then attribute it to you. No intrusion is simulated technically; only the preparation, the chance of success, the effect, its duration and its political consequences count.

Cyber is part of geopolitics: it exists only when geopolitics is active (9.0). It is controlled from the **Cyber** tab of the Geopolitics panel and through the radial or context menu of a contact, “Cyber operation” (“Right-click a contact › Cyber operation.”).

### 9.1.1 Teams

Each side has **cyber teams**: 2 by default, a number set by the scenario (key `cyber`, for example `{ blue = 2, red = 3 }`; 0: none). A team prepares **one** operation at a time; it is released at the end of the preparation, whether the operation succeeds or not. The maximum defensive posture ties up one team (9.1.5). The panel shows “free teams: {0} of {1}”.

### 9.1.2 Launching an operation

:::fiche Preparing a cyber operation
**Trigger**: “Cyber operation” order on a contact in your tactical picture, with a free team.
**What the unit does**: the team checks that the unit behind the contact suits the chosen operation (9.1.3), then prepares it. At the end of the preparation, if the target still exists, a draw decides success: if successful, the operation produces its effect for its duration; if it fails, it produces nothing. A target destroyed before the end of the preparation makes the operation void.
**Values**: success **60 %**, minus **20 points** for each earlier operation by your side against the same target within 24 h (the opponent fixes its flaws), minus 15 or 30 points depending on the opponent's defensive posture (estimate and STORM assumptions).
**Setting**: Geopolitics panel, Cyber tab (“Our operations”, chance shown as “chance {0} %”, “Cancel” button during preparation).
**AI**: the AI launches its own operations (9.1.6).
**Log**: “Cyber operation “{0}” prepared against {1}”; “… against {1}: success”; “… against {1}: failure”; “… against {1}: effect over”; “… against {1} cancelled”; “Cyber operation “{0}”: target {1} lost”.
**Limits**: launching an operation is **not** capped by the escalation level: only its attribution counts for escalation (9.1.4). The contact is enough: there is no need to see the target during the preparation.
:::

### 9.1.3 The six operations

| Operation | Required target | Preparation | Duration of effect | Level |
|---|---|---|---|---|
| Reconnaissance | any enemy unit | 1 h | 2 h | 1 |
| Network cut | a unit fitted with a radio, a data link or a satellite link | 2 h | 30 min | 2 |
| Command jamming | the opposing side's command post, or a command installation | 2 h | 1 h | 2 |
| Radar neutralisation | a unit carrying a radar | 3 h | 20 min | 2 |
| Base paralysis | a runway, shelter, hangar, tank or depot of a base | 4 h | 2 h | 3 |
| Satellite products | a space ground station of the opposing side | 3 h | 2 h | 2 |

These durations and levels are STORM assumptions.

:::fiche Reconnaissance
**Trigger**: success of a reconnaissance operation.
**What the unit does**: for 2 h, the target appears in your tactical picture **at its actual position**, updated every second, with an error of at most 100 m, and at least classified.
**Values**: 2 h, 100 m.
**Setting**: cyber operation order.
**AI**: the AI launches it against enemies it has not seen for more than an hour.
**Log**: as in 9.1.2.
**Limits**: reconnaissance does not give full identification if your side did not have it.
:::

:::fiche Network cut
**Trigger**: success of a network cut.
**What the unit does**: for 30 min, the target's most capable network family (that of its best radio or link) transmits nothing at all, **for the whole opposing side**: the units that depend on it stop sharing their picture and relaying orders by that means.
**Values**: 30 min.
**Setting**: cyber operation order.
**AI**: the AI launches it against an enemy within 100 km of its units.
**Log**: as in 9.1.2.
**Limits**: the affected units' other means of transmission remain usable.
:::

:::fiche Command jamming
**Trigger**: success of a command jamming.
**What the unit does**: for 1 h, all orders of the opposing side suffer an additional **5 min** delay.
**Values**: 1 h, +5 min.
**Setting**: cyber operation order.
**AI**: the AI launches it as soon as it knows an enemy command post.
**Log**: as in 9.1.2.
**Limits**: the delay is added to the network's when order delays are active (Options › Realism); without order delays, or for a unit without means of communication, it applies alone.
:::

:::fiche Radar neutralisation
**Trigger**: success of a radar neutralisation.
**What the unit does**: for 20 min, all the target's sensors are switched off, and cannot be switched back on; at the end, they return to the state they were in.
**Values**: 20 min.
**Setting**: cyber operation order.
**AI**: the AI launches it against air defences within 150 km of its strike or suppression areas.
**Log**: as in 9.1.2.
**Limits**: a 20 min window for a 3 h preparation: coordinate the strike with the end of the preparation.
:::

:::fiche Base paralysis
**Trigger**: success of a base paralysis.
**What the unit does**: for 2 h, the opposing side's aircraft on the ground within a radius of 3 km of the targeted installation have the remaining time of their turnaround **doubled** (once per aircraft).
**Values**: 2 h, 3 km, ×2.
**Setting**: cyber operation order.
**AI**: the AI launches it against an installation of an enemy air base (runway, shelter, hangar, fuel or ammunition depot) while it knows enemy aircraft, if its allowed level reaches 3.
**Log**: as in 9.1.2.
**Limits**: no effect on runways, stocks or aircraft in flight.
:::

:::fiche Satellite products
**Trigger**: success of an operation against a space ground station.
**What the unit does**: for 2 h, the opposing side receives its satellite imagery and electronic intelligence products **2 h later**.
**Values**: 2 h, +2 h.
**Setting**: cyber operation order.
**AI**: the AI launches it against an enemy ground station it knows.
**Log**: as in 9.1.2.
**Limits**: space must be active and the opposing side must have a known ground station.
:::

### 9.1.4 Detection and attribution

:::fiche Detection and attribution
**Trigger**: the end of an operation's preparation (successful or not).
**What the unit does**: the victim **detects** the operation with a probability that depends on its result and on the victim's posture. A detected operation is **attributed** to its author 4 h later, or never. Only an attributed operation has political consequences: the author loses legitimacy (all the more as the operation's level is high) and cohesion, the victim gains legitimacy, and the operation counts as an **act of its level** for escalation: beyond the author's allowed level, it is an overstep (9.0.5), with reciprocity.
**Values** (estimate and STORM assumptions):

| Quantity | Value |
|---|---|
| Detection of a successful operation | 50 %, +15 or +30 points depending on the victim's posture |
| Detection of a failed operation | 70 %, likewise |
| Attribution of a detected operation | 60 %, 4 h later |
| Cost to the author | legitimacy −5 per level of the operation, cohesion −3 |
| Gain for the victim | legitimacy +3 |

**Setting**: automatic.
**AI**: identical.
**Log**: on the author's side, “Our cyber operation “{0}” against {1} was detected”, “… was attributed to us”; on the victim's side, “Intrusion detected: “{0}” on {1}” (with the automatic stop “Cyber intrusion detected”) then “Intrusion “{0}” on {1} attributed to the adversary”. The Cyber tab lists the “Intrusions detected”.
**Limits**: an undetected operation remains unexplained for the victim: a radar switching off, orders delayed with no cause shown.
:::

Example: a base paralysis (level 3) launched while you are at level 2, detected then attributed, costs you 15 points of legitimacy and 3 of cohesion for the attribution, then 10 of legitimacy and 5 of cohesion for the overstep; the opponent is immediately allowed level 3. The overstep cost follows the 10-minute rule (9.0.5): if an overstep of the same level has already been counted within 10 min, only the attribution cost applies.

### 9.1.5 Defensive posture

:::fiche Cyber defensive posture
**Trigger**: choice of posture in the Cyber tab (“Defensive posture:”).
**What the unit does**: the posture makes enemy operations less certain and more visible, at the cost of your own order delays.
**Values** (STORM assumptions):

| Posture | Enemy success | Detection | Your orders | Teams |
|---|---|---|---|---|
| Normal | — | — | — | — |
| Reinforced | −15 points | +15 points | +1 min | — |
| Maximum | −30 points | +30 points | +3 min | one team tied up |

**Setting**: Cyber tab.
**AI**: the AI sets its posture according to the intrusions it detects (9.1.6).
**Log**: none for you; for the AI, “Cyber posture: {0}”.
**Limits**: the additional order delay applies without order delays too, as with command jamming.
:::

### 9.1.6 What the AI does

:::fiche Cyber operations (AI)
**Trigger**: every 5 min, for a Veteran AI (one operation in preparation at most) or an Expert AI (all its free teams).
**What the unit does**: it chooses its targets in this order, discarding any target already targeted within 24 h and any operation whose level exceeds its allowed level: neutralisation of the radars of air defences within 150 km of its strike or suppression areas; command jamming; base paralysis of an air base while it knows enemy aircraft; satellite products against an enemy ground station; network cut against an enemy within 100 km of its units; reconnaissance of enemies it has not seen for more than an hour.
**Values**: those of the rule (STORM assumptions).
**Setting**: difficulty.
**AI**: this is the AI's behaviour; a Recruit launches no operation.
**Log**: “Cyber operation “{0}” against contact {1}”.
**Limits**: the AI targets only what its situation holds (contacts of its tactical picture).
:::

:::fiche Cyber posture (AI)
**Trigger**: every 5 min, whatever the difficulty.
**What the unit does**: it switches to the **Reinforced** posture after at least one intrusion detected within 6 h, **Maximum** (Expert only) after two, and returns to Normal after 12 h without intrusion.
**Values**: 6 h, 12 h (STORM assumptions).
**Setting**: difficulty.
**AI**: this is the AI's behaviour.
**Log**: “Cyber posture: {0}” (“Normal”, “Reinforced”, “Maximum”).
**Limits**: the AI reacts only to the intrusions it has detected.
:::

:::conseil
The AI never launches an operation above its allowed level, but an allowed operation can still be attributed to it and cost it legitimacy. Conversely, your own operations are not capped: they are explicit orders, like a fire order (9.0.4). The **Cyber operation** submenu shows the level of each operation and marks “overstep” those above your allowed level; the confirmation message recalls it. A base paralysis at level 2 is tempting, but if it is attributed, it opens level 3 to the opponent.
:::

### 9.1.7 Limits

- No technical simulation: no vulnerabilities, computer networks or malware; only preparations, chances and effects.
- No active defensive operations (hunting, counter-intrusion) other than the posture.
- No cyber effect on the weapons themselves, missiles in flight or vehicles (apart from neutralised sensors).
- No influence operations or information warfare: communication goes through the menu decisions (9.0.7).
