# 9. Events and triggers

A scenario also lives through what happens during the simulation: an ultimatum at a fixed time, a second wave committed after three hours, a neutral country joining a side when the conflict spreads, a mediation that ends the crisis if a side loses all legitimacy. STORM writes these facts as **scenario events**: a trigger (a time, a political gauge, an escalation level) and effects (a message, modified gauges, an imposed level, reinforcements, a country changing side, an end).

Events belong to the **geopolitics** module: they are written in `[[geopolitics.event]]` and only act if geopolitics is active, that is, if the scenario has a `[geopolitics]` section (which does not disable it with `enabled = false`) **and** if the player has enabled geopolitics in their Options. Chapter 11 (11.4) describes the rest of the section; this chapter describes events, then the other ways of scripting a simulation (9.5).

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

These errors only appear with geopolitics active: the editor's check does not see them, but the ten-minute test and the launch of the simulation do (2.11).

## 9.5 Scripting without events

Many sequences can be written without geopolitics, and therefore apply for all players:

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

Only reinforcements held outside the world, political gauges, escalation and countries changing side require geopolitics.
