# 1. Welcome

This volume teaches you how to use STORM: installing the software and its geographic data, starting a simulation, reading the screen, managing time, setting up the map, giving orders to your units and finding every window and every setting. It describes the interface and nothing else. What a radar, a missile or an armoured battalion actually does once the order is given is explained in volume 2; whenever the question arises, a cross-reference tells you which chapter to read.

This first chapter sets the scene:

| Section | Question |
|---|---|
| 1.1 STORM in brief | What is STORM, and what is your role? |
| 1.2 The four volumes | Where can you find which information? |
| 1.3 Installation and geographic data | What needs to be installed, and where do the files go? |
| 1.4 First launch | What happens the first time STORM starts? |
| 1.5 The home screen | How do you choose and start a scenario? |
| 1.6 Conventions of this manual | How do you read menu paths, keys and cross-references? |

## 1.1 STORM in brief

### 1.1.1 A theatre simulation

STORM (*Simulation of Theater Operations, Realistic & Multidomains*) is a single-player military simulation at the scale of a theatre of operations. It covers every domain at once: air, sea surface, undersea, land and space, as well as, if the scenario provides for it, the political chessboard and cyber. Everything takes place on a real map, with its terrain, land cover, roads and seabed.

You command one side, the **blue** side. Opposite you, the **red** side is directed either by STORM's AI or by orders written in advance in the scenario. The summary of each scenario tells you which of the two to expect.

### 1.1.2 Your role: command, not pilot

You take the place of a theatre commander in front of the map. You do not fly an aircraft and you do not drive a tank: you give orders and you watch how they are carried out. In practice, you can:

- assign **missions** to your units (patrol, strike, escort, refuelling…) and let the crews carry them out;
- take direct **control** of a unit at any time: give it a course, a speed, an altitude or a depth, switch its sensors on or off, set its rules of engagement, choose its weapons and order it to fire;
- set your side's **doctrine**, that is, the way your units behave when you tell them nothing;
- **control time**: pause it to think, speed it up when nothing is happening, let STORM stop it on its own when an important event occurs.

Units do not sit idle between two orders: they have crew reflexes (evading a missile, firing at a target within range according to the rules of engagement…). These reflexes are detailed in volume 2.

### 1.1.3 A computed simulation

Everything that happens on screen is computed: radar and sonar detection, missile trajectories, damage, vehicle mobility over the terrain. Equipment is described by the STORM equipment database, rebuilt from open sources; the “About STORM” screen (Help menu) states its origin and credits.

The engine is **deterministic**: the same simulation, with the same orders given at the same moments, unfolds in exactly the same way. A save that is reloaded and then continued gives the same result as if you had never stopped.

## 1.2 The four volumes

The STORM manual has four volumes. Each one answers a different question.

| Volume | Title | What it contains |
|---|---|---|
| 1 | Getting started | The interface: menus, windows, mouse, keyboard, settings. This volume. |
| 2 | Reference manual | The behaviour of units and of the AI, domain by domain: air, naval and submarine, land, sensors, engagements, space, networks and electronic warfare, geopolitics and cyber. |
| 3 | The opposing AI | How the side played by the computer thinks and decides: situation picture, decision levels, doctrines, profiles, difficulty, decision log. |
| 4 | Scenario creation | The scenario editor, a complete tutorial, the scenario file. |

Chapters 1 to 6 of this volume are meant to be read in order, as they form the foundation: after them, you know how to start a simulation, find your way around the screen, move time forward, read the map and give orders. Chapter 2 takes you through a first complete simulation, step by step. The following chapters can be consulted as needed:

| Chapters | Subject |
|---|---|
| 1 to 6 | Welcome, first simulation, main screen, time, map, orders |
| 7 and 8 | Contacts; log and firing rules |
| 9 and 10 | Missions and doctrine; Ares mode and AI |
| 11 to 15 | Bases and logistics, land units, networks and order delays, space, geopolitics and cyber |
| 16 and 17 | Debriefing; options |
| Appendices A to C | Keyboard shortcuts, built-in scenarios, glossary |

:::conseil
If you are new to STORM, read this chapter, then go straight to the tutorial in chapter 2. Then come back to chapters 3 to 6 for everything the tutorial only touched on.
:::

## 1.3 Installation and geographic data

### 1.3.1 The installer

STORM is installed on Windows with a standard installer. Installation is **for your user account**: it does not require administrator rights and does not affect the other accounts on the computer. At the start, the installer lets you choose its language, French or English.

The installer copies the application, its equipment database (built into the executable) and the equipment photos (an `images` folder next to the executable). It does not copy the geographic data, which is supplied separately.

Before copying anything, the installer shows the STORM licence, in French then in English: STORM is protected, all rights reserved, and may not be copied, distributed or modified without its author's written permission. Click **I Agree** to continue; without your agreement, the installation stops. The installer also places three texts next to the application: the STORM licence (`LICENSE.txt`), the credits for data, photos and fonts (`CREDITS.md`) and the licences of the third-party software libraries and fonts that STORM contains (`THIRD-PARTY-NOTICES.txt`). You can read them again at any time from the **About STORM** screen (**Help** menu): under the **Licences** heading, the **STORM licence**, **Third-party component licences** and **Credits** buttons show the full text in a box you can scroll; a second click on the same button closes it.

### 1.3.2 Geographic data packs

Maps, terrain, land cover, roads and seabed are grouped into **packs**. Each pack covers a large conflict zone and contains the theatres prepared for that zone. You install only the packs you need.

| Pack | Areas covered | Prepared theatre |
|---|---|---|
| Common base | Overview map of Europe | — (installed with the first pack) |
| Northern Europe – NATO northern flank | Baltic, High North, Western Russia (Moscow), Central Europe, North Sea and British Isles, North Atlantic (GIUK) | Baltic |
| Ukraine – Black Sea – Caucasus | Ukraine, Black Sea, Southern Russia and Volga, Caucasus and Caspian | Black Sea |
| Mediterranean – Balkans – Levant | Danubian Europe, Balkans and Central Mediterranean, France and Iberia, Eastern Mediterranean, Levant and Egypt | none |

A pack comes as an archive whose name begins with `storm-geo-` and ends with `.zip`. Place the archives **next to the installer** before running it: at the end of the installation, STORM opens the **Geographic data — theatres of operations** window by itself so that you can choose what to install.

### 1.3.3 The Geographic data window

The window shows a world map on which each pack is drawn with its areas; prepared theatres appear as dashed frames. The same list is shown next to the map. A status is displayed for each pack:

- **installed**: the pack is already in place; the **Remove** button deletes it;
- **archive found**: STORM has found the archive on disk, and the pack can be installed;
- **no archive**: no archive has been found; the size is then given as an estimate.

Tick the packs you want on the map or in the list, then click **Install selection**; the button shows the total size in gigabytes. A progress bar follows the installation pack by pack. When it has finished, **Reload the map** displays the new data without leaving STORM.

STORM looks for the archives in several places: next to the installer, next to the executable (and in its `packs` subfolder), in your Downloads folder and on the Desktop. If your archives are somewhere else, enter their folder in the **Other folder holding the storm-geo-…zip archives** field, then click **Search**; STORM remembers this folder for next time. The **Folders searched** list shows where it has looked, and the **Installed into** line shows where the packs will be unpacked (a `geo` folder next to the executable).

You can reopen this window at any time with **Options › Geographic data…**, or from the home screen with **Geographic data**.

:::attention
**Remove** really deletes the pack's files. Files shared with another pack that is still installed are kept. STORM asks you for confirmation before deleting anything.
:::

### 1.3.4 Without geographic data

STORM starts even without any pack, but the map is then reduced to coarse coastlines, with no terrain, no land cover and no roads. If a file is missing for a scenario's theatre, a message in the status bar reports it. Install at least the pack that covers the theatre of the scenarios you are interested in: all built-in scenarios take place in the Baltic, which is covered by the “Northern Europe – NATO northern flank” pack.

### 1.3.5 Your folders

STORM stores your personal files in your Documents folder:

| Folder | Contents |
|---|---|
| `Documents\STORM\scenarios` | Your scenarios (`.toml` files), created with the editor or copied there |
| `Documents\STORM\sauvegardes` | Your saves (`.stormsav` files) |
| `Documents\STORM\journaux` | The diagnostic log, which you can view with **Help › Diagnostic log…** |
| `Documents\STORM\orbites` | The satellite orbits downloaded from CelesTrak (section 14.1.1) |
| `Documents\STORM\sons` | The alert sounds, which you can replace with your own (section 17.8.3) |
| `Documents\STORM\musique` | Your own background music, if you put one there (section 17.8.1) |

You do not have to create these folders yourself: STORM does so the first time they are needed.

## 1.4 First launch

### 1.4.1 The loading screen

On startup, STORM displays a loading screen presented as an exercise message: the **EXERCISE · SIMULATION** banner, the marking **UNCLASSIFIED // TRAINING**, the date-time group, the position and the name of the theatre. A bar shows the loading progress, step by step:

1. Equipment database;
2. Scenario;
3. Terrain and land cover;
4. Road network;
5. Ocean and sonar tables;
6. Units;
7. Ready.

Meanwhile, STORM loads a first built-in scenario, **Battalion near Suwałki**, so that the map is not empty. You do not have to play it: you will choose your scenario on the home screen.

### 1.4.2 What opens next

Once loading has finished:

- if no theatre is installed, the **Geographic data** window opens by itself (section 1.3.3);
- otherwise, the **home screen** opens over the map (section 1.5).

The home screen opens automatically once each time STORM is launched. Once it is closed, you can reopen it with **STORM › Home**. At the first launch, STORM also offers to download the satellite orbits, in the **Satellite orbits** window (section 14.1.1).

### 1.4.3 Language and initial settings

The interface is displayed in French by default. To switch to English, choose **Options › Language › English**; the choice is kept from one session to the next. The other initial settings are suitable for a first simulation: mixed units of measure (kilometres and metres, knots at sea and in the air, km/h on land), Zulu time (UTC), graphite night theme for the interface. Chapter 17 describes all these settings.

## 1.5 The home screen

![The home screen, Scenarios tab: the commands on the left, the list of scenarios in the centre, the summary of the chosen scenario on the right with the seed and the Start simulation and Edit a copy buttons](img/home.webp)

The home screen is a large window placed in the centre of the screen, over the map. It has three columns: the commands on the left, the list of scenarios in the centre, the summary of the chosen scenario on the right.

### 1.5.1 The commands on the left

| Button | Effect |
|---|---|
| **New simulation** | Displays the list of scenarios (default view) |
| **Create a scenario** | Opens the scenario editor on an empty scenario (volume 4) |
| **Resume simulation** | Closes the home screen and returns to the current simulation, without restarting anything; its name is shown under the button. Greyed out if there is no current simulation |
| **Load a save** | Opens the list of your saves |
| **Geographic data** | Opens the packs window (section 1.3.3) |
| **Quit** | Closes STORM |

The cross at the top right, or the **Esc** key, closes the home screen.

### 1.5.2 The list of scenarios

The centre column sorts the scenarios under three tabs, each followed by the number of scenarios it holds:

| Tab | Contents |
|---|---|
| **Scenarios** | the built-in scenarios supplied with STORM (appendix B) |
| **Tutorials** | the tutorials, in the order of their names: the one supplied with STORM and those you have copied into your scenarios folder (section 1.5.6) |
| **Yours** | the files in your `Documents\STORM\scenarios` folder; the folder path is shown under the list |

Each line gives the name of the scenario and its start date. The open tab is kept from one session to the next. An empty tab shows “No scenario in this category.” If one of your files cannot be read, its line is marked **unreadable** and the summary displays the error instead.

Clicking a line selects it and displays its summary on the right. A **double-click** starts the simulation directly. Appendix B presents each of the built-in scenarios.

### 1.5.3 The scenario summary

The right-hand column gives the essentials of what the briefing will say, so that you can choose without starting anything:

- the **name** and start **date**;
- a **description** of the situation;
- **blue**: the number of units and formations on your side;
- **red**: “scripted opposing forces” if the opponent follows orders written in the scenario, “commanded by the AI, forces unknown” if it is the AI;
- **AI**: for each side assigned to the AI, its doctrine, its profile and its level (volume 3 explains these settings);
- **Weather**: wind, cloud cover in eighths, visibility and temperature at the start;
- **Your objectives**, or “No objective set by the scenario”.

### 1.5.4 Start or edit

Two buttons complete the summary:

- **Start simulation** creates the simulation. A loading screen is displayed, the map is framed on your forces, then the **Briefing** window opens. The simulation is **paused**: nothing moves until you start the clock, with the **Space** key or the **Start the clock** button in the briefing. If the scenario cannot start (a file the loader refuses, for instance), the home screen stays open and gives the reason: “The scenario could not start: …”.
- **Edit a copy** (built-in scenario) or **Edit** (one of your scenarios) opens the scenario in the editor. A built-in scenario is never modified: you work on a copy, saved in your folder. Volume 4 describes the editor.

:::conseil
The briefing contains a **Getting started** box that recalls the basic actions. Read it before starting the clock: you have plenty of time to prepare your orders while the simulation is paused. The **Missions…** button in the briefing opens the missions window directly.
:::

![The briefing of Raid over the Baltic: your forces, the weather, realism, your objectives and the Getting started box. At the bottom, the Missions… and Start the clock buttons.](img/briefing.webp)

The **Your forces** heading of the briefing counts your living units by nature: **air**, **surface**, **subsurface**, **land**. An aircraft parked or on ground alert counts as air, not land. Facilities (buildings, runways, fuel depots) are counted apart, on the **facilities** row. Only the rows that are not empty are shown.

### 1.5.5 Loading a save

**Load a save** (or **STORM › Load…**, **Ctrl+O**) opens the **Load a save** window: the list of your saves, with their name, date and size. Clicking a save resumes it and **replaces the current simulation**. To save, use **STORM › Save** or **Ctrl+S**; chapter 3 returns to this.

![The Load a save window: name, date and size of each save.](img/load.webp)

:::attention
Loading a save replaces the current simulation without further confirmation. Save first if you intend to come back to it.
:::

### 1.5.6 Tutorials

Tutorials are scenarios that guide you step by step: messages appear as the simulation runs to tell you what to do, and the simulation stops by itself at the key moments. They are gathered under the **Tutorials** tab of the home screen.

- The first one, **Air 1: Baltic air policing**, teaches you to scramble on alert, intercept, identify and escort Russian aircraft along Estonian airspace, without firing (appendix B).
- The air tutorials (TA-01 to TA-10, and their “prepared” variants) are supplied with STORM as files, with their English texts and their illustrated guides. **At each start, STORM copies them into your `Documents\STORM\scenarios` folder** (and `scenarios\i18n`): you have nothing to copy. Any file whose name begins with `tuto-` appears under the **Tutorials** tab rather than under **Yours**, sorted with the others in the order of their names (`tuto-ta-01…`, `tuto-ta-02…`).
- **A tutorial you modify is not overwritten** by an update of STORM: the new version only replaces the files you have not changed (STORM keeps the file `.storm-tutorials.toml` in the scenarios folder for this). To get the supplied version back, delete the modified file: STORM copies it again at the next start.

**The illustrated guide.** A tutorial may come with an illustrated guide: an HTML page with the same name as the scenario, placed beside it in your folder (`tuto-ta-05-frappe.toml` and `tuto-ta-05-frappe.html`, for instance). The briefing then shows an **Illustrated guide** button, which opens that page in your web browser. Always copy the two files together. The button does not appear for a scenario without a guide, nor for a built-in scenario.

![The home screen open on the Tutorials tab: the three tabs with their number of scenarios, the list of tutorials and the summary of the one chosen](img/home-tutorials.webp)

## 1.6 Conventions of this manual

### 1.6.1 Labels and menu paths

Interface labels are written in **bold**, as they appear on screen in the English interface. A menu path is written with the › sign, from the menu to the command: **Time › Automatic stops…** means “open the Time menu, then choose Automatic stops…”. The first menu in the bar is called **STORM**.

Folder and file names are written in `monospace font`.

### 1.6.2 Keys and mouse

Keys are written as they appear on the keyboard: **Space**, **Esc**, **F6**, **Ctrl+S**. A combination reads “hold down the first key, press the second”.

STORM offers two key sets, which can be chosen in the options: **Wargame**, the default set (function keys for windows, letters for orders, as in naval and air wargames), and **Original STORM**. The manual gives the keys of the **Wargame** set. If you have changed your shortcuts, the menus always show your own keys next to each command. Appendix A lists them all.

For the mouse, “click” means clicking with the left button; “right-click” and “double-click” are specified where needed. A **long press** consists of holding the button down without moving the mouse; it opens the radial menu (chapter 6).

### 1.6.3 Sides

**Blue** refers to your side, **red** to the opposing side. On the map, the symbols follow the usual convention: friendly, hostile, unknown. The map legend (**View › Legend**) shows them.

### 1.6.4 Units of measure and time

Values in this manual are given in mixed units, the default setting: distances in kilometres and metres, speeds in knots at sea and in the air, in km/h on land. Time is Zulu time (UTC), followed by the letter Z. If you choose other units or local time in the options, the screen follows your choice; the manual, however, does not change.

### 1.6.5 Cross-references and boxes

A cross-reference to another volume is written “see volume 2, chapter 4”. A cross-reference within this volume is written simply “chapter 5” or “section 5.3”.

Two kinds of box punctuate the text:

:::conseil
A **tip** gives a usage hint or a good habit to adopt.
:::

:::attention
A **caution** box flags an action that cannot be undone, or a common pitfall.
:::
