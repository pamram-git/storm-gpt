# 3. The three levels

## 3.1 Overview

The AI commander breaks its work down like a staff: a **theatre** level that chooses where to place the effort, an **operational** level that translates this choice into missions, and a **tactical** level that reacts within the second. All three read the same situation picture (chapter 2); each has its own pace.

| Level | Input | Output | Pace |
|---|---|---|---|
| Theatre | sectors of the phase, estimated forces, profile | main effort, secondary effort | 60 / 30 / 15 min (recruit / veteran / expert), at each change of phase, and on a surprise |
| Operational | theatre plan, free units, doctrine | desired missions; missions created, kept, repaired, cancelled; chaining, groups, times on target | 180 / 60 / 30 s, and immediately after each theatre decision |
| Tactical | side's picture, units, current missions | engine reflexes (for all sides); commander's reflexes (jammers, artillery, counter-battery, concealment) | every second |

Within a single reflection, the order is fixed:

1. update of the situation picture;
2. **naval tasks** (once a minute): the units that receive one are set aside;
3. **theatre**, if due;
4. **operational**, if due;
5. positioning and satellite-link jammers, counter-battery on early warning, artillery;
6. space (concealment, imaging, anti-satellite fire);
7. geopolitics and cyber.

## 3.2 The theatre level

### 3.2.1 Sectors

The theatre level does not see units but **sectors**: the side's objectives for the current phase, with their zone, their value, their offensive or defensive character and the environments they concern (chapter 2, 2.8). It never looks at future phases. When the phase changes, it replans immediately. When the phase no longer has any sector, it logs this (“No objective left in this phase: forces stay where they are.”) and no longer has a main effort.

### 3.2.2 A sector's score

:::fiche Scoring of sectors
**Trigger**: theatre cycle, change of phase or surprise.
**What the AI does**: it measures, in the sector's zone enlarged by 20 km, the estimated friendly and enemy forces (chapter 2, 2.7), then calculates a score:
- **offensive** sector (take, destroy, neutralise): value × offensive weight × (1 + friendly forces) / (1 + enemy forces);
- **defensive** sector (hold, deny, protect): value × (enemy forces + 0.5) / (friendly forces + 1) / offensive weight.
It scores only the first sectors of the phase, in scenario order: 2 for a recruit, 4 for a veteran, all of them for an expert.
**Values**: offensive weight 1.4 (aggressive), 0.7 (cautious), 1.0 (methodical), 1.1 (opportunist); 20 km margin (STORM assumptions).
**Setting**: scenario (objectives, values, order, phases); AI profile and difficulty.
**AI**: this is the AI's behaviour.
**Log**: the score appears in changes of main effort (“score {4} against {5}”).
**Limits**: the score takes account of neither the distance of forces from the sector, nor logistics, nor terrain.
:::

The two formulae express two opposing logics:

- an **offensive** objective draws the effort when you are strong there and the enemy is weak: the commander attacks where it has the advantage;
- a **defensive** objective draws the effort when the enemy is strong there and you are weak: the commander reinforces what is threatened.

Example: two sectors of value 10. “Port” is to be held; the enemy there is estimated at 3.5 (an unidentified ship), the side at 1. “Hill” is to be taken; the side has 2 there (four vehicles), the enemy 0.5. For a methodical commander (weight 1.0), Port is worth 10 × 4 / 2 = 20, Hill is worth 10 × 3 / 1.5 = 20: a tie, broken by the objective number. For an aggressive commander (weight 1.4), Port falls to 14.3 and Hill rises to 28: it attacks. For a cautious one (weight 0.7), Port rises to 28.6 and Hill falls to 14: it defends.

### 3.2.3 Main effort, secondary effort

The best-scoring sector becomes the **main effort**; the next one, the **secondary effort**. The main effort drives the whole operational level: that is where the manoeuvre formations, the main-effort combat air patrol, the strikes, the long-range launchers, the escort and the airborne early warning go.

The secondary effort is designated and kept in the plan. It directs the **reconnaissance**: the land sectors of the main and secondary efforts always have their reconnaissance aircraft, the others only when the side's sensors do not cover them (2.9). Sectors other than the main effort otherwise receive their permanent missions (garrisons, patrols over defended zones, naval patrols, minefields).

### 3.2.4 The reserve

The theatre plan keeps a share of the manoeuvre forces in **reserve**. The share comes from the doctrine (20 % NATO, 30 % Russian), multiplied according to the profile (×0.4 aggressive, ×1.5 cautious), capped at 60 %. It is applied at the operational level (3.3.3): these are the manoeuvre formations furthest from the main effort. With the doctrine's manoeuvre (`maneuver_reserve`, both doctrines shipped), it waits behind the effort and is committed once, its reason logged: to plug a defended zone (enemy inside the zone, an enemy stronger than the side's forces within 5 km of its edge, garrison halved or falling back), otherwise to exploit success (volume 2, 4.6.5).

### 3.2.5 Inertia

A commander that changed its effort with every variation in its estimates would go back and forth to no purpose. The current plan is therefore **kept** as long as another sector does not clearly outdo it: the new best sector must have a score higher than that of the current effort multiplied by (1 + inertia).

| Profile | Inertia | The new effort must do better by… |
|---|---|---|
| Aggressive | 0.25 | 25 % |
| Cautious | 0.5 | 50 % |
| Methodical | 0.1 | 10 % |
| Opportunist | 0.15 | 15 % |

Every review of the plan is logged, including when the effort does not change: “Main effort kept on {0}.” (or, on a surprise, the form naming the sector where the enemy grows). When inertia holds the plan back, the log records it: “Main effort kept on {0} despite {1} (score {2} against {3}, profile inertia).” Inertia applies only within the same phase and only if the current effort is among the sectors compared.

### 3.2.6 Replanning on a surprise

:::fiche Surprise
**Trigger**: at each reflection, the commander compares, for each sector, the enemy forces estimated now and those it estimated when it made its plan. There is a **surprise** when they have gained at least 1 **and** at least half of their value at that time (counted as at least 0.5).
**What the AI does**: it reopens the theatre plan immediately, without waiting for its cycle, then launches an operational cycle. It does not do so more often than the minimum delay of its difficulty since the last theatre decision; a surprise occurring earlier remains pending until that delay (if it persists).
**Values**:

| Difficulty | Minimum delay between two re-examinations on a surprise | Normal theatre cycle |
|---|---|---|
| Recruit | 15 min | 60 min |
| Veteran | 5 min | 30 min |
| Expert | 2 min | 15 min |

Thresholds: +1 and +50 % (STORM assumptions).
**Setting**: difficulty.
**AI**: this is the AI's behaviour.
**Log**: when the effort changes or is designated: “Change of main effort: {0} → {1} (surprise: the enemy is reinforcing at {6}). …” or “Main effort: {0} (surprise: the enemy is reinforcing at {4}) …”.
**Limits**: a surprise that does not change the effort leaves no trace in the log. The threshold applies to estimated power (2.7): a single unidentified ship (3.5) appearing in an empty sector is a surprise; one more land vehicle (0.5) in a sector that already had four (2) is not.
:::

The surprise is the mechanism that makes the AI reactive without a script: if you suddenly bring your forces to bear on one of the adversary's defensive sectors, its estimated forces there jump, so does the sector's score, and the main effort shifts there, taking manoeuvre formations, patrols and strikes with it.

## 3.3 The operational level

### 3.3.1 The principle: a list of desired missions

At each operational cycle, the commander does not “modify” its missions: it draws up the **complete list of the missions it wants** given the plan and the situation, each designated by a key (the nature of the mission and the sector, formation or contact it concerns). It then **reconciles** this list with what exists (3.3.4). A mission that is still wanted continues; a mission that is no longer wanted is cancelled; a desired mission that does not exist, or no longer exists, is created.

This approach makes the operational level robust: a mission that is lost, destroyed or completed is naturally replaced as long as it remains useful, without the commander needing to “remember” that it had to be redone.

### 3.3.2 Doctrinal methods

Each type of sector is translated into missions by **methods** that the doctrine parameterises. Here is the list, in the order in which the commander assigns its units: a mission placed higher up is served with units first.

| Order | Desired mission | Condition | Size | Detail |
|---|---|---|---|---|
| 1 | **Defence** (or **delaying action**) by each garrison | formation that was in a defensive land sector at the taking of command | the formation | volume 2, 4.6.3 and 4.6.4 |
| 2 | **Attack** or **defence** of the main effort by each committed manoeuvre formation | land main effort; attack if the force ratio allows | the formation | volume 2, 4.6.5 |
| 3 | **Combat air patrol** over the main effort | always | doctrine (2 aircraft) | volume 2, 2.7.2 |
| 4 | **Suppression of defences** | known targets in the effort, doctrine that requires it, a known or assumed air defence (not an aircraft) reaching the centre of the sector at 5 km at least | doctrine (2) | ditto |
| 5 | **Strike** | known surface or ground targets in the effort (zone enlarged by 20 km) | doctrine (4) | ditto |
| 6 | **Long-range launchers** | free ships, submarines and land units whose weapons reach the effort | 4 at most, the nearest | ditto |
| 7 | **Escort** | a strike exists and the adversary has known aircraft | doctrine (2) | ditto |
| 8 | **Combat air patrol** over each other defended zone | NATO doctrine; known enemy aircraft, or enemy armed against ships within 300 km | doctrine (2) | ditto |
| 9 | **Airborne early warning** behind the effort | early warning aircraft available | 2 with continuous patrol, 1 otherwise | volume 2, 2.7.3 |
| 10 | **Tankers** (and protective patrol) | tankers available, missions short of fuel | as needed | ditto |
| 11 | **Reconnaissance** of each land sector | always | 1 aircraft | volume 2, 2.7.2 |
| 12 | **Naval patrol** (surface or anti-submarine) of each defensive maritime sector | always | 2 ships | volume 2, 3.7 |
| 13 | **Strike of opportunity** on each enemy ship seen | aggressive or opportunist profile, free attack aircraft within 400 km | 2 aircraft | volume 2, 2.7.2 |

In summary, the methods by objective type:

| Objective | What the commander does with it |
|---|---|
| Hold | garrison in defence (and Russian delaying action); if it is the main effort, manoeuvre formations in defence, combat air patrol, strikes on the known enemy in the zone; reconnaissance; NATO combat air patrol if it is threatened from the air |
| Take | if it is the main effort: attack by the manoeuvre formations when the force ratio allows, strikes, suppression, launchers, escort; reconnaissance |
| Deny (sea) | surface patrol, or anti-submarine patrol if the objective targets submarines; defensive minefield with a channel; NATO combat air patrol if threatened |
| Destroy | if it is the main effort: strikes, suppression, launchers, escort (against the surface if the zone is at sea, the ground if ashore, both when the side's map does not tell); offensive minelaying if it is at sea and escalation allows; reconnaissance if ashore |
| Protect | like a mobile defended zone around the protected units, in their own domains only: naval patrol for ships, reconnaissance and defence for land units, NATO combat air patrol |

### 3.3.3 Choice of units

The commander has only its **free** units at its disposal:

- alive;
- not in a mission written by the scenario;
- not already in one of its current or pending missions;
- not reserved for a naval task.

On land, it uses only **whole formations** of which no vehicle is in a scenario mission (even one it gets only after its `delay_min`) or a naval task; a land unit attached to no formation counts as a formation of its own, except a fixed or support unit (artillery, launchers, air defence). It classifies them once and for all, at the first cycle, into garrisons and manoeuvre formations. Among the manoeuvre formations, sorted by distance from the main effort, it keeps the furthest in reserve: their number is the reserve share multiplied by the number of manoeuvre formations, rounded, and at least one if the share reaches 20 % (no reserve with a single manoeuvre formation).

In the air and at sea, it chooses, for each mission, **the units of the right role nearest to the zone**:

| Role | Units | Missions |
|---|---|---|
| Attack aircraft | aircraft carrying a weapon against surface or ground | strike, suppression, strike of opportunity; patrol if there are no fighters |
| Fighter | aircraft carrying only air-to-air weapons | patrol, escort, tanker protection |
| Reconnaissance | unarmed aircraft that can see the ground | reconnaissance |
| Tanker, early warning aircraft | reserved for their missions | refuelling, airborne early warning |
| Ship | armed ship or submarine | naval patrol, long-range launcher |
| Other | transport ships and oilers | never in patrols: reserved for naval tasks |

It also excludes units returning to their base, drones whose satellite link is cut, and drones dependent on satellite positioning over a known zone of full jamming; a strike whose aircraft carry satellite-guided weapons over a jammed zone receives one extra aircraft (volume 2, 2.7.2 and 7.6.6). Ties in distance are broken by unit number.

A mission that finds **no** unit is not created; it will be retried at the next cycle. A mission that finds fewer than wanted is created with what there is.

### 3.3.4 Reconciling and repairing missions

:::fiche Repair of missions
**Trigger**: operational cycle.
**What the AI does**: it compares the list of desired missions with its existing missions:
1. **Mission no longer wanted**: cancelled, its units released. Exception: a strike, suppression, escort, strike of opportunity or launcher mission **in progress** is allowed to finish (it ends of its own accord when it no longer finds anything), as is a package waiting for its suppression.
2. **Mission wanted and in progress** (or waiting for a trigger that can still fire): kept. If losses have brought the number of aircraft below the launch threshold, the threshold is lowered to the number of remaining aircraft.
3. **Wanted mission that has failed, completed or been stopped**: replaced by a new one, with new free units.
4. **Pending mission whose trigger can no longer fire** (its suppression has been cancelled or has failed): cancelled, then replaced if it is still wanted.
5. **Wanted mission that does not exist**: created.
Reconnaissance missions, renewed continuously, are written to the log only when first created.
**Values**: not applicable.
**Setting**: automatic.
**AI**: this is the AI's behaviour.
**Log**: “Mission {0}: {1} unit(s) for {2}.”; “Mission {0} failed.”; “Mission {0} completed.”; “Mission {0} stopped.”; “Mission {0} cancelled: it no longer serves the plan.”; “Mission {0} cancelled with {1} (linked cancellation).”; “Mission {0} cancelled: its trigger can no longer fire.”; “Mission {0}: launch threshold lowered to {1} aircraft (losses while waiting).”
**Limits**: a replaced mission starts from scratch: new units, new flight plan, new number. The commander draws no lesson from a failure: if conditions remain the same, it carries out the same mission again.
:::

The AI's missions carry the code of their nature followed by a number: CAP, STRIKE, SEAD, ESCORT, RECCE, AEW, AAR for air, SUW and ASW for naval patrols, ATK, DEF and DELAY on land.

### 3.3.5 Chaining and coordination

A modern strike is a package: suppression of defences, strike, escort, stand-off missiles. The commander links them in the same cycle, according to its doctrine and difficulty:

| Link | Veteran, expert | Recruit |
|---|---|---|
| The strike leaves a few minutes after the **end** of the suppression, and is cancelled with it | yes (5 min NATO, 3 min Russian) | no: the strike leaves at once, alongside the suppression |
| The escort waits for its strike to start, and is cancelled with it | yes | no |
| The long-range launchers follow the chaining of the strike | yes | not applicable (the strike is not chained) |
| Suppression, strike, launchers and escort form a **coordination group** “ia:<sector>” | yes | no |
| A package with launchers receives a common **time on target** | yes: transit of the furthest aircraft (plus take-off if it is on the ground) + doctrine margin (10 min NATO, 15 min Russian) | no |
| Aircraft leave in **flights** and wait for a **launch threshold** | yes: flights of 2, leaving at 2 (NATO) or 4 (Russian) aircraft ready | flights of 2, no threshold: each aircraft leaves as soon as it is ready |

These mechanisms are detailed in volume 2, 2.3 and 2.7.4. The key point for understanding the AI is that coordination is a **skill**: the doctrine says how to coordinate, the difficulty says whether the commander manages to.

### 3.3.6 Complete plans

The profile decides whether a strike waits until it is complete. A **cautious** or **methodical** commander launches its strike only if its escort can fly: when the adversary has known aircraft, it needs enough free fighters for the patrol and the escort, or an escort already in place. An **aggressive** or **opportunist** commander strikes without waiting (volume 2, 2.7.2, card “Complete plans and profiles”).

### 3.3.7 Logistics

The commander handles logistics like a staff, through settings and missions:

- **air logistics**: at the taking of command, it sets its side's options according to its doctrine: automatic weapon loadout, continuous patrols, air-to-air refuelling, relief from the base (volume 2, 2.6); thereafter, the squadrons manage reliefs and refuelling, by the same mechanisms as yours;
- **tankers and airborne early warning**: it calculates the fuel its patrols and strikes lack, places its racetracks outside known defences and has them protected (volume 2, 2.7.3);
- **resupply of bases**: every 10 min, for each base whose stock of a munition has fallen below half of its initial allocation, a free transport aircraft goes to fetch the balance from the base with the largest surplus (volume 2, 2.3.2);
- **idle aircraft**: a free aircraft without a mission returns to its base and stays there for 2 h, rather than flying until it runs dry; dipping-sonar helicopters remain available when a sector targets submarines;
- **sea**: replenishment at sea, oilers on station behind the patrols, escort of transports (3.3.8).

### 3.3.8 Naval tasks

Once a minute, **before** missions, the commander reviews its naval assets and gives them **tasks**: laying a minefield, hunting mines, replenishing at sea, holding an oiler station, dipping a sonar, escorting a transport. A unit that receives a task first leaves the AI mission it was in, then stays out of missions for as long as the task lasts. Each task can be enabled by the doctrine; neither profile nor difficulty modifies them (volume 2, 3.7).

## 3.4 The tactical level

### 3.4.1 Crew reflexes, identical for all

Most of the tactical level does not belong to the AI: these are the **engine's reflexes**, applied in the same way to your units and to its own, with the same settings and the same log. The AI's difficulty does not change them.

| Reflex | Volume 2 |
|---|---|
| Evasion of missiles and decoys | 2.5.2 |
| Fire then break away, beaming, emissions according to the threat, attack profiles | 2.5.4 to 2.5.8 |
| Conduct of missions: patrol, strike, escort, reconnaissance, land attack and defence | 2.3, 4.2 |
| Continuous patrols, reliefs, air-to-air refuelling, rearming | 2.6 |
| Automatic engagement according to the rules of engagement, area defence, defence against munitions | 6 |
| Direct fire on land, smoke by reflex | 4.3 |
| Automatic submarine depth keeping | 3.4.5 |
| Capping of fire below the authorised escalation level | 9.0.4 |

The only difference: with geopolitics active, the engine caps **all** fire from the AI's side, including fire that would be explicit orders on your side, so that it never exceeds the authorised level.

### 3.4.2 The commander's reflexes

A few of the commander's decisions are taken **every second**, outside the cycles, because they cannot wait:

| Decision | Rule in brief | Volume 2 |
|---|---|---|
| Positioning jammers | switched on as long as an enemy contact is known within 1.5 times their radius, switched off otherwise; switched off if its own drones or strikes are operating within the radius, unless there is an air threat | 7.6.5 |
| Satellite-link jammers | same rule; never below escalation level 2 | 7.6.5 |
| Counter-battery on early warning | the launch point of a ballistic missile located by its satellites is engaged by the nearest land unit that can reach it | 7.6.7 |
| Artillery | support of units in contact, then counter-battery on identified artillery, then preparation of attacks | 4.6.6 |
| Concealment during passes | its land units without a mission or contact stop and go silent during the pass of an adversary satellite (depending on difficulty) | 7.6.2 |

These decisions read the same picture, with the same reaction delay: an AI battery does not fire on a contact that its commander has not yet “taken account” of.

## 3.5 Cycles and paces

| Activity | Pace | Recruit | Veteran | Expert |
|---|---|---|---|---|
| Reading the picture, updating the situation picture | every second | yes | yes | yes |
| Theatre plan | cycle | 60 min | 30 min | 15 min |
| Re-examination on a surprise | at most every | 15 min | 5 min | 2 min |
| Missions | cycle | 180 s | 60 s | 30 s |
| Naval tasks | every minute | yes | yes | yes |
| Jammers, artillery, counter-battery | every second | yes | yes | yes |
| Concealment during satellite passes | at each pass | never | one in two | every one |
| Imaging | at the start, then every minute | yes | yes | yes |
| Anti-satellite fire | every minute | no | no | yes |
| Resupply of bases | every 10 min | yes | yes | yes |
| Escalation request | every 3 min (depending on profile) | yes | yes | yes |
| Geopolitical decisions | every 10 min | no | yes | yes |
| Cyber operations | every 5 min | no | one at a time | all teams |
| Cyber posture | every 5 min | yes | yes | yes (highest possible) |

Two sequences are automatic: each theatre decision is followed, in the same second, by an operational cycle; each change of phase triggers a theatre decision.

:::conseil
The commander's real reaction time is the sum of the reaction delay (the contact must enter its situation) and the wait for the next cycle. On average, about 3 min for a recruit, 1 min for a veteran, 20 s for an expert, to which the transmission delays of its orders are added. Against a recruit, an attack carried out in under three minutes can be over before its staff has reacted; its crews, for their part, will defend themselves from the very first second.
:::
