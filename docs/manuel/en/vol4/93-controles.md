# 12. Checks, error messages and good practice

A scenario goes through several checks before it is played: reading the file, the loader building the world, the editor's live checks and the ten-minute test. This chapter explains what each one checks, how to read the messages, what nobody checks, and gathers good design practice.

## 12.1 Check stages

| Stage | When | What it checks | Where to read the result |
|---|---|---|---|
| Reading | opening in the editor, summary on the home screen, launch | TOML syntax, known keys, required keys, types | `scenario: …` message |
| Building | Check, live check, test, launch | references, accepted values, bounds, consistency with the equipment database | loader message |
| Editor checks | at each change | inconsistencies and omissions (unit without a platform, mission without units…) | badge and list in the header (2.12) |
| Ten-minute test | on demand | actual behaviour: losses, shots, motionless units, crashes | test frame (2.14) |

Building stops at the **first error**: correct it, then run the check again to see the next one. The building order is that of paragraph 1.1.1: header and end, weather, routes, formations, units, batteries, bases and stocks, minefields, channels, magazines, command, objectives, missions and their links, coordination groups, per-side settings, planned targets, AI, space, geopolitics.

:::attention
The editor's check and its live checks build the scenario **without space or geopolitics**. Errors in `[space]` and `[geopolitics]` only appear in the ten-minute test (geopolitics always, space if `enabled = true`) and when the simulation is launched with the corresponding options. Always test a scenario that contains these sections.
:::

## 12.2 Reading a loader message

Loader messages are in English. Almost all follow the same form: **the element at fault, its name, a colon, the problem**, and often, in brackets, the accepted values.

```
mission Escorte frappe: lead must name an earlier mission
unit Sokol: no base "Chkalovks"
weapon_doctrine: range_pct 20 (30 to 100)
ai: unknown profile "agresif" (agressif, prudent, methodique, opportuniste)
```

The name given is that of the line in the file (`unit Sokol`), not the numbered name of a unit of a group. Faulty values are in straight quotation marks, which reveals stray spaces (`"Sokol "`).

### 12.2.1 Reading errors

Reading errors begin with `scenario:`; the text that follows comes from the TOML reader and gives the line and column at fault. The most frequent:

| Error | Usual cause |
|---|---|
| unknown key (*unknown field*), followed by the expected keys | typing error in a key name, or key placed in the wrong table (a `[[unit]]` key written after a `[[base]]`) |
| missing key (*missing field*) | required key forgotten: `start` of the header, `side` of a mission, `step` of a weather zone |
| unexpected type (*invalid type*) | quotation marks around a number (`count = "2"`), decimal number for an integer key (`count = 2.0`), number without square brackets for a position (`goto = 55.5`) |
| table defined twice | two `[scenario]`, two `[end]` or two `[weather]` |
| syntax | unclosed quotation mark, missing comma in a list, brace of an inline table split over two lines |

:::conseil
An inline table (`zone = { … }`) must fit on **a single line**. For a long polygon zone, prefer the `[objective.zone]` or `[mission.zone]` sub-table, where the `polygon` list can spread over several lines.
:::

### 12.2.2 Where to find each message

Each card in chapters 5 to 11 ends with the list of its messages:

| Message family | Begins with | Section |
|---|---|---|
| Unreadable time | `bad UTC time` | 4.4, 10.6 |
| Units | `unit …:` or the name of the platform | 5.2.8 |
| Formations | `formation …:` | 5.3.5 |
| Bases and routes | `base …:`, `route …:` | 5.5, 5.6 |
| Batteries, command, planned targets | `battery …:`, `command:`, `planned_target:` | 5.7 to 5.9 |
| Missions, waypoints | `mission …:` | 6.9 |
| Coordination groups | `coord_group …:` | 6.7.2 |
| Weapon employment, tactics, depth, logistics | `weapon_doctrine:`, `air_tactics:`, `sub_reflex:`, `air_logistics:` | 7.1 to 7.4 |
| Minefields, channels | `minefield:`, `mine_channel:`, `channel:` | 7.5, 7.6 |
| AI | `ai:`, `ai intel:` | 8.1, 8.2 |
| Events | `geopolitics: event …:` | 9.4 |
| Objectives, end | `objective …:`, `end:` | 10.6 |
| Weather | `precip`, `weather zone …:`, `weather front …:` | 11.1 |
| Space, jamming | `space:` | 11.2.5 |
| Geopolitics | `geopolitics:` | 11.4.4 |

## 12.3 Warnings

Some inconsistencies do not make loading fail: the loader corrects them and warns. The editor displays them under Check; during the simulation, they go to the diagnostic log.

| Warning | Correction applied |
|---|---|
| “Formation {name}: {country} does not use {platform} (nations: {list}); its vehicles take the side's most present nation.” | the vehicles concerned take the side's most represented nation (5.3.4) |

The editor adds, under Check, the list of aircraft without a home base: “Aircraft with no home base, which cannot return when short of fuel: {list}. Give them a base.” This is not an error (a drone or an aircraft that is not meant to return can do without one), but it is almost always an oversight.

## 12.4 What nobody checks

The loader refuses many errors, but lets others through, which give a scenario that can be played but is wrong. Here they are, with the means of spotting them.

| Situation | Effect | How to spot it |
|---|---|---|
| zone without a radius, or polygon of fewer than three points | zone of zero radius, or centred on 0°, 0° | the editor's map draws the zones |
| “deny” objective without `domains` | objective always achieved | review the objective in the Objectives tab |
| objective of negative value, or of phase 0 | inverted score; objective never pursued by the AI | review the values |
| `min_launch` greater than the number of aircraft of the mission | the mission never leaves | editor checks |
| a unit's `delay_min` without a departure order | no effect | ten-minute test: the unit does not move |
| negative `delay_min` | counted as 0 | — |
| `drift_to` without `drift_kt` (or the reverse) | the zone does not drift | timeline and map during the simulation |
| `loadout` given with `stores` | `loadout` ignored | the editor's unit card |
| waypoints or air logistics on a resupply mission | ignored | — |
| two missions with the same name in a side | references go to the last one | editor checks (links) |
| two units with the same name | references go to the last one | editor checks (“name already taken”) |
| two `[[ai]]` for a side | the second replaces the first | review the file |
| several `delays` in `[[command]]` | the last one prevails | Command tab |
| two `[[weapon_doctrine]]` for the same side and the same domain | the second replaces the first entirely | review the file |
| coordination group without a mission | no effect | editor checks |
| misspelt country code in `remove` | no effect | territory map during the simulation |
| geopolitics reinforcements, option disabled | reinforcements present from the start | scenario description |
| “hold” or “deny” objective and end on decided objectives | the end on objectives never triggers for this side | review the end (10.4) |

## 12.5 Good practice

### 12.5.1 Building

- **Start from a model.** A built-in scenario close to your idea, opened as a copy, shows a structure that works. Empty it, keep the framework.
- **Start small.** A dozen units, one objective per side, an end. Test, then flesh it out. A scenario that does not work with ten units will not work with a thousand.
- **Bases first.** Write the bases, the routes and the resupply missions before the units that cite them, and the carrier ships before their aircraft.
- **Formations for land.** The land forces of an AI side in formations, placed according to their role: in the zone of a “hold” objective to defend, away from it to attack (volume 3, 8.2).
- **Keys rather than names.** Cite platforms, weapons and formations by their `dbs:` key: it does not change when a name is corrected in the database.

### 12.5.2 Naming

- Give **meaningful, unique names**: call sign for aircraft (“Sokol”, “Jastrząb”), given name for ships, designation for sites (“PC de la flotte”, “Batterie S-400”).
- Avoid ending a name with a number (“Patrouille 2”) if the unit has a `count` greater than 1: its members would be called “Patrouille 2 1”, “Patrouille 2 2”.
- Name missions and objectives as they would be read in the briefing: “Frappe PC”, “Protéger les navires de débarquement”.

### 12.5.3 Writing the file by hand

- Keep a **commented source file** for your hand-written scenarios, and a copy before each pass through the editor, which erases comments.
- Group the file by side, then by domain, with a comment line at the head of each block, as in the built-in scenarios.
- Write `blue` and `red`, never `bleu` and `rouge`: they are accepted everywhere.
- After a change by hand, **reopen** the scenario in the editor: it checks and draws everything.

### 12.5.4 Testing

- Run the **ten-minute test** after each important step, with at least five draws. A unit “that has not moved” indicates an unreachable destination (a ship sent ashore, a vehicle sent out to sea).
- Tick **AI plays my side** to see how your side behaves without you, and whether the opponent has enough to do.
- Then play **the complete simulation** at least twice with different seeds. An outcome that changes completely from one seed to another indicates a fragile scenario.
- If the scenario contains `[space]` or `[geopolitics]`, launch it with the corresponding options active.

### 12.5.5 Describing

- The **description** (two or three sentences) states the situation, what is at stake and the opponent. It is displayed on the home screen and in the briefing.
- Say what the scenario assumes: required options (space, geopolitics), duration, difficulty.
- If you share the scenario with players of another language, add a translation file in `scenarios\i18n` (1.5).

## 12.6 Troubleshooting

| Symptom | Probable cause | Remedy |
|---|---|---|
| On the home screen, the scenario only shows an error message | reading error: the summary cannot be built | read the `scenario:` message displayed, correct the file |
| The scenario does not appear on the home screen | file outside the scenarios folder, or without the `.toml` extension | move it into the scenarios folder (1.5) |
| Aircraft start airborne instead of leaving from their base | they have a position (`lat`, `lon`) in addition to their base | remove `lat` and `lon` (3.8) |
| Aircraft do not take off | neither order nor mission; mission waiting for a chained mission; launch threshold unreachable | give a patrol, a destination or a mission; check the links and `min_launch` |
| A ship stays motionless | destination ashore, or behind a coast; no order | ten-minute test; move the destination |
| The AI does nothing | no objective in its current phase | give objectives (volume 3, 8.3) |
| A second wave leaves from the start | delay set on a unit without an order; geopolitics reinforcement with the option disabled | add a departure order; delayed mission (9.5) |
| The simulation never ends before the limit set in the Options | no end, or end on objectives with “hold” or “deny” objectives | add `hours` or `at` |
| The verdict is always a draw | objectives missing or of values too low on one side | balance the values (10.5) |
| A minefield holds fewer mines than requested | little water of the right depth in the circle | enlarge the radius, move the centre |
| An error appears at launch but not under Check | error in `[space]` or `[geopolitics]` | ten-minute test, or review these sections (11.2.5, 11.4.4) |
