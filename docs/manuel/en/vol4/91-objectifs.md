# 10. Objectives, victory and score

Objectives state what each side must achieve. They serve three purposes: the referee judges them and derives from them the **score** and the **verdict** of the debriefing; an AI side derives from them **its whole plan** (volume 3, 8.3); the end of the scenario can depend on them. This chapter describes the `[[objective]]` table, how each type of objective is judged, phases, the `[end]` table and the calculation of the verdict.

## 10.1 Principle

The referee examines each objective once per second, on the real state of the world (and not on what a side knows). At any moment, an objective is **achieved**, **missed** or **pending**. During the simulation, “take”, “destroy” and “endure” count as soon as they are achieved, and “protect” as soon as it is missed; “hold” and “deny” remain pending until the end. At the end of the simulation, each objective is judged on the state of the world at that moment, and any objective that is not achieved is missed.

## 10.2 The `[[objective]]` table

:::fiche [[objective]]
**Role**: an objective of a side, with its value and its phase.
**Required keys**: `side`, `name`, `kind`; depending on the type: `zone`, `units`, `until_min`.
**Optional keys**: `zone`, `domains`, `allowed`, `platforms`, `units`, `until_min`, `value`, `phase`.
**Defaults**: `value = 1`; `phase = 1`; `platforms` empty (all platforms); `domains` empty; `allowed = 0`.
**Checks**: known side and type, zone present, known domains, platforms and units, deadline present, `allowed` only for “deny” (10.6).
**See also**: 2.7 (Objectives tab), volume 3 (8.3).
:::

| Key | Type | Unit | Default | Role |
|---|---|---|---|---|
| `side` | string | — | required | side that must achieve the objective |
| `name` | string | — | required | name shown in the briefing, in the objectives window and in the debriefing |
| `kind` | string | — | required | type (10.2.1) |
| `zone` | zone (6.2.3) | — | — | zone of the objective: circle or polygon |
| `domains` | list | — | empty | “deny”: denied domains |
| `allowed` | integer | units | 0 | “deny”: tolerance, number of enemy units allowed in the zone |
| `platforms` | list of keys or names | — | empty | “destroy”, “neutralise”: targeted platforms |
| `units` | list of unit names | — | empty | “protect”: units to protect |
| `until_min` | number | min | — | “endure”: deadline, in minutes after the start |
| `value` | number | points | 1 | weight in the score and in the choice of the AI's effort |
| `phase` | integer | — | 1 | phase to which the objective belongs |

### 10.2.1 The seven types

| `kind` (accepted forms) | Achieved when… | Missed when… | Specific keys |
|---|---|---|---|
| `tenir` (`hold`) | no enemy land unit in the zone | at the end, if an enemy land unit is in the zone | `zone` |
| `prendre` (`take`) | land units of the side are in the zone and no enemy land unit is there | at the end, if it is not achieved | `zone` |
| `interdire` (`deny`) | at most `allowed` enemy units of the chosen domains in the zone (none by default) | at the end, if it is not achieved | `zone`, `domains`, `allowed` |
| `detruire` (`détruire`, `destroy`) | no targeted enemy unit left in the zone | at the end, if it is not achieved | `zone`, `platforms` |
| `neutraliser` (`neutralise`, `neutralize`) | no targeted enemy unit in the zone is in action: all are destroyed or out of action; judged at every moment | at the end, if it is not achieved at that moment | `zone`, `platforms` |
| `proteger` (`protéger`, `protect`) | all the named units are alive, even out of action | one of them is destroyed | `units` |
| `durer` (`endure`) | the deadline is reached | at the end, if the deadline is not reached | `until_min` |

**Land units** means land vehicles and systems that move: tanks, combat vehicles, launchers, mobile radars. Fixed installations do not count: a runway or a buried command post does not “hold” a zone and does not prevent it from being taken.

**“Deny”** judges the domains of `domains`: `air`, `surface`, `sous-marin` (`subsurface`), `terre` (`land`). A “deny” objective **without** a domain denies every domain.

**The tolerance of “deny”.** The key `allowed = N` accepts up to N enemy units of the chosen domains in the zone: the objective is achieved as long as there are no more than N, and must stay so for one hour without a break, as without a tolerance (10.3); the unit too many resets the count. Without `allowed`, or with `allowed = 0`, no enemy unit is accepted. The key is refused on another type of objective. It is an objective to give when a perfect barrier is out of reach: a few drones or a fast boat getting through do not lose it all. The player has the same setting (**Tolerance** field, volume 1, 9.3.2), and STORM Editor offers it in the objective's card (13.3).

```toml
# (excerpt)
[[objective]]
side = "blue"
name = "Deny the Gulf of Gdańsk"
kind = "interdire"
domains = ["surface", "sous-marin"]
allowed = 2
zone = { lat = 54.55, lon = 18.95, radius_km = 30 }
value = 10
```

**“Destroy”** targets the enemy units present in the zone, of all platforms or only of those listed in `platforms` (database keys, or exact names). The objective is achieved when none are left in the zone: destroyed, or gone out of the zone. In the editor, `platforms` is set with the **Platforms targeted** list.

```toml
# (extract)
[[objective]]
side = "blue"
name = "Couler les navires de débarquement"
kind = "detruire"
zone = { lat = 44.63, lon = 33.30, radius_km = 25 }
platforms = ["dbs:surface:ropucha"]
value = 10
```

**“Neutralise”** targets, like “destroy”, the enemy units of the zone (all, or those of `platforms`), but is content to put them **out of action**: a site struck by cruise missiles is more often out of action than destroyed. A unit only damaged still counts as in action. The objective is judged **at every moment**, without the one-hour hold of “hold”: it is achieved as long as all the targeted units are out of action or destroyed, and becomes pending again when one of them is repaired. While it is achieved, it counts for the phases, for the missions attached to it and for the scenario events; but it is never settled before the end and does not enter the running score. At the end, it is achieved if it is achieved at that moment.

```toml
# (extract)
[[objective]]
side = "blue"
name = "Neutralise the S-400 batteries"
kind = "neutraliser"
zone = { lat = 54.88, lon = 21.10, radius_km = 15 }
platforms = ["dbs:ground:s-400-tel", "dbs:ground:92n6e"]
value = 20
```

**“Protect”** names units by their name (numbered for a unit with a `count` greater than 1). The objective is missed as soon as one of them is destroyed. **Game rule**: only destruction counts; a unit out of action but repairable, a facility out of service for instance, remains protected. In the player's Missions and objectives window, the objective is served when each of its living units is assigned to a mission under way or waiting (volume 1, 9.1.1). For an AI side, it designates a defensive zone of 20 km around the units to protect that are still alive (volume 3, 8.3.1).

**“Endure”** has neither zone nor unit: it is achieved at the `until_min` deadline. It is the objective of a side that must hold out until a given time; the AI does not plan it.

### 10.2.2 Zones

The zone follows the rules of paragraph 6.2.3: a circle (`lat`, `lon`, `radius_km`) or a polygon of at least three points (`polygon`). The referee judges the objective on the exact polygon; the AI plans on the circle that contains it. A zone at sea suits “deny” and “destroy” objectives; a “hold” or “take” zone must contain land, since it is judged on land units.

### 10.2.3 Value

`value` weighs in the score: an achieved objective earns its value for its side, a missed objective deducts it. For an AI side, it multiplies the sector's rating and guides its main effort (volume 3, 8.3.2). Give values that express relative importance: 10 for the main objective, 3 to 5 for secondary objectives, 1 for minor objectives.

## 10.3 Phases

A side starts in phase 1. It moves to the next phase when **all** its objectives of the current phase are achieved, provided it has objectives in a later phase. The objectives of a phase not yet opened are judged like the others for the score, but an AI side only pursues those of its current phase.

Phases script an offensive: take a bridgehead in phase 1, exploit beyond it in phase 2; or a defence: hold for three hours, then counter-attack.

:::attention
For the phase change, a “hold” or “deny” objective must be achieved **without a break for one hour**, counted from the start of the current phase: a zone empty at the start therefore does not pass the phase in the first second. The other types count as soon as they are achieved. An enemy entering the zone resets the count.
:::

A phase is written as an integer from 1; the loader refuses a phase 0.

## 10.4 The end of the scenario: `[end]`

:::fiche [end]
**Role**: sets the end time and stop conditions; the first one reached ends the simulation.
**Required keys**: none.
**Optional keys**: `at`, `hours`, `objectives`, `score_margin`, `attrition_pct`, `attrition_domains`, `quiet_hours`.
**Defaults**: without `[end]` (or with an empty table), the simulation stops after the maximum duration set in the Options (96 h by default).
**Checks**: `at` or `hours`, not both; positive, bounded values (10.6).
**See also**: 2.4.5 (General tab), 2.9 (timeline).
:::

| Key | Type | Unit | Ends when… |
|---|---|---|---|
| `at` | string, UTC time | — | this time is reached (after the start) |
| `hours` | number | h | so many hours have elapsed since the start |
| `objectives` | string | — | all the objectives of the designated side are decided: `blue` (`bleu`), `red` (`rouge`), `any` (`un`, `either`) one or the other, `both` (`les-deux`) both |
| `score_margin` | number | points | a side leads by at least this number of points |
| `attrition_pct` | number | % (0 to 100) | a side has lost at least this share of its units |
| `attrition_domains` | list | — | domains counted for `attrition_pct`: `air`, `surface`, `sous-marin`, `terre`; empty: all units |
| `quiet_hours` | number | h | no fire for so many hours, counted from the first shot |

The engine examines the conditions once per second, in this order: losses, decided objectives, score margin, calm, time. The first that is true stops the simulation: time stops and the debriefing opens. “Continue anyway” resumes the simulation; the end does not trigger a second time.

**Decided objectives.** An objective is decided when it already counts during the simulation: “take”, “destroy” or “endure” achieved at that moment, “protect” missed. A zone taken and then lost again becomes pending again. For the `objectives` condition only: “hold” and “deny” count as decided once achieved without a break for one hour (the same rule as for phases); “protect”, while its units are alive, counts as decided once every other objective of the side is. A side with only “protect” objectives triggers the condition only by losing a protected unit. The score during the simulation is unchanged: “hold”, “deny” and a living “protect” only count at the end.

**Losses.** `attrition_pct` counts the lost units of each side, relative to its units at the start, of all domains or of the domains of `attrition_domains` only. Installations count as units: an air base template adds twenty units to the side. For an end based on the attrition of combat forces, specify the domains (`attrition_domains = ["terre"]`).

**Calm.** `quiet_hours` only counts from the first shot of the simulation: a long approach without contact never stops a scenario.

```toml
[end]
hours = 24
score_margin = 60
attrition_pct = 60
```

Two other ends exist outside this table: the **political defeat** of a side whose opinion falls below 15, and the end imposed by a scenario **event** (`end` of `[[geopolitics.event]]`). Both require geopolitics to be active (chapter 9).

## 10.5 Score and verdict

**The score** of a side is the sum of the values of its achieved objectives, minus the sum of the values of its missed objectives. During the simulation, only the objectives that already count are included (10.1); at the end, any objective not achieved is missed. A side with no objective has a score of zero.

**The verdict** of the debriefing is calculated as follows:

| Situation | Winner | Decisive |
|---|---|---|
| political defeat of a side | the other side | yes |
| end imposed by an event | the designated side, or draw | no |
| the scenario has objectives | the side leading on score; draw if the margin is less than 10 % of the total value of all objectives | if the margin reaches 50 % of that total |
| the scenario has no objective | the side that has lost the smallest share of its units; draw if the shares differ by less than 10 points | if they differ by 40 points or more |

Example: blue has two objectives of value 10 and 5, red one objective of value 5; the total is 20. At the end, blue has achieved the first and missed the second (score 10 − 5 = 5), red has missed its own (score −5). The margin, 10 points, exceeds 10 % of the total (2 points): blue wins; it reaches 50 % of the total (10 points): the victory is decisive.

:::conseil
Balance the values between the sides. If only one side has objectives, the other always has a score of zero: the first wins if it achieves enough of them, loses if it misses too many, without the opponent having anything to gain. Give each side at least one achievable objective, however modest.
:::

## 10.6 Loader messages

| Message | Cause |
|---|---|
| `objective …: unknown side "…"` | unknown side |
| `objective …: unknown kind "…" (tenir, prendre, interdire, detruire, neutraliser, proteger, durer; hold, take, deny, destroy, neutralise, protect, endure)` | unknown type |
| `objective …: zone needed` | zone missing for “hold”, “take”, “deny”, “destroy” or “neutralise” |
| `objective …: zone radius_km … (more than 0; or a polygon of 3 points or more)` | circle of zero or negative radius |
| `objective …: a polygon zone needs at least 3 points [lat, lon] (… given)` | polygon of one or two points (it was ignored) |
| `objective …: value … (0 or more)` | negative value |
| `objective …: phase 0 (phases count from 1)` | phase 0 |
| `objective …: unknown domain "…" (air, surface, subsurface, land; sous-marin, terre)` | unknown domain |
| `objective …: no platform "…" in the base` | unknown targeted platform |
| `objective …: no unit named "…"` | unknown unit to protect |
| `objective …: until_min needed` | “endure” without a deadline |
| `objective …: allowed is for interdire only` | `allowed` on an objective that is not “deny” |
| `end: give at or hours, not both` | `at` and `hours` together |
| `end: … is not after the start` | `at` earlier than or equal to the start |
| `end: hours must be positive` | zero or negative duration |
| `end: objectives "…" (blue, red, any, both)` | unknown side |
| `end: score_margin must be positive` | zero or negative margin |
| `end: attrition_pct … (0 to 100)` | share out of bounds (0 excluded) |
| `end attrition_domains: unknown domain "…" (air, surface, subsurface, land; sous-marin, terre)` | unknown domain |
| `end: quiet_hours must be positive` | zero or negative duration |
| `bad UTC time "…" (expected YYYY-MM-DDTHH:MM:SSZ)` | unreadable `at` |

The loader refuses a negative `value` and a `phase` 0.
