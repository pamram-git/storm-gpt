# 4. Time

In STORM, you set the speed of simulated time. You can stop it to think, let it run in real time during an engagement, or speed it up greatly during a long transit. This chapter describes the commands used to do so:

| Sub-chapter | Question |
|---|---|
| 4.1 Pause and compression | How do you stop, restart and speed up time? |
| 4.2 Automatic stops | When does STORM stop the time by itself, and how do you set this? |
| 4.3 Run until… | How do you jump directly to a given moment? |
| 4.4 The end of the simulation | What happens when the simulation reaches its end? |

The time bar, at the top of the screen, is presented in sub-chapter 3.3. The commands of this chapter are in the **Time** menu (3.2) and in the **Options** window (chapter 17).

## 4.1 Pause and compression

### 4.1.1 Pause

When a simulation opens, and after a save has been loaded, the time is **stopped**. You can therefore read the briefing, look at the map, open the order of battle and give your first orders before the slightest second elapses. The briefing reminds you of this in its “Getting started” box: the clock stays stopped until you start it.

Three actions start or stop the time:

| Action | Effect |
|---|---|
| Space bar | starts the time if it is stopped, stops it if it is running |
| **▶** / **❚❚** button of the time bar | same effect |
| **Time › Pause / play** menu | same effect |
| **Start the clock** button of the briefing | starts the time and closes the briefing |

The Ctrl+Enter shortcut has the same effect as the space bar. You can change the keys in the options (chapter 17).

When you press **Start the clock** in the briefing, the window waits for confirmation that the clock has indeed restarted, then closes by itself and the keyboard returns to the map. If the clock has not restarted, for example because an automatic stop has just been triggered, the briefing remains open and displays: “The clock did not start: check the time bar (automatic stop?).”

With the time stopped, the whole interface remains available: you can select, consult the cards, create missions and give orders. The simulation takes them into account as soon as the clock restarts.

### 4.1.2 Compression steps

**Compression** indicates how many simulated seconds elapse during one real second. STORM offers seven steps:

| Step | One real minute represents | Typical use |
|---|---|---|
| ×1 | 1 simulated minute | following an engagement in real time |
| ×2 | 2 minutes | somewhat long engagement |
| ×5 | 5 minutes | approach, setting up |
| ×15 | 15 minutes | patrol, short transit |
| ×30 | 30 minutes | air or naval transit |
| ×60 | 1 hour | long wait, deployment |
| max | as fast as the machine allows | waiting for a distant event |

You go from one step to the next with the **+** key (or the **+** button of the bar, or **Time › Faster**), and to the previous step with the **−** key (**−** button, **Time › Slower**). Changing step does not start the time if it is stopped: the chosen step will apply when the clock restarts.

The **max** step has no fixed value. STORM computes as many simulation steps as the time available for each frame allows. The compression obtained therefore depends on the machine and on the load of the simulation: it is very high at the start of a quiet scenario, and much lower in the middle of a dense air engagement.

:::conseil
Detections, shots and manoeuvres are computed in the same way at every step: speeding up does not make the simulation less accurate. What changes is your ability to react. At ×60 or max, one real minute of inattention is enough for an enemy raid to cross the theatre. Rely on the automatic stops (4.2) to hand control back to you at the right moment.
:::

### 4.1.3 Held compression and lowered compression

The chosen step is a request. What the machine actually achieves is displayed next to the step, in the time bar: “held ×…” when the time is running, “paused” when it is stopped (3.3). This value is measured over the last real second.

When the simulation is very heavily loaded, the machine may not keep up with the requested step. If the lag lasts several frames in a row, STORM drops one step by itself, rather than letting the time advance in jerks. It reports this for a few seconds in the message area: “time compression lowered: machine at its limit”. The step displayed in the bar follows this change. You can go back up a step with **+** as soon as the load decreases, for example at the end of an engagement.

This automatic reduction concerns only the steps ×1 to ×60. At the **max** step, the machine is already working at full capacity, and only the held compression varies.

Under the gauge, the discreet line “eng … ms/f” gives the time taken by one engine step, and “map … ms · … fps” the drawing time of the map (3.3). These two values help to understand a held compression lower than expected: a slow engine indicates a heavily loaded simulation, a slow map an overly rich display. In the second case, hiding a few map layers is often enough (chapter 5).

The internal workings of the clock (computation step, regulation) are described in volume 2.

## 4.2 Automatic stops

### 4.2.1 The principle

A theatre of operations sometimes stays quiet for hours, then everything is decided in a few minutes. So that you can speed up without missing the essentials, STORM **stops the time by itself** when an event that you have chosen to watch occurs.

The stop shows itself in three ways:

- the clock pauses;
- an inset is displayed in the bar, to the right of the selection: “Automatic stop · ” followed by the reason, for example “new contact C2” or “enemy weapon closing on…”;
- the inset offers **Go to**, which centres the map on the event (zooming in if the map was too wide), and **✕**, which closes it. Without action on your part, it disappears after twenty seconds.

![Automatic stop inset on a new contact, with the “Go to” and ✕ buttons](img/autostop.webp)

Once you have examined the event and given your orders, restart the time with the space bar. An automatic stop never changes the compression step: the time restarts at the step where it was.

There is only one stop at a time. If several events occur at the same instant, the inset announces only one. The others remain visible in the window concerned: Contacts, Engagement log, Missions, etc.

### 4.2.2 The “Automatic stops…” window

The **Time › Automatic stops…** menu opens a checklist. Each click on a line ticks or unticks the event, the list stays open, and a message confirms the change (“Automatic stop on: …” or “Automatic stop off: …”).

![The list of automatic stops, opened from the Time menu (interface in English)](img/stops.webp)

The first line, **Automatic stops on**, is the **main switch**. When it is unticked, no event stops the time any more, and STORM announces it: “Automatic stops off: the clock no longer stops by itself”. The following lines keep their setting but bear the mention “(inactive)”. Meanwhile, STORM continues to follow events without stopping the clock. When you reactivate the switch, it therefore does not stop after the fact on what happened in the meantime.

The following lines set each type of event:

| Event (label in the list) | What triggers the stop | Default |
|---|---|---|
| new enemy contact | a new contact appears in your side's tactical picture | ticked |
| enemy weapon closing in (30 km) | an enemy munition comes within 30 km of one of your units (once per munition) | ticked |
| loss of a unit | one of your units is destroyed | ticked |
| severe damage (over half) | one of your units exceeds half of its damage | ticked |
| mission done or failed | a mission of your side ends | ticked |
| mission started by its chain link | a pending mission starts because the previous one has ended | ticked |
| fuel at threshold | one of your units reaches its fuel threshold (or battery threshold for an electric craft) | ticked |
| Enemy satellite | an enemy intelligence satellite will pass over the theatre within ten minutes | unticked |
| Ballistic launch detected | your side's early warning satellites detect an enemy ballistic missile launch | ticked |
| Adverse overstep | the adversary crosses a level of the escalation ladder | ticked |
| Cyber intrusion detected | a cyber operation against your side is detected | ticked |
| Critical gauge | national opinion or alliance cohesion reaches a critical threshold | ticked |
| Scenario event | a geopolitical event planned by the scenario occurs | ticked |
| unit attacked unable to answer (rules of engagement) | one of your units is engaged, but its rules of engagement forbid it to respond | ticked |

A few clarifications:

- The two space-related stops (enemy satellite and ballistic launch) have an effect only if space is activated (chapter 14). The four geopolitics and cyber stops have an effect only if geopolitics is activated (chapter 15).
- The “Enemy satellite” stop is unticked by default, because passes number in the dozens in a day. Tick it when the secrecy of your movements matters.
- The stop on a unit unable to answer repeats at most once a minute for the same unit. If you have unticked it, STORM still announces it with a message in the message area, without stopping the time. The rules of engagement are set from the Doctrine and ROE window (chapters 8 and 9).
- The main switch and the per-event settings are **kept** from one session to the next.

:::attention
Turning off the main switch and going up to the max step is the surest way to lose a simulation without seeing it. If you find the stops too frequent, untick instead the events that do not concern you, for example “new enemy contact” at the start of a scenario in which the tactical picture fills up very quickly.
:::

### 4.2.3 The same setting in the options

The **Options** window (menu **Options › Options…**) contains an “Automatic stops” section. There you find the main switch under the label “Stop the clock on events”, then an on / off setting per type of event. The two places act on the same settings: what you change in one appears in the other.

There is one difference: the “Ballistic launch detected” stop can only be set from the **Time** menu. Chapter 17 describes the Options window.

## 4.3 Run until…

### 4.3.1 The list of runs

When you know that nothing important will happen before a precise moment (the arrival of a group on station, the time of a strike, daybreak), there is no point in watching the max step. The **Time › Run until…** menu opens a short list:

![The “Run until…” list: 15 min, 1 h, 3 h, 6 h or a precise time](img/until.webp)

| Choice | Effect |
|---|---|
| Run 15 min ahead | the time runs until 15 simulated minutes later |
| Run 1 h ahead | until one hour later |
| Run 3 h ahead | until three hours later |
| Run 6 h ahead | until six hours later |
| Until a precise time… | opens a small field in which to enter the desired time (4.3.2) |
| Cancel the run | appears only during a run; interrupts it |

When you make a choice, STORM switches to the **max** step, restarts the time if it was stopped and displays “Running fast until” followed by the target time. Once the time is reached, it pauses the time again, returns to the step you were at before the run and announces it: “Time reached: paused”.

### 4.3.2 Until a precise time

The **Until a precise time…** choice opens a small field entitled “Run until (Z)”, the letter being that of the time zone displayed: **Z** for Zulu time, another letter if you have chosen local time in the options. The field proposes the next hour by default. Enter the hours and minutes, then confirm with **Run** or the Enter key. The Esc key or the **✕** button closes the field without doing anything.

STORM targets the **next** occurrence of this time. If it has already passed in the simulated day, the run goes until the following day, at the same time. For example, at 22:40, requesting 06:00 runs until 6 o'clock the following morning.

This choice works only if the scenario has a start date and time. A scenario without a date displays the elapsed time in the form `D+0 00:00:00` (3.3): in that case, use the runs from 15 minutes to 6 hours.

### 4.3.3 A run is interrupted

During a run, the **automatic stops remain active**. If a watched event occurs, the time stops as usual. The run is then abandoned and STORM returns to the step from before the run: when you restart the time, you do not unexpectedly set off again at the max step.

The same applies if you stop the time yourself with the space bar, or if you choose **Cancel the run** in the list. To resume, reopen **Run until…** and make a new choice.

:::conseil
The run is made for waiting phases. Before starting it, check that your missions are in place (chapter 9) and that the stops that matter to you are ticked. If the run stops within the first few seconds, an event was already about to occur: read the stop inset before restarting.
:::

## 4.4 The end of the simulation

### 4.4.1 Planned ends

A simulation does not last indefinitely. The scenario sets its end conditions, and the first one reached ends the simulation. They are of two kinds:

- an **end time**, at which the simulation stops whatever happens;
- **event-based ends**: all of a side's objectives decided, a given score margin, a share of a side's units lost, a period without any shot, the loss of the support of national opinion, or a scenario event that ends it.

If the scenario sets **no** end, STORM applies a **safety end**: the simulation stops after the maximum duration set in the options, 96 simulated hours by default (4.4.4).

During the simulation, you can consult the end conditions in the **Debriefing** window (menu **STORM › Debriefing**), “Result” tab. As long as the end has not been reached, a line indicates the planned time: “End planned at … (after …)”, “Safety end at … (after …), the scenario setting none”, or “No end planned”. It then gives the other ends: “Other ends: objectives decided (blue side); score margin of … points; … % of a side's units lost; … h without a shot”.

How to set these conditions in a scenario is described in volume 4.

### 4.4.2 The end stop

When an end condition is reached, three things happen:

1. the clock stops at the very moment of the end, whatever the step, and any run (4.3) is abandoned;
2. the inset in the bar displays **End of the simulation**, the reason and the verdict, for example “End of the simulation · end time of the scenario reached · blue victory”;
3. the **Debriefing** window opens.

The possible reasons are as follows:

| Reason displayed | Condition |
|---|---|
| end time of the scenario reached | end time set by the scenario |
| maximum duration reached (no end set by the scenario) | safety end of the options |
| every objective of the … side is decided | end on objectives |
| the … side leads at the score | score margin |
| the … side has suffered the losses set by the scenario | losses |
| no shot fired for the time set by the scenario | period without a shot |
| side … lost the support of its national opinion | geopolitics (chapter 15) |
| an event of the scenario ended it | scenario event |

The verdict is “… victory”, “Decisive … victory” or “Draw”. How it is established is explained in chapter 16.

Unlike an automatic stop, the end stop does not depend on your settings: it takes place even if the main switch of the automatic stops is turned off.

### 4.4.3 Debriefing or “Continue anyway”

The end inset offers two buttons:

- **Debriefing** opens (or brings to the front) the debriefing window, described in chapter 16;
- **Continue anyway** closes the inset and restarts the time. STORM announces it: “The simulation goes on after its end; the debriefing keeps the verdict of the end”.

After **Continue anyway**, the simulation continues normally and the end is not triggered again: you can for example follow the aircraft still in flight back to their base, or see what the rest would have given. The verdict, however, remains that of the moment of the end. What happens afterwards does not modify it.

Likewise, a save made after the end, then reloaded, does not stop a second time.

### 4.4.4 The maximum duration

The duration of the safety end is set in the **Options** window, “End of the simulation” section, in the **Maximum duration without a planned end** field. It is expressed in simulated hours: 96 by default, 0 never to stop. This setting concerns only scenarios that set no end. It applies to the **next** simulation started, not to the current one.

:::conseil
Before a long scenario, open the debriefing once (“Result” tab) to read the planned end time and the other ends. You will know how much time you have to fulfil your objectives, and whether heavy losses on one side or the other could end everything before the set time.
:::
