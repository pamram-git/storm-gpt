## 2.7 The AI in the air

### 2.7.1 Principles

The side commanded by the AI obeys three rules:

- it sees only what its side sees (its tactical picture, its memories, the initial intelligence of the scenario);
- it gives the same orders as you: it creates missions, assigns aircraft to them, sets links, flights, times on target; its orders follow its network and its delays;
- its aircraft fly, burn fuel, evade and refuel according to the same laws as yours. Difficulty changes only the **quality** of its decisions, never its means or what it sees.

It reasons on three levels:

| Level | Role in the air | Rhythm |
|---|---|---|
| Theatre | chooses the main effort among the objectives of the phase | 60 min (recruit), 30 min (veteran), 15 min (expert), or immediately on a surprise |
| Operational | translates the plan into air missions, repairs them, cancels them | 180 s, 60 s or 30 s |
| Tactical | the engine's reflexes, air tactics and air logistics (2.5, 2.6), shared with your units | continuously |

When it takes command, it switches its side to **weapons free** (except with the cautious profile) and applies the air logistics settings of its doctrine.

### 2.7.2 The missions the AI creates

At each operational cycle, the AI draws up the list of missions it wants, keeps those that are running, cancels those that no longer serve (a strike in progress is allowed to finish) and replaces those that have failed or ended. It names its missions by their code followed by a number: CAP, SWEEP, STRIKE, ESCORT, SEAD, RECCE, AEW, AAR, LOG.

:::fiche AI air missions
**Trigger**: operational cycle.
**What the unit does**: the AI wants, in this order:
1. a **patrol** over its main effort (zone of at least 30 km radius);
2. if surface or ground targets are known there: a **suppression** when the doctrine requires it and an air defence is known there, a **strike** (zone enlarged by 20 km), a **long-range launchers** mission with the free ships, submarines and land units whose weapons reach the sector, and an **escort** if the opponent has aircraft;
3. a **support strike** (close air support, without escort) over each land sector where enemy ground forces are located, in the sector or within 20 km of it, unless it already has its strike;
4. in NATO doctrine, a **patrol** over each defended zone threatened from the air (known enemy aircraft, or enemy unit whose weapons can reach ships within 300 km of the zone);
5. an **airborne early warning** mission behind the main effort, if it has early warning aircraft;
6. **tankers**, if it has any (2.7.3);
7. a one-aircraft **reconnaissance** (zone enlarged by 15 km), renewed continuously, over the land sectors of the main and secondary efforts, and over the other land sectors its sensors do not cover; a flight under way goes on to its end;
8. with an aggressive or opportunist profile, a two-aircraft **strike of opportunity** on any enemy ship seen within 400 km of a free attack aircraft.
It chooses the aircraft closest to the zone according to their role: attack aircraft if it carries a weapon against surface or ground, fighter if it carries only air-to-air weapons, reconnaissance if it sees the ground; tankers and early warning aircraft are reserved for their missions. For lack of fighters, attack aircraft complete a patrol. An attack helicopter counts for strikes against the ground with the weapons of its direct-fire kit (missiles, rockets, gun). It assigns neither an aircraft at its bingo nor a drone whose satellite link is cut. The aircraft it does not use go home to their base and stay there for 2 h.
**Values**: sizes and altitudes from the doctrine:

| Parameter | NATO | Russia |
|---|---|---|
| Patrol | 2 aircraft at 9,000 m | 2 aircraft at 8,000 m |
| Strike | 4 aircraft at 6,000 m | 4 aircraft at 5,000 m |
| Suppression before the strike | yes, 2 aircraft | no |
| Escort | 2 aircraft | 2 aircraft |
| Patrols over defended zones | yes | no |
| Strike after the suppression | 5 min after its end | 3 min (if a suppression is planned) |
| Strike flights / launch threshold | 2 / 2 | 2 / 4 |
| Long-range launchers in strikes | yes | yes |
| Time-on-target margin | 10 min | 15 min |

**Setting**: doctrine (`otan`, `russie`), profile and difficulty of the AI in the scenario.
**AI**: —
**Log**: “Mission {0}: {1} unit(s).” or “Mission {0}: {1} unit(s) for {2}.”; “Mission {0} completed.”, “Mission {0} failed.”, “Mission {0} cancelled: it no longer serves the plan.”, “Mission {0} stopped.”; “Mission {0}: flights of {1} aircraft, leaving once {2} aircraft are ready.”; “Mission {0}: {1} long-range launcher(s) fire from where they are, with {2}.”; “Mission {0}: {1} long-range launcher(s) strike {2} from where they are (no aircraft available).”
**Limits**: the AI creates neither sweeps nor edited flight plans; it does not impose weapon loadouts.
:::

:::fiche Complete plans and profiles
**Trigger**: a strike is wanted while the opponent has aircraft and the escort is missing.
**What the unit does**: a cautious or methodical commander waits, before launching its strike, until it has enough free fighters for the patrol and the escort (or until the escort already exists). An aggressive or opportunist commander strikes without waiting.
**Values**: free fighters ≥ patrol size + escort size.
**Setting**: AI profile in the scenario.
**AI**: —
**Log**: none of its own.
**Limits**: none.
:::

:::fiche Positioning jamming and drones
**Trigger**: the side knows of satellite positioning jamming over the zone of a mission.
**What the unit does**: in a full jamming zone, the AI keeps its drones out; a strike whose aircraft carry satellite-guided weapons receives one more aircraft.
**Values**: one additional aircraft.
**Setting**: automatic.
**AI**: —
**Log**: “Mission {0}: full jamming zone, one more aircraft (satellite-guided weapons less precise).”; “Mission {0}: jammed zone, drones kept out.”
**Limits**: none.
:::

### 2.7.3 Airborne early warning, tankers and their protection

:::fiche AI airborne early warning
**Trigger**: the AI has a main effort and early warning aircraft (radar reaching 250 km or more).
**What the unit does**: it places a racetrack of 20 km radius 150 km behind the zone of the main effort (beyond its radius), towards the barycentre of its bases, without exceeding 80 % of the way, at 9,000 m; two aircraft with the continuous patrol, one otherwise.
**Values**: set-back 150 km, altitude 9,000 m (doctrine).
**Setting**: doctrine.
**AI**: —
**Log**: “Mission {0}: early warning racetrack behind sector {1}, {2} km back from its centre towards the bases.”
**Limits**: the racetrack does not take known enemy defences into account.
:::

:::fiche Tanker planning
**Trigger**: the AI has tankers and its wanted patrols, strikes, suppressions or escorts are short of fuel.
**What the unit does**:
- **need**: for each mission, it compares the fuel each aircraft will burn over the whole mission with its tanks: outbound and return at cruise (with a 15 % margin), time in the zone (1 h of patrol at loiter fuel flow; 15 min of combat at 2.5 times the loiter flow for a strike, a suppression or an escort), 10 % reserve. A mission that is short by less than 1,000 kg does not need a tanker;
- **location**: a refuelling point on the route from the bases to the zone, 150 km before the edge of the zone and at least halfway, but at least a fifth of the way from the bases; points less than 150 km apart share a racetrack (at the barycentre weighted by the needs); a racetrack within range of a known air defence plus 30 km moves back towards the bases in steps of 10 km until it is out of it;
- **number**: tankers on station = need of the racetrack divided by what one tanker gives with full tanks (average of the side's tankers), rounded up, at least one; as many in reserve if the racetrack serves a patrol and the continuous patrol is required; never more than the free tankers.
**Values**:

| Parameter | Value (STORM assumptions) |
|---|---|
| Time in the zone for a patrol | 1 h |
| Combat for a strike | 15 min at 2.5 times the loiter flow |
| Minimum need | 1,000 kg |
| Refuelling point | 150 km before the edge of the zone |
| Grouping | 150 km |
| Margin on air defences | 30 km, set-back in steps of 10 km |
| Racetrack altitude | 8,000 m (doctrine) |
| Racetrack radius | 20 km |

**Setting**: doctrine (`tanker_planning`, `air_refuel`, `tanker_alt`). Without planning, the AI places a racetrack for each patrol more than 300 km from its bases.
**AI**: —
**Log**: “Mission {0}: the {1} mission(s) of {2} lack {3} kg of fuel over their mission ({4} aircraft; up to {5} kg burnt each for {6} kg of tanks); {7} tanker(s) on station ({8} kg to give each), {9} with the relief; racetrack {10} km from the bases.”; “Mission {0}: {1} tanker(s) wanted, {2} free.”; “Mission {0}: racetrack moved {1} km back towards the bases, out of reach of a known air defence ({2} km).”; without planning: “Mission {0}: a patrol {1} km from the bases (beyond {2} km) gets a tanker racetrack {3} km from the bases.”
**Limits**: only one refuelling per aircraft and per sortie is planned; all receivers are compatible with all tankers.
:::

:::fiche Tanker protection
**Trigger**: a known enemy aircraft within 250 km of a refuelling racetrack.
**What the unit does**: if a patrol whose zone extends to within 100 km of the centre of the racetrack covers it (wanted or active), the AI is satisfied with it; otherwise it requests a patrol of two fighters over the racetrack (zone of 30 km, patrol altitude).
**Values**: threat 250 km; coverage 100 km; protection patrol of 2 aircraft.
**Setting**: doctrine (`tanker_protect`, `tanker_escort_size`).
**AI**: —
**Log**: “Mission {0}: enemy aircraft {1} km from the racetrack; covered by the patrol of {2}.”; “Mission {0}: enemy aircraft {1} km from the racetrack and no patrol covering it; a patrol is asked over it.”; “Mission {0}: patrol over the tanker racetrack of {1} (enemy aircraft {2} km away).”
**Limits**: the protection patrol comes after the other patrols in the allocation of fighters.
:::

### 2.7.4 Coordination and difficulty

:::fiche AI packages
**Trigger**: in the same cycle, the AI creates a suppression, a strike, launchers and an escort for a sector.
**What the unit does**: at veteran or expert level, it chains the strike after the suppression (cancelled with it), makes the escort wait with its strike, brings everything together in a coordination group “ia:<secteur>” and, if the package includes launchers, sets a time on target for it. At recruit level, it launches each mission on its own, without a group, without a common time, without a launch threshold, and the strike leaves without waiting for the suppression.
**Values**: time on target = transit of the most distant aircraft (plus 60 s if it is on the ground) + doctrine margin.
**Setting**: AI difficulty.
**AI**: —
**Log**: “Group {0}: time on target in {1} min (farthest aircraft {2} min away, margin {3} min).”; at recruit level: “Sector {0}: missions {1} sent each on its own, without coordination group nor common time on target (recruit level).” and “Mission {0}: leaving without waiting for the end of suppression {1} (recruit level).”; links: “Mission {0} cancelled with {1} (linked cancellation).”, “Mission {0} cancelled: its trigger can no longer fire.”
**Limits**: none.
:::

:::fiche Difficulty levels
**Trigger**: scenario setting.
**What the unit does**: difficulty sets the speed and subtlety of decisions:

| Parameter | Recruit | Veteran | Expert |
|---|---|---|---|
| Mean delay before a new contact enters the situation | 90 s | 30 s | 5 s |
| Operational cycle | 180 s | 60 s | 30 s |
| Total mean reaction | about 3 min | about 1 min | about 20 s |
| Re-examination of the plan on a surprise, at most every | 15 min | 5 min | 2 min |
| Plans compared at theatre level | 2 | 4 | all |
| Memory of lost contacts | 30 min | 6 h | 6 h |
| Coordinated packages (groups, common time, chain links, thresholds) | no | yes | yes |

Each delay before taking into account is drawn between half and one and a half times the mean.
**Values**: see table.
**Setting**: scenario (`recrue`, `veteran`, `expert`).
**AI**: —
**Log**: “{0} new contact(s) taken into the situation (mean reaction delay {1} s, {2} level).”
**Limits**: difficulty changes neither the aircraft, nor the sensors, nor the crews' tactics.
:::

### 2.7.5 Doctrines and air logistics

At its first decision, the AI sets its side's options according to its doctrine. The two current doctrines keep the four air tactics on and require the automatic loadout, the continuous patrol, air-to-air refuelling and relief from the base. Since the engine leaves the continuous patrol and relief from the base off by default, the log shows at the start of the simulation:

- “Side doctrine: air logistics ‘continuous patrols’ switched on.”
- “Side doctrine: air logistics ‘relief by aircraft of the base’ switched on.”

A doctrine that switched off a tactic would write: “Side doctrine: air behaviour ‘{0}’ switched off.”

The AI also resupplies its bases by transport aircraft (2.3.2, Transport card).

### 2.7.6 Reading the decision log

The **AI decisions** window (Windows menu) shows nothing in normal play: “The AI's intentions are shown only in Ares mode (View menu), then at the debriefing.” In Ares mode, it displays the last 80 decisions of all sides, time-stamped, with their level (theatre, operational, tactical):

- **theatre**: taking command (“Taking command: {0} units; {1} doctrine, {2} profile, {3} difficulty.”), main effort and its changes;
- **operational**: creation, end and repair of missions, links, groups, times on target, tankers, and air logistics decisions (loadouts, reliefs, refuelling) — including those of **your** squadrons;
- **operational** again: the departure of each strike or suppression aircraft, its return with the reason, and the end of the mission, done or failed (volume 3, 7.8.16);
- **tactical**: air tactics (crank, notch, silence, profiles), escort jamming, here again for all sides.

:::conseil
To understand a lost simulation, open the debriefing: all the decisions are there, in order. A sequence “Mission STRIKE-…: 4 unit(s)” followed by “Mission … chained after suppression …” then “Group ia:…: time on target in 34 min” tells you exactly when the enemy raid was decided and when it was due to strike. Ares mode during the simulation reveals everything: keep it for learning.
:::

:::attention
Ares mode shows the truth about all units and the opponent's intentions. In a serious simulation, read instead the state of your own aircraft in the unit card (“Air logistics” line) and the Unit reasoning window.
:::
