# 1. Designing a scenario

This volume is for those who write scenarios: for themselves, to prepare a study, or to let others play out a situation they have imagined. It describes the scenario editor built into STORM and STORM Editor, the dedicated editor installed with it (chapter 13), then the file they produce, table by table and key by key. The previous volumes explain what the units do (volume 2) and how the opposing AI thinks (volume 3); this one explains how to stage all of that.

The volume can be read in two ways. The designer in a hurry opens the editor, follows the tutorial in chapter 3 and comes back to chapter 2 when a tab proves stubborn. The methodical designer reads this chapter, then chapter 4 and the following ones, which describe the file itself: everything the editor can do is found there, and many settings exist only there.

| Chapter | Contents |
|---|---|
| 1. Designing a scenario | what a scenario is, design approach, conventions |
| 2. The scenario editor | screen-by-screen reference |
| 3. Tutorial | a complete scenario, from the blank page to the simulation |
| 4. The scenario file | general structure, header, reading rules |
| 5. Sides, units, formations, bases | the forces and their placement |
| 6. Missions | standing orders, flight plans, resupply, chaining |
| 7. Behaviour tables | air tactics and logistics, weapon employment, depth, mines and channels |
| 8. AI and doctrines | giving a side to the AI |
| 9. Events and triggers | the scripted events of the scenario |
| 10. Objectives, victory and score | what decides the outcome |
| 11. Environment | weather, space, GNSS, geopolitics and cyber |
| 12. Checks and error messages | what the loader says, good practice |
| 13. STORM Editor | the dedicated editor: frame, forces, missions and routes, events, with the mouse |
| Appendices | alphabetical key reference, complete annotated scenario, recipes |

## 1.1 What a STORM scenario is

### 1.1.1 A text file

A STORM scenario is a **text file in TOML format** (extension `.toml`). It describes the state of the theatre at the start of the simulation and the standing orders of each side: who is where, with what, under what orders, against which objectives, in what weather, and when the simulation stops. It contains no equipment performance: a scenario cites the platforms of the equipment database by their key (`dbs:aircraft:su-35s`, `dbs:surface:orkan`…) and the engine reads speeds, sensors, weapons and signatures from it.

The same file is read by the editor, by the home screen (which draws from it the summary shown to the right of the list) and by the engine when the simulation is launched. The editor saves it; you can also write or touch it up in any text editor, then reopen it in the STORM editor.

A scenario contains, in the order in which the engine builds it:

1. a **header**: name, description, start date and time (UTC), random seed;
2. an optional **end**: end time and stop conditions;
3. the background **weather** of the theatre, its areas and its fronts;
4. the **air bases**, with their munition stocks;
5. the named **routes**, followed by patrols and convoys;
6. the **units** and **formations** of both sides;
7. the air defence **batteries**, the **minefields** and their **channels**, the aircraft carriers' magazines;
8. the **command posts** and order delays;
9. the **objectives** of each side and the **missions** given by the scenario;
10. the **per-side settings**: weapon employment, air tactics and logistics, submarine depth;
11. the **planned targets** known from the start;
12. the sides given to the **AI**, with their initial intelligence;
13. **space** (satellites, GNSS and satellite jamming, space weapons rule);
14. **geopolitics**: escalation ladder, territories, gauges, events, cyber teams.

Only the header is required. A file that contains nothing but `[scenario]` loads: it gives an empty theatre, with no unit and no objective.

### 1.1.2 What the scenario does not set

Several things are a matter for the player or the software, not the scenario:

| Setting | Where it is decided | Effect on the scenario |
|---|---|---|
| Equipment performance | equipment database | the scenario chooses the platforms and their stores, never their performance |
| NATO and Russia doctrines | built into the software (volume 3, chapter 6) | the scenario chooses a doctrine, it does not modify it |
| Space domain | player's Options | the scenario can turn it off (`[space] enabled = false`), not impose it on a player who has turned it off |
| Geopolitics | player's Options | the `[geopolitics]` section only acts if the option is on |
| Order delays | scenario, then player's Options | the player can override the scenario's setting |
| Maximum duration | player's Options | only applies to a scenario with no end at all |

:::attention
A scenario that relies on geopolitics (reinforcements triggered by an event, an end on a gauge) plays differently if the player has turned the option off: the whole `[geopolitics]` section is then ignored, reinforcements included, which are present from the start. Say so in the scenario description.
:::

### 1.1.3 The player's side

The player always commands the **blue** side. The red side is either **scripted** (it carries out the orders written in the scenario: destinations, routes, delayed starts, missions; without orders, a red unit stays where it is and defends itself through its reflexes), or commanded by the **AI**. The blue side can also be given to the AI: the simulation is then watched as a spectator (volume 3, 8.9).

A classic duel scenario therefore takes the form: blue to the player, red to the AI. A training scenario can keep a scripted red, which is more predictable. A study scenario gives both sides to the AI.

## 1.2 The design approach

A good scenario is rarely born from a list of equipment. It is born from a **question**: “can a flight of F-16s hold the Gulf of Gdańsk against two Su-35Ss coming from Kaliningrad?”, “what is a raid by uncrewed surface vessels worth against a fleet at anchor, at night?”. The approach that follows starts from that question and takes it all the way to the trial.

### 1.2.1 The intent

Write in two or three sentences what the player must experience and decide. These sentences become the scenario's **description** (shown on the home screen and at the briefing); they also guide every later choice. A clear intent answers three questions:

- **Whom** does the player command, and against whom?
- **What** must they achieve, and what stands in their way?
- **What dilemma** must they resolve (risk their aircraft to protect a ship, engage early or wait for reinforcements, strike a defended objective or bypass it)?

A scenario without a dilemma boils down to a demonstration; that is sometimes the aim, but you need to know it.

### 1.2.2 The theatre, the date and the time

The theatre sets the geography: distances, coasts, sea floor, terrain. The **date** and **time** set the light (sun and moon), the season, the sea temperature and the state of the ground. The same situation plays very differently at noon in June and at 2 in the morning in November: optical and infrared sensors, visibility and the use of helicopters depend on it.

A few landmarks:

- the scenario time is in **UTC**: over the Baltic, add 1 h in winter and 2 h in summer for local time in Poland, 2 h all year round for Kaliningrad;
- an attack at dawn (about one hour before sunrise) puts both sides on an equal footing for light at the moment of contact;
- distances drive the pace: a fighter covers 100 km in 7 to 8 minutes, a ship in 3 to 4 hours, an armoured column in 2 to 3 hours by road.

Terrain, road and sea-floor data depend on the geographic packs installed; without them, the map has only a coarse coastline and the depths are estimated.

### 1.2.3 The forces

Next choose each side's forces, **starting from the missions** and not from the catalogue: what does the side need to fulfil its objectives, and what does the opponent need to prevent it? A coherent force includes its support: aircraft without a base have nowhere to land; a combat air patrol without an early warning aircraft sees late; a strike without escort facing enemy fighters is held back by a cautious AI (volume 3, 8.8).

There are three main ways of placing forces:

| Means | For | Advantage |
|---|---|---|
| **Unit** (`[[unit]]`) | one aircraft, ship or vehicle, or several identical ones (`count`) | full control: stores, emissions, rules of engagement, orders |
| **Formation** (`[[formation]]`) | a company, battery, squadron or naval group from the database | real organisation in one go, vehicles lined up behind the head |
| **Group template** (editor) | a group that you reuse from one scenario to another | placed with one click in all your scenarios |

On the ground, the AI only manoeuvres **formations**: an isolated land unit keeps its reflexes but receives no land mission from the AI (volume 3, 8.2). So place the land forces of an AI side in formations.

### 1.2.4 The objectives

The objectives say what each side must achieve; they decide the score and the winner (chapter 10) and, for an AI side, **its whole plan**: with no objective in the current phase, the AI creates no mission. There are seven types: hold, take, deny, destroy, neutralise, protect, endure. Give some to each side, with **values** that state their relative importance, and think about **phases** if the scenario must unfold in sequence (take a bridge, then exploit beyond it).

An objective is judged on the real state of the world: it must therefore be **achievable** and **verifiable**. “Holding” an area empty of enemies is won in advance; “destroying” ships beyond the range of your weapons is lost in advance. The ten-minute trial and a few complete simulations soon show it.

### 1.2.5 Command and the AI

Decide who commands each side then, for an AI side, its **doctrine** (NATO or Russia), its **profile** (cautious, aggressive, methodical, opportunist) and its **difficulty** (recruit, veteran, expert). Volume 3 describes the effect of each setting; remember here that difficulty sets the quality of decisions, never the performance of units, and that the cautious profile is the default setting.

The **initial intelligence** (`[[ai.intel]]`) states what the AI believes it knows about the enemy before first contact; it is the finest lever for steering its first hours without giving it an advantage.

### 1.2.6 Balance

A balanced scenario is not a symmetrical scenario. Balance is born from asymmetry: the weaker side has the terrain, the initiative, surprise or more modest objectives. The levers, from the gentlest to the most brutal:

1. the value and order of the objectives (where each side puts its effort);
2. the date and time (night favours whoever can see in the dark);
3. the AI's initial intelligence;
4. the rules of engagement and the starting escalation level;
5. order delays and command posts;
6. the AI's profile and difficulty;
7. the composition of the forces.

Do not compensate for a low difficulty with extra assets: a recruit AI given twice the forces does not play like an expert AI (volume 3, 8.8.2).

### 1.2.7 The trial

No scenario is right first time. The editor offers three levels of trial, from the quickest to the most complete:

1. the **live checks**, which reread the scenario at every change and flag inconsistencies (2.12);
2. the **10-minute test**, which plays the first minutes separately with several seeds and shows losses, shots, motionless units and tracks (2.14);
3. the **complete simulation**, launched from the File tab, preferably several times with different seeds.

An outcome that changes completely from one seed to another signals a fragile scenario: a single lucky shot decides everything. Then increase redundancy (two patrols rather than one) or spread the objectives.

## 1.3 Editor or file?

The editor covers the essentials: header, weather and fronts, space, end, units and formations, bases and stocks, routes, minefields, jamming zones, objectives, missions and their links, coordination groups, command of the sides, order delays, air logistics of the sides. It checks, measures and tests.

Other settings can only be written in the file. The editor **keeps** them when it opens and then resaves a file (it only loses the comments):

| Setting | Table or key | Chapter |
|---|---|---|
| AI initial intelligence | `[[ai.intel]]` | 8 |
| Air defence batteries | `[[battery]]` | 5 |
| Command post, reflexes of a side | `[[command]]`: `post`, `reflexes` | 5 |
| Planned targets | `[[planned_target]]` | 5 |
| Platforms targeted by a “destroy” objective | `[[objective]]`: `platforms` | 10 |
| Waypoints of an air mission | `[[mission.waypoints]]` | 6 |
| Relief from the base, mission by mission | `[[mission]]`: `relief_pool` | 6 |
| Embarked aircraft, aircraft carrier magazine | `[[unit]]`: `ship`, `stock` | 5 |
| Facing of a unit, nation of a single unit | `[[unit]]`: `heading`, `nation` | 5 |
| Vehicle replacement, nation, emissions of a formation | `[[formation]]`: `replace`, `nation`, `emcon` | 5 |
| Minefield options, channels | `ship_count`, `moored_depth_m`, `own_risk`, `[[mine_channel]]` | 7 |
| Weapon employment, air tactics, depth | `[[weapon_doctrine]]`, `[[air_tactics]]`, `[[sub_reflex]]` | 7 |
| Ammunition economy, air game rules | `[[ammo_economy]]`, `[[air_tactics]]`: `radar_battery`, `plan_first` | 7 |
| Zones of engagement | `[[roe_zone]]` | 7 |
| Weather changes over time | steps beyond the first, `cloud_top_m`, `cell_km` | 11 |
| Satellites added or removed, reference point, space weapons | `[space]`: `side`, `area`, `roe` | 11 |
| Geopolitics, events, cyber | `[geopolitics]` | 9, 11 |
| Scenario events: trigger, conditions, actions | `[[event]]` | 9 |

The safest method combines the two: build the scenario in the editor, save, add in the file what the editor does not set, then reopen it in the editor to check and test.

:::attention
The editor rewrites the whole file at every save: **comments** (lines starting with `#`) written by hand **are lost**, and the order of the tables is the editor's. Keep an annotated copy of your hand-written files, or from then on only touch them as text.
:::

## 1.4 Conventions of this volume

### 1.4.1 File units

The file speaks the language of an operation order, and the loader converts everything into SI units for the engine:

| Quantity | Unit in the file | Example key |
|---|---|---|
| Position | decimal degrees, latitude then longitude | `lat = 54.53`, `goto = [54.65, 19.17]` |
| Direction | degrees, from 0 to 360, counted from north towards east | `heading`, `wind_from`, `drift_to` |
| Altitude, depth, height | metres | `alt_m`, `depth_m`, `cloud_base_m`, `elevation_m`; `alt` in a mission |
| Distance, radius | kilometres | `radius_km`, `visibility_km`, `error_km` |
| Channel width | metres | `width_m` |
| Speed | knots | `speed_kt`, `wind_kt`, `drift_kt` |
| Delay, relative time | minutes from the start | `delay_min`, `until_min`, `tot_min`, `at_min` |
| Long duration | hours | `hours`, `quiet_hours`, `at_h`, `delay_h` |
| Absolute time | UTC, `YYYY-MM-DDTHH:MM:SSZ` | `start`, `at` |
| Temperature | degrees Celsius | `temperature_c` |
| Precipitation | millimetres per hour | `precip_mm_h` |
| Fraction | 0 to 1 | `cloud_cover`, `showers` |
| Percentage | 0 to 100 | `attrition_pct`, `range_pct` |

In the reference tables, the “Unit” column gives the unit used in the file.

:::attention
Two exceptions to the latitude-then-longitude order: the territory polygons of geopolitics (`[[geopolitics.side]] polygon`) are written **[longitude, latitude]**, and the `[geopolitics] area` box is written **[west, south, east, north]**. All other positions in the file are [latitude, longitude] pairs.
:::

### 1.4.2 Values in French or in English

The values of closed lists (objective and mission types, doctrine, profile, side…) can most often be written in either French or English: `kind = "tenir"` or `kind = "hold"`, `doctrine = "russie"` or `"russia"`. The editor writes the French values. The tables in this volume give all the accepted forms; when a form is missing (for example `rouge` for a unit's side), the loader does not accept it.

### 1.4.3 Names

Names (units, bases, routes, missions, objectives) are free and serve as **references**: a mission cites its units by name, a unit cites its base and its route by name. References are **exact**, capitals, accents and spaces included. A unit with `count = 3` named “Sokol” gives three units “Sokol 1”, “Sokol 2”, “Sokol 3”: these are the names under which they are cited elsewhere.

### 1.4.4 The cards

Each table of the file is summarised by a card:

:::fiche Example card
**Role**: what the table does.
**Required keys**: those without which the loader refuses the table.
**Optional keys**: the others.
**Defaults**: the values taken when an optional key is missing.
**Checks**: what the loader checks, with its messages.
**See also**: the related chapters.
:::

The loader's messages are quoted as it writes them, in English. Those of the editor are quoted in the interface language.

## 1.5 Where scenarios live

The editor saves scenarios in the **scenarios folder**, `Documents\STORM\scenarios` under Windows (the environment variable `STORM_SCENARIOS` points to another one). The editor's File tab shows its path. The home screen lists these files below the built-in scenarios; the editor can only open a file that is in this folder.

The **built-in scenarios** are supplied with STORM; they cannot be modified. “Edit a copy”, on the home screen, or “Start from a scenario…”, in the editor, opens a copy of one (a file whose name ends in `-copie.toml`), which you save in your folder. The built-in scenarios are annotated and show most of the possibilities: appendix B annotates one in detail.

**Translation.** A scenario can be accompanied by a translation file of the same name, placed in an `i18n` subfolder of the scenarios folder (`scenarios\i18n\mon-scenario.toml`). Each section carries a language code; each line pairs a text of the scenario (name, description, name of a unit, mission or objective) with its translation:

```
[en]
"Tutoriel — Golfe de Gdańsk" = "Tutorial — Gulf of Gdańsk"
"Protéger l'Orkan" = "Protect the Orkan"
```

Texts absent from the file are shown as they are written in the scenario.
