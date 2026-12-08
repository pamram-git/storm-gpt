# Geopolitics and cyber

With geopolitics, each side acts under a **political authority**: an escalation ladder sets what it may do without paying for it, three gauges measure its standing, and cyber teams carry out covert operations. All of this is a simulation rule: no real method of computer attack is represented.

## Turning geopolitics on

- Geopolitics only applies to scenarios that have a `[geopolitics]` section (see the scenario creation guide).
- Built-in scenario to discover it: **"Crisis over the Baltic"** (both sides in crisis, opportunist red AI, ultimatum, reinforcement, Sweden joining at level 3, mediation).
- The AI never goes beyond its authorised level; it asks to escalate according to its profile and, at Veteran and Expert, takes the decisions of the menu and carries out cyber operations.
- **Options › Options… › Realism › Geopolitics and cyber**: on by default. The setting applies to the **next** simulation. When it is off, the scenario runs without geopolitics.

## The escalation ladder

**Windows › Geopolitics and cyber** menu, **Escalation** tab.

| Level | What is allowed without overstepping |
|---|---|
| 1 Crisis | self-defence only: against munitions, and return fire against a unit that has fired on the side within the last 10 min |
| 2 Limited conflict | fire on enemy forces outside their territory (at sea, in the air, on our soil); reversible space weapons |
| 3 Open conflict | fire on enemy forces on their territory |
| 4 Deep strikes | fire on fixed installations on their territory; anti-satellite missile |

- **Ask to escalate**: the political authority's answer arrives after a delay (2 h by default). It is refused if legitimacy is below the threshold.
- **Step down**: immediate. With a request pending, the button withdraws it.
- **Automatic fire**: your units with weapons free never fire above the authorised level. Only an **explicit order** can go beyond it: a fire order, an attack order, or a sweep, strike, defence suppression or ground attack mission.
- **Overstepping**: the act takes place, but it costs gauge points, and the enemy may escalate without delay to the level you have reached. Striking a **neutral country** is always overstepping.
- **View › Territories** shows each side's territory (blue, red) and neutral countries (grey). The borders are those of Natural Earth, in its "de facto" view.

## The gauges

| Gauge | What it triggers |
|---|---|
| International legitimacy | below the threshold (mark on the bar), requests to escalate are refused |
| National opinion | below 15: political defeat, end of the simulation |
| Alliance cohesion | below 30: the units of allied countries go to weapons hold |

What moves them:
- overstepping and strikes on a neutral country;
- being the victim of enemy overstepping, which earns points;
- losses of aircraft and ships, costlier than those of vehicles;
- objectives achieved or lost;
- the decisions of the menu;
- cyber operations attributed to you.

Without events, each gauge slowly returns towards its starting value.

**Decisions**: press release (opinion +5, recharge 6 h), diplomatic démarche (legitimacy and cohesion +5 after 4 h, recharge 12 h), civil measure (opinion and legitimacy +3, recharge 12 h).

At the end of the simulation, the **political score** (average of the three gauges) is shown in the debriefing, next to the military score.

## Cyber

**Cyber** tab of the same window. To launch an operation: **right-click on a contact › Cyber operation**, then choose the operation.

| Operation | Effect | Preparation | Duration |
|---|---|---|---|
| Reconnaissance | the target's position stays known | 1 h | 2 h |
| Network cut | the target's network no longer relays for its side | 2 h | 30 min |
| Command disruption (command post) | enemy orders delayed by 5 min | 2 h | 1 h |
| Radar neutralisation | the target's sensors switched off | 3 h | 20 min |
| Base paralysis (runway, shelter, depot…) | aircraft on the ground rearmed twice as slowly | 4 h | 2 h |
| Space products (ground station) | enemy products delayed by 2 h | 3 h | 2 h |

- **Teams**: each side has a few (2 by default). A team is busy during the preparation.
- **Success**: 60 %, minus 20 points for each operation already carried out against the same target in the last 24 h.
- **Detection and attribution**: the enemy may detect the operation, then attribute it to your side a few hours later. Only an **attributed** operation counts for escalation and costs legitimacy; an undetected operation remains an unexplained effect for the enemy.
- **Defensive posture**:
  - reinforced: less success and more detection for the enemy, but your orders arrive a little later;
  - maximum: effect doubled, and one of your teams is tied up.

## Automatic stops

**Time › Automatic stops** menu:
- enemy overstepping;
- cyber intrusion detected;
- critical gauge (opinion below 25 or cohesion below 40);
- scenario event.

The log has a **Geopolitics** filter.
