# 15. Geopolitics and cyber

Some scenarios add a political dimension to the forces present: an escalation ladder that limits what each side is allowed to do, three gauges that measure the support it enjoys, a small menu of political decisions and teams in charge of cyber operations. This chapter shows where these elements appear in the interface and how to handle them: the **Geopolitics and cyber** window, the radial menu on a contact, the map's **Territories** layer, the log, automatic stops and the debriefing.

It does not say how escalation is decided, how the gauges change, what each cyber operation produces or how the AI uses them. Volume 2 covers these mechanisms in chapter 9 (9.0 Geopolitics, 9.1 Cyber); volume 3 describes the AI's political conduct.

| Element | Where to find it | Section |
|---|---|---|
| Activation | Options › Realism › **Geopolitics and cyber** | 15.1 |
| Ladder, gauges, decisions | **Geopolitics and cyber** window, **Escalation** tab | 15.2 |
| Cyber operations | **Cyber** tab of the same window; a contact's radial menu | 15.3 |
| Territories | View menu › **Territories** | 15.4 |
| Log, stops, debriefing | Log window, stop panel, debriefing | 15.5 |

## 15.1 Activating geopolitics

Geopolitics exists only in scenarios that provide for it. Among the built-in scenarios, this is the case for **Crisis over the Baltic** (appendix B); a scenario you create can also include it (volume 4).

The **Geopolitics and cyber** setting must also be ticked in Options › Realism. It is ticked by default. Like all realism settings, it is read when the simulation starts and saved with it: changing it during a simulation takes effect only in the next one (17.2).

When geopolitics is not active, whether because the scenario has none or because the setting is unticked, nothing changes on screen, apart from three details:

- the **Geopolitics and cyber** window still opens, but displays only one sentence: “Geopolitics is not active in this scenario (no [geopolitics] section, or switched off in Options › Realism).”;
- the **Cyber operation** entry does not appear in a contact's radial menu;
- the **Territories** layer stays empty.

:::conseil
The Help › **Geopolitics and cyber…** menu opens a help page on this subject, which you can consult without leaving the simulation.
:::

## 15.2 The Geopolitics and cyber window

### 15.2.1 Opening the window

The window opens with the Windows › **Geopolitics and cyber** menu, or with **Shift+F12** in the Wargame key set (the Original STORM set has no key for it, appendix A). Like the other windows, it can be moved, resized and compacted (3.5).

It has two tabs, **Escalation** and **Cyber**. STORM remembers the last tab viewed and reopens it the next time. Its contents update by themselves, roughly every second and a half.

The window shows your side's situation. In Ares mode (chapter 10), it shows the blue side; the header of the Escalation tab then carries the note “· Ares mode”, the Cyber tab lists the operations of both sides and the political score is displayed (15.2.4).

![The Geopolitics and cyber window, Escalation tab: ladder, gauges and decisions](img/geo-escalation.webp)

### 15.2.2 The escalation ladder

At the top of the tab, the heading **Escalation ladder** is followed by the level available to your side: “allowed level: crisis”, for example.

The ladder itself is a stack of four numbered rungs, the highest at the top:

| Rung | Label |
|---|---|
| 4 | deep strikes |
| 3 | open conflict |
| 2 | limited conflict |
| 1 | crisis |

The rungs up to the allowed level are lit; the one at the allowed level is framed. Two notes may be added to a rung:

- **adversary**, in colour, on the rung where the opposing side stands;
- **requested, answer in …** on the rung your side has requested, with the time remaining before the answer (“52 min”, “1 h 05”).

Below the ladder, two buttons:

| Button | Effect on screen | Greyed out when |
|---|---|---|
| **Request escalation** | sends the political authority a request to move up to the next level; the note “requested, answer in …” appears on the target rung | a request is already pending, or your side is at level 4 |
| **Go down** | goes down one level immediately | your side is at level 1 and no request is pending |
| **Withdraw the request** | same button as **Go down**: it takes this name while a request is pending, and withdraws it | — |

The tooltips of the two buttons recall their effect: escalation is granted after a delay if legitimacy is sufficient, going down is immediate. The political authority's answer arrives in the log (15.5): approval, or refusal for insufficient legitimacy.

To the right of the buttons, two counters in alert colour appear only if they are not zero:

- **… overstep(s)**: the number of acts by your side that belonged to a level higher than the allowed level;
- **… strike(s) on a neutral country**.

What constitutes an overstep, and what it costs, is described in volume 2, chapter 9.

### 15.2.3 The gauges

The **Gauges** part presents three bars, from 0 to 100:

| Gauge | Mark on the bar | Tooltip |
|---|---|---|
| **International legitimacy** | threshold set by the scenario | below the threshold, escalation requests are refused |
| **National opinion** | 15 | below 15: political defeat |
| **Alliance cohesion** | 30 | below 30: allied units go to weapons hold |

Each bar reads as follows:

- a vertical line marks the threshold;
- the bar changes colour when the value approaches the mark (less than 10 points above), then again when it falls below it;
- the value is written on the right, in figures;
- an arrow **▲** or **▼** shows that the gauge is above or below its starting value; there is no arrow if it has not moved.

The meaning of the thresholds and what makes each gauge rise or fall are covered in volume 2, chapter 9.

### 15.2.4 The political score

In Ares mode only, a line is added under the gauges: “Political score: blue … · red …”. Outside Ares mode, the window does not show it; you will find it at the debriefing (15.5).

### 15.2.5 Decisions

The **Decisions** part is a three-row table, one row per political decision available to your side:

| Decision | What the second column displays |
|---|---|
| **statement** | National opinion +5 |
| **diplomatic step** | International legitimacy +5, Alliance cohesion +5 · after 4 h |
| **civil measure** | International legitimacy +3, National opinion +3 |

The second column therefore shows, for each decision, the gauges it raises and, where applicable, the delay before it takes effect (“after 4 h”). The third column contains:

- the **Take** button, when the decision is available: a click takes it immediately, and the log records it (“Decision taken: …”);
- otherwise, the note **ready in …**, with the time remaining before it can be taken again.

### 15.2.6 Territories

At the bottom of the tab, an unobtrusive line recalls each side's countries, by their two-letter code: “Blue territory: FR PL · red: BY RU”, for example. It changes when a neutral country joins a side during the scenario. The map shows the same territories (15.4).

## 15.3 Cyber operations

### 15.3.1 The Cyber tab

![The Cyber tab: posture, operations in progress and intrusions detected](img/geo-cyber.webp)

The header of the tab shows the number of cyber teams available: “free teams: 2 of 2”. Each operation in preparation or in progress occupies one team.

Next comes the **Defensive posture** line, with three buttons of which only one is lit:

| Button | Tooltip (on the label) |
|---|---|
| **Normal** | — |
| **Reinforced** | enemy success −15 points, detection +15, our orders +1 min |
| **Maximum** | −30, +30, orders +3 min and one team taken |

Clicking a button changes your side's posture. The tooltip is displayed by leaving the pointer on the **Defensive posture:** label; volume 2, chapter 9.1, explains what these figures cover.

A help sentence then recalls how to launch an operation (15.3.2) and the success rules displayed by the interface.

### 15.3.2 Launching an operation

Cyber operations are launched from the map, never from the window. Right-click a contact, or open the radial menu on it (6.3.1), then choose **Cyber operation**: a submenu offers six operations, each followed by its escalation level (“level 2”). An operation above your allowed level is marked “level 3: overstep”: it is still launched, and counts as an overstep if the opponent attributes it to you (volume 2, chapter 9.1.4).

![The Cyber operation submenu on a contact](img/geo-radial.webp)

| Operation | Level |
|---|---|
| reconnaissance | 1 |
| network cut | 2 |
| command jamming | 2 |
| radar neutralisation | 2 |
| base paralysis | 3 |
| satellite products | 2 |

The operation targets the unit behind the contact. You do not need to have selected one of your units: it is the side's cyber teams that act. Once the operation has been chosen, a brief message confirms that it has been sent (“Cyber operation “reconnaissance” launched against contact 312”, followed for an overstep by “overstep (level 3 with 2 allowed): counted if attributed to us”) and the line appears in the Cyber tab.

The choice of operation according to the target, and the effect of each one, are described in volume 2, chapter 9.1.

### 15.3.3 Following your operations

The **Our operations** part lists your side's operations, most recent at the top, in four columns:

| Column | Contents |
|---|---|
| **Operation** | the name of the operation and, below it, its chance of success (“chance 60 %”) |
| **Target** | the contact targeted, by its number, or the name of the unit when it is known |
| **State** | the state of the operation, with the time remaining in brackets when there is one |
| (untitled) | the **Cancel** button while the operation is in preparation |

The possible states:

| State | Time in brackets |
|---|---|
| **preparing** | time before preparation ends |
| **effect running** | time before the effect ends |
| **failed** | — |
| **over** | — |
| **cancelled** | — |
| **target lost** | — |

Below the state, a note in alert colour flags that an operation has been spotted: **detected by the adversary**, or **attributed to our side** if the adversary has also attributed it to your side.

**Cancel** withdraws an operation still in preparation and frees its team. Once the effect has begun, the button disappears.

When your side has launched no operation, the part displays “No operation.”

### 15.3.4 Intrusions detected

The **Intrusions detected** part lists the opposing operations your side has spotted, one per line: the time of detection, the name of the operation, the unit targeted and, where applicable, the note **attributed to the adversary**. With no intrusion spotted, it displays “No intrusion detected.”

A detected intrusion also triggers the corresponding automatic stop, if you have left it active (15.5).

## 15.4 On the map

### 15.4.1 The Territories layer

The View › **Territories** menu colours the territories of the countries involved (5.4):

- steel blue for the countries of your side;
- brick for those of the opposing side;
- grey for neutral countries.

Each territory is filled with a very light tint and outlined with a thin line of the same colour, which lets you read the map underneath. The map legend has the **Controlled territory** entry, with its colours, as soon as territories are visible on screen (5.8).

![The Territories layer in the Crisis over the Baltic scenario](img/geo-territories.webp)

The drawing refreshes by itself: a neutral country that joins a side changes colour within the next minute without you having to do anything. The choice of whether or not to display the layer is kept from one session to the next.

### 15.4.2 The radial menu

On the map, geopolitics adds only a single entry to the menus: **Cyber operation**, on a contact, described in 15.3.2. Political decisions and escalation are commanded only from the window.

## 15.5 In the log, at stops and at the debriefing

**In the log.** The Engagement log window (chapter 8) records your side's political and cyber events: request to move to a level, approval, refusal for insufficient legitimacy, de-escalation, overstep, strike on a neutral country, a level crossed by the adversary (“you may go up to it at once”), decision taken, allies going to weapons hold, political defeat, and each stage of cyber operations (preparation, success, failure, end of effect, cancellation, target lost, detection, attribution, intrusion). The log's **Geopolitics** filter displays only these lines.

**At automatic stops.** Four stops concern geopolitics (4.2): **Adverse overstep**, **Cyber intrusion detected**, **Critical gauge** (opinion or cohesion approaching its threshold) and **Scenario event**. The stop panel gives the reason; for an intrusion, its button centres the map on the unit targeted. These stops are set like the others, in the Time menu or in the Options (17.4).

**At the end and at the debriefing.** The collapse of a side's national opinion ends the simulation; the end panel and the **Result** tab of the debriefing give the reason (4.4). A scenario event can also end it. When geopolitics is active, the **Result** tab adds each side's political score, the average of its gauges (16.2).
