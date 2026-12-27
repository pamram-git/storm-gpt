# 16. The debriefing

The debriefing is the window that takes stock of the simulation: the verdict, each side's objectives, the losses, the chronology of hits and the decisions of the opposing commander. It is usually associated with the end of the simulation, but it can be consulted at any time: while the simulation is running, it gives the state of the situation at the present moment.

This chapter describes the window, tab by tab, then the **Losses summary** window, which follows losses during the simulation, the replay of the simulation on the map and the seed that lets you run it again identically. End conditions and the end panel are described in chapter 4 (4.4); how hits are assessed is covered in volume 2, chapter 6.

## 16.1 Opening the debriefing

The debriefing opens in three ways:

| Action | When |
|---|---|
| **STORM › Debriefing** menu | at any time, whether the simulation is running or over |
| **Debriefing** button of the end panel | when the simulation has just ended (4.4.2) |
| automatic opening | at the very moment of the end, at the same time as the clock stops |

The debriefing is a window like any other (chapter 3): you can move it, leave it open while time runs and close it whenever you like. Its contents update by themselves about every five seconds.

The window title recalls the name of the scenario and the simulated time elapsed since the start, for example “Raid over the Baltic · 43 min elapsed”.

Below the title, four buttons choose the tab displayed:

| Tab | Contents |
|---|---|
| **Result** | planned or reached end, verdict, score or losses of each side, objectives |
| **Losses and munitions** | your losses, the hits you have scored, the munitions fired |
| **Chronology** | hits, damage and losses of both sides, in time order |
| **AI intentions** | the decisions of the commander or commanders assigned to the AI |

A line at the bottom of the window recalls what the debriefing shows: “The debriefing shows the referee's truth, both sides included: losses, objectives and the AI's decisions.” This rule has one exception, the **Losses and munitions** tab, which shows your own view of the hits scored on the enemy (16.3).

:::attention
While the simulation runs and Ares mode is off, the debriefing shows only what your side knows: your objectives, your score, your units, the chronology as your side sees it. The opponent's score and objectives, its units, the provisional verdict, the political scores and the "AI intentions" tab stay hidden ("Revealed at the end of the simulation (or in Ares mode)."); the foot of the window says so: "Simulation in progress: the debriefing shows only what your side knows […]. The AI's intentions and the truth about the enemy are revealed at the end." At the end of the simulation, or in Ares mode, it shows the whole referee's truth as described below.
:::

## 16.2 The “Result” tab

![The Result tab during the simulation (Raid over the Baltic): the planned end, the score of each side, the blue objectives pending; the red ones will be revealed at the end](img/debrief.webp)

This is the tab displayed when the window opens. From top to bottom, it presents the end, the two sides, the verdict and the objectives.

### 16.2.1 The end

The first line depends on the state of the simulation.

**Before the end**, an unobtrusive line gives the planned end time and the scenario's other end conditions, for example: “End planned at 13:00:00 (after 3 h 00 min) · Other ends: score margin of 50 points; 60 % of a side's units lost”. The possible wordings are detailed in chapter 4 (4.4.1).

**After the end**, a box replaces it. It shows **End of the simulation**, the time of the end and its reason, and gives the verdict on a second line: “blue victory”, “Decisive red victory” or “Draw”. The list of possible reasons is given in chapter 4 (4.4.2).

If you have chosen **Continue anyway**, the box remains the one from the moment of the end: the verdict is not recalculated.

### 16.2.2 The two sides

Two frames side by side summarise each side: the blue side on the left, with a blue border; the red side on the right, with a red border. Their contents depend on whether the scenario has objectives.

**If the scenario has objectives**, each frame displays the side's **objective score**, in large figures, and below it the number of units still alive, for example “12 of 15 units alive”. A side's score is the sum of the values of its objectives achieved, minus the sum of the values of its objectives failed. Objectives still pending do not count.

**If the scenario has no objective**, each frame displays the side's share of **units lost**, as a percentage, and the same count of units alive. A sentence then recalls the rule: “No objective: the verdict compares the share of units each side lost (a draw within 10 points, decisive from 40).”

The unit counts are the referee's: they include all units of both sides, including those you have never detected.

### 16.2.3 The verdict

After the end, the verdict appears in the end box (16.2.1). Before the end, a sentence gives the current trend when the scenario has objectives: “Blue ahead on the objectives, as things stand.”, “Red ahead on the objectives, as things stand.” or “Even on the objectives, as things stand.”. Without objectives, the sentence is: “No objective in this scenario: judge by the losses.”

The verdict is established as follows:

| Situation | Draw | Victory | Decisive victory |
|---|---|---|---|
| scenario with objectives | score margin below 10 % of the total value of the objectives | margin of at least 10 % | margin of at least 50 % of the total value |
| scenario without objectives | margin of less than 10 points between the shares of units lost | margin of at least 10 points | margin of at least 40 points |

The winning side is the one with the better score or, without objectives, the one that has lost the smaller share of its units.

Two endings are exceptions and designate the winner themselves:

- when a side has lost the support of its national opinion, the other side wins a decisive victory;
- when a scenario event ends the simulation, it is the scenario that designates the winner, or none; the victory is then never decisive.

When geopolitics is enabled (chapter 15), an additional line gives each side's political score, the average of its gauges: “Political score (mean of the gauges): blue … · red …”.

### 16.2.4 The objectives

Two lists complete the tab: “blue objectives”, then “red objectives”. Each line gives:

- the **name** of the objective;
- its **type** and its **value**, for example “protect · value 30”; the possible types are *hold*, *take*, *deny*, *destroy*, *neutralise*, *protect* and *endure*;
- its **state**: *pending*, *achieved* or *failed*.

During the simulation, only objectives that have been settled for good change state: a *take*, *destroy* or *endure* objective can be achieved before the end, a *protect* objective can be failed before the end, by the destruction of a protected unit (a unit that is merely out of action does not make it fail). *Hold* and *deny* objectives, and a *protect* objective that has not yet been failed, remain *pending* until the end of the simulation, when the referee judges them.

If a side has no objective, its list says so. The **Objectives and phases** window (chapter 9) gives the details of your side's objectives during the simulation; how to define them in a scenario is described in volume 4.

## 16.3 The “Losses and munitions” tab

This tab shows the contents of the **Losses summary** window (16.6), all in one piece.

At the top, two frames:

- **Received**: the number of your units destroyed, then the breakdown “… destroyed · … damaged”;
- **Inflicted**: the number of opposing units destroyed by your fire, then the same breakdown.

Three lists follow:

| List | One line per… | Columns |
|---|---|---|
| **Received** | unit of your side destroyed or damaged | name, equipment type, state (*destroyed* or *damaged*), time of destruction |
| **Inflicted** | opposing contact hit by your fire | contact name, state (*hit*, *damaged* or *destroyed*), time |
| **Rounds** | weapon fired by your side | weapon name, number of rounds |

Your destroyed units appear first in the **Received** list, from most recent to oldest, followed by damaged units.

Unlike the rest of the debriefing, this tab shows what **your side** knows. Hits on the enemy appear in it as your sensors and your fire have observed them: a contact carries its track number, followed by the equipment type if it has been identified, for example “C14 · …”. A contact you have lost sight of keeps the name under which you knew it; if it had none, the line shows “contact lost from sight”. For the truth on both sides, consult the **Chronology**.

The **Rounds** list counts the missiles, bombs and torpedoes fired, and gun bursts counted as rounds.

## 16.4 The “Chronology” tab

The chronology gives, in time order, the events of the engagement log that produced an effect: hits, damage and losses, for both sides. Each line begins with the simulation time, followed by the text of the event, in the same form as in the engagement log (chapter 8).

![The debriefing chronology: each line gives the time and the event, here munitions shot down by a naval force's defences](img/debrief-chrono.webp)

Units lost outside combat, for example an aircraft that ran out of fuel or crashed, appear at the end of the list in the form “… lost outside combat (out of fuel, crash)”. Their time is not known: it is replaced by a dash.

For a very long scenario, the chronology keeps only the 400 most recent events. As long as no shot has hit, the tab shows “No hit, damage or loss yet.”

The meaning of the different results of a shot is covered in volume 2, chapter 6.

## 16.5 The “AI intentions” tab

This tab lists the decisions of the commanders assigned to the AI, from oldest to most recent. Each line gives the time, the side that made the decision, then the decision in plain language.

A bar of four buttons filters the list by decision level: **All**, **Theatre**, **Operational**, **Tactical**. If no decision has been made, or if no side is assigned to the AI, the tab shows “No AI decision recorded.”

During the simulation, the **AI decisions** window (chapter 10) shows the same decisions as they happen. The three levels, and how to read these decisions, are explained in volume 3.

:::conseil
After a lost simulation, filter the tab on **Theatre**, then read the chronology alongside: you will see when the opposing commander chose its main effort, and what that cost you. It is the quickest way to understand what happened.
:::

## 16.6 The “Losses summary” window

The **Losses summary** window follows losses during the simulation, without opening the debriefing. It opens with the **Windows › Losses summary** menu or with the **F12** key, and updates every few seconds.

![The Losses summary window, munitions fired tab (Rounds)](img/losses-rounds.webp)

At the top, the same two frames as in the debriefing: **Received** (your units destroyed, then “… destroyed · … damaged”) and **Inflicted** (opposing units destroyed, then “… destroyed · … damaged · … hit”). The **Inflicted** frame of this window also counts contacts that have simply been hit.

Three buttons choose the list displayed: **Received**, **Inflicted** and **Rounds**. Their columns are those described in 16.3. An empty list says so: “No loss”, “No hit observed” or “No shot”.

Clicking a line in the **Received** and **Inflicted** lists takes you to the event:

- for one of your units, it selects it and centres the map on it;
- for an opposing contact, it centres the map on the position where it was hit.

The bottom line recalls the rule that applies to the whole window: “Losses inflicted are those your sensors and fire observed, not the ground truth.” A hit you have not observed does not appear; a contact you believe destroyed may not be. How your side assesses the hits it scores is covered in volume 2, chapter 6.

:::conseil
Keep the **Losses summary** window open in a corner of the screen during combat phases. You can see at a glance what you have lost and what you have fired, without having to go through the engagement log.
:::

## 16.7 The replay

The replay brings the simulation back to life on the map, from its start up to the moment you open it: the movements of the units, the contacts, the munitions in flight and the hits play again as they happened. It is the way to understand afterwards what took place, for example to watch an attack again through the opponent's eyes.

The replay opens in two ways:

| Action | When |
|---|---|
| **Replay** button of the debriefing, beside the tabs | at any time, whether the simulation is running or over |
| **STORM › Replay** menu | at any time |

When it opens, the simulation is paused and a replay bar appears at the bottom of the map. As long as the replay stays open, the map shows the replay and not the running simulation, and no order reaches your units: an order given on the map is refused with the message “Replay open: close it to give orders to the simulation.”. The replay does not change the running simulation in any way: when you close it, you find the simulation exactly where you left it, still paused.

### 16.7.1 The replay bar

From left to right:

| Element | Role |
|---|---|
| **⏮** | back to the start of the simulation |
| **▶ / ❚❚** | plays or pauses; the Space key and the play button of the time bar do the same |
| speed | simulated time per real second, from ×1 (real time) to ×10 min/s; the **+** and **−** buttons of the time bar change it too |
| time slider | position of the replay between its start and its end; drag it to jump to an instant |
| time | simulated time shown, followed by the end time of the replay |
| eyes | **Ares (truth)**, **Blue side view** or **Red side view** |
| **✕** | closes the replay and gives the map back to the simulation |

During the replay, the time bar at the top of the screen shows “replay” and the chosen speed in place of the compression.

A jump back is almost immediate. A long jump forward means computing the simulation again up to the chosen instant: the bar says so (“computing up to …”) and the map follows the computation up to the instant asked. At the end, the replay stops; pressing **▶** again starts over from the beginning.

### 16.7.2 The views

- **Ares (truth)** shows every unit of both sides and every munition, like Ares mode (chapter 10).
- **Blue side view** and **Red side view** show what that side saw at that moment: its own units, its contacts as its sensors held them, its munitions and those it detected.

Comparing the opponent's view with the truth is the best way to learn when you were detected, and what the opponent did not know.

### 16.7.3 Replay and saves

A save keeps what is needed to replay the simulation from its start: you can load a save, then open the replay. A save made with an older version of STORM can only be replayed from the moment it was made; the bar says so (“from the loaded save (older format)”).

The replay ends at the moment it was opened. To watch the rest of a simulation that went on, close it and open it again.

## 16.8 The seed of the simulation

Everything left to chance in STORM depends on one number, the **seed** of the simulation. The engine has no other source of chance: every draw (a detection, a hit and its effects, a reaction of the AI, the dispersion of a mine, the effect of jamming…) is computed from this seed.

**Same seed, same simulation.** With the same seed, the same scenario, the same equipment base, the same realism options and the same orders given at the same instants, the simulation unfolds in exactly the same way, every time and on any computer.

**Another seed, another course.** With another seed, the draws change: a radar detects a little earlier or later, a missile hits or misses its target, the AI chooses another reaction. These differences add up, and both the course and the outcome diverge.

The number itself means nothing: there is no good or bad seed, only different sequences of draws.

**What it is for:**

- playing a scenario out differently, by changing the seed, to see what other draws give;
- reproducing a simulation identically, to understand what happened or to report a fault (then give the seed, the scenario and the version of STORM);
- testing a plan: a plan that succeeds with one seed only depends on luck. In the editor, **Test 10 min** plays the start of the scenario with several seeds (volume 4, 2.14).

**Where to read it, where to enter it.** The seed is shown in the briefing and in the toolbar of the debriefing (“Seed: …”), and the tooltip of the replay bar recalls it. To choose one, type it in the **Seed** field of the scenario sheet, on the home screen, before clicking the start button. The field accepts a decimal number, or a hexadecimal one after `0x`. Left empty, it keeps the seed the scenario provides, shown greyed in the field. In headless mode, the `--seed <n>` option of the `storm` program (subcommands `scenario`, `run`, `demo` and `bench`) likewise replaces the planned seed.
