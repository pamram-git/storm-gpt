# 9. Events and triggers

A scenario also lives through what happens during the simulation: an ultimatum at a fixed time, a second wave committed after three hours, a neutral country joining a side when the conflict spreads, a mediation that ends the crisis if a side loses all legitimacy. STORM writes these facts as **scenario events**: a trigger (a time, a political gauge, an escalation level) and effects (a message, modified gauges, an imposed level, reinforcements, a country changing side, an end).

STORM knows two kinds of events. **Scenario events** `[[event]]` (9.5) apply for every player: they fire on a time, losses, a zone reached or an objective decided, and send a message, activate or cancel missions, bring in reinforcements, change the rules of engagement of a side or end the simulation. **Geopolitics events** (9.1 to 9.4) act on the political gauges, escalation and countries.

Geopolitics events belong to that module: they are written in `[[geopolitics.event]]` and only act if geopolitics is active, that is, if the scenario has a `[geopolitics]` section (which does not disable it with `enabled = false`) **and** if the player has enabled geopolitics in their Options. Chapter 11 (11.4) describes the rest of the section; this chapter describes these events, then scenario events (9.5) and the other ways of scripting a simulation (9.6).

## 9.1 The `[[geopolitics.event]]` table

:::fiche [[geopolitics.event]]
**Role**: a scenario event, triggered only once when all its conditions are met.
**Required keys**: `name`; and at least one trigger: `at_h`, a gauge (`gauge` with `below` or `above`) or `level_at_least`.
**Optional keys**: `at_h`, `side`, `gauge`, `below`, `above`, `level_at_least`, `message`, `change`, `set_level`, `reinforce`, `join`, `end`.
**Defaults**: no message, no effect.
**Checks**: at least one trigger, `side` whenever a condition or an effect depends on it, known gauges, levels, countries and names (9.4).
**See also**: 11.4 (geopolitics), volume 2 (9.0, geopolitics).
:::

| Key | Type | Unit | Role |
|---|---|---|---|
| `name` | string | — | name of the event, shown in the log |
| `at_h` | number | h | **trigger**: from so many hours after the start |
| `side` | string | — | side whose gauge and level are watched, and to which `change`, `set_level` and `join` apply |
| `gauge` | string | — | **trigger**: gauge of the side, `legitimite` (`légitimité`, `legitimacy`), `opinion`, `cohesion` (`cohésion`) |
| `below` | number | 0 to 100 | the gauge falls below this value |
| `above` | number | 0 to 100 | the gauge rises above this value |
| `level_at_least` | integer or string | 1 to 4 | **trigger**: the side's authorised escalation level reaches at least this level |
| `message` | string | — | **effect**: message written in the log, for both sides |
| `change` | table of gauges | points | **effect**: change in the side's gauges, for example `{ opinion = -10 }` |
| `set_level` | integer or string | 1 to 4 | **effect**: imposes this authorised escalation level on the side |
| `reinforce` | list of names | — | **effect**: units or formations held outside the world until then, which enter the simulation |
| `join` | string | ISO code | **effect**: a neutral country joins the side's territory |
| `end` | string | — | **effect**: end of the scenario, `blue` (`bleu`), `red` (`rouge`) winner, or `draw` (`nul`) |

## 9.2 Triggers

An event carries one, two or three triggers; it fires as soon as **all** those it carries are true, and fires **only once**. The engine examines the events every ten simulated seconds, in file order.

| Trigger | Written as | True when… |
|---|---|---|
| Time | `at_h = 1.5` | at least 1 h 30 has elapsed since the start |
| Gauge below a threshold | `side = "blue"`, `gauge = "legitimite"`, `below = 20` | the blue side's legitimacy is strictly lower than 20 |
| Gauge above a threshold | `side = "red"`, `gauge = "opinion"`, `above = 80` | the red side's opinion is strictly higher than 80 |
| Escalation level | `side = "blue"`, `level_at_least = 3` | the blue side's authorised level is at least “open conflict” |

A gauge takes **exactly one** of `below` or `above`. Levels are written by their number or by their name:

| Level | Number | Accepted names |
|---|---|---|
| Crisis | `1` | `crise`, `crisis` |
| Limited conflict | `2` | `conflit limité`, `conflit limite`, `limited`, `limited conflict` |
| Open conflict | `3` | `conflit ouvert`, `open`, `open conflict` |
| Deep strikes | `4` | `frappes en profondeur`, `deep`, `deep strikes` |

Names ignore case; the number can also be written as a string (`"3"`).

Combining a time and a gauge gives an event that is **conditional from a given time**: “if, after 6 h, red opinion has fallen below 30”. For an event at a fixed time that depends on nothing else, `at_h` is enough.

## 9.3 Effects

**The message** is written in the log for all players. It is the way to tell the story of the crisis: ultimatum, declaration, communiqué. An event without a message acts silently.

**The gauges** (`change`) vary by the number of points given, up or down: legitimacy, opinion and cohesion of the side designated by `side`. They are 60, 60 and 70 at the start, unless `[[geopolitics.side]]` gives others (11.4.2). Two gauge thresholds have consequences of their own, independent of events: a side whose **opinion** falls below 15 suffers a **political defeat** (end of the simulation, decisive victory for the other side); a side whose **cohesion** falls below 30 sees its allies (units of nations other than its main nation) switch to weapons hold (volume 2, 9.0.8).

**The level** (`set_level`) imposes an authorised escalation level on the side, from 1 to 4, and cancels its pending escalation request.

**Reinforcements** (`reinforce`) name `[[unit]]` lines (by their `name`, without a number: all the units of the line) or `[[formation]]` entries (by their `name`: all their vehicles). These units are removed from the world on loading and enter it, at their position and with their orders, when the event fires. A unit named by several events is only held by the first.

**The country** (`join`) given by its two-letter ISO code passes from neutral territory to the side's territory. Fire on its soil ceases to be a violation against a neutral (volume 2, 9.0.5). The country must be neutral at that moment; if it already belongs to a side, the effect has no purpose.

**The end** (`end`) ends the scenario: the named side wins, or the simulation is a draw. The verdict is then not decisive (10.5). The stop follows the same rules as the other ends: time stops and the debriefing opens.

:::attention
Reinforcements depend on geopolitics. If the player has disabled it in their Options, the `[geopolitics]` section is ignored, and the units named by `reinforce` are **present from the start**. A scenario that relies on reinforcements must say so in its description, or write its second waves another way (9.5).
:::

## 9.4 Examples

The four events of “Crisis over the Baltic”, a built-in scenario:

```toml
[geopolitics]
delay_h = 1
cyber = { blue = 2, red = 3 }

[[geopolitics.side]]
side = "blue"
level = "crise"

[[geopolitics.side]]
side = "red"
level = "crise"

# At 1 h 30, NATO issues an ultimatum: red legitimacy drops by 5 points.
[[geopolitics.event]]
name = "Ultimatum"
at_h = 1.5
side = "red"
change = { legitimite = -5 }
message = "Le Conseil de l'Atlantique Nord exige le retrait des forces russes de la frontière de Kaliningrad"

# At 3 h, the second blue company, held outside the world until then, enters the simulation.
[[geopolitics.event]]
name = "Seconde compagnie"
at_h = 3
reinforce = ["Effort est 2"]
message = "La seconde compagnie blindée polonaise est engagée près de la frontière"

# As soon as blue is authorised for open conflict, Sweden joins its side.
[[geopolitics.event]]
name = "La Suède s'engage"
side = "blue"
level_at_least = 3
join = "SE"
message = "La Suède ouvre son territoire et son espace aérien aux forces de l'OTAN"

# If blue legitimacy falls below 20, the simulation stops on a red victory.
[[geopolitics.event]]
name = "Médiation"
side = "blue"
gauge = "legitimite"
below = 20
end = "red"
message = "Isolée diplomatiquement, la Pologne accepte une médiation défavorable"
```

In the complete scenario, “Effort est 2” is a `[[formation]]` of the blue side, with its position, destination and delay: it enters the simulation at 3 h and sets off at once towards its destination if its delay has elapsed.

Other useful combinations:

```toml
# (extract)
# Imposed escalation: at 4 h, the red political authority authorises limited conflict.
[[geopolitics.event]]
name = "Feu vert de Moscou"
at_h = 4
side = "red"
set_level = "conflit limité"
message = "Le commandement russe autorise des frappes limitées contre les forces engagées"

# Shift in opinion: after 6 h, if blue opinion exceeds 75, its cohesion rises.
[[geopolitics.event]]
name = "Union sacrée"
at_h = 6
side = "blue"
gauge = "opinion"
above = 75
change = { cohesion = 10, legitimite = 5 }

# Ceasefire: at 18 h, the simulation stops on a draw.
[[geopolitics.event]]
name = "Cessez-le-feu"
at_h = 18
end = "draw"
message = "Les deux parties acceptent un cessez-le-feu sous l'égide de l'ONU"
```

| Message | Cause |
|---|---|
| `geopolitics: event …: unknown side "…"` | unknown side |
| `geopolitics: event …: a gauge needs exactly one of below or above` | gauge without a threshold, with two thresholds, or threshold without a gauge |
| `geopolitics: event …: unknown gauge "…" (legitimite, opinion, cohesion)` | unknown gauge, in `gauge` or in `change` |
| `geopolitics: event …: level … (1 to 4, crise, conflit limité, conflit ouvert, frappes en profondeur)` | unknown level |
| `geopolitics: event …: give the side` | gauge, level, `change`, `set_level` or `join` without `side` |
| `geopolitics: event …: needs at_h, a gauge or level_at_least` | no trigger |
| `geopolitics: event …: no unit or formation named "…"` | unknown reinforcement |
| `geopolitics: event …: no country "…"` | unknown country code |
| `geopolitics: event …: end "…" (blue, red or draw)` | unknown end |

These errors only appear with geopolitics active: the editor's check and the ten-minute test always turn it on; at launch, the option must be on for the player (2.11).

## 9.5 Scenario events: `[[event]]`

The `[[event]]` table writes events that apply **for every player**, whether geopolitics is active or not: a trigger, optional conditions and actions, with no programming language. An event fires **only once**, at the first second when its trigger and all its conditions hold.

:::fiche [[event]]
**Role**: a scenario event: trigger → conditions → actions.
**Required keys**: `name`, `trigger` (with its `type`) and at least one action.
**Optional keys**: `condition` (one or more), `message`, `cancel`, `activate`, `reinforce`, `roe`, `end`.
**Defaults**: no condition; no action that is not written.
**Checks**: unique event names, known types and values, existing units, formations, missions and objectives, a mission activated by one event only, a unit brought in by one event only (9.5.4).
**See also**: 9.1 (geopolitics events), 6.7 (mission sequencing), 10.4 (end).
:::

| Key | Type | Role |
|---|---|---|
| `name` | string | name of the event, shown in the log; unique in the file |
| `trigger` | table | **trigger** (9.5.1) |
| `[[event.condition]]` | array of tables | extra **conditions**, of the same form as the trigger, all required |
| `message` | table `{ en, fr }` | **action**: message to the player, in English and French; a single language given serves for both |
| `cancel` | list of names | **action**: missions cancelled |
| `activate` | list of names | **action**: missions activated (9.5.2) |
| `reinforce` | list of names | **action**: reinforcements entering the simulation (9.5.2) |
| `roe` | table `{ side, level }` | **action**: rules of engagement of a side, `free`, `tight` or `hold` (`libres`, `restreintes`, `tenues`) |
| `end` | string | **action**: end of the simulation, `blue` (`bleu`), `red` (`rouge`) or `draw` (`nul`) |

### 9.5.1 Triggers and conditions

The trigger and each condition have the same form: a `type` key and the keys of that type.

| `type` | Keys | True when |
|---|---|---|
| `time` (`heure`) | `at` (UTC time) or `after_min` (minutes after the start); `jitter_min` (optional) | the time is reached |
| `units_lost` (`unites_perdues`) | `units` (names of unit lines, formations or units), `count` | at least `count` of the units listed are lost; all of them by default |
| `side_losses` (`pertes`) | `side`, `count` (1 by default), `domains` | the side has lost at least `count` units of the domains listed (all by default) |
| `zone_entered` (`zone`) | `side`, `zone`, `count` (1 by default), `domains` | at least `count` living units of the side, of the domains listed, are in the zone |
| `objective` (`objectif`) | `objective`, `outcome`, `side` | the named objective is decided as asked |

- The zone is written as everywhere else: a circle `{ lat, lon, radius_km }` or a polygon `{ polygon = [[lat, lon], …] }` of three points or more (6.2.3). The trigger looks at the units' positions every second: a unit already in the zone at the start fires it at the first second.
- The domains are those of the objectives: `air`, `surface`, `subsurface` (`sous-marin`), `land` (`terre`).
- `outcome` is `achieved` (`atteint`), `failed` (`echoue`) or `decided` (`tranche`, the default: either one). The objective is judged as during the simulation (10.4): a "take", "destroy" or "endure" objective is decided when achieved, a "protect" objective when lost; a "hold" or "deny" objective counts as achieved once held for one hour without a break, the same rule as for the missions attached to an objective and the end on decided objectives. If both sides have an objective of the same name, `side` says which.
- A unit held as a reinforcement is not lost while it has not entered the simulation.
- **Random time.** `jitter_min = N` shifts the time of a `time` trigger or condition by a number of minutes drawn at random between −N and +N (N ≥ 0). The draw is made once, at loading, from the simulation's seed: the same seed gives the same time, another seed another time (volume 1, 16.8). The shifted time never falls before the start. The player who replays the scenario therefore does not know to the minute when the wave or the reinforcement arrives.

```toml
# (excerpt) A red wave between 45 and 75 minutes after the start.
[[event]]
name = "Wave"
trigger = { type = "time", after_min = 60, jitter_min = 15 }
reinforce = ["Second wave"]
message = { fr = "Une deuxième vague approche.", en = "A second wave is approaching." }
```

### 9.5.2 The actions

The actions of an event run in the order of the table: message, cancellations, activations, reinforcements, rules of engagement, end.

- **Message**: it is written to the combat log, in the language of the interface, for the player whatever their side; the automatic stop "Scenario event" pauses the simulation and shows it. An event without a message is logged too ("Event … fired").
- **Activated missions**: a mission listed in `activate` waits from the start; its units are held (aircraft on the ground at their base, ships and ground units stopped) until the event, which starts it. A mission that also has an `after` (6.7.1) starts at the first of the two.
- **Cancelled missions**: the mission stops as if the player cancelled it; its units are released (aircraft return).
- **Reinforcements**: the units listed (a `[[unit]]` line, a formation or a unit by its name) are held **outside the world** from the start: they do not move, do not see and are not seen. At the event, they enter where the scenario placed them, with the orders it gives them (route, destination, mission, delay); those whose time has passed are carried out at once.
- **Rules of engagement**: the side takes the level given, and its units lose the rules of their own (a unit's `roe`, the player's orders); the other side does not change.
- **End**: the simulation ends on the victory of the side given, or on a draw; an end already reached is not replaced.

Events are evaluated once per simulated second, in the order of the file: an event that fires can make the next one true in the same second. Their state (events already fired, reinforcements still held) is kept in the save.

### 9.5.3 Example

```toml
# Without its frigate, blue receives a reserve squadron and its missions change.
[[event]]
name = "Frigate lost"
trigger = { type = "units_lost", units = ["Frigate Gdansk"] }
message = { en = "The frigate is lost: the reserve squadron takes off.", fr = "La frégate est perdue : l'escadrille de réserve décolle." }
reinforce = ["Reserve squadron"]
activate = ["Replacement patrol"]
cancel = ["Frigate escort"]

# If two red armoured vehicles enter the Suwałki area after the first hour, blue goes weapons free.
[[event]]
name = "Breakthrough"
trigger = { type = "zone_entered", side = "red", count = 2, domains = ["land"], zone = { polygon = [[54.0, 22.8], [54.3, 22.8], [54.3, 23.3], [54.0, 23.3]] } }
roe = { side = "blue", level = "free" }
message = { en = "Red breakthrough at Suwałki: weapons free.", fr = "Percée rouge à Suwałki : armes libres." }

[[event.condition]]
type = "time"
after_min = 60

# The blue objective "Protect the bridge" failed ends the simulation.
[[event]]
name = "Bridge lost"
trigger = { type = "objective", objective = "Protect the bridge", outcome = "failed" }
end = "red"
```

In the editor, events are built in the Timeline tab, **Scenario events** section (2.9); the random time (`jitter_min`) is set in the File tab, **Advanced sections**, entry "Scenario events [[event]]". The live checks verify the result. In STORM Editor, it is the Events step (13.6).

### 9.5.4 Error messages

| Message | Cause |
|---|---|
| `event …: name given to another event` | two events with the same name |
| `event …: trigger: unknown type "…"` | unknown trigger or condition type |
| `event …: trigger: give at or after_min, not both` / `a time needs at or after_min` | time badly given |
| `event …: trigger: … is before the start` | `at` time before the start |
| `event …: trigger: jitter_min … (0 or more)` | negative `jitter_min` |
| `event …: trigger: no unit line, formation or unit named "…"` | unknown unit |
| `event …: trigger: count … above the … units listed` | `count` larger than the list |
| `event …: trigger: side needed` | `side_losses` or `zone_entered` without a side |
| `event …: trigger: zone needed` | `zone_entered` without a zone, or invalid zone (6.2.3) |
| `event …: trigger: no objective named "…"` / `names several objectives: give the side` | unknown or ambiguous objective |
| `event …: no mission named "…"` | unknown mission in `cancel` or `activate` |
| `event …: mission "…" is activated by another event` | mission activated by two events |
| `event …: unit "…" is brought in by another event` | reinforcement listed by two events |
| `event …: unit "…" is already held out of the world (geopolitics)` | reinforcement already held by a geopolitics event |
| `event …: unknown roe "…"` | unknown rules of engagement level |
| `event …: end "…" (blue, red or draw; bleu, rouge, nul)` | unknown end |
| `event …: no action (…)` | event without an action |

The word `trigger` becomes `condition` when the error concerns a condition.

## 9.6 Scripting without geopolitics

Besides scenario events (9.5), many sequences can be written without geopolitics, and therefore apply for all players:

| Desired effect | Means | See |
|---|---|---|
| a unit that leaves later | the unit's `delay_min`, with a departure order | 5.2.4 |
| a formation that moves off later | the formation's `delay_min` and `goto` | 5.3 |
| a mission given later | the mission's `delay_min` | 6.2.2 |
| a mission that follows another | `after`, `after_on`, `after_delay_min`, `take_units` | 6.7.1 |
| a mission that falls with another | `cancel_with` | 6.7.1 |
| simultaneous strikes at a given time | `tot_min`, `coord`, `[[coord_group]]` | 6.7.2 |
| aircraft that wait on the ground | aircraft at its base with an order and a delay; parked squadron | 5.2.4, 5.3.2 |
| changing weather | `[[weather.zone.step]]`, `[[weather.front.step]]` steps | 11.1.3 |
| an objective that only counts later | objective phases | 10.3 |
| an end on a result | `[end]`: decided objectives, score margin, losses, calm | 10.4 |
| reinforcements, a message, missions, rules of engagement or an end on a fact of the simulation | `[[event]]` | 9.5 |

Only political gauges, escalation and countries changing side require geopolitics.
