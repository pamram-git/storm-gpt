# Appendix A. Alphabetical reference of keys

This appendix lists every key that the loader accepts in a scenario file: 348 lines, one per key and table (tables with the same keys share a line), aliases included, spread across the tables and sub-tables. A key missing from this list is rejected on loading (4.3.1).

## A.1 How to read this appendix

The keys are in alphabetical order; a key that exists in several tables (`name`, `side`, `lat`…) has one row per table.

- **Table**: the table in which the key is written, in single brackets for a single table, double brackets for an array of tables. Lists of `{ weapon, count }` (stocks, stores, loads) appear as arrays: `[[base.stock]]`, `[[unit.stores]]`, `[[unit.stock]]`, `[[mission.load]]`.
- **Type**: string, integer, number (integer or decimal), boolean, list, pair [lat, lon], table.
- **Unit**: the unit in the file, then, after the arrow, the SI unit into which the loader converts it for the engine (° → rad: degrees converted to radians; kt → m/s; km → m; min → s; h → s; % → fraction). A single unit means that it is already the engine's unit (m, °C, mm/h, fraction).
- **Default**: the value taken when the key is missing; “required” if the loader rejects its absence; “—” if absence simply means that the setting is not made.
- **§**: the section of the volume that describes the key.

## A.2 The tables

| Table | Form | § | | Table | Form | § |
|---|---|---|---|---|---|---|
| `[scenario]` | single, required | 4.4 | | `[[mission]]` | array | 6.2 |
| `[end]` | single | 10.4 | | `[mission.zone]`, `[mission.fallback]` | sub-table | 6.2.3 |
| `[weather]` | single | 11.1.1 | | `[[mission.load]]` | sub-array | 6.5 |
| `[[weather.zone]]` | sub-array | 11.1.2 | | `[[mission.waypoints]]` | sub-array | 6.4 |
| `[[weather.front]]` | sub-array | 11.1.3 | | `[[coord_group]]` | array | 6.7.2 |
| `[[weather.zone.step]]`, `[[weather.front.step]]` | sub-array | 11.1.4 | | `[[planned_target]]` | array | 5.9 |
| `[[base]]`, `[[base.stock]]` | array | 5.5 | | `[[minefield]]` | array | 7.5 |
| `[[route]]` | array | 5.6 | | `[[mine_channel]]` | array | 7.6 |
| `[[unit]]` | array | 5.2 | | `[space]` | single | 11.2 |
| `[[unit.stores]]`, `[[unit.stock]]` | sub-array | 5.2.6, 5.2.7 | | `[[space.side]]` | sub-array | 11.2.1 |
| `[[formation]]` | array | 5.3 | | `[[space.gnss_zone]]`, `[[space.satcom_zone]]` | sub-array | 11.3 |
| `[[battery]]` | array | 5.7 | | `[geopolitics]` | single | 11.4 |
| `[[command]]` | array | 5.8 | | `[[geopolitics.side]]` | sub-array | 11.4.2 |
| `[[ai]]`, `[[ai.intel]]` | array | 8.1, 8.2 | | `[[geopolitics.event]]` | sub-array | 9.1 |
| `[[objective]]` | array | 10.2 | | `[[weapon_doctrine]]`, `[[air_tactics]]` | array | 7.1, 7.2 |
| `[[event]]`, `[[event.condition]]` | array | 9.5 | | `[event.trigger]`, `[event.message]`, `[event.roe]` | sub-table | 9.5 |
| `[[roe_zone]]` | array | 7.7 | | `[[fire_reserve]]`, `[[ammo_economy]]` | array | 7.8, 7.9 |
| `[briefing]`, `[briefing.blue]`, `[briefing.red]` | single | 4.4.1 | | | | |
| `[objective.zone]` | sub-table | 6.2.3 | | `[[air_logistics]]`, `[[sub_reflex]]` | array | 7.3, 7.4 |

## A.3 Keys from A to Z

### A

| Key | Table | Type | Unit (file → engine) | Default | Role | § |
|---|---|---|---|---|---|---|
| `aar` | `[[air_logistics]]` | boolean | — | `true` | air-to-air refuelling | 7.3 |
| `above` | `[[geopolitics.event]]` | number 0–100 | points | — | upper threshold | 9.1 |
| `activate` | `[[event]]` | list of names | — | — | action: missions activated | 9.5.2 |
| `add` | `[[geopolitics.side]]` | list of ISO codes | — | — | countries added to the territory | 11.4.2 |
| `add` | `[[space.side]]` | list of keys | `dbs:satellite:` | — | systems given to the side | 11.2.1 |
| `after` | `[[mission]]` | string | — | — | awaited mission | 6.2 |
| `after_delay_min` | `[[mission]]` | number | min → s | 0 | delay after the condition | 6.2 |
| `after_min` | `[event.trigger]`, `[[event.condition]]` | number | min → s | — | `time`: minutes after the start | 9.5.1 |
| `after_on` | `[[mission]]` | string | — | `done` | condition: `done`, `failed`, `ended` | 6.2 |
| `ahead_km` | `[[weather.front]]` | number | km → m | depends on type | band ahead of the line | 11.1.3 |
| `airdrop_at` | `[[unit]]` | [lat, lon] | ° → rad | — | carrying aircraft: drops its units when passing the point | 5.2.9 |
| `alert` (alias `alerte`) | `[[unit]]` | boolean | — | `false` | based aircraft on ground alert: takes off as soon as it is given an order | 5.2.3 |
| `allowed` | `[[objective]]` | integer ≥ 0 | units | 0 | “deny”: tolerance, enemy units accepted in the zone | 10.2 |
| `alt` | `[[mission]]` | number | m | 6,000 | altitude of air missions (also `alt_m`, not both) | 6.2 |
| `alt_m` | `[[mission]]` | number | m | 6,000 | altitude of air missions: alias of `alt`, which is the form to write | 6.2 |
| `alt_m` | `[[formation]]` | number | m | 6,000 | squadron in flight: altitude | 5.3 |
| `alt_m` | `[[mission.waypoints]]` | number | m | mission altitude | altitude of the leg | 6.4 |
| `alt_m` | `[[unit]]` | number | m | 6,000 | flight altitude | 5.2 |
| `area` | `[geopolitics]` | [west, south, east, north] | ° → rad | units' frame, enlarged | frame of the territories (old form; prefer `bounds`) | 11.4 |
| `area` | `[space]` | [lat, lon] | ° → rad | centre of the units | reference point for passes | 11.2 |
| `at` | `[end]` | UTC string | `YYYY-MM-DDTHH:MM:SSZ` | — | end time | 10.4 |
| `at` | `[event.trigger]`, `[[event.condition]]` | UTC string | `YYYY-MM-DDTHH:MM:SSZ` | — | `time`: time | 9.5.1 |
| `at_h` | `[[geopolitics.event]]` | number | h → s | — | trigger: time | 9.1 |
| `at_min` | `[[weather.front.step]]` | number | min → s | required | time of the step after the start | 11.1.4 |
| `at_min` | `[[weather.zone.step]]` | number | min → s | required | time of the step after the start | 11.1.4 |
| `attrition_domains` | `[end]` | list | — | all units | domains counted for losses | 10.4 |
| `attrition_pct` | `[end]` | number | % → fraction | — | end on losses | 10.4 |
| `auto_loadout` | `[[mission]]` | boolean | — | side setting | automatic loadout | 6.2 |
| `axis` | `[[mission]]` | two points [lat, lon] | ° → rad | — | electronic support: axis of the racetrack, instead of `zone` (at least 10 km) | 6.3.4 |

### B

| Key | Table | Type | Unit (file → engine) | Default | Role | § |
|---|---|---|---|---|---|---|
| `base` | `[[formation]]` | string | — | — | squadron: base where it waits | 5.3 |
| `base` | `[[unit]]` | string | — | — | home base of an aircraft | 5.2 |
| `behind_km` | `[[weather.front]]` | number | km → m | depends on type | band behind the line | 11.1.3 |
| `below` | `[[geopolitics.event]]` | number 0–100 | points | — | lower threshold | 9.1 |
| `bounds` | `[geopolitics]` | table `{ south, west, north, east }` | ° → rad | units' frame, enlarged | frame of the territories, named sides (not with `area`) | 11.4 |

### C

| Key | Table | Type | Unit (file → engine) | Default | Role | § |
|---|---|---|---|---|---|---|
| `cancel` | `[[event]]` | list of names | — | — | action: missions cancelled | 9.5.2 |
| `cancel_with` | `[[mission]]` | string | — | — | linked cancellation | 6.2 |
| `cell_km` | `[[weather.front]]` | number | km → m | 25 | size of shower cells | 11.1.3 |
| `cell_km` | `[[weather.zone]]` | number | km → m | 25 | size of shower cells | 11.1.2 |
| `center` | `[[space.gnss_zone]]` | [lat, lon] | ° → rad | required | centre | 11.3.1 |
| `center` | `[[space.satcom_zone]]` | [lat, lon] | ° → rad | required | centre | 11.3.2 |
| `change` | `[[geopolitics.event]]` | table of gauges | points | — | effect: change in gauges | 9.1 |
| `channel` | `[[mission]]` | list of [lat, lon] | ° → rad | — | mine clearance: centre line of the channel (at least 2 points), instead of `zone` | 6.6.2 |
| `channel_width_m` | `[[mission]]` | number | m | required with `channel` | mine clearance: channel width (100 to 20,000) | 6.6.2 |
| `cloud_base_m` | `[weather]` | number | m | 3,000 | cloud base | 11.1.1 |
| `cloud_base_m` | `[[weather.front.step]]` | number | m | previous step | cloud base | 11.1.4 |
| `cloud_base_m` | `[[weather.zone.step]]` | number | m | previous step | cloud base | 11.1.4 |
| `cloud_cover` | `[weather]` | number | fraction 0–1 | 0 | share of the sky covered | 11.1.1 |
| `cloud_cover` | `[[weather.front.step]]` | number | fraction 0–1 | previous step | share of the sky covered | 11.1.4 |
| `cloud_cover` | `[[weather.zone.step]]` | number | fraction 0–1 | previous step | share of the sky covered | 11.1.4 |
| `cloud_top_m` | `[weather]` | number | m | 3,000 | cloud top | 11.1.1 |
| `cloud_top_m` | `[[weather.front.step]]` | number | m | previous step | cloud top | 11.1.4 |
| `cloud_top_m` | `[[weather.zone.step]]` | number | m | previous step | cloud top | 11.1.4 |
| `cohesion` | `[[geopolitics.side]]` | number 0–100 | points | 70 | cohesion at the start | 11.4.2 |
| `condition` | `[[event]]` | array | — | none | additional conditions (`[[event.condition]]`) | 9.5.1 |
| `continuous` | `[[mission]]` | boolean | — | side setting | continuous patrol | 6.2 |
| `coord` | `[[mission]]` | string | — | — | coordination group | 6.2 |
| `count` | `[[ai.intel]]` | integer | — | 1 | estimated units | 8.2 |
| `count` | `[[base.stock]]` | integer | — | required | number | 5.5 |
| `count` | `[event.trigger]`, `[[event.condition]]` | integer | — | all (`units_lost`), 1 (others) | number of units lost or present | 9.5.1 |
| `count` | `[[minefield]]` | integer | — | required | number of mines | 7.5 |
| `count` | `[[mission]]` | integer | — | required (mine laying) | mine laying: number of mines (1 to 10,000; also `mines`) | 6.6.1 |
| `count` | `[[mission.load]]` | integer | — | required | number | 6.5 |
| `count` | `[[unit]]` | integer | — | 1 | number of identical units | 5.2 |
| `count` | `[[unit.stock]]` | integer | — | required | number | 5.2.7 |
| `count` | `[[unit.stores]]` | integer | — | required | number | 5.2.6 |
| `cp` | `[[battery]]` | string | — | — | fire control post (unit name) | 5.7 |
| `crank` | `[[air_tactics]]` | boolean | — | `true` | fire then crank away | 7.2 |
| `cyber` | `[geopolitics]` | table of sides | teams 0–10 | 2 per side | cyber teams | 11.4 |

### D

| Key | Table | Type | Unit (file → engine) | Default | Role | § |
|---|---|---|---|---|---|---|
| `delay_h` | `[geopolitics]` | number | h → s | 2 | political delay | 11.4 |
| `delay_min` | `[[formation]]` | number | min → s | 0 | delay before departing towards `goto` | 5.3 |
| `delay_min` | `[[mission]]` | number | min → s | 0 | delay before units are assigned | 6.2 |
| `delay_min` | `[[unit]]` | number | min → s | 0 | delay before departure orders | 5.2 |
| `delays` | `[[command]]` | string | — | `none` | order delays: `none`, `simplified`, `realistic` | 5.8 |
| `depth` | `[[sub_reflex]]` | boolean | — | required | depth reflex active or not | 7.4 |
| `depth_m` | `[[mission]]` | number | m | 2,000 | screen: depth watched on either side of the line (0 to 20,000) | 6.2 |
| `depth_m` | `[[unit]]` | number | m | 50 | depth of a submarine | 5.2 |
| `description` | `[scenario]` | string | — | empty | situation shown on the home screen and in the briefing | 4.4 |
| `destination` | `[[mission]]` | point `{ lat, lon }` | ° → rad | required (convoy) | convoy: destination | 6.6.3 |
| `difficulty` | `[[ai]]` | string | — | `veteran` | `recrue`, `veteran`, `expert` | 8.1 |
| `disembark_at` | `[[unit]]` | [lat, lon] | ° → rad | — | carrier: sets its units down at this point of its route | 5.2.9 |
| `doctrine` | `[[ai]]` | string | — | required | `otan` or `russie` | 8.1 |
| `domain` | `[[ai.intel]]` | string | — | required | `air`, `surface`, `sous-marin`, `terre` | 8.2 |
| `domain` | `[[weapon_doctrine]]` | string | — | required | `air`, `surface`, `land` (`terre`, `sol`), `subsurface` (`sous-marin`) | 7.1 |
| `domains` | `[event.trigger]`, `[[event.condition]]` | list | — | every domain | `side_losses`, `zone_entered`: domains counted | 9.5.1 |
| `domains` | `[[mission]]` | list | — | surface and land | strike: targeted domains | 6.2 |
| `domains` | `[[objective]]` | list | — | every domain | “deny”: domains | 10.2 |
| `domains` | `[[ai]]` | list of names | — | all | components entrusted to the AI: `air`, `sea`, `land` | 8.1 |
| `drift_kt` | `[[weather.front]]` | number | kt → m/s | — | speed of movement (with `drift_to`) | 11.1.3 |
| `drift_kt` | `[[weather.zone]]` | number | kt → m/s | — | speed of movement (with `drift_to`) | 11.1.2 |
| `drift_to` | `[[weather.front]]` | number | ° → rad | — | direction of movement (with `drift_kt`) | 11.1.3 |
| `drift_to` | `[[weather.zone]]` | number | ° → rad | — | direction of movement (with `drift_kt`) | 11.1.2 |

### E

| Key | Table | Type | Unit (file → engine) | Default | Role | § |
|---|---|---|---|---|---|---|
| `edge_km` | `[[weather.front]]` | number | km → m | 40 | gradual edge | 11.1.3 |
| `edge_km` | `[[weather.zone]]` | number | km → m | 0 | gradual edge | 11.1.2 |
| `elevation_m` | `[[base]]` | number | m | 0 | ground elevation | 5.5 |
| `embarked_in` | `[[unit]]` | string | — | — | carrier the unit starts aboard (name of a unit of the same side) | 5.2.9 |
| `emcon` | `[[air_tactics]]` | boolean | — | `true` | silence under threat | 7.2 |
| `emcon` | `[[formation]]` | string | — | — | emissions of the vehicles | 5.3 |
| `emcon` | `[[unit]]` | string | — | depends on type | emissions: `silence`, `navigation`, `radars`, `actif` | 5.2 |
| `en` | `[event.message]` | string | — | `fr` text | message in English | 9.5 |
| `en` | `[briefing.blue]`, `[briefing.red]` | string | — | empty | briefing of the side in English | 4.4.1 |
| `enabled` | `[geopolitics]` | boolean | — | — | `false`: geopolitics disabled | 11.4 |
| `enabled` | `[space]` | boolean | — | as in Options | `false`: no space | 11.2 |
| `end` | `[[event]]` | string | — | — | action: end (`blue`, `red`, `draw`) | 9.5.2 |
| `end` | `[[geopolitics.event]]` | string | — | — | effect: end (`blue`, `red`, `draw`) | 9.1 |
| `end_min` | `[[mission]]` | number | min → s | — | electronic support: end of the mission, after the start | 6.3.4 |
| `error_km` | `[[ai.intel]]` | number | km → m | 10 | uncertainty | 8.2 |
| `escort_jam` (alias `brouillage`) | `[[mission]]` | boolean | — | `false` | escort: escort jamming of its aircraft (volume 2, 2.4.6) | 6.3.2 |
| `escorts` | `[[mission]]` | list of names | — | armed ships without cargo | convoy: escorts, also to be listed in `units` | 6.6.3 |
| `event` | `[geopolitics]` | array | — | — | events (9.1) | 11.4 |

### F

| Key | Table | Type | Unit (file → engine) | Default | Role | § |
|---|---|---|---|---|---|---|
| `fallback` | `[[mission]]` | zone | — | — | delaying action, screen: fallback zone | 6.2 |
| `flight_size` | `[[mission]]` | integer 0–255 | aircraft | 0 | size of flights | 6.2 |
| `formation` | `[[formation]]` | string | `dbs:formation:` key | required | formation from the database | 5.3 |
| `fr` | `[event.message]` | string | — | `en` text | message in French | 9.5 |
| `fr` | `[briefing.blue]`, `[briefing.red]` | string | — | empty | briefing of the side in French | 4.4.1 |
| `from` | `[[mission]]` | string | — | — | resupply: departure base | 6.2 |
| `front` | `[weather]` | array | — | — | weather fronts (11.1.3) | 11.1.1 |
| `fuel_kg` | `[[mission]]` | number | kg | — | resupply: fuel loaded per rotation, taken from the fuel stock of the departure base | 6.5 |
| `fuel_kg` | `[[base]]` | number | kg | none | fuel stock of the base; without it, default loads if the base has a munition stock, free refuelling otherwise | 5.5 |

### G

| Key | Table | Type | Unit (file → engine) | Default | Role | § |
|---|---|---|---|---|---|---|
| `gauge` | `[[geopolitics.event]]` | string | — | — | trigger: `legitimite`, `opinion`, `cohesion` | 9.1 |
| `gnss_kaliningrad` | `[space]` | boolean | — | `false` | Kaliningrad background jamming | 11.2 |
| `gnss_zone` | `[space]` | array | — | — | GNSS jamming zones | 11.2 |
| `goto` | `[[formation]]` | [lat, lon] | ° → rad | — | destination of the formation | 5.3 |
| `goto` | `[[unit]]` | [lat, lon] | ° → rad | — | destination | 5.2 |

### H

| Key | Table | Type | Unit (file → engine) | Default | Role | § |
|---|---|---|---|---|---|---|
| `heading` | `[[formation]]` | number | ° → rad | 0 | direction the formation faces | 5.3 |
| `heading` | `[[unit]]` | number | ° → rad | destination, otherwise north | heading at the start | 5.2 |
| `hours` | `[end]` | number | h → s | — | duration | 10.4 |

### I

| Key | Table | Type | Unit (file → engine) | Default | Role | § |
|---|---|---|---|---|---|---|
| `intel` | `[[ai]]` | array | — | none | initial intelligence (8.2) | 8.1 |

### J

| Key | Table | Type | Unit (file → engine) | Default | Role | § |
|---|---|---|---|---|---|---|
| `join` | `[[geopolitics.event]]` | string | ISO code | — | effect: country joining | 9.1 |
| `jitter_min` | `[event.trigger]`, `[[event.condition]]` | number ≥ 0 | min → s | 0 | `time`: offset drawn at random between −N and +N minutes, from the seed | 9.5.1 |

### K

| Key | Table | Type | Unit (file → engine) | Default | Role | § |
|---|---|---|---|---|---|---|
| `kind` | `[[mission]]` | string | — | required | mission type (6.2.1) | 6.2 |
| `kind` | `[[mission.waypoints]]` | string | — | `transit` | `transit`, `ip`, `station`, `egress` | 6.4 |
| `kind` | `[[objective]]` | string | — | required | `tenir`, `prendre`, `interdire`, `detruire`, `neutraliser`, `proteger`, `durer` | 10.2 |
| `kind` | `[[weather.front]]` | string | — | required | `cold`, `warm`, `occluded`, `stationary` | 11.1.3 |
| `known_by` | `[[mine_channel]]` | list of sides | — | none | other sides that know it | 7.6 |

### L

| Key | Table | Type | Unit (file → engine) | Default | Role | § |
|---|---|---|---|---|---|---|
| `lat` | `[[ai.intel]]` | number | ° → rad | required | estimated latitude | 8.2 |
| `lat` | `[[base]]` | number | ° → rad | required | latitude | 5.5 |
| `lat` | `[[formation]]` | number | ° → rad | required | latitude of the head | 5.3 |
| `lat` | `[[minefield]]` | number | ° → rad | required | latitude of the centre | 7.5 |
| `lat` | `[mission.fallback]` | number | ° → rad | 0 | latitude of the centre, fallback zone (only the centre counts) | 6.6 |
| `lat` | `[[mission.waypoints]]` | number | ° → rad | required | latitude of the point | 6.4 |
| `lat` | `[mission.zone]` | number | ° → rad | 0 | latitude of the centre, mission zone | 6.2.3 |
| `lat` | `[objective.zone]` | number | ° → rad | 0 | latitude of the centre, objective zone | 6.2.3 |
| `lat` | `[[unit]]` | number | ° → rad | — | starting latitude | 5.2 |
| `lead` | `[[mission]]` | string | — | — | escort: escorted mission (written before) | 6.2 |
| `legitimacy` | `[[geopolitics.side]]` | number 0–100 | points | 60 | legitimacy at the start | 11.4.2 |
| `legitimacy_min` | `[geopolitics]` | number 0–100 | points | 40 | legitimacy threshold | 11.4 |
| `level` | `[event.roe]` | string | — | required | `libres`, `restreintes`, `tenues` | 9.5 |
| `level` | `[[geopolitics.side]]` | integer or string | level 1–4 | `crise` | authorised level at the start | 11.4.2 |
| `level_at_least` | `[[geopolitics.event]]` | integer or string | level 1–4 | — | trigger: authorised level | 9.1 |
| `line` | `[[mission]]` | two points [lat, lon] | ° → rad | required (screen) | screen: line held (0.2 to 100 km) | 6.2 |
| `line` | `[[weather.front]]` | list of [lat, lon] | ° | required | front line, at least 2 points | 11.1.3 |
| `load` | `[[mission]]` | list of `{ weapon, count }` | — | — | resupply: load per rotation | 6.2 |
| `loadout` | `[[air_logistics]]` | boolean | — | `true` | automatic loadout | 7.3 |
| `loadout` | `[[mission]]` | string | — | — | imposed published loadout | 6.2 |
| `loadout` | `[[unit]]` | string | — | — | published loadout (key or part of the name) | 5.2 |
| `lon` | `[[ai.intel]]` | number | ° → rad | required | estimated longitude | 8.2 |
| `lon` | `[[base]]` | number | ° → rad | required | longitude | 5.5 |
| `lon` | `[[formation]]` | number | ° → rad | required | longitude of the head | 5.3 |
| `lon` | `[[minefield]]` | number | ° → rad | required | longitude of the centre | 7.5 |
| `lon` | `[mission.fallback]` | number | ° → rad | 0 | longitude of the centre | 6.6 |
| `lon` | `[[mission.waypoints]]` | number | ° → rad | required | longitude of the point | 6.4 |
| `lon` | `[mission.zone]` | number | ° → rad | 0 | longitude of the centre | 6.2.3 |
| `lon` | `[objective.zone]` | number | ° → rad | 0 | longitude of the centre | 6.2.3 |
| `lon` | `[[unit]]` | number | ° → rad | — | starting longitude | 5.2 |
| `loss_pct` | `[[mission]]` | integer | % | 50 | convoy: loss threshold (0 to 100) | 6.6.3 |

### M

| Key | Table | Type | Unit (file → engine) | Default | Role | § |
|---|---|---|---|---|---|---|
| `members` | `[[battery]]` | list of names | — | required | launchers and radars | 5.7 |
| `message` | `[[event]]` | table `{ en, fr }` | — | — | action: message to the player | 9.5.2 |
| `message` | `[[geopolitics.event]]` | string | — | — | effect: message in the log | 9.1 |
| `min_launch` | `[[mission]]` | integer 0–255 | aircraft | 0 | launch threshold | 6.2 |
| `munition_transit_min` | `[[mission]]` | number 0–600 | min → s | 0 | stand-off strike: munition flight time, taken off the time on target | 6.3.2 |
| `moored_depth_m` | `[[minefield]]` | number 2–50 | m | ground mine | moored mine: depth of the case | 7.5 |

### N

| Key | Table | Type | Unit (file → engine) | Default | Role | § |
|---|---|---|---|---|---|---|
| `name` | `[[base]]` | string | — | required | name of the base | 5.5 |
| `name` | `[[battery]]` | string | — | required | name of the battery | 5.7 |
| `name` | `[[coord_group]]` | string | — | required | name of the group | 6.7.2 |
| `name` | `[[event]]` | string | — | required | name, unique in the file | 9.5 |
| `name` | `[[formation]]` | string | — | required | name; vehicles “name 01 …” | 5.3 |
| `name` | `[[geopolitics.event]]` | string | — | required | name | 9.1 |
| `name` | `[[mission]]` | string | — | required | name | 6.2 |
| `name` | `[[objective]]` | string | — | required | name | 10.2 |
| `name` | `[[roe_zone]]` | string | — | — | name shown on the map and in the “Doctrine and ROE” window | 7.7 |
| `name` | `[[route]]` | string | — | required | name of the route | 5.6 |
| `name` | `[scenario]` | string | — | required | name of the scenario | 4.4 |
| `name` | `[[space.gnss_zone]]` | string | — | required | name | 11.3.1 |
| `name` | `[[space.satcom_zone]]` | string | — | required | name | 11.3.2 |
| `name` | `[[unit]]` | string | — | required | name (numbered if `count` > 1) | 5.2 |
| `name` | `[[weather.front]]` | string | — | required | name | 11.1.3 |
| `name` | `[[weather.zone]]` | string | — | required | name | 11.1.2 |
| `nation` | `[[formation]]` | string | ISO code | — | nation (choice by name, vehicles) | 5.3 |
| `nation` | `[[unit]]` | string | ISO code | 5.1 | nation of the unit | 5.2 |
| `nations` | `[[ai]]` | list of names | — | all | allied nations commanded by the AI, e.g. `GB` | 8.1 |
| `notch` | `[[air_tactics]]` | boolean | — | `true` | notching (beaming) | 7.2 |

### O

| Key | Table | Type | Unit (file → engine) | Default | Role | § |
|---|---|---|---|---|---|---|
| `objective` | `[event.trigger]`, `[[event.condition]]` | string | — | — | `objective`: name of the objective | 9.5.1 |
| `objective` | `[[mission]]` | string | — | — | objective of the side the mission works towards | 6.7.3 |
| `objectives` | `[end]` | string | — | — | end on decided objectives: `blue`, `red`, `any`, `both` | 10.4 |
| `on` | `[[ammo_economy]]` | boolean | — | required | ammunition economy active or inactive | 7.9 |
| `on_objective` | `[[mission]]` | string | — | `continue` | `continue` or `stop` once the objective is decided | 6.7.3 |
| `on_station` | `[[mission]]` | integer | — | — | aircraft wanted on station at a time (mission with a station), shown by STORM; `en_station` accepted | 6.8 |
| `opinion` | `[[geopolitics.side]]` | number 0–100 | points | 60 | opinion at the start | 11.4.2 |
| `outcome` | `[event.trigger]`, `[[event.condition]]` | string | — | `decided` | `objective`: `achieved`, `failed` or `decided` | 9.5.1 |
| `own_risk` | `[[minefield]]` | boolean | — | `false` | danger to the laying side itself | 7.5 |

### P

| Key | Table | Type | Unit (file → engine) | Default | Role | § |
|---|---|---|---|---|---|---|
| `patrol` | `[[unit]]` | string | — | — | route flown or sailed in a loop | 5.2 |
| `pct` | `[[fire_reserve]]` | integer 1–100 | % | required | share kept of each weapon, rounded up | 7.8 |
| `phase` | `[[objective]]` | integer ≥ 1 | — | 1 | phase | 10.2 |
| `plan_first` | `[[air_tactics]]` | boolean | — | `false` | game rule “flight plan first” | 7.2 |
| `platform` | `[[unit]]` | string | `dbs:` key | required | platform | 5.2 |
| `platforms` | `[[objective]]` | list of keys or names | — | all | “destroy”, “neutralise”: targeted platforms | 10.2 |
| `points` | `[[mine_channel]]` | list of [lat, lon] | ° → rad | required | axis, at least 2 points | 7.6 |
| `points` | `[[route]]` | list of [lat, lon] | ° | required | points, in order | 5.6 |
| `polygon` | `[[geopolitics.side]]` | list of polygons of [lon, lat] | ° → rad | — | areas added to the territory (old form; prefer `territory`) | 11.4.2 |
| `polygon` | `[mission.fallback]` | list of [lat, lon] | ° | — | polygon (at least 3 points), replaces the circle | 6.6 |
| `polygon` | `[mission.zone]` | list of [lat, lon] | ° | — | polygon (at least 3 points), replaces the circle | 6.2.3 |
| `polygon` | `[objective.zone]` | list of [lat, lon] | ° | — | polygon (at least 3 points), replaces the circle | 6.2.3 |
| `polygon` | `[[weather.zone]]` | list of [lat, lon] | ° | required | outline, at least 3 points | 11.1.2 |
| `post` | `[[command]]` | string | — | — | command post (unit name) | 5.8 |
| `precip` | `[weather]` | string | — | `none` | precipitation: `none`, `rain`, `snow` | 11.1.1 |
| `precip` | `[[weather.front.step]]` | string | — | previous step | precipitation: `none`, `rain`, `snow` | 11.1.4 |
| `precip` | `[[weather.zone.step]]` | string | — | previous step | precipitation: `none`, `rain`, `snow` | 11.1.4 |
| `precip_mm_h` | `[weather]` | number | mm/h | 0 | precipitation intensity | 11.1.1 |
| `precip_mm_h` | `[[weather.front.step]]` | number | mm/h | previous step | precipitation intensity | 11.1.4 |
| `precip_mm_h` | `[[weather.zone.step]]` | number | mm/h | previous step | precipitation intensity | 11.1.4 |
| `profile` | `[[ai]]` | string | — | `prudent` | `prudent`, `agressif`, `methodique`, `opportuniste` | 8.1 |
| `profile` | `[[air_tactics]]` | boolean | — | `true` | attack profile | 7.2 |

### Q

| Key | Table | Type | Unit (file → engine) | Default | Role | § |
|---|---|---|---|---|---|---|
| `quiet_hours` | `[end]` | number | h → s | — | end after so many hours without firing | 10.4 |

### R

| Key | Table | Type | Unit (file → engine) | Default | Role | § |
|---|---|---|---|---|---|---|
| `radar_battery` | `[[air_tactics]]` | boolean | — | `false` | game rule “batteries known by their radar” | 7.2 |
| `radius_air_km` | `[[space.gnss_zone]]` | number | km → m | ground radius | radius against aircraft | 11.3.1 |
| `radius_ground_km` | `[[space.gnss_zone]]` | number | km → m | required | radius against the ground | 11.3.1 |
| `radius_km` | `[[minefield]]` | number | km → m | required | radius (at least 100 m) | 7.5 |
| `radius_km` | `[mission.fallback]` | number | km → m | 0 | radius of the circle | 6.6 |
| `radius_km` | `[mission.zone]` | number > 0 | km → m | required without a polygon | radius of the circle | 6.2.3 |
| `radius_km` | `[objective.zone]` | number > 0 | km → m | required without a polygon | radius of the circle | 6.2.3 |
| `radius_km` | `[[space.satcom_zone]]` | number | km → m | required | radius | 11.3.2 |
| `range_pct` | `[[weapon_doctrine]]` | integer 30–100 | % → fraction | 85 (air), 90 | firing range | 7.1 |
| `ratio` | `[[mission]]` | number | — | 3 | screen: enemy land contacts per unit that trigger the fall-back (0.5 to 20) | 6.2 |
| `reflexes` | `[[command]]` | boolean | — | `true` | tactical reflexes of the side | 5.8 |
| `refuel` | `[[mission]]` | boolean | — | side setting | air-to-air refuelling | 6.2 |
| `reinforce` | `[[event]]` | list of names | — | — | action: reinforcements (unit lines, formations or units) | 9.5.2 |
| `reinforce` | `[[geopolitics.event]]` | list of names | — | — | effect: reinforcements | 9.1 |
| `relief` | `[[air_logistics]]` | boolean | — | `false` | continuous patrol | 7.3 |
| `relief_pool` | `[[air_logistics]]` | boolean | — | `false` | relief by the base | 7.3 |
| `relief_pool` | `[[mission]]` | boolean | — | side setting | relief by the base | 6.2 |
| `release_distance_km` | `[[mission]]` | number | km → m | required with `standoff` | stand-off strike: radius of the release line | 6.3.2 |
| `release_policy` | `[[mission]]` | string | — | `"strict"` | stand-off strike: release rule, `strict` only | 6.3.2 |
| `remove` | `[[geopolitics.side]]` | list of ISO codes | — | — | countries removed from the territory | 11.4.2 |
| `remove` | `[[space.side]]` | list of keys | `dbs:satellite:` | — | systems taken from the side | 11.2.1 |
| `repeat` | `[[mission]]` | boolean | — | `false` | resupply: rotations until cancelled | 6.2 |
| `replace` | `[[formation]]` | list of pairs of strings | database names | — | vehicles replaced | 5.3 |
| `roe` | `[[event]]` | table `{ side, level }` | — | — | action: rules of engagement of a side | 9.5.2 |
| `roe` | `[[formation]]` | string | — | — | rules of engagement of the vehicles | 5.3 |
| `roe` | `[[roe_zone]]` | string | — | required | rule in the zone: `libres`, `restreintes`, `tenues` | 7.7 |
| `roe` | `[space]` | table of sides | — | `interdites` | space weapons: `interdites`, `reversibles`, `tout` | 11.2 |
| `roe` | `[[unit]]` | string | — | those of the side | rules of engagement: `libres`, `restreintes`, `tenues` | 5.2 |
| `rounds` | `[[weapon_doctrine]]` | integer 1–8 | rounds | 2, 4, 1, 1 depending on the domain | rounds per target | 7.1 |
| `route` | `[[mission]]` | list of [lat, lon] | ° → rad | none | convoy: points of the itinerary | 6.6.3 |
| `route` | `[[unit]]` | string | — | — | route followed once | 5.2 |

### S

| Key | Table | Type | Unit (file → engine) | Default | Role | § |
|---|---|---|---|---|---|---|
| `satcom_zone` | `[space]` | array | — | — | satellite jamming zones | 11.2 |
| `score_margin` | `[end]` | number | points | — | end on score margin | 10.4 |
| `seed` | `[scenario]` | integer | — | 0 | seed of the random draws | 4.4 |
| `set_level` | `[[geopolitics.event]]` | integer or string | level 1–4 | — | effect: imposed level | 9.1 |
| `ship` | `[[formation]]` | string | — | — | squadron: aircraft carrier where it waits | 5.3 |
| `ship` | `[[unit]]` | string | — | — | ship carrying an embarked aircraft | 5.2 |
| `ship_count` | `[[minefield]]` | integer 1–10 | ships | 1 | ship counter | 7.5 |
| `showers` | `[[weather.front]]` | number | 0–1 | 0.6 | showery character | 11.1.3 |
| `showers` | `[[weather.zone]]` | number | 0–1 | 0 | showery character | 11.1.2 |
| `side` | `[[ai]]` | string | — | required | side given to the AI | 8.1 |
| `side` | `[[air_logistics]]` | string | — | required | side | 7.3 |
| `side` | `[[air_tactics]]` | string | — | required | side | 7.2 |
| `side` | `[[ammo_economy]]` | string | — | required | side | 7.9 |
| `side` | `[[command]]` | string | — | required | side | 5.8 |
| `side` | `[[coord_group]]` | string | — | required | side | 6.7.2 |
| `side` | `[event.roe]` | string | — | required | side | 9.5 |
| `side` | `[event.trigger]`, `[[event.condition]]` | string | — | — | side (`side_losses`, `zone_entered`, `objective`) | 9.5.1 |
| `side` | `[[formation]]` | string | — | required | `blue` (`bleu`) or `red` (`rouge`) | 5.3 |
| `side` | `[geopolitics]` | array | — | — | sides (11.4.2) | 11.4 |
| `side` | `[[geopolitics.event]]` | string | — | — | side of the conditions and effects | 9.1 |
| `side` | `[[geopolitics.side]]` | string | — | required | side | 11.4.2 |
| `side` | `[[mine_channel]]` | string | — | required | side whose minefields are crossed | 7.6 |
| `side` | `[[minefield]]` | string | — | required | laying side | 7.5 |
| `side` | `[[mission]]` | string | — | required | side | 6.2 |
| `side` | `[[objective]]` | string | — | required | side | 10.2 |
| `side` | `[[planned_target]]` | string | — | required | side that knows the targets | 5.9 |
| `side` | `[[roe_zone]]` | string | — | required | side applying the rule | 7.7 |
| `side` | `[space]` | array | — | — | satellites added or removed | 11.2 |
| `side` | `[[space.side]]` | string | — | required | side | 11.2.1 |
| `side` | `[[sub_reflex]]` | string | — | required | side | 7.4 |
| `side` | `[[unit]]` | string | — | required | `blue` (`bleu`) or `red` (`rouge`) | 5.2 |
| `side` | `[[weapon_doctrine]]` | string | — | required | side | 7.1 |
| `spacing_m` | `[[mission]]` | number | m | 150 | mine laying: mine spacing (50 to 2,000) | 6.6.1 |
| `speed_kt` | `[[formation]]` | number | kt → m/s | 15 m/s towards `goto` | speed | 5.3 |
| `speed_kt` | `[[mission]]` | number | kt → m/s | 10 (convoy), patrol speed (electronic support) | convoy: common speed (1 to 40); electronic support: speed on the racetrack | 6.3.4, 6.6.3 |
| `speed_kt` | `[[mission.waypoints]]` | number | kt → m/s | 250 m/s, or patrol | speed of the leg | 6.4 |
| `speed_kt` | `[[unit]]` | number | kt → m/s | depends on type | ordered speed | 5.2 |
| `spoof_km` | `[[space.gnss_zone]]` | number | km → m | 0 | spoofing offset | 11.3.1 |
| `standoff` | `[[mission]]` | boolean | — | `false` | strike: fire from a release line, without entering the zone | 6.3.2 |
| `starlink` | `[space]` | boolean | — | `false` | Starlink for blue only | 11.2 |
| `start` | `[[mission]]` | point `{ lat, lon }` | ° → rad | required (convoy) | convoy: gathering point | 6.6.3 |
| `start` | `[scenario]` | UTC string | `YYYY-MM-DDTHH:MM:SSZ` | required | start of the simulated clock | 4.4 |
| `start_min` | `[[mission]]` | number | min → s | — | electronic support: jammers on, after the start | 6.3.4 |
| `step` | `[[weather.front]]` | array | — | no step: theatre conditions | timed steps (11.1.4) | 11.1.3 |
| `step` | `[[weather.zone]]` | array | — | no step: theatre conditions | timed steps (11.1.4) | 11.1.2 |
| `stock` | `[[base]]` | list of `{ weapon, count }` | — | none | munitions in stock | 5.5 |
| `stock` | `[[unit]]` | list of `{ weapon, count }` | — | — | magazine of an aircraft carrier | 5.2 |
| `stores` | `[[unit]]` | list of `{ weapon, count }` | — | base allocation | chosen stores | 5.2 |
| `supply` | `[[unit]]` | list of `{ weapon, count }` | — | none | munitions a supply ship hands over at sea to the ships with launchers of the same weapons | 5.2 |
| `supported` | `[[mission]]` | string | — | required (fire support) | fire support: mission supported (written before, same side) | 6.2 |
| `sweep` | `[[mission]]` | boolean | — | `false` | mine clearance: sweeping instead of hunting | 6.6.2 |

### T

| Key | Table | Type | Unit (file → engine) | Default | Role | § |
|---|---|---|---|---|---|---|
| `take_units` | `[[mission]]` | boolean | — | `false` | take over the units of the awaited mission | 6.2 |
| `temperature_c` | `[weather]` | number | °C | 15 | air temperature | 11.1.1 |
| `temperature_c` | `[[weather.front.step]]` | number | °C | previous step | air temperature | 11.1.4 |
| `temperature_c` | `[[weather.zone.step]]` | number | °C | previous step | air temperature | 11.1.4 |
| `template` | `[scenario]` | boolean | — | `false` | editor scenario template (folder `modeles`): starting point, not listed among the scenarios to play | 4.4 |
| `territory` | `[[geopolitics.side]]` | list of polygons of [lat, lon] | ° → rad | — | areas added to the territory (preferred form of `polygon`) | 11.4.2 |
| `to` | `[[mission]]` | string | — | — | resupply: arrival base | 6.2 |
| `tot_min` | `[[coord_group]]` | number | min → s | required | time on target | 6.7.2 |
| `tot_min` | `[[mission]]` | number | min → s | — | time on target (strike, suppression) | 6.2 |
| `trigger` | `[[event]]` | table | — | required | trigger (`[event.trigger]`) | 9.5.1 |
| `type` | `[event.trigger]`, `[[event.condition]]` | string | — | required | `time`, `units_lost`, `side_losses`, `zone_entered`, `objective` | 9.5.1 |

### U

| Key | Table | Type | Unit (file → engine) | Default | Role | § |
|---|---|---|---|---|---|---|
| `unit` | `[[air_tactics]]` | string | — | whole side | aircraft of the side | 7.2 |
| `unit` | `[[ammo_economy]]` | string | — | whole side | unit of the side | 7.9 |
| `unit` | `[[sub_reflex]]` | string | — | whole side | submarine of the side | 7.4 |
| `unit` | `[[weapon_doctrine]]` | string | — | whole side | unit of the side | 7.1 |
| `units` | `[event.trigger]`, `[[event.condition]]` | list of names | — | — | `units_lost`: units, formations or unit lines | 9.5.1 |
| `units` | `[[fire_reserve]]` | list of names | — | required | units that keep a fire reserve | 7.8 |
| `units` | `[[mission]]` | list of names | — | none | assigned units | 6.2 |
| `units` | `[[objective]]` | list of names | — | empty | “protect”: units | 10.2 |
| `units` | `[[planned_target]]` | list of names | — | required | known enemy units | 5.9 |
| `until_min` | `[[objective]]` | number | min → s | — | “endure”: deadline | 10.2 |

### V

| Key | Table | Type | Unit (file → engine) | Default | Role | § |
|---|---|---|---|---|---|---|
| `value` | `[[objective]]` | number ≥ 0 | points | 1 | weight in the score | 10.2 |
| `visibility_km` | `[weather]` | number | km → m | 10 | visibility | 11.1.1 |
| `visibility_km` | `[[weather.front.step]]` | number | km → m | previous step | visibility | 11.1.4 |
| `visibility_km` | `[[weather.zone.step]]` | number | km → m | previous step | visibility | 11.1.4 |

### W

| Key | Table | Type | Unit (file → engine) | Default | Role | § |
|---|---|---|---|---|---|---|
| `waypoints` | `[[mission]]` | array | — | generated plan | waypoints (6.4) | 6.2 |
| `weapon` | `[[base.stock]]` | string | `dbs:munition:` key | required | stocked weapon | 5.5 |
| `weapon` | `[[minefield]]` | string | `dbs:munition:` key | required | mine | 7.5 |
| `weapon` | `[[mission.load]]` | string | `dbs:munition:` key | required | weapon loaded per rotation | 6.5 |
| `weapon` | `[[unit.stock]]` | string | `dbs:munition:` key | required | magazine weapon | 5.2.7 |
| `weapon` | `[[unit.stores]]` | string | `dbs:munition:` key | required | carried weapon | 5.2.6 |
| `width_m` | `[[mine_channel]]` | number 50–5,000 | m | required | total width | 7.6 |
| `wind_from` | `[weather]` | number | ° → rad | 0 | direction the wind blows from | 11.1.1 |
| `wind_from` | `[[weather.front.step]]` | number | ° → rad | previous step | direction the wind blows from | 11.1.4 |
| `wind_from` | `[[weather.zone.step]]` | number | ° → rad | previous step | direction the wind blows from | 11.1.4 |
| `wind_kt` | `[weather]` | number | kt → m/s | 0 | surface wind speed | 11.1.1 |
| `wind_kt` | `[[weather.front.step]]` | number | kt → m/s | previous step | surface wind speed | 11.1.4 |
| `wind_kt` | `[[weather.zone.step]]` | number | kt → m/s | previous step | surface wind speed | 11.1.4 |

### Z

| Key | Table | Type | Unit (file → engine) | Default | Role | § |
|---|---|---|---|---|---|---|
| `zone` | `[event.trigger]`, `[[event.condition]]` | zone | — | — | `zone_entered`: circle or polygon (6.2.3) | 9.5.1 |
| `zone` | `[[mission]]` | zone | — | depends on type | mission zone | 6.2 |
| `zone` | `[[objective]]` | zone | — | — | zone (circle or polygon) | 10.2 |
| `zone` | `[[roe_zone]]` | zone | — | required | circle or polygon (6.2.3) | 7.7 |
| `zone` | `[weather]` | array | — | — | weather zones (11.1.2) | 11.1.1 |
