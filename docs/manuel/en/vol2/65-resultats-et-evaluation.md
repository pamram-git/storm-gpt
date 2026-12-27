## 6.5 Results and assessment

A STORM shot always ends with a line in the Engagement Log: the munition reached its target, missed it, was decoyed, shot down or ran out of energy in flight. When it reaches its target, the damage model of the target's domain takes over (ships in 3.2, vehicles in 4.3, bursts in 4.4, installations in 2.2). This subsection explains how the software decides that a hit lands, how to read the result lines, what becomes of your units when they are hit, and what your side really knows of the hits it lands on the enemy.

One rule overrides everything else: **you see the truth about your own units, never about the enemy's.** An enemy's card, the map and the Losses summary show only what your own weapons produced and what your side was able to observe. Only the debriefing, at the end of the simulation, shows the umpire's truth.

### 6.5.1 Arrival of a munition

:::fiche Arrival at the target
**Trigger**: a guided munition passes closest to its target (its seeker has locked on), or an unguided munition reaches its aim point.
**What the unit does**: a munition locked on a unit arrives on it. Otherwise, the nearest enemy unit of the aimed domain within 500 m of the munition is taken. If there is none, the shot is lost: “{0} from {1}: missed”. A munition with no seeker of its own (satellite or inertial guidance) fired at a land contact, or at a stopped ship, strikes the unit behind the contact if it is within 300 m of the arrival point, or failing that the nearest enemy unit within that radius; the impact point is then drawn around it with the weapon's circular error probable.
**Values**: search radius 500 m; radius of a coordinate strike 300 m; circular error probable of a guided munition with no published value: 10 m (STORM assumptions).
**Adjustment**: automatic.
**AI**: identical.
**Log**: the result line (6.5.3).
**Limits**: a decoyed munition reaches its target only if the target stays very close to the decoy: within 2.5 lethal radii for an aircraft (towed decoy), within 12 m for a surface unit; otherwise “decoyed”. A coordinate-seeking bomb does not follow a ship under way: against one, it falls on the aim point.
:::

The **miss distance**, shown in brackets in the log, combines the geometric offset at closest approach with a guidance error drawn at random. This error depends on the seeker, on the target's manoeuvre and on the manoeuvre the missile has left; it doubles when the missile homes on a jammer (angles only), and grows when a satellite guidance is jammed (8.3). The model is the same as for interceptors (6.4.5).

### 6.5.2 The hit, by target

The hit lands if the miss distance, or the impact point, falls within the target's **hit zone**. It depends on the target and the weapon:

| Target | Missile, bomb, rocket | Torpedo, anti-submarine charge | Gun burst |
|---|---|---|---|
| Aircraft | destroyed with probability exp(−(miss / R)²), damaged out to 2 R (R: lethal radius of the warhead, 6.4.5) | — | number of rounds on target drawn at random on an area of 10 m²; each hit may destroy it, according to the shell's charge |
| Surface ship | half the width of the hull seen from the munition's track, at least 12 m (card below) | same zone, or 60 % of the lethal radius if larger | presented area according to the ship's size: 600 m² for 4,000 t and above |
| Submarine | 6 m | 6 m, or 60 % of the lethal radius if larger | — |
| Vehicle, land unit | 5 m, or the warhead's lethal radius for a bomb or rocket | — | 8 m² |
| Installation | radius of its footprint, plus the lethal radius for a bomb or rocket | — | 8 m², as for a vehicle |

These areas and radii are STORM assumptions. A bomb or rocket falls according to its circular error probable (database data); a salvo of anti-submarine charges covers the aim point with its pattern (3.4). Direct fire between land units follows its own probability of hit (4.3.2), and indirect fire its bursts (4.4.4).

:::fiche Hit on a ship: the hull seen from the track
**Trigger**: a missile, bomb, rocket or torpedo arrives on a surface ship.
**What the unit does**: the hull is a rectangle of length L (database data) and beam L / 8, aligned with the ship's heading. The hit zone is half the width that this rectangle presents seen from the munition's track: half the length when the munition arrives abeam, half the beam when it arrives over the bow or the stern, an intermediate value in between.
**Values**: length-to-beam ratio of 8 (warships range from 7 to 9); never less than 12 m (STORM assumptions).
**Adjustment**: automatic.
**AI**: identical.
**Log**: “hit (miss distance {0} m)” or “missed (miss distance {0} m)” (6.5.3).
**Limits**: the hull has no height: a missile passing over a small ship, within the zone, hits it. The superstructure is not told apart from the hull; the section hit is then chosen by the damage model from the weapon's bearing (3.2.2).
:::

Calculation under these rules for a 130 m frigate: abeam, the zone is 65 m; at 45° off the axis, about 52 m; bow-on, the 8 m half-beam is raised to the 12 m minimum. A missile with a guidance error of the order of 10 m is therefore almost certain to hit abeam, and may miss from ahead.

:::conseil
A ship that turns its bow to a salvo reduces its hit zone to the minimum. Conversely, bring your missiles in abeam of a ship whose heading you know.
:::

### 6.5.3 Reading a result line

A result line for a missile, bomb, rocket, torpedo or gun shot reads “{weapon} → {target}: {result}{miss distance}”. The target is named by its name if it is one of your units, by its contact number (“contact C12”) if your side is tracking it, otherwise “a target”.

| Text | Meaning |
|---|---|
| “hit (miss distance {0} m)”, “{0} hits” | the munition, or {0} rounds of a burst, struck; the effects follow the target's damage model |
| “destroyed (miss distance {0} m)” | aircraft shot down |
| “damaged, mission aborted (miss distance {0} m)” | aircraft hit but not shot down: it abandons its mission and returns to base (2.1) |
| “missed (miss distance {0} m)” | the munition arrived, but outside the hit zone |
| “no round on target out of {0} fired” | no round of the burst struck (no miss distance for a burst) |
| “no effect (no effect model for this weapon against this target)” | a weapon with no effect model against this domain: it does nothing |
| “{0} from {1}: missed” | no unit of the aimed domain at arrival |
| “{0} from {1}: target gone” | the aimed target (unit, unit behind the contact, or munition to intercept) has already been destroyed by another shot |
| “{0} from {1}: out of energy”, “…: out of range”, “…: crashed into the ground” | munition spent or lost before arriving (6.2.2) |
| “{0} from {1}: decoyed”, “{0} from {1} seduced by a decoy” | munition drawn by a decoy (6.4.6) |
| “{0} from {1} shot down in flight” | munition destroyed by the enemy defence (6.4) |

Direct fire and bursts have their own lines: “no penetration”, “damaged”, “destroyed”, “destroyed, ammunition cook-off”, with the face and the thicknesses (4.3.8); “{0} → {1}: no effect (burst at … m)” for a shell that fell too far away (4.4.4).

**Hit without effect.** A hit is not damage: it brings its damage points to the target's model, which may draw no visible damage from it. A ship that is hit loses damage points and may lose no system (3.2.3); a tank hit from the front may not be penetrated (“no penetration”, 4.3.8); an installation goes out of action only beyond its threshold (6.5.4). The damage to your units follows the result line (“{0}: {1} out of action”, “{0}: {1} destroyed”); the enemy's damage never appears in the log.

### 6.5.4 The state of a unit after a hit

A unit goes through four states, which do not read the same way whether it is yours or the enemy's:

| State | What happens | Where to read it for your units |
|---|---|---|
| **Hit** | a hit landed, with no visible damage | “hit” in the log; integrity bar of the card dented |
| **Damaged** | a system is out of action or destroyed, a fire or a leak is open, a vehicle has lost mobility, weapons, optics or crew | damage lines in the log; “State” block of the card; pictograms under the symbol (5.3.4) |
| **Out of action** | an installation or a ground system no longer works until it is back in action | “out of action, back in {0} min” on the card |
| **Destroyed** | the unit is lost | “{0} sinks” or “{0} is destroyed”; wreck on the map |

The detailed rules are those of each domain: a ship may be **out of combat** (3.2.6) while staying afloat and firing; a damaged aircraft returns; a land vehicle repairs nothing (4.3.8, 4.5).

:::fiche Out of action and back in action
**Trigger**: an installation (runway, shelter, hangar, fuel tank, depot, industrial site, barracks, command post) loses a share of its damage points beyond its threshold; or an unarmoured ground system (launcher, radar, site) is damaged by a burst.
**What the unit does**: its sensors switch off, its launchers stop firing and its salvos in progress are abandoned until it is back in action. Then its sensors return to the state they were in, a ground system recovers its mobility and its weapons, and an installation keeps half the damage that put it out of action (the craters are filled, the wreckage stays). It is destroyed only when all its points are lost.
**Values**: threshold and repair delay specific to each type of installation (2.2.2).
**Adjustment**: automatic.
**AI**: identical.
**Log**: “{0} out of action (back in {1})”, then “{0} back in action”; an enemy installation put out of action appears only if your side is tracking it.
**Limits**: a unit already out of action does not have its delay extended by a new hit; only its destruction then counts.
:::

The systems of a ship put out of action come back on their own after 10 minutes, under conditions (3.2.3). On the card, the **“State”** block gives the integrity bar and, for a ship, the **“Compartments”** diagram with the zones hit, on fire, flooded or wrecked (3.2.7); for a vehicle, the **“Top view”** and the mobility, weapons, optics and crew rows (vol. 1, 12.4.4). In the “Weapons” section, a launcher out of action carries the mention “out of action”.

:::conseil
Set the automatic stop “severe damage (over half)”: time stops as soon as one of your units loses half its points (“{0} badly damaged”), giving you time to decide whether it withdraws.
:::

### 6.5.5 The assessment as your side sees it

:::fiche Assessment of damage inflicted
**Trigger**: each event of the log concerning a hit by your side.
**What the interface does**: it gives each enemy unit the highest level your hits have reached, and never lowers it:

| Level | Contact card | Reached when |
|---|---|---|
| none | “no damage seen” | none of your munitions has reached it |
| hit | “hit, effect unknown” | one of your munitions, or one of your mines, has reached it |
| damaged | “damaged” | aircraft damaged by your hits, vehicle damaged by your direct fire, or a system put out of action or destroyed on a unit you had already hit |
| destroyed | “destroyed” | shot down or destroyed by your hits, or sunk after taking them |

The systems seen hit are listed by group (**Propulsion**, **Sensors**, **Weapons**, **Command**), each “hit” or “destroyed”.
**Values**: N/A.
**Adjustment**: automatic.
**AI**: the AI keeps its own picture; this assessment is your side's.
**Log**: **“Damage seen”** block of the card of an identified contact (vol. 1, 7.3.4), with the note “What your side saw of its own weapons' hits; the unit's true state is not known.”; Losses summary window, “Inflicted” list.
**Limits**: an enemy unit hit by others than you, or which repairs its damage, keeps the level you saw. Damage that occurs after your hit (a spreading fire, a system that fails) counts as seen. Bursts of indirect fire do not enter the assessment, and a vehicle struck by a bomb or missile stays “hit” in it whatever the effect of the burst: read the log instead.
:::

On the card, a bar completes the mention: three quarters for “hit”, half for “damaged”, full for “destroyed”. For an identified combat vehicle, the top view is coloured only at the level seen, never according to its real damage.

**On the map**, the level is written under the contact: “hit” in yellow, “damaged” in orange, “destroyed” in red. When the level rises, an amber flash marks the contact (option “Impact flashes on the map”, vol. 1, 17); a red flash likewise marks one of your units that has just been hit.

**When the contact is lost**, the assessment does not disappear at once. As soon as the contact is no longer drawn as a point (lost, reduced to a bearing, or more than 10 minutes old), the mention stays where it was last seen, **greyed out**, preceded by the sign ⊘ and followed by the time of the hit, for example “⊘ damaged · 10:42”. It fades out over 5 minutes. The contact's card, for its part, is no longer available: “Contact lost or no longer identified.”. In the Losses summary, the unit keeps the name under which you knew it, or “contact lost from sight”.

:::attention
“Hit” does not mean “neutralised”. A ship that took a missile with no visible damage stays “hit, effect unknown” and can still fire. As long as the card does not say “destroyed”, count the target as dangerous.
:::

### 6.5.6 Afterwards: the log and the debriefing

The **Engagement Log** (vol. 1, 8.2) keeps the whole history of the shots. To read back the outcome of an engagement:

- the **hits** filter keeps only hits, damage and losses; the **shots** filter shows, on the contrary, launches and shots that missed, were decoyed or lost;
- **Fold repeats** gathers identical results close in time into one line, miss distance aside, with their number (“×4”);
- your last three losses stay pinned at the top of the window.

The log shows what your side knows: your shots and their results, the hits your units take, and the loss of an enemy unit you were tracking. It shows neither the enemy's damage nor the launch of its munitions: an enemy shot appears only at its result on one of your units.

The **debriefing** (vol. 1, 16) presents these results in two forms:

| Tab | What it shows |
|---|---|
| **Losses and munitions** | your real losses, the losses inflicted as your side assessed them (the same assessment as 6.5.5), the munitions fired |
| **Chronology** | hits, damage and losses, in time order, in the form of the log; units lost outside combat at the end of the list |

During the simulation, the chronology is limited to what your side knows (“Simulation in progress: the debriefing shows only what your side knows…”). At the end, it shows the umpire's truth, both sides included: only there do you learn whether the ship that was “hit, effect unknown” had lost its radar, or whether the “destroyed” contact really was. The **Losses and munitions** tab, for its part, always remains your side's.

:::conseil
After a naval engagement, compare the **Losses and munitions** tab with the final **Chronology**: the gap between what you thought you inflicted and what happened measures the value of your assessment, and tells you whether a second salvo was needed.
:::

### 6.5.7 Limits

- A ship's hit zone is a flat rectangle; neither the height of the hull, nor the superstructure, nor list come into play.
- The level seen never goes down: an enemy installation back in action stays “damaged” for your side.
- The assessment takes only your hits into account: there is no post-strike reconnaissance by drone or satellite to correct it.
- The areas presented to guns, the hit zones and the search radii are STORM assumptions.
