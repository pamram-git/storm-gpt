# 7. Behaviour tables

Several tables set automatic behaviours **for an entire side, or for a unit of that side**, whoever commands the side: weapon employment, air tactics and logistics, automatic depth control of submarines. They apply from the very first second, before any AI decision, and are equivalent to the settings the player makes during the simulation in the doctrine windows. To these are added the minefields laid before the start and their channels, which govern the behaviour of the mines, the zones of engagement, the fire reserve of given units and the ammunition economy.

The tactical reflexes of an entire side (evasion, torpedo avoidance, smoke…) are switched off by the `reflexes` key of `[[command]]` (5.8).

## 7.1 Weapon employment: `[[weapon_doctrine]]`

:::fiche [[weapon_doctrine]]
**Role**: sets, for a side or a unit and for a target domain, the number of rounds fired at the same target and the firing range as a share of the weapon's range.
**Required keys**: `side`, `domain`.
**Optional keys**: `unit`, `rounds`, `range_pct`.
**Defaults**: with no setting, 2 rounds against an aircraft, 4 against a ship, 1 against a land or subsurface target; firing at 85 % of range against an aircraft, 90 % otherwise.
**Checks**: known side, domain and unit, unit of the side, value bounds.
**See also**: volume 3 (8.5.4).
:::

| Key | Type | Values | Role |
|---|---|---|---|
| `side` | string | side | side concerned |
| `unit` | string | name of a unit of the side | if present, the setting applies only to this unit |
| `domain` | string | `air`, `surface`, `land` (`sol`), `subsurface` (`sous-marin`) | domain of the target |
| `rounds` | integer | 1 to 8; 0 or absent: inherited | rounds fired at the same target |
| `range_pct` | integer | 30 to 100; 0 or absent: inherited | firing range, as a percentage of the weapon's range |

One line applies to one target domain; write one line per domain to set. A unit's setting takes precedence over its side's, which takes precedence over the default. A missing (or zero) value takes the level above.

:::attention
The domain is written here as `land` or `sol`, and not `terre` as in the other tables: `domain = "terre"` is refused. Two lines for the same side (or the same unit) and the same domain do not add up: the second replaces the first, including for the value it does not write.
:::

```toml
# (extract)
[[weapon_doctrine]]
side = "red"
domain = "air"
rounds = 1
range_pct = 70

[[weapon_doctrine]]
side = "blue"
unit = "Admiral Essen"
domain = "surface"
rounds = 8
```

The first setting makes the red side fire a single missile per aircraft, and closer in (70 % of range): economical and more accurate, but exposed for longer. The second makes a frigate fire salvoes of eight missiles against ships.

**Interception of munitions.** The `rounds` setting of the `air` domain, when it is written for the side or for the unit, also sets the number of interceptors the side fires at most at one incoming munition (cruise missile, attack drone): 1 with `rounds = 1`, 2 with any higher value. Without an `air` line, the cap stays at two interceptors per munition (volume 2, 6.4.3). It is a game rule: `rounds = 1` saves interceptors against waves of drones.

| Message | Cause |
|---|---|
| `weapon_doctrine: unknown side "…"` | unknown side |
| `weapon_doctrine: unknown domain "…" (air, surface, land, subsurface; terre, sous-marin)` | unknown domain |
| `weapon_doctrine: no unit named "…"` | unknown unit |
| `weapon_doctrine: rounds … (1 to 8)` | more than 8 rounds |
| `weapon_doctrine: range_pct … (30 to 100)` | range out of bounds |
| `weapon_doctrine: unit "…" is not of side …` | the unit is not of this side |

## 7.2 Air tactics: `[[air_tactics]]`

:::fiche [[air_tactics]]
**Role**: switches on or off, for a side or an aircraft, four crew tactics and two game rules.
**Required keys**: `side`.
**Optional keys**: `unit`, `crank`, `notch`, `emcon`, `profile`, `radar_battery`, `plan_first`.
**Defaults**: all four tactics active, both game rules inactive.
**Checks**: known side and unit, unit of the side.
**See also**: volume 1 (9.4.3), volume 2 (2.5), volume 3 (6.6 and 8.5.1).
:::

| Key | Type | Tactic |
|---|---|---|
| `side` | string | side concerned |
| `unit` | string | if present, an aircraft of the side |
| `crank` | boolean | **crank**: after firing a radar-guided missile that still needs it, the shooter puts the target 50° off its nose to close more slowly while keeping it in its radar |
| `notch` | boolean | **notch**: targeted by a radar-guided missile, the aircraft puts the guiding radar on its beam and descends below it to get lost in the Doppler filter |
| `emcon` | boolean | **threat silence**: an aircraft that does not need its radar switches it off while it knows it is within a threat, and switches it back on to fire |
| `profile` | boolean | **attack profile**: on the attack leg, the aircraft goes round known defences, flies low as it approaches them and climbs to release its unguided bombs |
| `radar_battery` | boolean | game rule **batteries known by their radar** (default `false`): a surface-to-air battery whose radar or command post the side has identified, but none of its launchers, counts as a known defence for `emcon` and `profile` (radars off, low flight, detour); without the rule, it counts only for escort jamming |
| `plan_first` | boolean | game rule **flight plan first** (default `false`): a stand-off strike (`standoff`, 6.3.2) with waypoints (6.4) follows its plan up to the release line, then the rule of the line applies (release, return); the departure time follows the duration of the plan; without the rule, the aircraft fly straight to the line |

A missing key keeps the side's setting, or the default (active for a tactic, inactive for a game rule); an aircraft's setting takes precedence over its side's. The scenario overrides the doctrine of an AI side (volume 3, 8.5.6). The doctrines' names are accepted too: `emcon_threat` for `emcon`, `attack_profile` for `profile`.

```toml
# (extract)
[[air_tactics]]
side = "red"
crank = false
notch = false

[[air_tactics]]
side = "red"
unit = "Sokol 1"
notch = true
```

Here, the red pilots neither crank nor notch, except the flight leader “Sokol 1”, who notches.

**The two game rules.** `radar_battery` and `plan_first` are game simplifications, inactive by default: a scenario without these keys keeps the former behaviour. The player can also set them in Doctrine and ROE and in an aircraft's unit card (volume 1, 9.4.3). During the simulation, the engine receives them through the journaled order `SetAirTactic`, numbers 4 (`radar_battery`) and 5 (`plan_first`), like tactics 0 to 3; the setting is kept in the save.

```toml
# (extract)
[[air_tactics]]
side = "blue"
radar_battery = true
plan_first = true
```

Here, the blue aircraft also avoid the batteries known by their radar alone, and their stand-off strikes follow their waypoints up to the release line.

| Message | Cause |
|---|---|
| `air_tactics: unknown side "…"` | unknown side |
| `air_tactics: no unit named "…"` | unknown unit |
| `air_tactics: unit "…" is not of side …` | the unit is not of this side |
| `air_tactics: two lines for side …` | two lines for the same side, or the same unit |

## 7.3 Air logistics: `[[air_logistics]]`

:::fiche [[air_logistics]]
**Role**: switches on or off, for a side, four air logistics behaviours.
**Required keys**: `side`.
**Optional keys**: `loadout`, `relief`, `aar`, `relief_pool`.
**Defaults**: `loadout` active, `relief` inactive, `aar` active, `relief_pool` inactive.
**Checks**: known side (`air_logistics: unknown side "…"`).
**See also**: 2.10 (Command tab), 6.8 (setting per mission), volume 2 (2.6), volume 3 (8.5.2).
:::

| Key | Type | Default | Behaviour |
|---|---|---|---|
| `side` | string | — | side concerned |
| `loadout` | boolean | active | **automatic configuration**: on rearming, the aircraft takes from its base's stock the published configuration suited to its mission |
| `relief` | boolean | inactive | **continuous patrol**: half the aircraft hold the station, the others wait on the ground and take off in time to each relieve one before its return level (combat air patrol, airborne early warning, air-to-air refuelling) |
| `aar` | boolean | active | **air-to-air refuelling**: an aircraft short of fuel joins the nearest tanker on station rather than returning |
| `relief_pool` | boolean | inactive | **relief from the base**: a continuous patrol with no spare aircraft draws an aircraft of the same type, with no mission, from the same base |

This table has no `unit` key: fine-tuning is done mission by mission (6.8), and a mission's setting overrides the side's. For an AI side, these settings prevail over the doctrine: the AI does not change them (volume 3, 8.5.6). The doctrines' names are accepted too: `auto_loadout` for `loadout`, `continuous` or `continuous_cap` for `relief`, `refuel` or `air_refuel` for `aar`.

The editor's Command tab writes this table; a line whose settings have all returned to the default is deleted.

```toml
# (extract)
[[air_logistics]]
side = "blue"
relief = true
relief_pool = true
```

## 7.4 Automatic depth control of submarines: `[[sub_reflex]]`

:::fiche [[sub_reflex]]
**Role**: switches on or off, for a side or a submarine, the automatic depth reflex.
**Required keys**: `side`, `depth`.
**Optional keys**: `unit`.
**Defaults**: with no line, the reflex is active for all.
**Checks**: known side and unit, unit of the side.
**See also**: volume 2 (3.4.5), volume 3 (8.5.3).
:::

| Key | Type | Role |
|---|---|---|
| `side` | string | side concerned |
| `unit` | string | if present, a submarine of the side |
| `depth` | boolean | `true`: reflex active; `false`: reflex switched off |

Without orders, the crew chooses its submarine's depth on its own, every ten seconds: launch depth, going deep to escape an anti-submarine threat, snorkelling when the battery runs low, diving below the layer near a surface contact, radio schedule, otherwise patrol depth (volume 2, 3.4.5). The `depth_m` depth given to the unit is only its starting and patrol depth. Switch off the reflex for a submarine that the scenario wants to keep at a given depth, for example for a demonstration.

```toml
# (extract)
[[sub_reflex]]
side = "blue"
unit = "Suffren"
depth = false
```

| Message | Cause |
|---|---|
| `sub_reflex: unknown side "…"` | unknown side |
| `sub_reflex: no unit named "…"` | unknown unit |
| `sub_reflex: unit "…" is not of side …` | the unit is not of this side |

## 7.5 Minefields: `[[minefield]]`

:::fiche [[minefield]]
**Role**: lays a minefield before the start of the simulation.
**Required keys**: `side`, `weapon`, `lat`, `lon`, `radius_km`, `count`.
**Optional keys**: `ship_count`, `moored_depth_m`, `own_risk`.
**Defaults**: bottom mines that target the first ship; harmless to their own side.
**Checks**: known side and weapon, weapon that is a mine, bounds of the options.
**See also**: 2.6 (Map tab), volume 2 (3.5).
:::

| Key | Type | Unit | Default | Role |
|---|---|---|---|---|
| `side` | string | — | required | laying side |
| `weapon` | string | — | required | key of the mine |
| `lat`, `lon` | numbers | degrees | required | centre of the field |
| `radius_km` | number | km | required | radius of the field (at least 100 m) |
| `count` | integer | — | required | number of mines requested |
| `ship_count` | integer | — | 1 | ship counter: the mine lets the first ships pass and only explodes under the n-th (1 to 10) |
| `moored_depth_m` | number | m | — (bottom mine) | moored mine, case at this depth below the surface (2 to 50 m) |
| `own_risk` | boolean | — | `false` | the mines also threaten their own side |

The mines are placed at random in the circle, where the bottom suits the chosen mine (the engine tries up to twenty locations per mine); they are **armed from the start**. A circle that contains little suitable water may therefore hold fewer mines than requested. A moored mine is laid in waters deeper than `moored_depth_m` + 5 m. No mine is laid in a channel of the laying side (7.6).

By default, a side's mines never target its own vessels: the laying side knows its fields. With `own_risk = true`, they also threaten the ships and submarines of their side, anywhere in the field except in a channel of their side.

The editor sets all these fields, options included (Map tab, 2.6).

```toml
# (extract)
[[minefield]]
side = "red"
weapon = "dbs:munition:mdm-1"
lat = 54.72
lon = 19.15
radius_km = 6
count = 24
ship_count = 2
own_risk = true
```

| Message | Cause |
|---|---|
| `minefield … (…): unknown side "…"` | unknown side; every message names the field by its rank in the file and its weapon: `minefield 2 (dbs:munition:…)` |
| `minefield … (…): unknown weapon "…"` | unknown weapon |
| `minefield … (…): … is not a mine` | the named weapon is not a mine |
| `minefield … (…): ship_count … (1 to 10)` | counter out of bounds |
| `minefield … (…): moored_depth_m … (2 to 50)` | mooring depth out of bounds |

## 7.6 Channels: `[[mine_channel]]`

:::fiche [[mine_channel]]
**Role**: declares a channel through a side's minefields: a polyline and a width.
**Required keys**: `side`, `points`, `width_m`.
**Optional keys**: `known_by`.
**Defaults**: only the laying side knows the channel.
**Checks**: known sides, at least two points, width from 50 to 5,000 m.
**See also**: volume 2 (3.5.5).
:::

| Key | Type | Unit | Role |
|---|---|---|---|
| `side` | string | — | side whose fields are crossed |
| `points` | list of [lat, lon] | degrees | axis of the channel, at least two points |
| `width_m` | number | m | total width, from 50 to 5,000 m |
| `known_by` | list of sides | — | other sides that know the channel |

A channel acts in two ways: no mine of the side is laid in it (scenario fields as well as minelaying during the simulation), and a mine of the side does not explode under a unit that is in it **if that unit's side knows the channel**. The laying side always knows it; another side only if it appears in `known_by`. Channels are read before the fields are laid: a field whose circle covers a channel leaves the channel clear. Nothing marks the channel on the map.

```toml
# (extract)
[[mine_channel]]
side = "red"
points = [[54.60, 19.60], [54.75, 19.95], [54.90, 20.10]]
width_m = 600
```

| Message | Cause |
|---|---|
| `mine_channel … (…): unknown side "…"` | unknown side or side in `known_by` |
| `mine_channel … (…): at least two points` | fewer than two points |
| `mine_channel … (…): width … m (50 to 5000)` | width out of bounds |

## 7.7 Zones of engagement: `[[roe_zone]]`

:::fiche [[roe_zone]]
**Role**: ties a side's rule of engagement to a zone, for the contacts inside the zone.
**Mandatory keys**: `side`, `roe`, `zone`.
**Optional keys**: `name`.
**Defaults**: without a line, no zone: the usual rules apply.
**Checks**: known side, known rule, valid zone (circle of positive radius or polygon of three points or more, on the globe).
**See also**: volume 2 (6.1.8).
:::

| Key | Type | Values | Role |
|---|---|---|---|
| `side` | string | side | side whose units apply the rule |
| `roe` | string | `free`, `tight`, `hold` (or `libres`, `restreintes`, `tenues`) | rule for the contacts inside the zone |
| `zone` | zone (6.2.3) | circle `lat`, `lon`, `radius_km`, or `polygon` of [lat, lon] points | extent of the zone |
| `name` | string | free text | name shown on the map and in the "Doctrine and ROE" window |

A zone's rule comes before those of the side, missions and formations, never before a unit's own rule (`roe` of `[[unit]]` or of `[[formation]]`). Where several zones of one side overlap, the most restrictive applies. Zones are numbered in the file's order; the player may change or remove them during the simulation.

```toml
# (excerpt)
[[roe_zone]]
side = "blue"
name = "Gdańsk"
roe = "hold"
zone = { lat = 54.35, lon = 18.65, radius_km = 25 }

[[roe_zone]]
side = "blue"
roe = "free"
zone = { polygon = [[55.2, 19.0], [55.2, 20.0], [55.6, 20.0], [55.6, 19.0]] }
```

The first setting forbids the blue side any automatic fire at the contacts over the city; the second frees fire in an offshore corridor, whatever the side's rule.

| Message | Cause |
|---|---|
| `roe_zone: unknown side "…"` | unknown side |
| `roe_zone …: unknown roe "…" (free, tight, hold)` | unknown rule |
| `roe_zone …: a polygon zone needs at least 3 points [lat, lon] (… given)` | polygon of fewer than three points |
| `roe_zone …: zone radius_km … (more than 0; or a polygon of 3 points or more)` | circle without radius |

## 7.8 The fire reserve: `[[fire_reserve]]`

:::fiche [[fire_reserve]]
**Role**: makes units keep a share of their rounds, which their automatic fire does not spend; only an attack order can fire them.
**Required keys**: `units`, `pct`.
**Optional keys**: none.
**Defaults**: without a line, no reserve.
**Checks**: known units, share from 1 to 100.
**See also**: volume 1 (6.2.4, 8.3).
:::

| Key | Type | Values | Role |
|---|---|---|---|
| `units` | list of strings | unit names | units that keep a reserve, of any side |
| `pct` | integer | 1 to 100 | share kept of each weapon, as a percentage of what the unit carries at the start, rounded up |

**Game rule.** Each unit named keeps `pct` % of each of its weapons, counted on its load at loading and rounded up: with `pct = 20` and eight Hellfire, it keeps two. Its automatic fire (weapons free, missions) stops when only these rounds are left; an attack order can fire them. The automatic defence against incoming munitions (volume 2, 6.4) ignores it. The player also sets the reserve of their units during the simulation (**Fire reserve** list of the unit card: none, 20, 50 or 100 %); the reserve is recorded in the save.

```toml
# (excerpt)
[[fire_reserve]]
units = ["Scout 1", "Scout 2"]
pct = 20
```

The two helicopters thus keep a fifth of their missiles for the target the player will designate, instead of firing everything at the first armoured vehicles they meet.

| Message | Cause |
|---|---|
| `fire_reserve: pct … (1 to 100)` | share of zero or above 100 |
| `fire_reserve: no unit named "…"` | unknown unit |

## 7.9 Ammunition economy: `[[ammo_economy]]`

:::fiche [[ammo_economy]]
**Role**: switches on or off, for a side or one of its units, the ammunition economy: automatic fire keeps its expensive missiles for close threats.
**Required keys**: `side`, `on`.
**Optional keys**: `unit`.
**Defaults**: without a line, the rule is inactive for all.
**Checks**: known side, unit of the side, a single line per side or per unit.
**See also**: volume 1 (8.3.1).
:::

| Key | Type | Values | Role |
|---|---|---|---|
| `side` | string | `blue`, `red` (`bleu`, `rouge`) | side concerned |
| `unit` | string | name of a unit of the side | if present, the setting applies to this unit only |
| `on` | boolean | `true`, `false` | rule active or inactive |

**Game rule.** It is a game simplification, with no price of the equipment. An **expensive missile** is a guided missile of more than 100 kg at launch, or with more than 20 km of air reach. A **cheap target** is a slow one-way munition (under 100 m/s in flight and in the catalogue) or an aircraft of the `decoy-drone` category. For a unit where the rule is active, the automatic choice of weapon leaves expensive missiles aside against a cheap target, unless it is less than 5 km away, in slant distance, from the launcher or from a living unit of the side covered by a `proteger` objective (10.2). The other weapons remain available. The orders where the player chooses the weapon are not concerned.

A unit's setting takes precedence over its side's. The lines apply at the first second, through the journaled order `SetAmmoEconomy`; the player also sets the rule during the simulation (**Doctrine and ROE** window, **Ammunition economy** part), and the setting is kept in the save.

```toml
# (extract)
[[ammo_economy]]
side = "blue"
on = true

[[ammo_economy]]
side = "blue"
unit = "Biała 1"
on = false
```

The whole blue side saves its expensive missiles, except “Biała 1”, which fires with all its weapons.

| Message | Cause |
|---|---|
| `ammo_economy: unknown side "…" (blue or red; bleu, rouge)` | unknown side |
| `ammo_economy: side "neutral": the neutral side is only for units and formations (blue or red here)` | neutral side |
| `ammo_economy: no unit "…" of side …` | unknown unit, or of another side |
| `ammo_economy: duplicate scope for side … and unit …` | two lines for the same side, or the same unit |
