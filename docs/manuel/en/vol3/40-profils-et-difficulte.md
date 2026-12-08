# 4. Profiles and difficulty

## 4.1 Three settings, three questions

An AI commander is defined by three settings, which answer three different questions:

| Setting | Question | What it affects | What it does not affect |
|---|---|---|---|
| **Doctrine** | *How* to carry out a task? | mission sizes and altitudes, suppression before a strike, patrols of defended zones, force ratio required, base reserve share, delaying action, artillery, minelaying, escorts, air logistics | the choice of effort, the speed of decision |
| **Profile** | *What temperament*? | appetite for the offensive, reserve, force ratio, attachment to the plan, waiting for complete plans, opportunities, initial rules of engagement, escalation | resources, information, speed of decision |
| **Difficulty** | *What competence*? | reaction delay, pace of cycles, reaction to surprises, number of plans compared, memory, coordination, concealment, political decisions, cyber | resources, information, crew reflexes |

The doctrine is described key by key in a reference chapter of this volume. This chapter describes profile and difficulty.

:::attention
None of these settings gives the AI more units, more munitions, better sensors or better information. An expert sees exactly what a recruit sees; it simply draws better decisions from it, faster.
:::

## 4.2 Profiles

### 4.2.1 What changes

| Parameter | Aggressive | Cautious | Methodical | Opportunist |
|---|---|---|---|---|
| Offensive weight in the sector score | 1.4 | 0.7 | 1.0 | 1.1 |
| Plan inertia | 25 % | 50 % | 10 % | 15 % |
| Reserve share (× doctrine) | × 0.4 | × 1.5 | × 1 | × 1 |
| Force ratio to attack (× doctrine) | × 0.7 | × 1.3 | × 1 | × 1 |
| Complete plans (the strike waits for its escort) | no | yes | yes | no |
| Strikes of opportunity on ships seen | yes | no | no | yes |
| Weapons free at the taking of command | yes | no | yes | yes |
| Escalation requests | at most every 30 min, up to level 4 | never | at most every 6 h, up to level 3 | as soon as the adversary is authorised higher; otherwise at most every 6 h if its legitimacy reaches 60 |

(STORM assumptions)

Applied to the two doctrines, this gives:

| Resulting value | Aggressive | Cautious | Methodical | Opportunist |
|---|---|---|---|---|
| Reserve, NATO | 8 % | 30 % | 20 % | 20 % |
| Reserve, Russian | 12 % | 45 % | 30 % | 30 % |
| Ratio to attack, NATO | 1.4 to 1 | 2.6 to 1 | 2 to 1 | 2 to 1 |
| Ratio to attack, Russian | 2.1 to 1 | 3.9 to 1 | 3 to 1 | 3 to 1 |

The reserve is a number of formations: the share multiplied by the number of manoeuvre formations, rounded. It amounts to at least one formation when the share reaches 20 %, and nothing with a single manoeuvre formation. With a share below 20 % (the aggressive profile), rounding can give zero: an aggressive NATO commander with five manoeuvre formations keeps none in reserve (5 × 0.08 = 0.4), an aggressive Russian commander keeps one (5 × 0.12 = 0.6).

The profile does **not** change: naval tasks, the conduct of artillery, tanker planning, airborne early warning, concealment from satellites, cyber operations, or any crew reflex.

### 4.2.2 The aggressive commander

It prefers attack: its offensive objectives weigh 40 % more in its score, its defensive objectives 30 % less. It attacks with a lower force ratio, keeps little in reserve, strikes without waiting for the escort to be ready and seizes opportunities: any enemy ship seen within 400 km of one of its free attack aircraft receives a two-aircraft strike. It is fairly attached to its plan (25 % inertia). Under geopolitics, it asks to go up one level every 30 min as long as it is in contact and its legitimacy allows.

**Its weakness**: it commits early, with less margin, and its strikes sometimes leave without an escort. It scatters its attack aircraft on opportunities.

### 4.2.3 The cautious commander

It prefers defence: its defensive objectives weigh more, it keeps a strong reserve and demands a high force ratio before attacking. It launches a strike only with its escort, does not pursue opportunities, and stays on the scenario's rules of engagement instead of setting its side to weapons free. It is the most attached to its plan: another sector must do 50 % better to make it change effort. It never requests escalation (reciprocity after an overstep on your part makes it go up all the same).

**Its weakness**: it is slow to reorient itself and leaves a large share of its forces unused. It is the default profile when the scenario does not specify one.

### 4.2.4 The methodical commander

This is the doctrine applied as it stands: neutral offensive weight, the doctrine's reserve and force ratio, complete plans, no opportunities. It is the least attached to its plan (10 % inertia): it reorients itself as soon as another sector becomes clearly better. It climbs the escalation ladder slowly, by at most one level every 6 h, and never beyond level 3.

**Its weakness**: it is predictable and follows its estimates closely; a variation in visible forces is enough to shift its effort.

### 4.2.5 The opportunist commander

Slightly offensive (weight 1.1), with the doctrine's reserve and force ratio, it strikes without waiting for the escort and pursues the ships it sees. It changes effort easily (15 % inertia). Under geopolitics, it models its level on yours: as soon as you are authorised higher than it is, it asks to join you; with high legitimacy, it even takes the initiative.

**Its weakness**: it reacts to what it sees, which makes it susceptible to bait.

### 4.2.6 Choosing a profile

| You want… | Recommended profile |
|---|---|
| an adversary that comes looking for you | aggressive |
| an adversary that holds the ground and wears down your attacks | cautious |
| a “textbook” adversary, readable, that applies its doctrine | methodical |
| a reactive adversary that exploits your mistakes and follows your escalation | opportunist |

## 4.3 Difficulty levels

### 4.3.1 What changes

| Parameter | Recruit | Veteran | Expert |
|---|---|---|---|
| Mean reaction delay (drawn between ½ and 1½ times) | 90 s | 30 s | 5 s |
| Operational cycle | 180 s | 60 s | 30 s |
| Total mean reaction | about 3 min | about 1 min | about 20 s |
| Theatre cycle | 60 min | 30 min | 15 min |
| Re-examination of the plan on a surprise, at most every | 15 min | 5 min | 2 min |
| Sectors compared at theatre level | the first 2 | the first 4 | all |
| Memory used (memories and intelligence) | 30 min | 6 h | 6 h |
| Coordinated packages: groups, common time, chaining after suppression, escort that waits, launch threshold | no | yes | yes |
| Concealment of its land units during adversary satellite passes | never | one pass in two | every pass |
| Anti-satellite fire (if the scenario allows everything and at escalation level 4) | no | no | yes |
| Geopolitical decisions (statement, démarche, civilian measure) | no | yes | yes |
| Cyber operations | none | one in preparation at a time | all its free teams |
| Highest cyber posture (after two intrusions in 6 h) | no | no | yes |

(STORM assumptions)

Difficulty does **not** change: units, sensors, weapons, munitions, crew reflexes, air tactics, transmission delays, what the side sees. Nor does it change naval tasks, the conduct of artillery (apart from the reaction delay, which also applies to targets), or tanker planning.

### 4.3.2 Speed: reaction and cycles

The AI's speed has two components. The **reaction delay** is the time between the detection of a contact by its side and its being taken into account by the commander (chapter 2, 2.2). The **operational cycle** is the interval between two revisions of the missions. An enemy strike decided on a new contact therefore leaves, on average, after the reaction delay plus half a cycle:

| | Recruit | Veteran | Expert |
|---|---|---|---|
| Mean reaction delay | 90 s | 30 s | 5 s |
| Mean wait for the cycle | 90 s | 30 s | 15 s |
| Total mean reaction | 180 s | 60 s | 20 s |

To this are added the transmission delays of the assignment orders, then the flight time.

### 4.3.3 Surprise

Re-examination of the plan on a surprise (chapter 3, 3.2.6) is capped by difficulty. A recruit that has just decided does not go back on its decision for 15 min, even if the enemy is massing before its eyes; an expert can reorient itself every 2 min. Apart from surprises, the plan is reviewed at each theatre cycle: 60, 30 or 15 min.

### 4.3.4 The number of plans compared

The theatre level scores only the first sectors of the phase, in the order the scenario gives them: two for a recruit, four for a veteran, all of them for an expert. A recruit facing a scenario with five objectives will never see the last three as possible efforts: they will receive only their permanent missions (garrisons, patrols, reconnaissance).

:::conseil
If you are writing a scenario, place at the top of the phase the objectives that the AI absolutely must consider. If you are playing against a recruit, look at the order of the adversary's objectives at the briefing: those at the end of the list are, for it, mere zones to be garrisoned.
:::

### 4.3.5 Estimating the enemy

A recruit uses only what it has seen or learned within the last 30 min. After that, a naval group lost from sight, an armoured column reported by initial intelligence or a battery located an hour ago no longer exist for its decisions: it may attack a sector it knew to be defended, or strip a zone it knew to be threatened. The veteran and the expert keep their memories until they are erased (30 min for an aircraft, 6 h for the rest).

### 4.3.6 Coordination

This is the most visible difference in the air. A recruit launches each mission separately: its strike leaves at the same time as its suppression instead of following it, its escort does not wait for it, there is neither a group nor a common time on target, and its aircraft take off one by one as soon as they are ready. The log says so: “Sector {0}: missions {1} sent each on its own, without coordination group nor common time on target (recruit level).” and “Mission {0}: leaving without waiting for the end of suppression {1} (recruit level).”

The veteran and the expert apply the doctrine in full: the strike leaves a few minutes after the end of the suppression, the escort leaves with it, the launchers' missiles and the aircraft's bombs arrive at the same time.

### 4.3.7 Concealment, space, politics and cyber

Beyond military decisions, difficulty determines the use of a few finer tools:

- **concealment**: an expert stops and silences its free land units at each pass of a known adversary observation satellite, a veteran one time in two, a recruit never (volume 2, 7.6.2);
- **anti-satellite fire**: only the expert resorts to it, and only if the scenario allows everything in the matter of space weapons and escalation level 4 has been reached (volume 2, 7.6.8);
- **geopolitical decisions**: the veteran and the expert look after their gauges; the recruit lets them drift (volume 2, 9.0.10);
- **cyber**: the recruit launches no operations, the veteran one at a time, the expert as many as its teams allow; all adapt their defensive posture, but only the expert goes to the highest posture (volume 2, 9.1.6).

### 4.3.8 Choosing a difficulty

| Level | For whom | What you face |
|---|---|---|
| Recruit | discovering the simulation, a domain or a scenario | a slow adversary that forgets quickly, attacks piecemeal and sees only its first two objectives |
| Veteran | normal simulation | an adversary that reacts in about a minute, coordinates its strikes and remembers what it has seen |
| Expert | seasoned player | an adversary that reacts in around twenty seconds, compares all its objectives, hides from satellites and uses its full cyber toolkit |

## 4.4 Combinations

Profile and difficulty are independent: you can face a cautious expert (fast, well coordinated, but taking no risks) or an aggressive recruit (attacking early, piecemeal). A few typical combinations:

| Combination | Expected behaviour |
|---|---|
| Cautious recruit | the easiest: few reactions, large unused reserve, rare and uncoordinated strikes |
| Methodical veteran | the “reference” adversary: doctrine applied, frequent and readable reorientations |
| Aggressive veteran | constant pressure, coordinated strikes but sometimes without escort, opportunities seized |
| Opportunist expert | reactive, follows your escalation, exploits every ship located, reorients quickly |
| Cautious expert | solid and hard to surprise, but not very offensive: you have to go and get it |

:::conseil
To learn a scenario, play it first against a recruit in Ares mode: you will read in the log why the AI does each thing. Then replay it at veteran level without Ares mode, and compare the two debriefings.
:::
