# 11. Environment: weather, space, GNSS, geopolitics and cyber

This chapter describes the tables that set the framework of the simulation: the weather of the theatre and how it evolves, the space domain and its jamming, geopolitics and cyber teams. Geopolitical events have their own chapter (9).

## 11.1 Weather: `[weather]`

The weather of a scenario is made up of **background weather**, valid over the whole theatre and for the whole simulation, of **zones** (polygons that can drift and change over time) and of **fronts** (lines that move with their band of bad weather). At a given point, the zone or the front prevails over the background weather, with a gradual transition at their edge.

### 11.1.1 Background weather

:::fiche [weather]
**Role**: background weather of the theatre; also contains the zones and fronts.
**Required keys**: none.
**Optional keys**: `wind_from`, `wind_kt`, `cloud_cover`, `cloud_base_m`, `cloud_top_m`, `precip`, `precip_mm_h`, `visibility_km`, `temperature_c`; sub-tables `[[weather.zone]]` and `[[weather.front]]`.
**Defaults**: no wind, clear sky, clouds between 3,000 and 3,000 m, no precipitation, visibility 10 km, 15 °C.
**Checks**: known `precip` (`precip "…": none, rain or snow`); `cloud_cover` clamped between 0 and 1.
**See also**: 2.4.2 and 2.4.3 (General tab), volume 2 (5.3.4, visibility and clouds).
:::

| Key | Type | Unit | Default | Role |
|---|---|---|---|---|
| `wind_from` | number | degrees | 0 | direction the wind blows from |
| `wind_kt` | number | kt | 0 | wind strength at ground level |
| `cloud_cover` | number | 0 to 1 | 0 | share of the sky covered (3/8 is written 0.375) |
| `cloud_base_m` | number | m | 3,000 | cloud base |
| `cloud_top_m` | number | m | 3,000 | cloud top |
| `precip` | string | — | `none` | precipitation: `none`, `rain`, `snow` |
| `precip_mm_h` | number | mm/h | 0 | precipitation intensity |
| `visibility_km` | number | km | 10 | horizontal visibility |
| `temperature_c` | number | °C | 15 | air temperature |

These conditions affect optical and infrared sensors, radar attenuation by rain, sea state, flight and the employment of aircraft. Wind increases with altitude up to 1,000 m. The editor sets all the keys except `cloud_top_m`.

```toml
[weather]
wind_from = 230
wind_kt = 12
cloud_cover = 0.5
cloud_base_m = 1500
cloud_top_m = 4000
visibility_km = 20
temperature_c = 9
```

### 11.1.2 Weather zones: `[[weather.zone]]`

:::fiche [[weather.zone]]
**Role**: a zone of different weather, as a polygon, which can drift and evolve over time.
**Required keys**: `name`, `polygon`.
**Optional keys**: `step` (without steps, the zone keeps the theatre conditions), `drift_to` and `drift_kt` (together), `edge_km`, `showers`, `cell_km`.
**Defaults**: stationary; sharp edge; uniform precipitation; 25 km cells.
**Checks**: at least three points (`weather zone …: at least 3 points`).
**See also**: 2.4.3.
:::

| Key | Type | Unit | Default | Role |
|---|---|---|---|---|
| `name` | string | — | required | name of the zone |
| `polygon` | list of [lat, lon] | degrees | required | outline at the start of the simulation, at least three points |
| `drift_to` | number | degrees | — | direction in which the zone moves |
| `drift_kt` | number | kt | — | speed of movement |
| `edge_km` | number | km | 0 | width of the gradual edge, over which the zone fades out |
| `showers` | number | 0 to 1 | 0 | showery character: 0 uniform, 1 highly cellular (precipitation varies from 0 to twice the zone's intensity) |
| `cell_km` | number | km | 25 | size of the shower cells |
| `step` | array `[[weather.zone.step]]` | — | required | conditions of the zone over time (11.1.4) |

The zone only drifts if `drift_to` **and** `drift_kt` are given; one without the other is ignored.

### 11.1.3 Fronts: `[[weather.front]]`

:::fiche [[weather.front]]
**Role**: a weather front, a line that moves with its band of bad weather ahead of and behind it.
**Required keys**: `name`, `kind`, `line`.
**Optional keys**: `step` (without steps, the theatre conditions), `drift_to` and `drift_kt` (together), `behind_km`, `ahead_km`, `edge_km`, `showers`, `cell_km`.
**Defaults**: bands according to the type; 40 km edge; showers 0.6; 25 km cells.
**Checks**: known type (`weather front …: kind "…" (cold, warm, occluded or stationary)`), at least two points (`weather front …: at least 2 points`).
**See also**: 2.4.3.
:::

| Key | Type | Unit | Default | Role |
|---|---|---|---|---|
| `name` | string | — | required | name of the front |
| `kind` | string | — | required | `cold`, `warm`, `occluded`, `stationary` |
| `line` | list of [lat, lon] | degrees | required | line of the front at the start, at least two points |
| `drift_to`, `drift_kt` | numbers | degrees, kt | — | direction and speed of movement |
| `behind_km` | number | km | according to the type | width of the band behind the line |
| `ahead_km` | number | km | according to the type | width of the band ahead of the line |
| `edge_km` | number | km | 40 | gradual edge |
| `showers` | number | 0 to 1 | 0.6 | showery character |
| `cell_km` | number | km | 25 | size of the cells |
| `step` | array `[[weather.front.step]]` | — | required | conditions under the front over time |

| Type | Band behind | Band ahead | Weather |
|---|---|---|---|
| `cold` | 150 km | 30 km | rain mainly behind the line |
| `warm` | 50 km | 250 km | rain mainly ahead of the line |
| `occluded` | 150 km | 150 km | on both sides |
| `stationary` | 100 km | 100 km | on both sides |

“Behind” and “ahead” are understood relative to the direction of movement of the front. Precipitation is heavier near the line.

### 11.1.4 Steps

The conditions of a zone or a front are written in dated **steps**: each `[[weather.zone.step]]` (or `[[weather.front.step]]`) gives a time `at_min`, in minutes after the start, and the conditions that change at that time, with the same keys as the background weather. A key missing from a step **inherits** from the previous step, and the first step inherits from the background weather. Steps are sorted by time.

| Key | Type | Unit | Role |
|---|---|---|---|
| `at_min` | number | min | time of the step, required |
| `wind_from`, `wind_kt`, `cloud_cover`, `cloud_base_m`, `cloud_top_m`, `precip`, `precip_mm_h`, `visibility_km`, `temperature_c` | as in 11.1.1 | — | conditions that change |

Always write a first step at `at_min = 0`: it sets the conditions of the zone from the start. The editor only sets this first step; it keeps the following ones, and their time can be moved in the timeline.

```toml
# (extract)
[[weather.front]]
name = "Front de pluie"
kind = "cold"
line = [[53.0, 15.0], [55.0, 15.6], [57.5, 15.9], [60.0, 16.4]]
drift_to = 75
drift_kt = 20
behind_km = 170
ahead_km = 25
edge_km = 40
showers = 0.6

[[weather.front.step]]
at_min = 0
wind_from = 240
wind_kt = 25
cloud_cover = 1.0
cloud_base_m = 500
cloud_top_m = 7000
precip = "rain"
precip_mm_h = 4
visibility_km = 4
temperature_c = 8

[[weather.front.step]]
at_min = 600
wind_kt = 30
visibility_km = 3
```

This cold front coming from the west at 20 kt reaches the Polish coast around T+5 h; at T+10 h, the wind strengthens and visibility drops further in the rain.

```toml
# (extract)
[[weather.zone]]
name = "Brouillard du Frisches Haff"
polygon = [[54.30, 19.40], [54.55, 19.85], [54.45, 20.10], [54.25, 19.70]]
edge_km = 10

[[weather.zone.step]]
at_min = 0
cloud_cover = 1.0
cloud_base_m = 100
cloud_top_m = 400
visibility_km = 0.4
wind_kt = 3

[[weather.zone.step]]
at_min = 180
visibility_km = 5
cloud_base_m = 400
```

A bank of morning fog that lifts after three hours.

## 11.2 Space: `[space]`

The space domain (imaging, signals intelligence, early warning, communication and navigation satellites; GNSS and satellite jamming; anti-satellite weapons) is described in volume 2, chapter 7. It only acts if the player has enabled it in their Options and if the scenario does not disable it. The `[space]` section is optional: without it, space applies with its default settings.

:::fiche [space]
**Role**: disables space for this scenario, sets its reference point, adds satellites to or removes them from the sides, sets jamming and the space weapons rule.
**Required keys**: none.
**Optional keys**: `enabled`, `area`, `gnss_kaliningrad`, `starlink`, `roe`; sub-tables `[[space.side]]`, `[[space.gnss_zone]]`, `[[space.satcom_zone]]`.
**Defaults**: space according to the Options; reference point at the centre of the units; satellites by nation and by alliance; neither Kaliningrad jamming nor Starlink; space weapons forbidden.
**Checks**: sides, satellite systems, rules and radii checked (11.2.5); only when space is active.
**See also**: 2.4.4, 2.6, volume 2 (7.0 to 7.6, 8.3).
:::

| Key | Type | Unit | Default | Role |
|---|---|---|---|---|
| `enabled` | boolean | — | — | `false`: no space in this scenario, whatever the Options; `true`: according to the Options (and taken into account by the ten-minute test) |
| `area` | [lat, lon] | degrees | centre of the units | reference point for calculating passes |
| `gnss_kaliningrad` | boolean | — | `false` | background GNSS jamming from Kaliningrad |
| `starlink` | boolean | — | `false` | only the blue side's Starlink terminals work, and they can be jammed |
| `roe` | table of sides | — | `interdites` | space weapons rule per side |
| `side` | array `[[space.side]]` | — | — | satellite systems added or removed |
| `gnss_zone` | array `[[space.gnss_zone]]` | — | — | GNSS jamming zones |
| `satcom_zone` | array `[[space.satcom_zone]]` | — | — | satellite communications jamming zones |

### 11.2.1 The sides' satellites

With space active, each side receives the satellites of its nations and its alliance: on one side the NATO members and the European Union, on the other Russia and Belarus. A side's alliance is decided from the nations of its units. When the two sides are in different alliances, each system goes to the side of its alliance; otherwise, to the side whose units include the most of its nations. Satellites whose orbital elements are public fly on those elements; the others on reference orbits, whose arrangement depends on the scenario's seed.

`[[space.side]]` corrects this distribution:

| Key | Type | Role |
|---|---|---|
| `side` | string | side concerned, required |
| `add` | list of `dbs:satellite:…` keys | systems given to the side (removed from the other if it had them) |
| `remove` | list of `dbs:satellite:…` keys | systems removed from the side (they go to nobody) |

```toml
# (extract)
[[space.side]]
side = "blue"
add = ["dbs:satellite:cso", "dbs:satellite:sar-lupe"]

[[space.side]]
side = "red"
remove = ["dbs:satellite:kondor-fka"]
```

### 11.2.2 The reference point

Satellite passes over the theatre are calculated around a point: by default the geographical centre of all the units of the scenario; `area = [lat, lon]` imposes another. A scenario without units must give `area`.

### 11.2.3 Starlink

Without the option, every Starlink terminal works, on both sides. With `starlink = true`, only the blue side's terminals work (coverage everywhere), and they can be jammed by satellite communications jamming zones and by enemy jammers (volume 2, 7.4).

### 11.2.4 The space weapons rule

`roe` gives, for each side, the rule for using weapons against satellites:

| Value | Permits |
|---|---|
| `interdites` (`forbidden`) | no space weapon (default) |
| `reversibles` (`réversibles`, `reversible`) | laser dazzling and jamming, reversible effects |
| `tout` (`all`) | also the destructive anti-satellite shot |

Side names are written here as `blue` and `red` only. An AI side only attempts an anti-satellite shot at expert level and with the `tout` rule, which it never raises on its own; with geopolitics active, the anti-satellite shot also requires level 4 of the escalation ladder (volume 2, 7.5).

```toml
[space]
gnss_kaliningrad = true
roe = { red = "tout" }
```

### 11.2.5 Loader messages

| Message | Cause |
|---|---|
| `space: unknown side "…"` | unknown side in `[[space.side]]` |
| `space: no satellite system "…" in the base` | unknown system in `add` or `remove` |
| `space: no unit and no [space] area` | neither units nor reference point |
| `space: roe: side "…" (red or blue)` | unknown side in `roe` (`bleu` and `rouge` are refused here) |
| `space: roe …: "…" (interdites, reversibles or tout)` | unknown rule |
| `space: gnss zone …: radius_ground_km must be positive` | zero or negative radius |
| `space: satcom zone …: radius_km must be positive` | zero or negative radius |

These checks only take place if space is active; the editor's check, which builds the scenario without space, does not perform them (2.11).

## 11.3 GNSS and satellite jamming

### 11.3.1 GNSS jamming zones: `[[space.gnss_zone]]`

:::fiche [[space.gnss_zone]]
**Role**: a satellite navigation jamming zone, centred on a point.
**Required keys**: `name`, `center`, `radius_ground_km`.
**Optional keys**: `radius_air_km`, `spoof_km`.
**Defaults**: radius against aircraft equal to the ground radius; no spoofing.
**Checks**: positive ground radius.
**See also**: 2.6, volume 2 (8.3).
:::

| Key | Type | Unit | Default | Role |
|---|---|---|---|---|
| `name` | string | — | required | name of the zone |
| `center` | [lat, lon] | degrees | required | centre of the jamming |
| `radius_ground_km` | number | km | required | radius of effect against receivers on the ground |
| `radius_air_km` | number | km | ground radius | radius of effect against airborne receivers |
| `spoof_km` | number | km | 0 | spoofing: position offset imposed on receivers |

The background jamming from Kaliningrad (`gnss_kaliningrad = true`) is equivalent to a zone centred on the oblast (54.71° N, 20.51° E), of 150 km against the ground and 400 km against aircraft, without spoofing. Jamming degrades unit navigation and the guidance of satellite-guided weapons (volume 2, 8.3).

```toml
# (extract)
[[space.gnss_zone]]
name = "Brouilleurs de Sébastopol"
center = [44.60, 33.50]
radius_ground_km = 60
radius_air_km = 150
spoof_km = 2
```

### 11.3.2 Satellite communications jamming zones: `[[space.satcom_zone]]`

:::fiche [[space.satcom_zone]]
**Role**: a jamming zone for satellite communication terminals.
**Required keys**: `name`, `center`, `radius_km`.
**Optional keys**: none.
**Defaults**: none.
**Checks**: positive radius.
**See also**: 2.6, volume 2 (7.4).
:::

| Key | Type | Unit | Role |
|---|---|---|---|
| `name` | string | — | name of the zone |
| `center` | [lat, lon] | degrees | centre |
| `radius_km` | number | km | radius of effect on terminals |

Jamming zones, GNSS and satellite alike, only take effect if space is active.

## 11.4 Geopolitics and cyber: `[geopolitics]`

Geopolitics frames the war: a four-level **escalation ladder** sets what each side is allowed to do, a **political authority** grants or refuses escalations after a delay, three **gauges** measure the side's support, and acts committed beyond what is permitted are paid for in legitimacy. **Cyber teams** conduct operations against the opponent's assets. Volume 2 (9.0 and 9.1) describes these rules.

The module only acts if the scenario has a `[geopolitics]` section (without `enabled = false`) and if the player has enabled geopolitics in their Options. Without the section, there are no levels, no gauges and no cyber.

:::fiche [geopolitics]
**Role**: enables geopolitics for this scenario and sets the political delay, the legitimacy threshold, the territory frame and the cyber teams; contains the sides and the events.
**Required keys**: none; the section alone enables the module.
**Optional keys**: `enabled`, `delay_h`, `legitimacy_min`, `area`, `cyber`; sub-tables `[[geopolitics.side]]` and `[[geopolitics.event]]`.
**Defaults**: political delay 2 h; minimum legitimacy 40; frame of the units widened by 8° in latitude and 15° in longitude; two cyber teams per side.
**Checks**: well-formed frame, known sides, levels and countries (11.4.4); only when geopolitics is active.
**See also**: 9 (events), volume 2 (9.0 and 9.1), volume 3 (8.7).
:::

| Key | Type | Unit | Default | Role |
|---|---|---|---|---|
| `enabled` | boolean | — | — | `false`: geopolitics disabled for this scenario despite the section |
| `delay_h` | number | h | 2 | response delay of the political authority to an escalation request |
| `legitimacy_min` | number | 0 to 100 | 40 | legitimacy below which a request is refused |
| `area` | [west, south, east, north] | degrees | widened frame of the units | frame to which territories are clipped |
| `cyber` | table of sides | teams | 2 per side | number of cyber teams of each side; 0: none |
| `side` | array `[[geopolitics.side]]` | — | — | levels, territories and gauges of the sides |
| `event` | array `[[geopolitics.event]]` | — | — | scenario events (chapter 9) |

```toml
[geopolitics]
delay_h = 1
legitimacy_min = 35
area = [12.0, 52.0, 26.0, 58.0]
cyber = { blue = 2, red = 3 }
```

### 11.4.1 Territories

Each side has a territory: by default, the land of the countries of its units that are in its alliance (code `UK` read as `GB`; the European Union does not count as a country), clipped to the `area` frame. The land of the other countries in the frame is **neutral**: a strike there is a violation at any level. `[[geopolitics.side]]` corrects these territories.

### 11.4.2 Sides: `[[geopolitics.side]]`

| Key | Type | Unit | Default | Role |
|---|---|---|---|---|
| `side` | string | — | required | side concerned |
| `level` | integer or string | 1 to 4 | `crise` (1) | authorised escalation level at the start (names in 9.2) |
| `add` | list of ISO codes | — | — | countries added to the side's territory (removed from the other) |
| `remove` | list of ISO codes | — | — | countries removed from the side's territory (they become neutral) |
| `polygon` | list of polygons of [lon, lat] | degrees | — | zones added to the territory (occupied zones, for example), at least three points each |
| `legitimacy` | number | 0 to 100 | 60 | legitimacy at the start |
| `opinion` | number | 0 to 100 | 60 | national opinion at the start |
| `cohesion` | number | 0 to 100 | 70 | alliance cohesion at the start |

:::attention
The `polygon` key is written as **[longitude, latitude]**, the reverse of all other positions in the file, and the `area` frame as [west, south, east, north]. Since lot M29, prefer `territory`, in [latitude, longitude] like the rest of the file, and `bounds = { south, west, north, east }`; the old keys keep their meaning (4.3.6).
:::

```toml
# (extract)
[[geopolitics.side]]
side = "blue"
level = "crise"
add = ["SE"]
legitimacy = 70

[[geopolitics.side]]
side = "red"
level = 2
opinion = 55
polygon = [[[22.0, 54.2], [23.0, 54.2], [23.0, 54.6], [22.0, 54.6]]]
```

Here, Sweden counts as blue territory from the start, and the red side, authorised for limited conflict from the outset, holds a zone of the Suwałki Gap.

### 11.4.3 Cyber

Each side has two cyber teams, unless `cyber` gives another number; 0 removes cyber from a side. Operations (reconnaissance, disruption of networks, of a radar, of a base…) and their detection are described in volume 2 (9.1). An AI side conducts cyber operations at veteran and expert levels.

An AI side never exceeds the authorised escalation level: the engine restrains its fire. It requests escalation according to its profile, the cautious one never (volume 3, 8.7).

### 11.4.4 Loader messages

| Message | Cause |
|---|---|
| `geopolitics: no unit and no area` | neither units nor frame |
| `geopolitics: area […]: [west, south, east, north]` | frame in the wrong order |
| `geopolitics: side: unknown side "…"` | unknown side in `[[geopolitics.side]]` |
| `geopolitics: …: level … (1 to 4, crise, conflit limité, conflit ouvert, frappes en profondeur)` | unknown level |
| `geopolitics: …: no country "…" (ISO code, e.g. PL)` | unknown country in `add` |
| `geopolitics: …: a polygon needs at least three points` | polygon too short |
| `geopolitics: cyber: unknown side "…"` | unknown side in `cyber` |

The codes in `remove` are not checked: a misspelt code has no effect. As for space, these checks only take place with geopolitics active (2.11).
