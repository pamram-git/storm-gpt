# 3. The main screen

This chapter describes what you see once a scenario has started: the map window, its menu bar, its time bar, and the auxiliary windows that open around it. It goes through each menu so that you know where to look for a command; the following chapters cover each area in detail.

| Section | Question |
|---|---|
| 3.1 Overview | How is the screen organised? |
| 3.2 The menu bar | What does each menu contain? |
| 3.3 The time bar | How do you read the time and the compression? |
| 3.4 The selection bar and the messages | What is selected, and what is STORM saying? |
| 3.5 The windows | How do you open, place and close the windows? |
| 3.6 The command palette | How do you find a command without browsing the menus? |
| 3.7 Saving and loading | How do you interrupt a simulation and resume it? |

## 3.1 Overview

STORM opens in a single large window, the **map window**, entitled “STORM: ” followed by the name of the current scenario. From top to bottom, it comprises:

1. the **exercise banner**, a thin strip that recalls the name of the scenario (“EXERCISE — … — UNCLASSIFIED”). You can hide it with **View › Exercise banner**;
2. the **menu bar**, with the STORM menu on the left, then Time, View, Windows, Command, Editors, Options and Help; at its right-hand end, a reminder “Command palette Ctrl+K”;
3. the **time bar**, which groups from left to right the date-time group, the time controls, the compression gauge, the current selection, the automatic stops and a message area;
4. the **map**, which occupies the rest of the screen. The legend is displayed on it by default in a corner; it lists only what the map is showing at the present moment.

Everything else (unit card, contacts, log, missions, options…) opens in **separate windows** that you place where you like, including on a second screen (section 3.5).

:::conseil
STORM can be controlled just as well with the keyboard as with the mouse. The shortcuts are displayed opposite each command in the menus; appendix A lists them all.
:::

## 3.2 The menu bar

A click on a menu title opens it; once a menu is open, simply hover over the other titles to move from one to another. A click outside, or the **Esc** key, closes it. Commands preceded by a box are switches: the box is ticked when the item is active. An arrow **›** indicates a submenu.

The shortcuts indicated below are those of the key set offered by default. You can switch key set or change a key in **Options › Keyboard shortcuts…** (chapter 17); the menus then display your own keys.

### 3.2.1 The STORM menu

![The STORM menu: home, simulations, briefing, save, debriefing, replay and quit](img/menu-storm.webp)

The first menu bears the name of the software. It groups what concerns the simulation as a whole.

| Command | Shortcut | Effect |
|---|---|---|
| Home | | returns to the home screen and the list of scenarios |
| New simulation… | | opens the list of scenarios of the home screen |
| Create a scenario… | | opens the scenario editor on a blank scenario |
| Open a scenario… | | opens the list of scenarios of the home screen |
| Briefing | | reopens the briefing window of the current scenario |
| Save | Ctrl+S | saves the current simulation (section 3.7) |
| Load… | Ctrl+O | opens the list of saves (section 3.7) |
| Debriefing | | opens the debriefing window (chapter 16) |
| Replay | | opens the replay bar (chapter 16, section 16.7) |
| Quit | Alt+F4 | closes STORM |

The home screen and starting a scenario are described in chapter 1; creating scenarios is the subject of volume 4.

### 3.2.2 The Time menu

![The Time menu: pause and play, speeding up, slowing down, running until a time, automatic stops](img/menu-time.webp)

| Command | Shortcut | Effect |
|---|---|---|
| Pause / play | Space | suspends or resumes the passage of time |
| Faster | + | goes to the next higher compression step |
| Slower | − | goes to the next lower compression step |
| Run until… | | runs the time as fast as possible until the chosen time, then stops |
| Automatic stops… | | chooses the events that suspend the time by themselves |

The **Ctrl+Enter** key also acts as Pause / play. Chapter 4 explains compression, automatic stops and running until a time.

### 3.2.3 The View menu

![The View menu: themes, relief, map layers, map aids and tools](img/menu-view.webp)

This is the longest menu: it sets the appearance of the map and the information layers it overlays.

| Command | Shortcut | Effect |
|---|---|---|
| Interface theme › | Ctrl+↑ / Ctrl+↓ | Graphite night or Graphite day, for the map and all the windows; the last two lines switch to the next or previous theme |
| Map theme › | Ctrl+→ / Ctrl+← | Standard, Modern military, Futuristic military, Day (light), Graphite night, Graphite day; next or previous theme |
| Symbols › | | NTDS or APP-6 |
| 3D relief | | tilts the map and shows the relief in volume |
| Relief exaggeration › | | ×1, ×1.5, ×2 (default), ×3 or ×5 (section 5.5) |
| Camera flight to a kept view › | | Quick (0.6 s) or Cinematic (6, 10 or 15 s): length of the movement to a stored view (section 5.1.2) |
| Aircraft at altitude (tilted view) | | in tilted view, places aircraft at their altitude above the ground |
| Night and twilight | | shades the part of the theatre where it is night |
| Weather | | displays the weather zones of the scenario |
| Weather layers › | | Precipitation, Cloud and fog, Wind (barbs), Fronts |
| Land cover | | colours the map according to land cover (forests, crops, built-up areas…) |
| Communication networks | | shows the links of your side (chapter 13) |
| Jamming (GNSS and satellites) | | shows the known jamming zones (chapter 14) |
| Space (satellites) | | shows the ground tracks of the satellites (chapter 14) |
| Territories | | colours the territories of the countries (chapter 15) |
| Zones of engagement | | draws your side's zones of engagement (section 9.4) |
| Missions | | in Ares mode, draws the zones of the opposing missions (chapter 9) |
| Ranges of the selected unit | | draws the range circles of its sensors and weapons |
| Legend | | shows or hides the map legend |
| Ares mode (the truth, all units) | Ctrl+Shift+A | shows all the units as they are (chapter 10) |
| Exercise banner | | shows or hides the banner at the top of the screen |
| Search the map (place, unit, coordinates) | Ctrl+F | puts the cursor in the map's search field (section 5.1.5) |
| Ruler, compass and distance | R | measures a distance and a bearing on the map |
| Line of sight and viewshed | V | tells whether one point sees another and draws the viewshed of a point (section 5.7.1) |
| Follow the selected unit | T | keeps the selected unit at the centre of the map |
| Show / hide names | * | shows or hides the names of the units on the map |
| Zoom in | Page Up | zooms the map in |
| Zoom out | Page Down | zooms the map out |

This whole menu is covered in detail in chapter 5, devoted to the map. What the range circles show exactly is explained in volume 2, chapter 6.

### 3.2.4 The Windows menu

![The Windows menu and their shortcuts](img/menu-windows.webp)

This menu opens the information and command windows. Choosing a window that is already open brings it to the front.

| Command | Shortcut | Window opened | Chapter |
|---|---|---|---|
| Order of battle | F6 | the tree of your units, by formation | 5 |
| Unit card | F2 | the card of the selected unit | 6 |
| Contacts | F3 | the list of your side's contacts | 7 |
| Engagement log | F4 | shots, impacts and losses, in order | 8 |
| AI decisions | Shift+F5 | what the opposing side decides (requires Ares mode) | 10 |
| Formation view | F7 | the table of the units of a formation | 6 |
| To do | Shift+F8 | what requires your attention | 9 |
| Losses summary | F12 | the losses of both sides | 16 |
| Space (satellites) | | the satellites of the theatre | 14 |
| Geopolitics and cyber | Shift+F12 | escalation, the gauges and cyber operations | 15 |
| Search the database (sheet) | Ctrl+I | the sheet of an item of equipment from the database, with a search | 6 |
| Missions and objectives | F11 | the missions and objectives of your side | 9 |
| Mission plan (timeline) | | the missions on a timeline | 9 |
| Objectives and phases | | the same window as Missions and objectives, which brings together missions and objectives | 9 |
| Doctrine and ROE | Ctrl+F9 | doctrine and rules of engagement | 9 |
| Unit reasoning | Shift+F10 | why the selected unit is acting as it does | 9 |

The engagement log also opens with **Ctrl+Shift+M**, the doctrine with **Ctrl+Shift+F9**. Four keys, without a menu entry, open a part of the unit card directly: **F5** and **F8** the weapons, **F9** the sensors, **F10** the damage and state. The **O** key opens the order of battle and the contacts window together.

### 3.2.5 The Command menu

![The Command menu: missions, objectives, doctrine, delegation, then the orders to the selection](img/menu-command.webp)

This menu groups the orders. The first seven commands open planning or command windows; the following ones apply to the current selection.

| Command | Shortcut | Effect |
|---|---|---|
| New mission… | Ctrl+F11 | opens the missions window to create one |
| Mission plan… | | opens the chronological plan of the missions |
| Objectives and phases… | | opens the missions and objectives window |
| Side doctrine and ROE… | | opens the doctrine window |
| Delegate to the AI… | | opens the “Delegation to the AI” box: give components or allied nations of your side to an AI commander (section 10.4) |
| Command posts and delays… | | tells you in a message which is your command post and the order delay setting, and centres the map on the post (chapter 13) |
| Side emissions… | | opens the Doctrine and ROE window, where the side's emissions are set (section 9.4) |
| Go to (click the destination) | Insert | the next click on the map sets the destination of the selection; Esc cancels it |
| Attack the contact under the cursor | F1 | the selection attacks the contact the mouse is hovering over |
| Attack with… (weapon and salvo) | Shift+F1 | the same, choosing the weapon and the salvo in a menu |
| Cancel the attack (selection) | E | cancels the selection's attacks in progress |
| Stop (selection) | L | stops the selection where it is |
| Weapons hold / inherit (selection) | A | puts the selection on weapons hold, or returns it to the rules of its mission and its side if it already is |
| Leave its mission | U | removes the selection from its mission |
| Next unit | Home | selects the next unit of your side |
| Previous unit | End | selects the previous unit |

Several of these orders also exist for all your units at once, without a menu entry: **Ctrl+E** cancels all attacks, **Ctrl+L** stops all units, **Ctrl+A** switches all units between weapons hold and inherited rules. Chapter 6 describes selection and orders; chapter 8, weapons states; chapter 9, missions and doctrine.

:::attention
The “(selection)” orders concern only the selected units of your side. Without a selection, STORM says so with a message and does nothing.
:::

### 3.2.6 The Editors menu

![The Editors menu: scenario editor, scenario missions, forces, objectives and weather](img/menu-editors.webp)

Each command opens the **scenario editor** window on the corresponding tab:

| Command | Tab opened |
|---|---|
| Scenario editor… | the general tab |
| Scenario missions… | the missions |
| Scenario forces… | the forces |
| Scenario objectives… | the objectives |
| Scenario weather… | the general tab, where the weather is set |

The editor is fully described in volume 4.

### 3.2.7 The Options menu

![The Options menu: the options window, its sections, the language and two direct settings](img/menu-options.webp)

| Command | Effect |
|---|---|
| Options… | opens the options window |
| Geographic data… | opens the geographic data packs window (chapter 1) |
| Realism (delays, networks, reflexes)… | opens the options window |
| Map and display… | opens the options window |
| Units of measure… | opens the options window |
| Zulu or local time… | opens the options window |
| Language › | Français or English; the change is immediate, menus and windows included |
| Compact windows | tightens the lines and lightens the characters in all windows |
| Impact flashes on the map | shows or hides the flash that marks an impact on the map |
| Keyboard shortcuts… | opens the options window |

The options window and each of its settings are presented in chapter 17.

### 3.2.8 The Help menu

![The Help menu: help pages, command palette, database search, updates and diagnostic log](img/menu-help.webp)

| Command | Shortcut | Effect |
|---|---|---|
| The windows of STORM… | | opens the help window on the presentation of the windows |
| Space and satellites… | | opens the help on space |
| Geopolitics and cyber… | | opens the help on geopolitics |
| Creating a scenario… | | opens the help on creating scenarios |
| Shortcuts | | opens the options window, where the shortcuts are listed |
| Command palette | Ctrl+K | opens the palette (section 3.6) |
| Search the database (sheet) | Ctrl+I | opens the database sheet in search mode |
| Check for updates… | | checks whether a new version of STORM is available and offers to install it |
| Diagnostic log… | | indicates the log file of the session and its folder |
| About STORM | | displays the “About” screen, with the credits |

The diagnostic log records start-up, scenarios, orders, time control, saves and errors. It is used to understand afterwards what happened and has no influence on the simulation.

:::conseil
Checking for updates works only if STORM was installed by its installer. Otherwise, STORM invites you to install the new version over the old one.
:::

## 3.3 The time bar

![The time bar: date-time group, compression buttons, chosen step, gauge and held compression (here paused)](img/timebar.webp)

The left-hand part of the bar is devoted to time.

**The date-time group.** In large characters, the simulation time is written in military style: day, middle dot, hours and minutes, time zone letter, month and year, for example `15·1043Z FEB 27`, followed by the seconds in small type. The letter **Z** stands for Zulu time (universal time); if you have chosen local time in the options, the letter changes (A for UTC+1, B for UTC+2…). Under the time, a small line gives the time elapsed since the start of the scenario: `T+05:42:10`, then `T+1 d 02:03:04` beyond one day. A scenario without a start date displays the elapsed time in the form `D+0 00:00:00`.

**The three buttons.** In the centre, **▶** starts the clock and becomes **❚❚** while time is running; a click suspends it. The **−** and **+** buttons frame this button and lower or raise the compression by one step, like the − and + keys.

**The step and the gauge.** To the right of the buttons, the chosen step is displayed in large type: ×1, ×2, ×5, ×15, ×30, ×60, then **max**. The gauge below has one segment per step, lit up to the chosen step.

**The held compression.** Next to the step, a small mention reads “paused” when the time is stopped, otherwise “held ×…”, that is, the compression actually achieved, which may be lower than the step requested if the simulation is very heavily loaded. If STORM has to reduce the compression itself, a message “time compression lowered: machine at its limit” appears for a few seconds in the message area. Under the gauge, a discreet line gives the computing time of one engine step and that of drawing the map.

Chapter 4 explains how to choose a step and let STORM manage the time.

## 3.4 The selection bar and the messages

### 3.4.1 The selection

In the middle of the bar, STORM recalls what is selected:

- for **one of your units**, its name and, if the database contains one, a small photo of its equipment; underneath, a reminder: “click on the map to send it there, Esc to deselect”;
- for **a group** of units, “group of N units”;
- for **a formation**, its name;
- for **a unit not under your orders**, its name, a frame in the colour of its side and the mention “unit outside your command”.

With nothing selected, the area remains empty. Chapter 6 explains how to select.

### 3.4.2 Automatic stops and the end

When an automatic stop suspends the time, an inset appears to the right of the selection: “Automatic stop · ” followed by the reason (new contact, loss of a unit, enemy weapon closing in…). The **Go to** button centres the map on the event, the **✕** button closes the inset, which disappears by itself after twenty seconds.

When the simulation reaches its end, the same inset displays “End of the simulation”, the reason and the verdict, with two buttons: **Debriefing** and **Continue anyway**. Automatic stops are described in chapter 4, the end and the debriefing in chapters 4 and 16.

### 3.4.3 The message area

At the far right of the bar, an area displays short pieces of information:

- STORM's **messages**, which remain for a few seconds: confirmation of a save, of an order, of a change of theme, or the explanation of a refused order (“Nothing selected”, for example);
- the **display delay** of an order, “order → screen N ms”, that is, the time between your click and its taking effect on screen;
- the **ARES** indicator, when Ares mode is active;
- a counter “N error(s)” if a window or the engine has encountered an error; its tooltip gives the last message. The diagnostic log (Help menu) keeps the details.

## 3.5 The windows

### 3.5.1 Opening and closing

STORM's windows open from the Windows menu, with their key, with the command palette or from another window or the map (a unit's context menu opens its card, for example). Each bears the title “STORM · ” followed by its name. A window opens only once: requesting it again brings it to the front, even if it was minimised.

You close a window with the close button of its title bar, like any window of your system. The simulation continues: closing a window changes nothing in what is happening.

### 3.5.2 Placing and resizing

The windows are genuine system windows. You move them by their title bar and resize them by their edges, freely, including on a second screen. Each window opens at a size suited to its content and cannot be reduced below a minimum size.

They remain attached to the map window: under Windows, they stay above it; minimising the map hides them, and returning to the map from another program brings them all back.

### 3.5.3 Getting your windows back

STORM remembers the open windows. At the next launch, once loading is complete, it reopens those that were open at the end of the previous session.

### 3.5.4 Theme and compact windows

All windows follow the interface theme chosen in **View › Interface theme** (Graphite night or Graphite day); the change is immediate everywhere.

The **Options › Compact windows** switch tightens the lines and lightens the characters of all windows at once. It is useful on a small screen or when you keep many windows open around the map.

:::conseil
A common layout consists of keeping the unit card (F2) and the contacts window (F3) on one side of the map, the engagement log (F4) at the bottom, and opening the other windows on demand. On two screens, the map occupies one and the windows the other.
:::

## 3.6 The command palette

![The command palette: typing “range” suggests the command “Ranges of the selected unit” from the View menu](img/palette.webp)

The command palette is the shortest route to any command. Open it with **Ctrl+K** (or **Help › Command palette**): an input field appears in the centre of the screen.

Type a few letters: the list narrows to the items that contain all the words typed, ignoring accents and capitals. It searches in:

- the **menus**: all the commands of the menu bar, with their path and their shortcut;
- the **orders to the selection**, when units of your side are selected: rules of engagement (free, tight, hold), stop, cancelling the attack, ordered speed at half or maximum, centring the map on the selection;
- your **units** and your **formations**: choosing them selects them and centres the map on them;
- your side's **contacts**: choosing them centres the map on them;
- active or pending **missions**: choosing them centres the map on their zone.

The arrows **↑** and **↓** move the choice, **Enter** runs it, **Esc** closes the palette; a click on a row also runs it. With the palette empty, STORM first offers the last commands used, under the heading “Recent”, then the menu commands.

## 3.7 Saving and loading

### 3.7.1 Saving

**STORM › Save** (Ctrl+S) saves the current simulation, without interrupting it. The file name is formed from the elapsed time, for example `storm-J0-014500` for 1 h 45 min after the start; if this name already exists, a number is added. A message confirms the save, with its name and its size.

Saves are stored in the folder `Documents\STORM\sauvegardes`.

**Automatic saves.** STORM also saves by itself, every 15 minutes of simulated time by default (**Automatic save** setting, section 17.4.2). It keeps the last three, `storm-auto-1` to `storm-auto-3`, the oldest being replaced. The first of the session is announced in the message area; the later ones only in the diagnostic log.

**The rescue save.** If the engine stops on an error, STORM writes a `storm-secours-…` save of the state at the time of the error and says so in a message. Load it with care, or go back to an older save.

### 3.7.2 Loading

**STORM › Load…** (Ctrl+O) opens the “Load a save” box. It lists the saves from the most recent to the oldest, with their name, their date and their size. A click on a row resumes it; **the current simulation is then replaced**, without further confirmation. The box closes with its ✕ button, with Esc or with a click outside.

The home screen also offers to load a save (chapter 1).

A save keeps the fingerprint of the equipment base it was made with. Made with another base, it is loaded with a warning (some equipment may have changed since), or refused if the current base cannot read it back. A save of an older format, without a fingerprint, is loaded with a warning.

:::attention
Loading a save immediately replaces the current simulation. Save the current one first if you want to be able to return to it.
:::

A resumed save continues exactly like the original simulation: with the same orders at the same moments, the course of events is the same as if you had never stopped.
