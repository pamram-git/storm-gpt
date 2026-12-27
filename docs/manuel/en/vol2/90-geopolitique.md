# Geopolitics and cyber

## 9.0 Geopolitics

Geopolitics frames the war you are waging: an **escalation ladder** sets what your side is allowed to do, a **political authority** grants or refuses escalation, three **gauges** measure the support you enjoy, and acts committed beyond what is allowed come at a price. These are simulation rules, deliberately abstract: STORM simulates neither diplomacy, nor economy, nor population.

The module is **optional**. It acts only in scenarios that have a `[geopolitics]` section, and only if **Options › Realism › Geopolitics and cyber** is on. When it is off, nothing changes: no levels, no gauges, no cyber (“Geopolitics is not active in this scenario (no [geopolitics] section, or switched off in Options › Realism).”). The **Geopolitics** panel (Windows menu, “Geopolitics and cyber”) groups two tabs, “Escalation” and “Cyber” (9.1).

### 9.0.1 Territories

Each side owns a **territory**: the land of the countries of its units and of its alliance, clipped to the theatre frame (de facto borders), plus the polygons added by the scenario (occupied areas, for example). The land of other countries is **neutral**; the sea and the airspace outside the land belong to no one. A scenario may also place units of a **neutral side**: they never fire, no automatic fire targets them, and a shot you order at them counts as a strike on a neutral country, wherever they are. The “Territories” map layer shows them, and the panel shows “Blue territory: {0} · red: {1}”.

Territory is known to within about 1 km (0.01° mesh). It is the **actual** position of the target at the moment of firing that counts, not the one the shooter believes.

### 9.0.2 The escalation ladder

Four levels, from lowest to highest:

| Level | Name | What it additionally allows |
|---|---|---|
| 1 | crisis | retaliating against a unit that has fired on your side within the last 10 minutes; cyber reconnaissance |
| 2 | limited conflict | striking enemy forces **outside their territory** (at sea, in the air, on your soil); reversible space weapons (dazzling, jamming); most cyber operations |
| 3 | open conflict | striking enemy forces **on their territory**; cyber paralysis of a base |
| 4 | deep strikes | striking **fixed installations** on enemy territory (bases, depots, command posts); anti-satellite fire |

Nuclear weapons remain outside the simulation. Defence against a munition in flight (interception of a missile, a bomb) is always allowed, at any level. A strike on a **neutral country** is allowed at no level.

:::fiche Level required by a shot
**Trigger**: each shot by a unit of either side (launch of a munition or direct fire), each mine laid, each use of a space weapon, each attributed cyber operation (9.1).
**What the unit does**: the engine determines the level the act requires, in this order: target in a neutral country or unit of the neutral side, off the ladder; target that has fired on the side within the last 10 min, level 1; target outside enemy territory, level 2; target on enemy territory, level 3; fixed installation on enemy territory, level 4.
**Values**: self-defence window 10 min; reversible space weapons 2, anti-satellite fire 4; a mine counts as an act at the point where it is laid: 2 outside enemy territory, 3 inside, once per layer and per second (STORM assumptions).
**Setting**: automatic.
**AI**: identical.
**Log**: none for an allowed act; see overstep (9.0.5).
**Limits**: a shot at an enemy unit that has just fired on you requires only level 1, even on its own soil and even against an installation.
:::

### 9.0.3 The political authority

:::fiche Request escalation, go down
**Trigger**: “Request escalation” or “Go down” button in the Geopolitics panel.
**What the unit does**: a request concerns the next level; the answer comes after the **political delay**. It is granted if international legitimacy then reaches the threshold, refused otherwise. One request at a time; “Withdraw the request” cancels it. Going down one level is **immediate** (or withdraws the waiting request).
**Values**: political delay 2 h and legitimacy threshold 40 by default; the scenario sets them (`delay_h`, `legitimacy_min`). Answers are examined every 10 s.
**Setting**: Geopolitics panel, “Escalation” tab; starting level per side in the scenario (`level`, “crisis” by default).
**AI**: the AI requests escalation according to its profile (9.0.10).
**Log**: “Move to level “{0}” requested from the political authority”; “Move to level “{0}” granted”; “Move to level “{0}” refused: international legitimacy too low”; “De-escalation: back to level “{0}””.
**Limits**: going down does not make the opponent go down. The level reached through an overstep is not lost over time.
:::

### 9.0.4 Capping of fire

:::fiche Automatic fire under the allowed level
**Trigger**: any shot the unit would decide **on its own**: automatic engagement (missiles, artillery, guns, direct fire), area defence, weapons free.
**What the unit does**: it fires only if the act requires at most its side's allowed level. Otherwise it holds off, and looks for another target.
**Values**: not applicable.
**Setting**: automatic.
**AI**: identical, and the AI additionally caps **all** its fire, including its attack orders, its offensive missions and its salvoes already ordered (a salvo whose target crosses a border is interrupted).
**Log**: none.
**Limits**: defence against munitions is never capped.
:::

Three kinds of fire, on the other hand, are **explicit orders** on your part and are not capped: fire by units assigned to an **offensive** mission (sweep, strike, suppression of defences, ground attack), fire at a contact designated by an **attack order**, and the **fire order** of a salvo. They go off, and if they require a level higher than the one allowed, they constitute an overstep.

:::attention
An air strike or a ground attack that you launch on enemy territory while you are only at level 2 really does go off: it is an overstep, with its costs and the reciprocity it grants the opponent. Check the allowed level before launching an offensive mission near a border.
:::

### 9.0.5 Overstep and reciprocity

:::fiche Overstep
**Trigger**: an act by a side requires a level higher than its allowed level, or strikes a neutral country (checked every second).
**What the unit does**: the act takes place; it is counted. The side loses legitimacy and cohesion, all the more as the level crossed is high; the opponent, as victim, gains on its three gauges. Above all, **the opponent is immediately allowed** to go up to the level reached, without request or delay (its rules of engagement do not change for all that). A strike on a neutral country carries its own penalties, without reciprocity.
**Values** (STORM assumptions):

| Event | Legitimacy | Opinion | Cohesion |
|---|---|---|---|
| Overstep, per level crossed | −10 | 0 | −5 |
| Victim of an overstep | +5 | +5 | +5 |
| Strike on a neutral country | −15 | −3 | −10 |

The costs are counted only **once per 10-minute period** for a given level (unless a higher level is crossed); the counter, for its part, counts every act.
**Setting**: automatic.
**AI**: the AI never commits an overstep (9.0.4); it takes advantage of reciprocity.
**Log**: “Overstep: an act of level “{0}”, above the allowed level”; “Strike on a neutral country”; on the opponent's side, “The adversary crossed level “{0}”: you may go up to it at once”, with the automatic stop “Adverse overstep”. The panel counts “{0} overstep(s)” and “{0} strike(s) on a neutral country”.
**Limits**: a salvo of several missiles is a single cost, but each round is counted.
:::

Example: you are at level 2; a strike you launch hits an enemy air base (level 4). You lose 20 points of legitimacy and 10 of cohesion, the opponent gains 5 on each gauge and can now fire on your own bases.

### 9.0.6 Gauges

:::fiche Political gauges
**Trigger**: examined every 10 s.
**What the unit does**: each side has three gauges from 0 to 100: **international legitimacy**, **national opinion**, **alliance cohesion**. They return by themselves towards their starting value, and move with events:

| Event | Legitimacy | Opinion | Cohesion |
|---|---|---|---|
| Loss of an aircraft, ship or submarine | 0 | −2 | 0 |
| Loss of a land unit | 0 | −0.5 | 0 |
| Objective achieved | 0 | +5 | +2 |
| Objective missed | 0 | −5 | −2 |
| Overstep, neutral strike, victim | see 9.0.5 | | |
| Decisions, attributed cyber operations | see 9.0.7 and 9.1 | | |

**Values**: start 60, 60, 70 by default (the scenario sets them per side: `legitimacy`, `opinion`, `cohesion`); return towards the start of 1 point per hour (STORM assumptions).
**Setting**: scenario.
**AI**: identical.
**Log**: Geopolitics panel, “Gauges” section, with the threshold marks; automatic stop “Critical gauge” when opinion falls below 25 or cohesion below 40.
**Limits**: the gauges do not depend on civilian casualties or collateral damage, which are not simulated.
:::

A side's **political score** is the mean of its three gauges; it is shown in the panel (“Political score: blue {0} · red {1}”) and at the debriefing.

### 9.0.7 Decisions

:::fiche Menu decisions
**Trigger**: “Take” button of an available decision, “Decisions” section of the panel.
**What the unit does**: the decision acts on the gauges, at once or after a delay, then is no longer available during its recharge time.
**Values** (STORM assumptions):

| Decision | Effect | Delay | Recharge |
|---|---|---|---|
| Statement | opinion +5 | immediate | 6 h |
| Diplomatic step | legitimacy +5, cohesion +5 | 4 h | 12 h |
| Civil measure | legitimacy +3, opinion +3 | immediate | 12 h |

**Setting**: Geopolitics panel, “Escalation” tab.
**AI**: the AI takes these decisions according to its gauges (9.0.10).
**Log**: “Decision taken: {0}”; the panel shows “after {0} h” and “ready in {0}”.
**Limits**: the effects add up with no ceiling other than 100; the return towards the starting value gradually erases a gain above the start.
:::

### 9.0.8 Thresholds

:::fiche Defection of allies
**Trigger**: a side's alliance cohesion falls below 30.
**What the unit does**: all the side's allied units, that is those of a nation other than its main nation, switch to **weapons hold**.
**Values**: threshold 30 (STORM assumption).
**Setting**: automatic.
**AI**: identical.
**Log**: “Alliance cohesion too low: the allied units hold their fire”; automatic stop “Critical gauge” from 40.
**Limits**: defection happens only once and is not lifted if cohesion rises again: you can give the allied units back their rules of engagement one by one. The allied units remain under your orders and can still be attacked.
:::

:::fiche Political defeat
**Trigger**: a side's national opinion falls below 15.
**What the unit does**: the scenario ends, lost by that side.
**Values**: threshold 15 (STORM assumption).
**Setting**: automatic.
**AI**: identical.
**Log**: “National opinion has collapsed: political defeat”; end “side {0} lost the support of its national opinion”.
**Limits**: none.
:::

### 9.0.9 Scenario events

The scenario can provide political events, each triggered once when all their conditions are met: a time (`at_h`), a side's gauge below or above a value (`gauge`, `below`, `above`), an allowed level reached (`level_at_least`). Their effects: a message for everyone (`message`), a change in a side's gauges (`change`), an imposed level (`set_level`, which cancels the waiting request), the arrival of reinforcements held outside the world until then (`reinforce`), a neutral country joining a side and whose territory switches over (`join`), an end of the simulation (`end`: victory of a side or draw). An event carrying a message triggers the automatic stop “Scenario event”.

### 9.0.10 What the AI does

:::fiche Escalation (AI)
**Trigger**: every 3 min, when geopolitics is active, the AI's side is below level 4, has no waiting request, has a legitimacy at least 5 points above the threshold, and an enemy contact is within 100 km of one of its units.
**What the unit does**: depending on its profile, it requests the next level from the political authority:

| Profile | Request rule |
|---|---|
| Aggressive | one request every 30 min at most, up to level 4 |
| Methodical | one request every 6 h at most, up to level 3 |
| Opportunist | as soon as the opponent is allowed higher than it; otherwise one request every 6 h at most if its legitimacy reaches 60 |
| Cautious | never (the reciprocity of an enemy overstep still makes it go up) |

**Values**: those in the table; contact at 100 km (STORM assumptions).
**Setting**: AI profile (scenario).
**AI**: this is the AI's behaviour.
**Log**: “Asks the political authority for level {0}”.
**Limits**: the AI never goes down by itself.
:::

:::fiche Decisions (AI)
**Trigger**: every 10 min, for a Veteran or Expert AI.
**What the unit does**: it takes a **statement** if its opinion is more than 10 points below its start; a **diplomatic step** if its legitimacy is less than 15 points above the threshold or its cohesion below 45; a **civil measure** if its opinion is below 35; each time the decision is available.
**Values**: those of the rule (STORM assumptions).
**Setting**: difficulty.
**AI**: this is the AI's behaviour; a Recruit takes none.
**Log**: “Statement to support the opinion”; “Diplomatic step for legitimacy and cohesion”; “Civil measure for the opinion”.
**Limits**: no anticipation: the AI reacts to its gauges, it does not prepare them.
:::

Finally, the AI **never commits an overstep**: all its fire is capped (9.0.4), its artillery spares the targets it cannot strike (4.6.6), its satellite link jammers stay off below level 2 and its anti-satellite fire waits for level 4. Its cyber operations are described in 9.1.

:::conseil
The AI will never strike your territory as long as you do not allow it to, either through the political authority or through an overstep on your part. A sanctuary can thus hold for a whole simulation against a cautious AI; against an opportunist AI, your own escalation drags it along at once.
:::

### 9.0.11 What you see

Geopolitical events appear in the Engagement log (“Geopolitics” filter) and trigger four automatic stops: “Adverse overstep”, “Cyber intrusion detected”, “Critical gauge”, “Scenario event”. The panel shows the escalation ladder (“allowed level: {0}”, the opponent's level marked “adversary”, the current request “requested, answer in {0}”), the gauges, the decisions and the overstep counters.

### 9.0.12 Limits

- No nuclear weapons, chemical weapons or nuclear threshold.
- No negotiation, ceasefire, sanctions or war economy.
- No civilian population, civilian casualties or collateral damage: striking a city has no cost other than that of its level.
- Neutral countries do not react on their own; they change sides only through a scenario event. Units of the neutral side are passive: they do not fire and their losses count for no side.
- The political authority takes only legitimacy into account; it never refuses a step down.
