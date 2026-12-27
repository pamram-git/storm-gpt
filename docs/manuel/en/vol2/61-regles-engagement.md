## 6.1 Doctrine settings

Doctrine tells your units what they may do **on their own**: what to open fire on, how many rounds to fire and at what distance, which emissions to keep, which automatic behaviours to apply. It does not limit what you order them to do: an attack order overrides the rules of engagement (6.1.4).

These settings are made at four levels, from the widest to the closest to the unit: the **side**, the **mission**, the **formation**, the **unit**. Each unit applies the setting of the closest level that sets one. This subsection describes the "Doctrine and ROE" window, the rules of engagement and how they are inherited, the difference between automatic fire and an order, then the alert given when a unit under attack cannot answer.

### 6.1.1 The "Doctrine and ROE" window

:::fiche "Doctrine and ROE" window
**Trigger**: Windows menu › "Doctrine and ROE", or Command menu › "Side doctrine and ROE…". Shortcut: Ctrl+F9 (or Ctrl+Shift+F9) with the "Wargame" keys (default), F11 with the "Original STORM" keys (volume 1, appendix A).
**What the interface does**: from top to bottom, it shows the side's settings, then those of each active mission and of each formation. The header reads "{0} unit(s) with their own setting": the number of your units that have their own rules of engagement and so do not inherit from their level. A setting made at a level (rather than inherited) is highlighted.

| Section | Content |
|---|---|
| Box "Apply to every unit concerned (overwrite the unit-by-unit settings)" | see 6.1.3 |
| "Side" › "All the units of the side" | general rules of engagement of the side, rules by domain of contact, emissions |
| "Weapon employment" | rounds per target and firing distance, by target domain (6.1.5) |
| "Ammunition economy" | optional rule, for the side then by unit (6.4.4) |
| "Air tactics" | crank, notch, silence under threat, attack profile (2.5), then the two air game rules (2.5.9) |
| "Submarine depth" | automatic depth (3.4.5) |
| "Artillery" | shoot and scoot (4.4) |
| "Air logistics" | automatic loadout, continuous patrol, air-to-air refuelling, relief from the base (2.6.1) |
| "Active missions" | one line per mission: name, "{0} unit(s)", rules of engagement, rules by domain, emissions; "No mission; draw one above" when there is none |
| "Formations" | one line per formation, same settings; "No formation" when there is none |

**Values**: see the tables below.
**Adjustment**: each button or list acts at once on the level concerned.
**AI**: a side commanded by the AI has the same doctrine; when it takes command, the AI commander sets its side to weapons free, except with the cautious profile (volume 3, 1.1.4).
**Log**: none of its own.
**Limitations**: the window only sets your own side. A single unit is set from its card (6.1.2).
:::

Each line (side, mission or formation) carries three groups of settings:

| Setting | Values (interface labels) | Note |
|---|---|---|
| General rules of engagement | "inherit", "Free", "Tight", "Hold" | no "inherit" on the side's line, which always has a rule |
| Rules by domain of contact: "air", "surface", "subsurface", "land" | "inherit", "Free", "Tight", "Hold" | "inherit": the general rule of the same line applies |
| "Emissions" | "inherit", "Silent", "Nav.", "Radars", "All active" | no "inherit" on the side's line; see 5.5 |

The three levels of rules of engagement ("weapons free", "weapons tight", "weapons hold") govern **automatic** fire:

| Rule | Automatic fire at a contact |
|---|---|
| "weapons free" | any confirmed contact of the side's tactical picture, within reach, within the limits of the weapon employment doctrine (6.2.3) |
| "weapons tight" | only an **identified** contact, or an air contact judged **hostile by IFF** (5.1.8); a planned target of the scenario is not fired at on the unit's own: it is struck by the planned strikes, at their time |
| "weapons hold" | none |

Whatever the rule, a ship or a land unit defends itself against the munitions attacking it, even under weapons hold (6.4); an aircraft in flight likewise engages slow, low munitions (2.8.4). The rounds kept in the **fire reserve** (volume 1, 6.2.4; volume 4, 7.8) are not spent by automatic fire: only on your attack order. A neutral contact is never engaged on the unit's own, even under weapons free: only on an attack order.

With no setting, a side is on "weapons tight".

:::conseil
Set "Hold" for the side and "Free" on the one patrol mission tasked with intercepting: the rest of your forces will not fire without your order.
:::

### 6.1.2 Setting a unit

The unit card carries the "Rules" section, with three buttons "Free", "Tight", "Hold". Next to the label, the origin of the rule in force:

| Origin shown | Meaning |
|---|---|
| "own setting" | the unit has its own rule |
| "formation {0}" | rule inherited from its formation |
| "mission {0}" | rule inherited from its mission |
| "side" | the side's rule |

When the unit has its own setting, an "inherit" button appears ("Drop its own setting and take its formation's, its mission's or its side's again"). Below the buttons, one list per domain of contact ("air", "surface", "subsurface", "land") shows the rule that applies against that domain and lets you set it for this unit alone ("inherit", "Free", "Tight", "Hold").

Other ways give one or more units their own rule:

- the card of a selection of several units, "Rules" section, sets all the selected units;
- the command palette (Ctrl+K) offers "Rules: Free", "Rules: Tight", "Rules: Hold";
- Command menu › "Weapons hold / inherit (selection)" (key A with the "Wargame" keys): puts the selected units on weapons hold or, if the first one already holds, gives them back their inherited rules; message "Weapons hold for {0} unit(s)" or "Inherited rules for {0} unit(s)";
- "Weapons hold / inherit (all units)" (Ctrl+A) does the same for all your units.

The cards of enemy units show their rule without letting you change it.

### 6.1.3 Inheritance of settings

:::fiche Rule of engagement in force for a unit
**Trigger**: whenever a unit considers an automatic shot, or is ordered to fire directly.
**What the unit does**: it takes the closest rule. For a contact of a given domain, the search order is as follows; the first value found wins:

| Rank | Setting |
|---|---|
| 1 | the unit's own rule for that domain |
| 2 | the unit's own general rule |
| 3 | the rule of the side's zone of engagement the contact lies in (6.1.8) |
| 4 | its formation's rule for that domain, else its mission's for that domain |
| 5 | its formation's general rule, else its mission's |
| 6 | the side's rule for that domain |
| 7 | the side's general rule |

A unit that belongs both to a formation and to a mission therefore takes the formation's setting. A mission's rule applies only to its units and only while the mission is active; a unit that joins it inherits it, a unit that leaves it loses it.
**Values**: default rule of the side: "weapons tight".
**Adjustment**: "Doctrine and ROE" window (side, missions, formations); unit card (unit).
**AI**: identical.
**Log**: the unit card shows where the general rule comes from (6.1.2).
**Limitations**: the origin shown on the card is that of the general rule; a rule by domain set at a wider level may still apply against that domain, as the card's per-domain list shows.
:::

**Overwrite or not.** Setting a level without ticking "Apply to every unit concerned (overwrite the unit-by-unit settings)" leaves the units' own rules in place: they keep their setting. Ticked, the box clears the own general rule of each unit of the level, which then inherits the new setting. On the side's line, it also clears the rules of the side's missions and formations: the whole side follows the same rule. Overwriting does not touch the rules by domain of contact.

The window's reminder sums it up: "Each unit takes the closest rule: its own, then its formation's, its mission's, lastly its side's. Without overwriting, units set one by one keep their setting. Under each line, a rule by domain of contact (air, surface, subsurface, land) comes before that level's general rule."

**"inherit" on a mission or a formation** removes that level's setting: its units take the next level's again.

**Emissions.** A level's emission posture is not inherited the same way: it is applied at once to all the units of the level, and to a unit that later joins a mission that has a posture (5.5). The closest level wins: formation, then mission, then side.

**Other automatic behaviours.** Air tactics, automatic depth and "Shoot and scoot" are set for the side in this window and for a unit on its card, the unit's setting winning. Air logistics is set for the side here and for a mission in the Missions window, the mission's setting winning. The values offered are "default (on)" or "default (off)" depending on the behaviour, "on" and "off".

| Behaviour | Default |
|---|---|
| Crank, Notch, Silence under threat, Attack profile | on |
| Automatic depth | on |
| Shoot and scoot | off |
| Automatic loadout, Air-to-air refuelling | on |
| Continuous patrol, Relief from the base | off |

### 6.1.4 Automatic behaviour and player orders

The rules of engagement bound what the unit does on its own. Your orders follow other rules:

| Path | Effect of the rules of engagement |
|---|---|
| Automatic fire (the unit picks its target) | applied, by domain of contact (6.1.3) |
| Attack order (contact menu, "Attack with the selection ({0})", "Attack the contact under the cursor") | **none**: the unit engages that contact whatever its rules, even under weapons hold, and serves it before any other |
| Direct fire ("Fire" window, "Attack with… (weapon and salvo)" menu) | applied, according to the unit's general rule: refused under weapons hold; under weapons tight, only at a contact identified or judged hostile by IFF |
| Defence against munitions | none: always allowed (6.4) |

:::fiche Attack order
**Trigger**: you order one or more units to attack a contact.
**What the unit does**: out of reach, it heads for the contact; within reach, a ship or a vehicle stops, an aircraft flies on. It fires at that contact first, whatever its rule of engagement; with a rule that allows it, it then engages the other contacts. A neutral contact is engaged only this way.
**Values**: firing distance and rounds per target of the weapon employment doctrine (6.2.3, 6.1.5).
**Adjustment**: the order is given from the contact; it is cancelled by Command › "Cancel the attack (selection)" (key E) or "Cancel the attacks (all units)" (Ctrl+E), or ends with the contact, or when nothing left reaches it.
**AI**: identical.
**Log**: the unit card shows "Attacking"; the unit's Reasoning window (6.2.4).
**Limitations**: the order does not lift the range limits: the unit fires when the contact enters its firing limit.
:::

:::fiche Direct fire refused
**Trigger**: you order direct fire from a unit whose general rule forbids it.
**What the unit does**: it does not fire.
**Values**: not applicable.
**Adjustment**: change the unit's rule, or give an attack order.
**AI**: identical.
**Log**: Engagement Log: "{0}: fire at {1} refused by the rules of engagement". The "Fire" window recalls it: "Fire obeys the rules of engagement: under « tight », only an identified contact can be targeted."
**Limitations**: direct fire follows the unit's general rule, not its rule by domain of contact.
:::

:::attention
Under weapons hold, a unit does not answer on its own, even when attacked, except against munitions. To have it engage one particular contact without lifting its restrictions on the others, give it an attack order.
:::

### 6.1.5 Weapon employment

The "Weapon employment" section sets, for the side and by target domain ("air", "surface", "land", "subsurface"), two values:

| List | Values |
|---|---|
| "Rounds per target" | "default ({0})", then "1 round(s)" to "8 round(s)" |
| "Firing distance (share of the reach)" | "default ({0} %)", then 100 %, 90 %, 80 %, 70 %, 60 %, 50 %, 40 %, 30 % |

The default values (STORM assumptions, cautious doctrine since 9 December 2026): 1 round per target in every domain (2 at a contact whose position is not measured); 60 % of the reach against an aircraft or a ship, 90 % against a land target or a submarine; an aircraft firing at an aircraft takes 45 % of the reach head-on and 25 % in a tail chase (2.8.1). Their effect on the distance at which fire opens is described in 6.2.3.

A unit's setting wins over the side's; it can only be set in the scenario file (6.1.7). There is no mission or formation level for weapon employment.

### 6.1.6 Unit attacked unable to answer

:::fiche Alert "attacked but cannot answer"
**Trigger**: one of your units was hit, in the last minute, by a munition or a direct shot from an enemy unit, and its rule against the attacker's domain keeps it from answering: weapons hold, or weapons tight against an attacker your side has not identified.
**What the interface does**: it stops the clock and shows "{0} is under attack but cannot answer: rules of engagement "{1}"", with the alert centred on the unit. If this automatic stop is switched off, the same text is shown as a plain message, without stopping the clock.
**Values**: checked about every 3 s; one alert per unit per minute.
**Adjustment**: stop kind "unit attacked unable to answer (rules of engagement)", on by default, in Time › "Automatic stops…" or Options › "Automatic stops". "Stop the clock on events" switched off disables all stops.
**AI**: not applicable (an aid to the player).
**Log**: the alert itself; the hits received appear in the Engagement Log.
**Limitations**: the alert changes no setting: it is up to you to lift the unit's restrictions or order it to attack. It ignores IFF: under weapons tight, an unidentified air attacker triggers the alert even if the unit can fire at it as hostile by IFF.
:::

### 6.1.7 Settings in the scenario file

A scenario sets only some of these settings at the start (volume 4):

| Setting | Scenario key | Volume 4 |
|---|---|---|
| A unit's own rules of engagement | `roe` of `[[unit]]`: `libres`, `restreintes`, `tenues` (or `free`, `tight`, `hold`) | 5.2.5 |
| Rules of engagement of a formation's vehicles | `roe` of `[[formation]]`; each vehicle receives it as its own rule | 5.3 |
| Emissions at the start | `emcon` of `[[unit]]` or of `[[formation]]` | 5.2.5, 5.3 |
| Weapon employment | `[[weapon_doctrine]]`: `side`, optional `unit`, `domain`, `rounds`, `range_pct` | 7.1 |
| Air tactics | `[[air_tactics]]` | 7.2 |
| Air logistics | `[[air_logistics]]`, and the mission's keys | 7.3, 6.8 |
| Automatic depth | `[[sub_reflex]]` | 7.4 |
| Zones of engagement | `[[roe_zone]]`: `side`, `roe`, `zone`, optional `name` | 7.7 |

The side's rules of engagement ("weapons tight" at the start), those of missions and formations as levels, and the rules by domain of contact have no key: they are set in the "Doctrine and ROE" window once the scenario is running. In the scenario editor, the "ROE" field of a unit or a formation offers "default", "Free", "Tight", "Hold".

### 6.1.8 Zones of engagement

A zone of engagement ties a rule ("Free", "Tight", "Hold") to an area of the map, for the contacts inside it. It serves, for instance, to forbid fire over a city, or to free fire in an enemy transit corridor without lifting the restrictions elsewhere.

**Creating a zone.** In the "Zones of engagement" section of the "Doctrine and ROE" window, choose the rule, then "Draw a circle" (press at the centre and drag to the radius) or "Draw a polygon" (one click per vertex, double click or Enter to close, Backspace to remove the last point, Esc to cancel). The zone appears in the list: the rule buttons change it, ◎ centres the map on it, ✕ removes it. A scenario may also provide zones from the start (volume 4, 7.7).

**Priority.** The zone's rule applies to the contact inside it, by the position your side estimates for it. It comes before the rules of the side, missions and formations, but never before a unit's own setting (table in 6.1.3, rank 3). Where several zones of your side overlap, the most restrictive applies: "Hold", then "Tight", then "Free". Zones apply to automatic fire and to direct fire; an attack order ignores them.

**Map.** Your side's zones are drawn dashed, in green ("Free"), amber ("Tight") or red ("Hold"), with their name and rule. The layer is shown or hidden with View › "Zones of engagement".

### 6.1.9 Posture by contact

The posture is your judgement on one contact. It replaces its classification in a unit's decision to open fire on its own:

| Posture | Automatic fire |
|---|---|
| "As classified" | rule of engagement applied as usual (6.1.4) |
| "Hostile" | engaged as an identified hostile contact: under weapons free or tight, not under weapons hold |
| "Neutral", "Assumed friend", "Ignore" | never engaged on the unit's own |

The posture is set in the "Posture" column of the Contacts window, in the card of an identified contact, or with the "Posture" entry of the contact's menu on the map. It shows on the symbol: its frame takes the chosen identity (hostile, neutral, assumed friend) and its label carries a short mark (HOS, NEU, FRD?, IGN). It applies to your whole side and clears by itself when the contact is lost. An attack order engages the contact whatever its posture; an actual neutral unit is never engaged on a unit's own, even when set "Hostile".
