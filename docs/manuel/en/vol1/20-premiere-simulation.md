# 2. Your first simulation

This chapter takes you through a first simulation from start to finish, on a short built-in scenario: **Raid over the Baltic**. It does not try to teach you how to win it, but to take you once through each basic action of the interface: starting a scenario, reading the briefing, selecting a unit, setting the time, reacting to a stop, giving an order, following the log, saving, reading the debriefing.

Each step refers to the chapter that covers it in detail. You can follow the walkthrough in one go, in a little under an hour, or stop at each reference to read the corresponding chapter.

| Step | What you do | Chapter |
|---|---|---|
| 1 | start the scenario from the home screen | 1 |
| 2 | read the briefing | 1 |
| 3 | look at the map and the order of battle | 5 |
| 4 | select a ship and read its card | 6 |
| 5 | set the automatic stops | 4 |
| 6 | start the clock and speed up | 4 |
| 7 | react to a stop and open the Contacts window | 4 and 7 |
| 8 | give a move order, then a mission to the fighters | 6 and 9 |
| 9 | follow the engagement log | 8 |
| 10 | run the time forward to a set point | 4 |
| 11 | save | 3 |
| 12 | read the debriefing | 16 |

The keys quoted are those of the default key set (appendix A).

## 2.1 The scenario

**Raid over the Baltic** takes place on 15 February 2027, from 10:00 Z (11:00 local time), in the middle of the Baltic Sea, between the island of Gotland and Kaliningrad. Its description, as shown on the home screen, announces what lies ahead: “February 2027, 11:00: anti-ship raid on a naval group, air combat, a submarine in ambush”.

You command the blue side, that is five units:

- three ships: **Sachsen**, **Iver Huitfeldt** and **Visby**;
- two Gripen combat aircraft, **Viking 1** and **Viking 2**, which have taken off from Ronneby air base, in Sweden.

The red side follows orders written in the scenario: the home screen indicates this with the mention “scripted opposing forces”. Neither the home screen nor the briefing says what it commits: you will discover that as contacts come in.

The simulation lasts three hours. The scenario sets four objectives for your side: protect the frigate **Sachsen**, the frigate **Iver Huitfeldt** and the corvette **Visby**, and sink the **Kilo** submarine waiting in ambush. The red side has its own: sink your two frigates and keep its submarine. The verdict will be based on the objectives score of each side (chapter 16, section 16.2.3).

:::conseil
If you change your mind along the way, nothing is lost: you can restart the scenario from the home screen as many times as you like. A built-in simulation never modifies the original scenario.
:::

## 2.2 Starting the simulation

### Step 1: choose the scenario

When STORM opens, the home screen is displayed over the map (chapter 1, section 1.5). If it is closed, reopen it with **STORM › Home**.

1. Click **New simulation**, on the left, if the list of scenarios is not already displayed.
2. Under the **Scenarios** tab, click **Raid over the Baltic**. The summary appears in the right-hand column: name, date, description, your forces, the mention “scripted opposing forces” for the red side, the weather and your four objectives.
3. Click **Start simulation** (double-clicking the row does the same).

A loading screen is displayed, the map frames your forces, then the **Briefing** window opens. The simulation is **paused**: nothing moves until you start the clock.

### Step 2: read the briefing

The briefing shows, from top to bottom:

- the name of the scenario, its start date and its description;
- **Your forces**, counted by nature of unit: **air 2**, **surface 3** (section 1.5.4);
- **Weather**: “wind from 250° at 15 kt, cover 3/8, visibility 20 km, -2 °C”;
- **Realism**: the realism settings in force for this simulation (chapter 17, section 17.2);
- **Your objectives**: the four objectives of the scenario, each with its kind (*protect*, *destroy*) and its state, “pending” at the start;
- the **Getting started** box, which summarises the basic actions.

As the red side is not commanded by the AI, the briefing has no **Opponent** section.

Do not click **Start the clock** yet: you will first review your forces. Close the briefing with its cross, or leave it open in a corner of the screen. You can find it again at any time with **STORM › Briefing**.

## 2.3 Reviewing your forces

### Step 3: the map and the order of battle

Take the time to look at the map (chapter 5). Your three ships are grouped south of Gotland; your symbols are in the colour of your side. Roll the wheel to zoom, drag the map to move it. If the names are not displayed, zoom in or press **\*** (**View › Show / hide names**).

Then open the **order of battle** with **F6** (chapter 5, section 5.9). The window sorts your units by domain: an **air** branch with the two Gripens, a **surface** branch with the three ships. Its title gives the number of units in service out of the total: 5/5 for now.

:::conseil
Place the windows where they are least in your way, for example along the edges of the map. STORM reopens them where you left them (chapter 3, section 3.5).
:::

### Step 4: select a ship and read its card

In the order of battle, **double-click** **Sachsen**: the ship is selected and the map centres on it. On the map, it is circled; in the middle of the bottom bar, its name is displayed (chapter 3, section 3.4.1).

Open the **unit card** with **F2** (chapter 6, section 6.2). It reads from top to bottom:

- the header, with the thumbnail, the name and class of the ship;
- the status band: **Task** (what the ship is doing at the moment), **State**, **Speed**, **Heading**, **Weapons** and the fuel gauge;
- four tabs: **Situation** (unit reasoning, position, **State** block with the diagram of the compartments), **Controls** (**Conduct**), **Tactic** (**Weapons**, **Rules**, **Emissions**, **Sensors**) and **Platform** (type, collapsible presentation and photo). Click each of them to look round.

Underlined names, such as that of a weapon or a sensor, open the equipment card in the database. What these sensors and weapons are worth is described in volume 2 (chapters 5 and 6).

Then try **Home** and **End**: these keys select the next or previous unit of your side and centre the map on it. The card follows the selection. When you reach **Viking 1**, look at the **Task** cell of the band: the two Gripens have received from the scenario a combat air patrol south of Gotland. Their band also shows an **Altitude** cell and a return marker on the fuel gauge, specific to aircraft (chapter 6, section 6.2.1).

To see what a unit covers, tick **View › Ranges of the selected unit**: range circles of its sensors and weapons are displayed around it (chapter 5, section 5.4.2). Untick it once you have seen them.

## 2.4 Preparing the time

### Step 5: set the automatic stops

Open **Time › Automatic stops…** (chapter 4, section 4.2). Check that the first line, **Automatic stops on**, is ticked. For this scenario, the default settings are suitable; simply make sure that these two lines are ticked:

- **new enemy contact**;
- **enemy weapon closing in (30 km)**.

Each click ticks or unticks a line, and a message confirms the change. Close the list by clicking elsewhere. These settings are kept from one session to the next.

## 2.5 Starting the clock

### Step 6: start the clock and speed up

Press the **space bar**, or **Start the clock** in the briefing if it is still open: the clock starts, and the briefing closes by itself. The time bar, at the top, displays the simulation time and the compression step, ×1 at the start (chapter 3, section 3.3).

At ×1, one real second equals one simulated second: your ships barely move. Press **+** two or three times to go to ×5 or ×15 (chapter 4, section 4.1.2). The **−** key returns to the previous step. The symbols start to glide across the map: the ships steam east, the Gripens circle on their patrol.

Do not hesitate to pause again with the space bar to look at the map or a card at leisure: the whole interface remains available while the time is stopped.

## 2.6 The first stop

### Step 7: react to a stop, open the Contacts window

Sooner or later, the clock stops by itself. An inset appears in the bottom bar: “Automatic stop · ” followed by the reason, for example a new contact (chapter 4, section 4.2.1).

1. Click **Go to** in the inset: the map centres on the event.
2. Open the **Contacts** window with **F3** (chapter 7, section 7.2). Each row is a contact held by your side: its number (C1, C2…), its type, its classification stage (“detected”, “classified” or “identified”), its speed and heading, the error on its position, the sensors tracking it and its age.
3. Click a row: the map centres on the contact.
4. On the map, move the pointer over the contact's symbol to read its tooltip (chapter 7, section 7.1.7). If it is identified, clicking it opens its card.

What your sensors know about a contact, and why it moves from one stage to another, is explained in volume 2 (chapter 5, section 5.4).

When you have seen what you needed to see, restart the clock with the space bar. The compression step has not changed. Other stops will follow: each time, the same reflex: **Go to**, a glance at the contacts, then the space bar.

:::attention
If the stops become too frequent, do not turn off the main switch: untick instead the event that keeps recurring (chapter 4, section 4.2.2). Without automatic stops, an engagement can take place entirely while the compression is high.
:::

## 2.7 Giving orders

### Step 8: a move order, then a mission

Your units are already following the scenario's orders: the ships are under way, the Gripens are patrolling. Nothing obliges you to change them; this step is for discovering the two ways of giving an order. Pause the time with the space bar.

**Sending a ship somewhere** (chapter 6, section 6.5):

1. Select **Visby**, for example by clicking its symbol or in the order of battle.
2. On the map, at the place you want to send it, **hold the left button still** for a short moment: a ring fills under the pointer, then the **radial menu** opens (chapter 6, section 6.3).
3. Choose **Go here (1)**. The **Task** line of the card changes immediately.

You can also press **Insert**, then click the destination. By default, a simple click on the map does not move the unit: a message then reminds you of these two methods. To stop the ship, press **L**.

**Giving a patrol to the Gripens** (chapter 9, section 9.1):

1. In the order of battle, click **Viking 1**, then **Ctrl** + click **Viking 2**: both aircraft are selected, and the bar displays “group of 2 units”.
2. Open the **Missions and objectives** window with **F11**.
3. In **New mission**, leave **combat air patrol** lit, and the proposed altitude. Check that the box **assign the selection to it (2)** is ticked.
4. Click **Draw the zone on the map**. The cursor turns into a cross: **press** at the centre of the desired zone, **drag** to set its radius, **release**.

The message area confirms the creation. The mission receives a short name, for example **CAP-1**. Its zone is drawn on the map in the colour of your side, with its name, its type and the number of units assigned. In the card of one of the Gripens, the **Mission** line now mentions it. To remove an aircraft from its mission, select it and press **U**.

What an aircraft on patrol does, and how to choose the zone or the altitude, is described in volume 2 (chapter 2, section 2.3). Restart the clock.

## 2.8 Following the engagements

### Step 9: the engagement log

Open the **engagement log** with **F4** (chapter 8, section 8.2). Each line begins with the simulation time and describes an event: a shot, a hit, damage, a loss. The most recent lines are at the top.

The row of buttons filters what is displayed: **all**, **losses**, **hits**, **shots**… The **my units only** box keeps only what concerns your side. The last three losses of your units remain pinned at the top of the window.

Keep the log open during active phases: it tells you what is happening when the map moves too fast to follow. In addition, the unit card shows the **State** of the selected unit, and the order of battle marks a lost unit “destroyed”.

Your units fire on their own according to their **rules of engagement**, displayed in the **Rules** part of their card (chapter 8, section 8.1). You can also designate a target yourself: a right click on a contact opens a menu whose first entry is **Attack (N)** (chapter 6, section 6.6). How engagements work is described in volume 2, chapter 6.

## 2.9 Running forward and saving

### Step 10: run forward to a set point

When things calm down, there is no need to watch the map minute by minute. Open **Time › Run until…** and choose **Run 1 h ahead** (chapter 4, section 4.3). STORM switches to the max step, restarts the clock and displays “Running fast until” followed by the target time. When that time is reached, it pauses again and returns to your previous step.

The automatic stops remain active during the run: if a new contact appears, the time stops and the run is abandoned.

### Step 11: save

Press **Ctrl+S** (**STORM › Save**) at any time (chapter 3, section 3.7). The simulation is not interrupted. A message confirms the save, with its name, formed from the elapsed time (for example `storm-J0-014500` for 1 h 45 min after the start), and its size. The file is stored in `Documents\STORM\sauvegardes`.

To resume later, use **Ctrl+O** (**STORM › Load…**) or the **Load a save** button of the home screen.

## 2.10 The end and the debriefing

### Step 12: read the debriefing

At 13:00 Z, three hours after the start, the simulation reaches its end. The clock stops, the inset in the bar displays “End of the simulation · end time of the scenario reached” followed by the verdict, and the **Debriefing** window opens by itself (chapter 4, section 4.4.2). If the end catches you in the middle of a fast run, the run is abandoned.

The debriefing has four tabs (chapter 16):

- **Result**: the end reached, the verdict and, for each side, the share of units lost. The objectives score decides: the side with the best score wins, and the gap tells whether the victory is decisive (section 16.2.3); the list of each side's objectives tells which are achieved or failed (section 16.2.4).
- **Losses and munitions**: your losses, the hits you have scored, the munitions fired.
- **Chronology**: the hits, damage and losses of both sides, in time order.
- **AI intentions**: not applicable here, since the red side is not commanded by the AI.

The end inset also offers **Continue anyway**, which restarts the clock without changing the verdict: you can thus follow your Gripens until their return (chapter 4, section 4.4.3).

:::attention
The debriefing shows the umpire's truth, both sides included. You can open it during the simulation with **STORM › Debriefing**, but it would reveal what your tactical picture does not know. For your first simulation, keep it for the end.
:::

## 2.11 If you are lost

Three aids remain within reach of a key throughout the simulation:

| Key | Window | What it tells you |
|---|---|---|
| **Shift+F8** | To do | what requires your attention (chapter 9, section 9.5) |
| **Shift+F10** | Unit reasoning | why a unit is acting as it does (chapter 9, section 9.6) |
| **Ctrl+K** | Command palette | any command, unit or contact, found by its name (chapter 3, section 3.6) |

Once this tour is complete, you know the essentials of the interface. Chapters 3 to 9 go over each action in detail. For a richer scenario, appendix B presents the eleven other built-in scenarios. **Carrier group in the Baltic** gives you an aircraft carrier, its escort and its embarked aircraft; **The AI in Kaliningrad** pits you against an opponent commanded by the AI (volume 3).
