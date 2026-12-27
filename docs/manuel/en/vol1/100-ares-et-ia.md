# 10. Ares mode and the AI

Normally, the screen shows you only what your side knows: your units, and the contacts your sensors have detected. **Ares mode** lifts this veil: it displays the theatre as it really is, with the units of both sides and the decisions of the commander assigned to the AI. This chapter describes how to activate it, what it changes on screen, and how to read the **AI decisions** window.

How the AI itself works, that is, what it knows, how it chooses its efforts and what its doctrine, profile and difficulty change, is the subject of volume 3.

## 10.1 Ares mode

### 10.1.1 Entering and leaving the mode

Ares mode can be activated in three ways:

| Action | Where |
|---|---|
| **View › Ares mode (the truth, all units)** | menu bar (chapter 3) |
| **Ctrl+Shift+A** | Wargame key set; the Original STORM set has no key for this mode (appendix A) |
| **Switch to Ares mode** button | AI decisions window (10.2) |

The first request opens a restricted-access screen, **ARES MODE**. It reminds you what the mode shows: the truth of the theatre, all the units of both sides and the AI's intentions, reserved for the referee and the debriefing. It asks for an **Access code**. **Enter** (or the Enter key) checks the code: “ACCESS GRANTED” opens the mode, “CODE REFUSED” leaves the field open for another attempt. **Cancel** (or Esc) closes the screen without changing anything.

![The Ares mode access screen (here in English: “Access code”, “Cancel”, “Enter”)](img/ares-prompt.webp)

The code is requested only once each time STORM is launched. After that, the mode is entered and left without any further question, until the application is closed.

To leave the mode, use the same menu or the same shortcut again. You can also click the **ARES** indicator in the banner (its tooltip says “Click to leave Ares mode”), or the **Leave Ares mode** button in the AI decisions window. In the View menu, the tick next to the entry follows the state of the mode.

### 10.1.2 What changes on screen

While the mode is active, the **ARES** indicator is displayed in the message area, on the right of the banner (chapter 3, section 3.4.3). The rest of the screen changes as follows:

| Element | Outside Ares mode | In Ares mode |
|---|---|---|
| Map | your units and your contacts | all the units of both sides, at their real position, with their symbol and name |
| Munitions in flight | yours, and those of the opponent that your side has detected | all of them |
| **Missions** layer | the areas of your missions | in addition, the areas of the opposing missions, dashed in their colour (chapter 9) |
| **Communication networks** layer | your networks | in addition, the opposing networks and jammers (chapter 13) |
| **Space (satellites)** and **Jamming (GNSS and satellites)** layers | what your side knows | the satellites and jammers of both sides (chapter 14) |
| Engagement log | the events your side knows about | the events of both sides (chapter 8) |
| Mission plan | your side's missions | the missions of both sides (chapter 9) |
| AI decisions window | empty, with a button to switch to Ares mode | the decisions of the opposing commander (10.2) |

![“The AI in Kaliningrad” in Ares mode: the opposing groupings appear in red with their links, and the ARES indicator is lit on the right of the banner](img/ares-missions.webp)

In Ares mode, an opposing unit is selected with a click, like your own. The selection banner then displays its name, with the note “unit outside your command”. Its information opens in the windows as for a unit of your side. However, you cannot give it orders: movement and attack commands apply only to your units.

Ares mode changes nothing in the simulation: your units do not see any further, the AI knows nothing more, and leaving the mode takes you back exactly to your tactical picture.

:::attention
Ares mode shows the referee's truth: the real position of all units and the opponent's intentions. It is used to check a scenario, to watch a simulation run entirely by the AI, or to understand afterwards what happened. If you open it during a simulation, you are commanding with information your side does not have.
:::

### 10.1.3 Ares mode and the debriefing

The debriefing also shows the referee's truth, without an access code: losses on both sides, objectives, and the AI's decisions in the **AI intentions** tab (chapter 16). Ares mode is therefore the tool for the simulation in progress; the debriefing is the tool for analysis.

## 10.2 The AI decisions window

### 10.2.1 Opening the window

The window opens with **Windows › AI decisions**, with **Shift+F5** in the Wargame key set, or with **F5** in the Original STORM set (appendix A).

Opening the window while Ares mode is off also requests the switch to Ares mode, with the access code if it has not yet been given. If you cancel, the window stays open and displays “The AI's intentions are shown only in Ares mode (View menu), then at the debriefing.”, with a **Switch to Ares mode** button.

### 10.2.2 Reading the window

In Ares mode, the header gives the title **AI decisions**, the number of decisions displayed and the **Leave Ares mode** button. Below, there is one line per decision, **most recent at the top**. Each line gives:

- the **time** of the decision, in the format of the simulation clock;
- the **side** that made the decision;
- the **decision in plain language**.

**Theatre**-level decisions (taking command, main effort, change of effort) are written in bolder characters, with their time in a separate colour. Decisions at the operational and tactical levels (missions created, chained, cancelled or completed, imaging requests to satellites, submarine depth, jammers switched on or off, artillery fire) are written in ordinary characters.

The log also follows, step by step, the **strikes and suppressions of air defences**, the AI's as well as yours: each aircraft's departure (“Aircraft 12 (STRIKE-1): leaves for the strike zone, 140 km away.”), its return and why (rounds fired, 5 min in the zone without a shot, fuel or recall), then the end of the mission (“Mission STRIKE-1 done: at least one shot at its targets.”). A stand-off strike records the departure for the release line, reaching it, the release or the return without release. An escort's escort jamming records each time its jammers are switched on and off.

![The AI decisions window (here in English): taking command of 60 units, main effort to the west, then the missions created to serve it](img/ai.webp)

The window keeps the **last 80 decisions** and updates every 2 seconds. It has no filter and no sorting. To filter by level (All, Theatre, Operational, Tactical) or to read all decisions again from the beginning, open the **AI intentions** tab of the debriefing (chapter 16, section 16.5).

Clicking a line selects nothing and does not move the map. To see on the map what a decision describes, activate the **Missions** layer (View menu): in Ares mode, it draws the areas of the opposing missions, which the window refers to by name (for example “Mission DEF-1”). If no decision has yet been made, the window displays “No decision”.

:::conseil
The numbers that appear in some lines (estimated forces, scores, force ratios) are the opposing commander's estimates, made from what its sensors see, and not the real values. Volume 3, chapter 7, explains how to read each type of decision.
:::

## 10.3 The side commanded by the AI

The scenario decides which side the AI commands, or whether it commands both. The screen shows this before the start and during the simulation:

- on the **home screen**, the summary of the chosen scenario gives, on the **AI** line, for each side assigned to the AI, a sentence such as “red commanded by the AI: Russia doctrine, cautious profile, veteran level” (chapter 1, section 1.5);
- in the **briefing** (STORM menu), the **Opponent** section repeats the same sentence;
- at the start, the first decision displayed in the AI decisions window is **taking command**: number of units assigned, doctrine, profile and difficulty.

When the summary has no AI line, the opponent follows orders written in advance in the scenario: the AI decisions window then stays empty, even in Ares mode.

Appendix B states, scenario by scenario, whether the opponent is scripted or commanded by the AI, with its settings. How to assign a side to the AI in a scenario you create is described in volume 3, chapter 8, and in volume 4.

To go further on the AI itself:

| Subject | Volume 3 |
|---|---|
| What the AI commander is, and what it forbids itself | chapter 1 |
| What it knows: its situation picture | chapter 2 |
| How it gets from an objective to orders | chapter 3 |
| Profiles and difficulty | chapter 4 |
| What it does in each domain | chapter 5 |
| Doctrines, parameter by parameter | chapter 6 |
| The decision log, line by line | chapter 7 |

## 10.4 Delegating part of your side to the AI

**Command › Delegate to the AI…** opens the **Delegation to the AI** box. Its title tells you whether a delegation is **active** or whether there is **none**.

![The Delegation to the AI box, with no delegation under way: components, allied nations and AI commander (doctrine, profile, level)](img/delegation.webp)

| Part | What it holds |
|---|---|
| Components given | three boxes: **air**, **sea**, **land** |
| Nations given, allies | one box per nation of your side, with its number of units |
| AI commander | three lists: the doctrine (**NATO** or **Russian**), the profile and the level; by default NATO, methodical, veteran |

Tick at least one component or nation, then **Delegate**. An AI commander then commands the chosen units and their missions. It counts the units you keep as friends (cover, support), without giving them orders. You keep the rest, the side's rules of engagement and escalation. A delegated unit shows, on its card, the line **Command: commanded by the AI**.

**Take back command** returns your whole side to your command. The commander's lists cannot be changed during a delegation: take back command, then delegate again. Delegating and taking back are recorded orders: the replay plays them at the same moment. Their effect is detailed in volume 3, chapter 8.
