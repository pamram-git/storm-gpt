# 4. The scenario file

This chapter opens the reference part of the volume. It presents the TOML format as STORM reads it, the list of a scenario's tables, the rules common to all of them, then the header. Chapters 5 to 11 describe the tables one by one; appendix A lists them all again in alphabetical order.

## 4.1 The TOML format in brief

TOML is a readable configuration format, made of `key = value` pairs grouped into tables. What you need to know about it to write a scenario fits into a few rules.

### 4.1.1 Tables and arrays of tables

A **table** opens with its name between single square brackets; it appears only once:

```toml
[scenario]
name = "Raid sur Sébastopol"
start = "2027-03-10T00:30:00Z"
```

An **array of tables** opens with its name between double square brackets; each occurrence adds an element. This is the form used for units, bases, missions and objectives:

```toml
# (excerpt)
[[base]]
name = "Saky"
lat = 45.093
lon = 33.596

[[base]]
name = "Belbek"
lat = 44.688
lon = 33.576
```

A **sub-table** attaches to the last element of the parent table through a dotted name: `[[ai.intel]]` adds an intelligence entry to the last `[[ai]]` written above it, `[[weather.zone.step]]` a step to the last weather area, `[objective.zone]` the zone of the last objective.

```toml
[[ai]]
side = "red"
doctrine = "russie"

[[ai.intel]]
lat = 44.60
lon = 32.40
domain = "surface"
count = 4
```

A short table can also be written **inline**, between braces, on a single line: this is the usual way for zones and stores.

```toml
# (excerpt)
zone = { lat = 54.70, lon = 19.60, radius_km = 25 }
stores = [{ weapon = "dbs:munition:r-77-1", count = 4 }, { weapon = "dbs:munition:r-73", count = 2 }]
```

The two notations are equivalent: `zone = { lat = 54.7, lon = 19.6, radius_km = 25 }` under an `[[objective]]` is worth an `[objective.zone]` sub-table with the same keys.

### 4.1.2 Values

| Type | Notation | Example |
|---|---|---|
| String | between straight double quotes | `name = "Sokol"` |
| Integer | without a decimal point | `count = 4`, `seed = 20270310` |
| Decimal number | with or without a point | `lat = 54.766`, `speed_kt = 14` |
| Boolean | `true` or `false`, without quotes | `repeat = true` |
| List | between square brackets, elements separated by commas | `units = ["Fencer 1", "Fencer 2"]` |
| Coordinate pair | list of two numbers | `goto = [55.5, 18.0]` |
| List of points | list of pairs | `points = [[55.3, 19.6], [55.6, 20.4]]` |

A key that expects a decimal number accepts an integer (`wind_kt = 10`). The reverse is not true: an integer key refuses `2.0`. The integer keys are `seed`, `count`, `phase`, `flight_size`, `min_launch`, `rounds`, `range_pct`, `ship_count` and the numbers of teams in `cyber`; the last six only accept values from 0 to 255.

### 4.1.3 Comments and encoding

Everything that follows `#` on a line is a comment. The file is in UTF-8: accents, transliterated Cyrillic and Polish letters (“Jastrząb”, “Łask”) are written as they are in strings.

## 4.2 The tables of a scenario

A scenario has at most twenty-seven top-level tables. Six are simple tables, the others arrays of tables:

| Table | Form | Role | Chapter |
|---|---|---|---|
| `[scenario]` | simple, **required** | header | 4.4 |
| `[briefing]` | simple, with `[briefing.blue]` and `[briefing.red]` | briefing of each side, in French and in English | 4.4.1 |
| `[end]` | simple | end of the scenario | 10.4 |
| `[weather]` | simple, with `[[weather.zone]]` and `[[weather.front]]` | weather | 11.1 |
| `[[base]]` | array | air bases and their stocks | 5.5 |
| `[[route]]` | array | named routes | 5.6 |
| `[[unit]]` | array | units | 5.2 |
| `[[formation]]` | array | formations from the equipment database | 5.3 |
| `[[battery]]` | array | air defence batteries | 5.7 |
| `[[command]]` | array | command posts, order delays, reflexes | 5.8 |
| `[[ai]]` | array, with `[[ai.intel]]` | sides given to the AI | 8.1 |
| `[[objective]]` | array | objectives | 10.2 |
| `[[mission]]` | array, with `[[mission.waypoints]]` | scenario missions | 6 |
| `[[coord_group]]` | array | times on target of coordination groups | 6.7 |
| `[[planned_target]]` | array | planned targets | 5.9 |
| `[[minefield]]` | array | minefields | 7.5 |
| `[[mine_channel]]` | array | channels through the minefields | 7.6 |
| `[space]` | simple, with its sub-tables | space, jamming, space weapons | 11.2 |
| `[geopolitics]` | simple, with its sub-tables | escalation, territories, events, cyber | 9, 11.4 |
| `[[weapon_doctrine]]` | array | weapon employment | 7.1 |
| `[[air_tactics]]` | array | air tactics | 7.2 |
| `[[air_logistics]]` | array | air logistics of the sides | 7.3 |
| `[[sub_reflex]]` | array | automatic submarine depth | 7.4 |
| `[[roe_zone]]` | array | engagement zones | 7.7 |
| `[[fire_reserve]]` | array | fire reserve | 7.8 |
| `[[ammo_economy]]` | array | ammunition economy | 7.9 |
| `[[event]]` | array | scenario events | 9.5 |

The order of the tables in the file is free, with two exceptions, which are due to the reading order:

- an embarked aircraft (`ship` in `[[unit]]`) must cite a ship **written before it** in the file;
- an escort (`lead` in `[[mission]]`) must cite a mission **written before it**.

For readability, the built-in scenarios follow the order: header, end, space, weather, bases, routes, command, AI, objectives, units and formations by side, batteries, planned targets, missions, minefields, geopolitics.

## 4.3 Common rules

### 4.3.1 Any unknown key is refused

The loader refuses any key it does not know, in all tables. A typing mistake (`lattitude`, `speed_kts`, `radius`) therefore never goes unnoticed: loading fails with a message that starts with `scenario:` and names the unknown key with the list of expected keys. This is a protection: otherwise a misspelt setting would never be applied.

### 4.3.2 Required keys

A missing required key makes reading the file fail, with a `scenario:` message that names the missing key. Each card in the following chapters lists them. At the very least: `name` and `start` in the header; `name`, `platform` and `side` for a unit; `side`, `name` and `kind` for a mission or an objective.

### 4.3.3 The sides

The two sides are called `blue` and `red`. **Every** side key (`side` of each table, `known_by`, `[end] objectives`, the side names of `[space] roe` and `[geopolitics] cyber`) also accepts `bleu` and `rouge`.

Prefer `blue` and `red`: this is what the editor writes.

Point 26.33: the `side` of a `[[unit]]` or `[[formation]]` table may also be `neutral` (preferred) or `neutre`: a passive neutral side (see volume 1, 7.4 bis). Everywhere else (AI, missions, objectives, doctrine…), a neutral side is refused with an explicit message, and so is a unit placed in a mission of another side.

### 4.3.4 References by name

A table often cites another by its name: a unit cites its base (`base`) and its route (`patrol`, `route`); a mission cites its units (`units`), another mission (`lead`, `after`, `cancel_with`) and bases (`from`, `to`); a battery cites its members; a command post, a planned target, a “protect” objective and a per-unit setting cite units. References are exact, to the letter. A unit with a `count` greater than 1 is cited by its numbered names: “Sokol 1”, “Sokol 2”.

A reference that cannot be found makes loading fail, with a message that names the faulty element and the name sought: `mission Frappe PC: no unit named "Fencer 3"`.

Names are unique: two `[[unit]]` lines, a unit and a formation, or two missions with the same name are refused, as is a unit name that repeats a group member's (“Sokol 2” beside a group “Sokol” of two) or a formation vehicle's.

### 4.3.5 Equipment database keys

Platforms, weapons, formations and satellite systems are cited by their **key** in the equipment database:

| Family | Key form | Example |
|---|---|---|
| Aircraft | `dbs:aircraft:…` | `dbs:aircraft:su-35s` |
| Surface ship | `dbs:surface:…` | `dbs:surface:admiral-grigorovich` |
| Submarine | `dbs:subsurface:…` | `dbs:subsurface:suffren` |
| Land vehicle and system | `dbs:ground:…` | `dbs:ground:s-400-tel` |
| Facility | `dbs:facility:…` | `dbs:facility:command-bunker` |
| Munition | `dbs:munition:…` | `dbs:munition:aim-120c` |
| Formation | `dbs:formation:…` | `dbs:formation:pl-leopard-2pl-company` |
| Satellite system | `dbs:satellite:…` | `dbs:satellite:cso` |

The editor's catalogue and search fields show the key of each piece of equipment; the database card window (full-text search) gives it too. A platform can also be cited by its exact name in the database, but the key is safer: it does not change when a name is corrected.

### 4.3.6 Accepted spellings and preferred forms

A few keys have two spellings; the loader reads both, never changing the meaning of an existing file.

| Subject | Preferred form | Also accepted |
|---|---|---|
| Sides | `blue`, `red` | `bleu`, `rouge` |
| Domains (`domains`, `domain`, `attrition_domains`) | `air`, `surface`, `subsurface`, `land` | `sous-marin`, `terre`, `sol` |
| Altitude of a mission | `alt_m` (as everywhere else) | `alt` (what the editor writes); not both at once |
| Geopolitics box | `bounds = { south, west, north, east }` | `area = [west, south, east, north]`; not both at once |
| Territories added to a side | `territory = [[[lat, lon], …]]` | `polygon = [[[lon, lat], …]]` (reverse order, kept as it is) |

**Order of coordinates.** Every point of the file is written [latitude, longitude], except the two old geopolitics keys: `polygon` ([longitude, latitude]) and `area` ([west, south, east, north]). They keep their meaning; their replacements `territory` and `bounds` follow the common rule. A point off the globe (latitude beyond 90°) is refused with a message recalling the expected order.

## 4.4 The header: `[scenario]`

:::fiche [scenario]
**Role**: name, description, start time and seed of the scenario.
**Required keys**: `name`, `start`.
**Optional keys**: `seed`, `description`.
**Defaults**: `seed = 0`; empty `description`.
**Checks**: `start` must be a readable UTC time, otherwise `bad UTC time "…" (expected YYYY-MM-DDTHH:MM:SSZ)`.
**See also**: 2.4.1 (General tab), 10.4 (end), 1.5 (translating the name and description).
:::

| Key | Type | Role |
|---|---|---|
| `name` | string | name shown on the home screen, at the briefing and in the banner |
| `start` | string, UTC time | start of the simulated clock |
| `seed` | positive integer | seed of the random draws |
| `description` | string | situation in two or three sentences |

**The start time** is written `YYYY-MM-DDTHH:MM:SSZ`, in universal time: `start = "2027-09-15T05:00:00Z"`. The seconds are optional (`2027-09-15T05:00Z` is read), and so is the final `Z`, but the `T` between the date and the time is required. The whole scenario is timed from this moment: delays in minutes, times on target, weather steps, events in hours, end in hours.

**The seed** fixes all the engine's draws: detections, hits, mine dispersion, positions of satellites without public orbital elements. Two simulations with the same seed, played with the same orders, unfold identically; this is what makes it possible to compare two settings with the same seed. The built-in scenarios often take the date as the seed (`seed = 20270310`). The editor sets 1 when the field is empty; the assistant draws a seed at random. The `seed` key is only a default: the player can replace it at launch (**Seed** field of the home screen) or on the command line (`storm scenario <base> <scenario> --seed <n>`), and the seed in effect is shown in the briefing and the debriefing.

```toml
[scenario]
name = "Crise sur la Baltique"
description = "Septembre 2027 : crise à la frontière de Kaliningrad ; échelle d'escalade, jauges politiques et cyber face à une IA russe opportuniste"
start = "2027-09-15T05:00:00Z"
seed = 20270916
```

### 4.4.1 The briefings of the sides: `[briefing]`

The header's description sums up the scenario in the home screen's list. The **briefing** gives each side its orders, in STORM's two languages: one sub-table per side (`[briefing.blue]`, `[briefing.red]`; `bleu` and `rouge` accepted), with one key per language.

| Key | Type | Role |
|---|---|---|
| `fr` | string | briefing of the side in French |
| `en` | string | briefing of the side in English |

STORM shows your side's briefing, under the **Orders** heading of the Briefing window, in the language of the interface, or in the other language if it is written only in that one. When the blue side is given to the AI (you watch the simulation), both briefings are shown, each under its side's name. With no briefing, only the description is shown. A string between triple quotes keeps its line breaks. A passage between two double asterisks (`**Do not fire**`) is shown in bold.

```toml
[briefing.blue]
fr = """
Tenez la ligne Gotland–Öland jusqu'à l'arrivée du groupe aéronaval.
Ne franchissez pas la limite des eaux territoriales russes."""
en = """
Hold the Gotland–Öland line until the carrier group arrives.
Do not cross into Russian territorial waters."""

[briefing.red]
en = "Deny the passage to the carrier group."
```

## 4.5 Tutorials: `tuto-…` files and illustrated guide

A tutorial is an ordinary scenario, guided by events (chapter 9) that show instructions and stop the simulation at the useful moments. Two conventions make STORM recognise it:

- **The file name** begins with `tuto-`: `tuto-ta-02-escorte.toml`. Placed in the `Documents\STORM\scenarios` folder, it appears on the home screen under the **Tutorials** tab, and not under **Yours**, sorted with the other tutorials in the alphabetical order of the file names. So number your tutorials in the name (`tuto-ta-01…`, `tuto-ta-02…`) to fix their order.
- **The illustrated guide** is an HTML page with the same name as the scenario, with the `.html` extension, in the same folder: `tuto-ta-02-escorte.html`. The briefing then shows an **Illustrated guide** button that opens it in the player's web browser. The page is self-contained: put its pictures inline (`data:` URLs) or in files beside it, with relative links. The button exists only for a scenario of the player's folder.

Always deliver the `.toml` and the `.html` together. The tutorials supplied with STORM are copied again into `Documents\STORM\scenarios` at each start; to derive your own, start from a copy under another name: a supplied tutorial you modify in place is no longer updated by STORM (volume 1, § 1.5.6). The illustrated guide is not read by the editor and is not changed when it rewrites the scenario.

## 4.6 What the editor rewrites

When the editor saves a file, it rereads it, then rewrites it entirely:

- a comment line at the top recalls that the file comes from the editor; **all other comments disappear**;
- the tables are written in a fixed order: header, weather, bases, routes, units, formations, batteries, command, AI, objectives, missions, coordination groups, planned targets, end, minefields, channels, space, geopolitics, weapon employment, air tactics, ammunition economy, fire reserve, air logistics, depth, engagement zones, events, briefings;
- decimal numbers are written with their decimal part (`12.0`);
- inline tables become sub-tables (`[objective.zone]`, `[[base.stock]]`);
- empty lists and absent optional keys are not written; a few keys are always written with their default value: `count` and `delay_min` of a unit, `heading` and `delay_min` of a formation, `value` and `phase` of an objective, `seed` and `description` of the header, `elevation_m` of a base, `lat`, `lon` and `radius_km` of a mission or objective zone (even when it is a polygon);
- values are kept as they are: a mission kind written `cap` remains `cap` as long as it is not changed in the editor, which shows it under its interface name.

The rewritten file is equivalent to the original: it loads in the same way. Only the layout changes.
