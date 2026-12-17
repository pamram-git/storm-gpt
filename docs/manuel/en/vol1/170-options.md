# 17. The options

STORM's settings are gathered in a single window, the **Options** window. In it you choose the level of realism of the next simulations, the map display, the automatic stops, the units of measure, the time, the language, the sound and the keyboard shortcuts. This chapter describes this window section by section, in the order in which it presents them, and states for each setting when it takes effect.

Only the geographic data have their own window; it is presented in chapter 1 (section 1.3.3).

## 17.1 The Options window

### 17.1.1 Opening it

Several commands open the same window:

| Command | Where |
|---|---|
| Options… | Options menu |
| Realism (delays, networks, reflexes)… | Options menu |
| Map and display… | Options menu |
| Units of measure… | Options menu |
| Zulu or local time… | Options menu |
| Keyboard shortcuts… | Options menu |
| Shortcuts | Help menu |

Whichever command is chosen, the window opens in full: the sections follow one another from top to bottom and you scroll the window to the one that interests you. Like the other STORM windows, it can be placed where you like, including on a second screen (section 3.5).

### 17.1.2 Its layout

The window comprises nine sections, always in this order:

1. **Realism (next simulation)**;
2. **Space**;
3. **Display**;
4. **Automatic stops**;
5. **End of the simulation**;
6. **Units and time**;
7. **Folders**;
8. **Sound**;
9. **Keyboard shortcuts**.

Each setting occupies one line: its label on the left, its choices on the right, in the form of a row of buttons of which the lit one indicates the value in force. A click on another button changes the value; there is no “Apply” or “OK” button. Under some settings, a small note recalls what each choice does.

### 17.1.3 When a setting takes effect

| Section | Takes effect |
|---|---|
| Realism | when the **next** simulation starts |
| Space (satellite orbits) | when the **next** scenario is loaded |
| Display | immediately |
| Automatic stops | immediately |
| End of the simulation | when the **next** simulation starts |
| Units and time | immediately, in all windows |
| Folders | at the **next start** of STORM |
| Sound | immediately, in all windows |
| Keyboard shortcuts | immediately; the menus display your keys at once |

Settings that take effect immediately also apply to windows that are already open: for example, you see the unit card change units of measure while you click.

## 17.2 Realism (next simulation)

This section sets the way the engine handles command, crew reflexes, space and geopolitics. It does not describe how they work: volume 2 does that, and the references in the table indicate where.

| Setting | Choices | Default | What it activates | Further reading |
|---|---|---|---|---|
| Command networks | full, simplified, off | full | the computation of the networks that link your units to their command post | volume 2, chapter 8 |
| Order delays | as in the scenario, none, simplified, realistic | as in the scenario | the time an order takes to reach the unit and be carried out | volume 2, section 8.1 |
| Reflexes of my units | on, off | on | the automatic reactions of your units: missile evasion, returning when out of rounds, turning away from a torpedo, smoke | volume 2, section 2.5 |
| Space (satellites) | on, off | on | the computation of the orbits and passes of satellites over the theatre | volume 2, chapter 7 |
| Geopolitics and cyber | on, off | on | the escalation ladder, the gauges and cyber operations, for scenarios that provide for them | volume 2, chapter 9 |
| Delay of space products | by priority, none | by priority | the delay between a satellite image being taken and the delivery of its product | volume 2, section 7.2 |

A few clarifications on the choices:

- **Command networks.** The note under the setting summarises the three levels. “Full” takes into account the relief between ground units and the interception of communications; “simplified” retains only range and horizon, recomputed every 30 seconds; “off” gives your side a perfectly shared picture and orders without delay.
- **Order delays.** “As in the scenario” takes the choice made by the scenario author. Delays exist only if the networks are active: with networks off, orders are always immediate.
- **Space (satellites).** On “off”, no space computation is done: no satellites on the map, no space intelligence, and the space-related stops do not apply. Chapter 14 describes what space adds to the screen.
- **Geopolitics and cyber.** This setting has an effect only for scenarios that include a geopolitical part. Chapter 15 describes the corresponding window.
- **Delay of space products.** The note gives the delays: 15 minutes for an urgent request, 1 hour for a priority request, 4 hours for routine, 1 hour for electronic intelligence. On “none”, the product reaches you as soon as the image is taken.

:::attention
These settings are **fixed when each simulation starts and saved with it**. Changing them during a simulation does not modify it: they will be used for the next one you start. A reloaded save keeps the realism settings with which its simulation was started.
:::

To find out the state of the open simulation, read the sentence that concludes the section: “Running simulation: networks…, delays…, reflexes…, space…, space products…, geopolitics…”. It gives the settings actually in force, which may differ from those you have just chosen.

:::conseil
For a first simulation, keep the default settings. If you want to concentrate on the interface first, set the networks to “off”: your orders then apply without delay, and you do not have to worry about your units' links.
:::

### 17.2.1 Space: satellite orbits

The **Space** section shows the orbits the satellites of the next scenario loaded will take: “CelesTrak of YYYY-MM-DD” when public orbits have been downloaded, otherwise “STORM reference orbits (no file downloaded)”. The **Update orbits** button downloads the day's orbits from CelesTrak; progress then the result show under it. A running simulation and your saves keep their own orbits. Details are in chapter 14 (section 14.1.1).

## 17.3 Display

The settings of this section change the appearance of the map and the windows, or the way the mouse gives orders. They apply immediately.

| Setting | Choices | Default | Effect |
|---|---|---|---|
| Ranges shown | weapons and sensors, weapons, sensors | weapons and sensors | the range circles drawn around the selected unit |
| Condensed windows | on, off | off | tightens the lines and lightens the characters of all windows |
| Impact flashes | on, off | on | displays a flash on the map at the location of an impact |
| Munition–shooter line | on, off | on | draws a very thin dotted line between a munition in flight and its shooter |
| Move on plain click | on, off | off | a click on the map sends the selection to the point clicked |
| Aircraft altitude stalks | on, off | on | on the tilted map, draws each aircraft at its altitude, linked to the ground by a line |
| Radial menu delay | from 0.3 to 1.5 s | 0.6 s | the press time before the radial menu opens |

**Ranges shown.** The range circles appear only if the “Ranges of the selected unit” layer is active in the View menu (section 5.4). This setting only chooses which ones are drawn: those of the weapons, those of the sensors, or both. What these circles represent is explained in volume 2, section 6.2.

**Condensed windows** and **Impact flashes** also exist as check boxes in the Options menu; the two places act on the same setting. Condensed mode is useful on a small screen or when many windows surround the map (section 3.5.4).

**Munition–shooter line.** The line appears only when the shooter is selected or when you hover over the munition with the mouse. It lets you see at a glance who fired what when several munitions are in flight.

**Move on plain click.** By default, a click on an empty point of the map gives no move order. You then send a unit with the “Go here” entry of the radial menu, or with the “Go to (click the destination)” command (**Insert** key) followed by a click on the destination (chapter 6). If you activate the setting, a simple click on the map sends the selection directly to the point clicked.

:::attention
With “Move on plain click” activated, one click too many on the map moves the selected unit. If you often click on the map to browse it or to deselect, leave this setting on “off”.
:::

**Aircraft altitude stalks.** This setting concerns the tilted map: each aircraft (yours, the air groups and the air contacts) is drawn there at its altitude and linked to the ground by a light line. It corresponds to the “Aircraft at altitude (tilted view)” entry of the View menu (section 5.5).

**Radial menu delay.** The slider goes from 0.3 to 1.5 seconds in steps of 0.1 second; the chosen value is displayed on the right. A short delay opens the radial menu faster, but at the risk of opening it unintentionally; a long delay does the opposite. The radial menu is described in chapter 6.

## 17.4 Automatic stops and end of the simulation

### 17.4.1 Automatic stops

The section repeats the settings of the **Time › Automatic stops…** window, described in chapter 4 (section 4.2):

- at the top, the main switch **Stop the clock on events** (“on” by default);
- below, an on / off setting per type of event: new enemy contact, enemy weapon closing in, loss of a unit, severe damage, mission done or failed, mission started by its chain link, fuel at threshold, enemy satellite, adverse overstep, cyber intrusion detected, critical gauge, scenario event, unit attacked unable to answer.

All types are set to “on” by default, except “Enemy satellite”. When the main switch is on “off”, the per-type lines are displayed greyed out and can no longer be modified: the time no longer stops by itself, but your per-type settings are kept for the day you turn the switch back on.

The two places act on the same settings. Only the “Ballistic launch detected” stop does not appear here: it is set from the Time menu (section 4.2.3).

### 17.4.2 End of the simulation

The **Maximum duration without a planned end** field sets, in simulated hours, the duration after which a simulation stops when its scenario provides no end. The default value is 96 hours; 0 means “never”. The arrows of the field advance in steps of 12 hours, and you can also type a value.

This setting applies to the **next** simulation started. Chapter 4 (section 4.4.4) explains this safety end and chapter 16 shows where to read it in the debriefing.

## 17.5 Units and time

### 17.5.1 Units of measure

Four systems are offered. Under the setting, an example shows a distance, an altitude, an aircraft speed and a land vehicle speed in the chosen system; it changes as soon as you click.

| System | Distances | Altitudes and depths | Speeds |
|---|---|---|---|
| **mixed** (default) | kilometres and metres | metres | knots at sea and in the air, km/h on land |
| **metric** | kilometres and metres | metres | km/h everywhere |
| **nautical** | nautical miles (NM), metres for very short distances | feet | knots |
| **imperial** | miles (mi), feet for short distances | feet | mph |

In mixed units, the map ruler gives distances in both nautical miles and kilometres (section 5.7). The change of units applies immediately to the map and to all open windows.

### 17.5.2 Time

Two choices: **Zulu (UTC)**, the default, and **local**. Local time is that of your computer's time zone. The date-time group of the time bar follows your choice: its time zone letter becomes A for UTC+1, B for UTC+2, and so on (section 3.3). The change is immediate.

Local time is that of your computer, not that of the theatre: if you are simulating a theatre located in a different time zone from yours, Zulu time remains the simplest reference to share with the briefing.

### 17.5.3 Language

Two buttons, **Français** and **English**, change the language of the interface: menus, windows, messages, and names of units and equipment when they exist in both languages. The change is immediate and the choice is kept from one session to the next. The same command exists in the **Options › Language** menu. The interface is in French at first launch.

## 17.6 Keyboard shortcuts

### 17.6.1 The key set

The **Key set** setting offers two complete sets of shortcuts:

- **Wargame**, the default: function keys for the parts of the unit card and letters for orders, as in naval and air wargames;
- **Original STORM**: one function key per window, without letters for orders.

The two sets share the basic keys: Space for pause, + and − for compression, Ctrl+S and Ctrl+O to save and load, Ctrl+K for the palette, Page Up and Page Down for zoom, Home and End for the next or previous unit, T to follow the unit, R for the ruler, Insert for “Go to”. They differ mainly as follows:

| Action | Wargame | Original STORM |
|---|---|---|
| Attack the contact under the cursor | F1 | — |
| AI decisions | Shift+F5 | F5 |
| To do | Shift+F8 | F8 |
| Missions | F11 | F9 |
| Unit reasoning | Shift+F10 | F10 |
| Doctrine and ROE | Ctrl+F9 | F11 |
| Card parts (weapons, mounts, sensors, damage) | F5, F8, F9, F10 | — |
| Selection orders (weapons hold, cancel the attack, stop, leave its mission) | A, E, L, U | — |
| Ares mode | Ctrl+Shift+A | — |

Appendix A gives the complete list of shortcuts of the Wargame set.

:::attention
Changing key set **erases all your changes** to shortcuts. Choose your set first, then customise it.
:::

### 17.6.2 Changing a key

Below the choice of set, the window lists the actions that can receive a shortcut, each with its current key (a dash “—” means that it has none). To change one:

1. click the key displayed opposite the action; the button displays “key?”;
2. press the desired key, possibly with Ctrl or Shift.

Two keys have a special role during this entry: **Delete** removes the shortcut from the action, **Esc** cancels without changing anything. A key can serve only one action: if it was already taken, it moves to the new action and the old one no longer has a shortcut.

Your keys apply straight away: the menus display the new shortcuts, and chapter 3 points out that the tables in this manual give those of the default set.

A few keys do not appear in the list and cannot be modified: the secondary shortcuts of the Wargame set (Ctrl+Enter for pause, Ctrl+Shift+M for the engagement log, Ctrl+Shift+F9 for the doctrine) and the numbers of the numeric keypad, reserved for the stored map views (section 5.1).

### 17.6.3 Resetting

The **Reset** button, on the title line of the section, erases your changes and restores the chosen key set to its original shortcuts.

## 17.7 Geographic data

The **Options › Geographic data…** command opens a separate window, in which you install or remove the data packs of each theatre. It is described in chapter 1 (section 1.3.3).

The **Folders** section tells where STORM reads its geographic data and writes its diagnostic logs: for each, type a folder or click **Choose…**, then restart STORM; the line says whether geographic data are found there, and **Default** goes back to the original folder (`geo` next to the application, or `Documents\STORM\geo`; `Documents\STORM\journaux`).

## 17.8 Sound

STORM accompanies the simulation with discreet sounds made by the program itself: no recording is played. They report only what your side knows: a contact your sensors have not detected, or a hostile munition nobody saw leave, stays silent (in Ares mode everything is heard, as everything is seen). During the replay, only the interface sounds are heard.

### 17.8.1 The four families

| Family | What you hear |
|---|---|
| **Alerts** | a new contact, a contact recognised as hostile, one of your munitions leaving, a hostile munition detected in flight (grave alert), the loss of one of your units, the destruction of an opposing unit, an automatic stop, the end of the simulation, a message on the information strip |
| **Interface** | an order sent, an order refused, a selection, a window opening or closing, a change of time speed, the pause |
| **Map** | the humming of the units that are on screen near the centre of the map (engines and rotors of aircraft, machinery of ships, engines and tracks of land units; submarines stay silent), and the impacts visible on screen. The sound comes from the left or the right according to the unit's place on the map; it fades as you zoom out and never counts more than eight voices at a time |
| **Ambience** | an operations-room background: ventilation, the breath of equipment, brief radio blips without speech. It grows stronger as the number of munitions in flight and of hostile contacts rises |

### 17.8.2 The settings

| Setting | Choices | Default |
|---|---|---|
| Master volume | 0, 25, 50, 75, 100 % | 60 % |
| Alerts | on or off, volume from 0 to 100 % | on, 70 % |
| Interface | on or off, volume from 0 to 100 % | on, 50 % |
| Map | on or off, volume from 0 to 100 % | on, 50 % |
| Ambience | on or off, volume from 0 to 100 % | on, 30 % |

A master volume of 0 % turns every sound off. The **Listen** button of each family plays a sample so that you can set its volume. Settings apply at once.

### 17.8.3 When the sound goes quiet

- **While paused**, the ambience and the humming of the units stop.
- **At high time compression**, the sounds of the map are cut from ×30; from ×60, only the grave alerts remain audible (hostile munition detected, loss of a unit, automatic stop, end of the simulation).
- **When many events arrive at once**, for example a salvo of missiles, STORM groups them into one stronger sound rather than stacking a hundred.
- **A sound that is off costs nothing**: STORM computes nothing for a family that is switched off.

Sound starts at the first click or key press after STORM is launched.

## 17.9 Where the options are kept

STORM keeps your options from one session to the next: you find them as you left them at the next launch. They are common to all the windows of the application, and a change made in the Options window reaches the map and the other open windows at once.

The realism settings have a second life: when a simulation starts, those in force are copied into the simulation itself and saved with its saves (section 17.2). Your current options may therefore differ from the settings of a running simulation or of a reloaded save; the “Running simulation…” sentence in the Realism section removes any doubt.
