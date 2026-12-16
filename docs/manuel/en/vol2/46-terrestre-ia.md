## 4.6 The AI on land

### 4.6.1 Principles

The side commanded by the AI obeys the same three rules as in the air and at sea:

- it sees only what its side sees: its tactical picture, what it remembers of lost contacts, and the initial intelligence the scenario gives it;
- it gives the same orders as you: land missions (4.2.5), formation orders, attack orders; these orders follow its network and its delays, echelon included;
- its vehicles drive, see, fire and take hits according to the same laws as yours, reflexes included. The difficulty only changes the **quality** of its decisions, never its means or what it sees.

It reasons on three levels:

| Level | Role on land | Rhythm (recruit / veteran / expert) |
|---|---|---|
| Theatre | chooses the main effort among the objectives of the phase | 60 / 30 / 15 min, or immediately on a surprise |
| Operational | distributes its formations between garrisons, effort and reserve; creates, repairs and cancels missions | 180 / 60 / 30 s |
| Tactical | automatic direct fire and the engine's reflexes (4.3), shared with your units; the conduct of its artillery (4.6.6) | every second |

On taking command, it switches its side to **weapons free**, except with the cautious profile (the side then stays at weapons tight, but its units on a land mission switch to weapons free on entering it).

**What it knows of the enemy.** A new contact only enters its situation after a **reaction delay** drawn between half and one and a half times a mean of 90 s (recruit), 30 s (veteran) or 5 s (expert). An enemy lost from sight stays in memory where it was seen, with an uncertainty that grows by 8 m/s for a land unit, for 30 min (recruit) or 6 h (veteran, expert). The scenario's initial intelligence counts as enemies seen at the start.

**What it estimates.** The strength of a land unit, friendly or enemy, is 0.5, plus 0.5 if it carries an anti-aircraft weapon with more than 20 km range (STORM assumptions). The forces of a sector are the sum of these strengths in the objective's area widened by 20 km.

### 4.6.2 The main effort

:::fiche Choice of the main effort
**Trigger**: theatre cycle, change of phase, or surprise (the enemy forces estimated in a sector have gained at least 1 and at least half of what they were worth when the plan was made).
**What the unit does**: the commander scores the first objectives of the phase (2 for a recruit, 4 for a veteran, all for an expert). An **offensive** objective (take, destroy) is worth its value × the profile's offensive weight × (1 + friendly forces) / (1 + enemy forces); a **defensive** objective (hold, deny, protect) is worth its value × (enemy forces + 0.5) / (friendly forces + 1), divided by the offensive weight. The best becomes the main effort; it only replaces the current effort if it exceeds it by the profile's inertia.
**Values**: offensive weight 1.4 (aggressive), 0.7 (cautious), 1.0 (methodical), 1.1 (opportunist); inertia 25 %, 50 %, 10 %, 15 %; minimum delay between two surprises 15, 5 or 2 min depending on difficulty (STORM assumptions).
**Setting**: scenario (AI doctrine, profile, difficulty; objectives, values and phases).
**AI**: this is the AI's behaviour.
**Log**: “Main effort: {0} ({1}; estimated forces {2} friendly against {3} enemy).”; “Change of main effort: {0} → {1}. …”; variants “(surprise: the enemy is reinforcing at {…})”; “Main effort kept on {0} despite {1} (score {2} against {3}, profile inertia).”
**Limits**: an “endure” objective is not a sector. A defensive objective attracts the effort all the more as the enemy is strong there: the AI reinforces what is threatened.
:::

### 4.6.3 Garrisons and defence

:::fiche Garrisons
**Trigger**: at the first operational cycle, then at each cycle.
**What the unit does**: the commander classifies its formations once and for all: a formation whose centre lies, on taking command, within a defensive land sector (widened by 5 km) becomes its **garrison**. Each garrison receives a **defence** mission for its sector, within a radius of at most 3 km around its centre, whether or not it is the main effort. The other formations **manoeuvre** (4.6.5).
**Values**: 5 km margin, defence radius capped at 3 km (STORM assumptions).
**Setting**: scenario (position of the formations at the start, objectives).
**AI**: this is the AI's behaviour.
**Log**: “Mission {0}: {1} unit(s) for {2}.”
**Limits**: a garrison never leaves its sector, even if another is threatened. Only whole formations none of whose vehicles is in a mission written by the scenario (even delayed by `delay_min`) are employed; a land unit in no formation counts as a formation of its own (“#number” in the log), except a fixed or support unit.
:::

### 4.6.4 Delaying ahead of the defence

:::fiche Delaying action (AI)
**Trigger**: the doctrine provides for a delaying action (non-zero distance), the sector has at least two garrisons, and the enemy is estimated to be present there.
**What the unit does**: the **first** garrison of the sector does not defend: it receives a **delaying** mission in an area of 1.5 km radius, placed ahead of the sector centre towards the nearest known enemy land unit, at the doctrine's distance (at most halfway to that enemy). It moves there, weapons free, then falls back to the sector centre as soon as a confirmed land contact comes within 3 km (4.2.5). The other garrisons defend.
**Values**: 10 km ahead (Russian doctrine; NATO does not do it); 1.5 km area (STORM assumptions).
**Setting**: doctrine (`delay_ahead_km`).
**AI**: this is the AI's behaviour.
**Log**: “Mission {0}: {1} unit(s) for {2}.” (the mission is of type “delaying action”, code DELAY).
**Limits**: a single fallback bound, without a new position. The delaying area is fixed when the mission is created and is not moved if the enemy arrives from elsewhere.
:::

### 4.6.5 Main effort, reserve and attack

:::fiche Reserve (AI)
**Trigger**: operational cycle, the main effort is on a land sector and the commander has at least two manoeuvring formations.
**What the unit does**: it ranks its manoeuvre formations by distance to the main effort and keeps the furthest in **reserve**, in a number equal to its doctrine's reserve share (rounded, at least one if this share reaches 20 %). Formations in reserve receive no mission: they stay where they are, and defend themselves with their automatic fire.
**Values**: reserve share 0.2 (NATO) or 0.3 (Russia), multiplied by 0.4 (aggressive) or 1.5 (cautious), capped at 0.6.
**Setting**: doctrine (`reserve`) and profile.
**AI**: this is the AI's behaviour.
**Log**: none of its own: the reserve is recognised by the formations that receive no mission.
**Limits**: without the doctrine's manoeuvre (`maneuver_reserve` off), the reserve is not committed: it only receives a mission when losses reduce the number of manoeuvre formations to the point where the reserve share drops. With it (both doctrines shipped), the reserve waits behind the effort and is committed once: to a defended zone the enemy has entered, where an enemy stronger than the side's forces stands within 5 km of the edge (“stronger enemy at the edge of the defended zone”), or whose garrison has lost half its units or falls back; otherwise to exploit success.
:::

:::fiche Attack (AI)
**Trigger**: operational cycle, the main effort is an offensive land objective.
**What the unit does**: the commander compares the friendly strength in the sector, increased by that of the formations it would commit (excluding the reserve), with the estimated enemy strength. If the ratio reaches its doctrine's ratio, each committed formation receives an **attack** mission on the objective's area (4.2.5); otherwise the attack is deferred, and the commander notes it once. If the main effort is defensive, the committed formations receive a **defence** mission for its area.
**Values**: minimum ratio 2 (NATO) or 3 (Russia), multiplied by 0.7 (aggressive) or 1.3 (cautious); enemy strength counted as at least 0.5.
**Setting**: doctrine (`attack_ratio`) and profile.
**AI**: this is the AI's behaviour.
**Log**: “Attack on {0} deferred: estimated force ratio {1} against {2} required.”; “Mission {0}: {1} unit(s) for {2}.”; when the effort changes, “Mission {0} cancelled: it no longer serves the plan.”
**Limits**: the estimate does not distinguish a tank from a lorry (same strength on land). The attack is frontal, on the centre of the area; no outflanking, secondary axis or timing coordination between formations.
:::

:::conseil
The AI's force ratio rests on what it **sees** and **remembers**. Hiding your forces (woods, built-up areas, hull-down, emissions off) pushes it to attack too early; showing them deliberately can make it defer its attack, and the “Attack … deferred” line of the debriefing will tell you by how much.
:::

### 4.6.6 The AI's artillery

The AI conducts its field artillery and rocket launchers (indirect fire weapons with a range of at most 100 km; beyond that, theatre missiles are reserved for strikes) with **attack orders**, as you would. A piece is available when an order can reach it, it has ready rounds, no salvo in progress and no attack order. Every second, three behaviours are examined in this order: support, counter-battery, preparation. All follow the same rules:

| Rule | Value |
|---|---|
| Maximum firing distance | 75 % of the piece's range (so as not to set it moving) |
| Minimum distance to a friendly unit | 400 m |
| Maximum position error of the contact | 500 m |
| Pieces per contact | one at a time; the engine's fire mission does the rest (4.4.2) |
| Escalation | never beyond the authorised level |

These are STORM assumptions; only land contacts present in the picture (not memories) are engaged.

:::fiche Support of units in contact (AI)
**Trigger**: an enemy land contact is within the doctrine's support distance of a friendly land unit.
**What the unit does**: the contacts so engaged are dealt with from the nearest to the furthest from the friendly unit; each receives the nearest available piece that can reach it.
**Values**: support distance 3 km (NATO, call for fire by the engaged unit) or 5 km (Russia, destruction of the enemy before contact).
**Setting**: doctrine (`artillery_support`, `artillery_support_km`).
**AI**: this is the AI's behaviour.
**Log**: “Support of the units in contact: battery {0} fires at contact {1}, {3} km from friendly unit {2} ({4} km shot).”
**Limits**: the 400 m rule prevents support when the contact is already at close quarters: support operates at 400 m–3 km (NATO).
:::

:::fiche Counter-battery (AI)
**Trigger**: a contact identified as a type of equipment carrying field artillery or rocket launchers.
**What the unit does**: these contacts are dealt with from the nearest to its pieces to the furthest; each receives the nearest available piece that can reach it.
**Values**: not applicable.
**Setting**: doctrine (`artillery_counter_battery`).
**AI**: this is the AI's behaviour.
**Log**: “Counter-battery: battery {0} answers the enemy artillery located (contact {1}, {2} km shot).”
**Limits**: without counter-battery radar (4.4.5), the AI only retaliates against artillery that its sensors have **identified**. Your pieces firing without being seen risk nothing.
:::

:::fiche Preparation of the attack (AI)
**Trigger**: during the doctrine's preparation time, after the start of an attack mission by the commander.
**What the unit does**: the land contacts in the attack area, widened by 2 km, are dealt with from the nearest to the centre to the furthest; each receives the nearest available piece. A contact whose engagement would require an unauthorised escalation level is spared, and the commander notes it once per operational cycle.
**Values**: 10 min (NATO, fire on call rather than long preparation) or 30 min (Russia, artillery preparation of the offensive); 2 km margin.
**Setting**: doctrine (`artillery_preparation`, `artillery_prep_min`).
**AI**: this is the AI's behaviour.
**Log**: “Preparation of attack {0}: battery {1} fires at contact {2} ({3} km shot, {4} min of preparation left).”; “Preparation of attack {0} held back on contact {1}: this fire needs escalation level {2}, level {3} allowed.”
**Limits**: the preparation starts with the mission, not before: the assault formations set off at the same time as the first shells fall.
:::

:::fiche Retaliation against a ballistic launch (AI)
**Trigger**: its side's early warning has just located the launch point of a ballistic missile (4.4.5).
**What the unit does**: the land unit nearest the point, reachable over its network, without an attack order and with a weapon that can reach it, receives the order to attack it. This may be an artillery piece, a rocket launcher or a missile launcher.
**Values**: not applicable.
**Setting**: automatic (space active).
**AI**: this is the AI's behaviour.
**Log**: “Counter-battery on the launch point of a ballistic missile (contact {0}, {1} km away)”
**Limits**: the launch point is known to within about 2 km; a launcher that has moved is no longer there.
:::

### 4.6.7 Concealment during satellite passes

:::fiche Concealment during a satellite pass (AI)
**Trigger**: an enemy imaging or signals satellite known to the side is going to pass over the theatre within the minute (space active).
**What the unit does**: land units without a mission and without an enemy contact within 15 km stop and fall silent (radars and radio); at the end of the pass, they resume their route and their emissions.
**Values**: 60 s in advance, 15 km (STORM assumptions); every pass for an expert, one in two for a veteran, never for a recruit.
**Setting**: difficulty.
**AI**: this is the AI's behaviour.
**Log**: “Enemy imaging satellite passing: {0} ground units stop and fall silent (about {1} min)”; “Pass over: {0} units take their route and emissions back”.
**Limits**: units on a mission (attack, defence) do not hide.
:::

### 4.6.8 Doctrines and profiles

| Parameter | Key | NATO | Russia |
|---|---|---|---|
| Reserve share | `reserve` | 0.2 | 0.3 |
| Force ratio to attack | `attack_ratio` | 2 | 3 |
| Delaying ahead | `delay_ahead_km` | none | 10 km |
| Support of units in contact | `artillery_support`, `artillery_support_km` | yes, 3 km | yes, 5 km |
| Preparation of the attack | `artillery_preparation`, `artillery_prep_min` | yes, 10 min | yes, 30 min |
| Counter-battery | `artillery_counter_battery` | yes | yes |

The **profile** modulates the doctrine: aggressive (reserve ×0.4, ratio ×0.7), cautious (reserve ×1.5, ratio ×1.3, no weapons free on taking command), methodical and opportunist (unchanged). Example: an aggressive Russian commander keeps 12 % in reserve and attacks at 2.1 to 1; a cautious NATO commander keeps 30 % in reserve and waits for 2.6 to 1.

The **difficulty** sets the rhythms, the number of options compared, the memory, the reaction delay and concealment from satellites (tables above).

### 4.6.9 Reading the decision log

The **AI decisions** window can only be read in Ares mode (View menu) during the simulation, then in the debriefing. On land, it shows:

- **theatre**: taking command, main effort, changes of effort and surprises;
- **operational**: missions created (“Mission ATK-12: 4 unit(s) for Objective North”), cancelled, failed or completed, deferred attacks, artillery preparations, new contacts taken into account (“{0} new contact(s) taken into the situation (mean reaction delay {1} s, {2} level).”), concealment during satellite passes;
- **tactical**: artillery support and counter-battery.

:::conseil
In the debriefing, look for the sequence “Main effort”, then “Mission ATK-…”, then “Preparation of attack …”: it dates the decision to attack, the departure of the formations and the start of the fires. A repeated “Attack … deferred” line on a sector indicates that your forces there were enough to deter.
:::

### 4.6.10 Limits

- No elaborate manoeuvre: no outflanking, envelopment or flank attack; formations go to the centre of the areas.
- The reserve is committed only once (threat, breakthrough, exploitation); no planned counter-attack.
- No choice of defensive positions on the terrain (crests, wood edges, hull-down) nor tactical movement under fire.
- The force estimate does not distinguish between types of land vehicle.
- The AI does not use smoke by decision (only by reflex) and does not change the roads / across country choice of its vehicles.
- Transport: the AI sets down and takes back aboard the infantry of its land vehicles (4.7.7), but plans no helicopter assault, no airdrop and no amphibious landing.
