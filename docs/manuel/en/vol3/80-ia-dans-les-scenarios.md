# 8. Configuring the AI of a scenario

This chapter is addressed to the scenario designer. It describes how to give a side to the AI, what the AI reads in the scenario file (objectives, intelligence, missions, switches), how these settings combine with its doctrine, and how to balance a simulation against it or make it play against itself. The examples are given in TOML, the format of scenario files; the scenario editor (Editors menu) offers the same settings.

## 8.1 Giving a side to the AI: the `[[ai]]` table

Each `[[ai]]` table gives a side to an AI commander. A side without an `[[ai]]` table is played by you; a scenario can give both sides to the AI (8.9).

| Key | Accepted values | Default | Role |
|---|---|---|---|
| `side` | `blue` or `bleu`, `red` or `rouge` | required | side given to the AI |
| `doctrine` | `otan` or `nato`, `russie` or `russia` | required | doctrine (chapter 6) |
| `profile` | `agressif` (`aggressive`), `prudent` (`cautious`), `methodique` or `méthodique` (`methodical`), `opportuniste` (`opportunist`) | `prudent` | commander's profile (chapter 4) |
| `difficulty` | `recrue` (`recruit`), `veteran` or `vétéran`, `expert` | `veteran` | quality of decisions (chapter 4) |
| `[[ai.intel]]` | sub-tables, see 8.4 | none | initial intelligence on the enemy |

```toml
[[ai]]
side = "red"
doctrine = "russie"
profile = "methodique"
difficulty = "expert"

[[ai.intel]]
lat = 54.15
lon = 23.00
domain = "terre"
count = 8
error_km = 25
```

Any other key is refused at loading, as is an unknown value; the error message recalls the accepted values (for example “ai: unknown profile … (agressif, prudent, methodique, opportuniste)”).

In the editor, the **AI** section of each side offers a player / AI choice, then **Doctrine**, **Profile** and **Level**. A side switched to the AI in the editor receives by default the Russian doctrine for red and NATO for blue, the cautious profile and the veteran level.

:::attention
Whether a side is player or AI is fixed by the scenario. There is no command to switch a side to the AI during a simulation; only the editor's trial can temporarily give your side to the AI (8.9).
:::

The scenario briefing announces the opponent in the form “{side} commanded by the AI: {…} doctrine, {…} profile, {…} level”.

## 8.2 What the AI takes over at the start

At the first second of the simulation, the AI commander:

1. writes its taking of command to the log (number of units, doctrine, profile, difficulty);
2. sets its side to **weapons free**, except with the cautious profile (the scenario's side setting is then replaced);
3. sends the air tactics and air logistics settings where its doctrine differs from the engine's default (chapter 6, 6.6 and 6.7);
4. fixes its **garrisons**: any formation whose centre is in a land defensive sector of the current phase, or within 5 km of its edge, will defend that sector for the whole simulation; the other formations manoeuvre;
5. receives its tactical picture as it is: the contacts its side already knows at the start are taken into account without reaction delay.

Then, at each cycle, it has only the **free** units at its disposal: alive, with no scenario mission. A unit placed in a scenario mission is never taken by the AI, even if that mission does not serve its plan.

:::conseil
The starting location of formations decides their role. Place in the zone of a “hold” objective those you want to see defend, and outside any defensive zone those the AI must be able to launch into the attack or keep in reserve.
:::

Reminder (chapter 6, 6.3.2): on the ground, the AI plans only **formations**. An isolated land unit keeps its reflexes and can fire in artillery support, but receives neither a defence mission nor an attack mission.

## 8.3 Objectives, the driver of the AI

The AI pursues only the objectives of its side **in the current phase** (`[[objective]]` table, keys `phase`, 1 by default, and `value`, 1 by default). A side moves to the next phase when all the objectives of its phase are achieved. Without an objective in the phase, the AI creates no mission: its aircraft return home, its formations stay where they are; only its reflexes, its artillery, its jammers and its automatic naval tasks continue.

### 8.3.1 How the AI reads each type of objective

| Type (`kind`) | Sector for the AI | Nature | Domains retained | What the AI does with it |
|---|---|---|---|---|
| `tenir` (`hold`) | the zone | defensive | land | garrisons; defence by the free formations if it becomes the main effort; fighter patrol (NATO); reconnaissance |
| `prendre` (`take`) | the zone | offensive | land | ground attack if the force ratio allows; strikes on the known land targets; reconnaissance |
| `interdire` (`deny`), with or without the tolerance `allowed` | the zone | defensive | those of the `domains` key | at sea (`surface`, `sous-marin`): naval patrol (anti-submarine with `sous-marin`), defensive mining, mine hunting; on land: as “hold”; in the air alone: fighter patrol (NATO) |
| `detruire` (`destroy`) | the zone | offensive | surface if the zone is at sea, land if ashore (both when the side's map does not tell) | strikes on the targets of these domains; offensive mining if the zone is at sea and escalation allows; ground attack by the free formations if ashore |
| `neutraliser` (`neutralise`) | the zone | offensive | as `detruire` | as `detruire`: the AI makes no difference between destroying and putting out of action |
| `proteger` (`protect`) | circle of 20 km around the barycentre of the units to protect still alive | defensive | those of the protected units | garrisons (at the start), fighter patrol (NATO), naval patrol, defensive mining if the centre is at sea, reconnaissance |
| `durer` (`endure`) | none | — | — | ignored by planning |

:::attention
A `detruire` objective is read from the terrain at the centre of its zone: at sea, against the surface (strikes, launchers, offensive mining); ashore, against the ground (strikes, attack of the free formations, reconnaissance). Without a land cover map there, it keeps both domains.
:::

:::attention
A `proteger` objective is read in the domains of the protected units: ships give a naval patrol (and, at sea, may draw a defensive minefield), land units a defence and a reconnaissance, aircraft only the fighter patrol (NATO).
:::

### 8.3.2 The order and value of objectives

The AI scores each sector (value of the objective, estimated forces, threat) and retains the best-scored as main effort (chapter 3). Two scenario settings weigh directly on this choice:

- **`value`** multiplies the score: it is the main lever for steering the AI's effort;
- **the order of objectives in the file**: the recruit compares only the **first two** objectives of the phase, the veteran the **first four**, the expert all of them. An objective placed in fifth position is never chosen as main effort by a veteran AI (it is still treated as a secondary sector: garrisons, patrols, reconnaissance).

:::conseil
Place at the head of the phase the objectives the AI must be able to choose as effort, and give them a value clearly higher than the others. Successive phases let you script an offensive: take a bridge in phase 1, exploit in phase 2.
:::

## 8.4 Initial intelligence

### 8.4.1 The `[[ai.intel]]` sub-table

Initial intelligence describes what the AI commander **believes** it knows about the enemy before the first contact. Each sub-table is an estimated enemy group.

| Key | Values | Default | Role |
|---|---|---|---|
| `lat`, `lon` | degrees | required | estimated centre of the group |
| `domain` | `air`, `surface`, `sous-marin` (`subsurface`), `terre` (`land`) | required | domain of the group |
| `count` | integer | 1 | number of estimated units, all placed at the centre |
| `error_km` | km | 10 | position uncertainty |

### 8.4.2 What the AI does with it

- Each estimated unit enters the AI's **situation** as an enemy seen at the start: it counts in the estimated forces of the sectors (hence in the choice of effort and in the attack force ratio), in the threat (weapon range assumed according to the domain) and in the targets of a strike.
- As soon as a real contact of the same domain is seen within the uncertainty plus 5 km of an estimate, it **replaces** it.
- An estimate **ages** like a memory: its uncertainty grows with the speed attributed to the domain (8 m/s on land, 10 m/s on the surface, 6 m/s underwater, 250 m/s in the air); it is forgotten after **6 h** (30 min for an air group). At recruit level, it is no longer taken into account after **30 min**.
- The AI's artillery never fires at an estimate: it needs a contact seen at that instant.

:::conseil
Initial intelligence is the finest tool for steering the AI without giving it an advantage. A strong, false estimate draws its strikes and its caution away from where you are; an accurate, precise estimate saves it from wasting its first hours. An error of 25 to 30 km makes an estimate credible without making it exact.
:::

### 8.4.3 Planned targets

The `[[planned_target]]` table (`side`, `units`) gives a side knowledge, from the start, of fixed installations of the opponent designated by their name: they are identified contacts of that side until their destruction. For an AI side, they are real contacts of its picture: they enter its situation without reaction delay, count in the forces, and can be struck by its missions and targeted by its artillery.

## 8.5 Switches per side

Several tables set automatic behaviours **for an entire side or a unit**, whatever the command of that side. They apply at the start, before the AI's first decision.

### 8.5.1 Air tactics: `[[air_tactics]]`

| Key | Role |
|---|---|
| `side` | side (required) |
| `unit` | name of a unit of the side (optional: otherwise the whole side) |
| `crank` | fire then crank away |
| `notch` | beaming (notch) |
| `emcon` | emissions according to the threat |
| `profile` | attack profile of strikes |
| `radar_battery` | game rule “batteries known by their radar” |
| `plan_first` | game rule “flight plan before the release line” |

Each key is `true` or `false`; a missing key keeps the side's setting, or the default (the four tactics on, the two game rules off). The AI does not touch the game rules. The detail is in volume 2 (2.5 and 2.5.9).

### 8.5.2 Air logistics: `[[air_logistics]]`

| Key | Role | Engine default |
|---|---|---|
| `side` | side (required) | — |
| `loadout` | choice of armament at rearming | active |
| `relief` | continuous patrols | inactive |
| `aar` | air-to-air refuelling from a tanker on station | active |
| `relief_pool` | relief of a continuous patrol by an aircraft of the base | inactive |

The same settings exist **mission by mission** in `[[mission]]`: `auto_loadout`, `continuous`, `refuel`, `relief_pool`, plus `loadout` to impose a published configuration (its key or part of its name). A mission's setting prevails over that of its side. The detail is in volume 2 (2.6).

### 8.5.3 Automatic submarine depth: `[[sub_reflex]]`

| Key | Role |
|---|---|
| `side` | side (required) |
| `unit` | name of a submarine of the side (optional) |
| `depth` | `true`: reflex active; `false`: switched off (required) |

Without a line, the reflex is active for all sides. An explicit depth order from the scenario after the start switches it off for the submarine concerned; the depth given to the submarine in its definition is only its starting and patrol depth. The detail is in volume 2 (3.4.5).

### 8.5.4 Weapon employment: `[[weapon_doctrine]]`

| Key | Role |
|---|---|
| `side`, `unit` | side, and optionally a unit |
| `domain` | `air`, `surface`, `land` or `sol`, `subsurface` or `sous-marin` |
| `rounds` | rounds fired per target, from 1 to 8 |
| `range_pct` | firing distance as a percentage of range, from 30 to 100 |

These settings apply to the AI's units as to yours; the AI does not modify them. The same holds for the fire reserve (`[[fire_reserve]]`, volume 4, 7.8) and the ammunition economy (`[[ammo_economy]]`, volume 4, 7.9; volume 2, 6.4.4): the AI does not set them by itself, but its units apply them if the scenario sets them for those units or for its side.

### 8.5.5 Command: `[[command]]`

| Key | Role |
|---|---|
| `side` | side |
| `post` | name of the unit serving as command post |
| `delays` | scenario order delays: `none` (default), `simplified`, `realistic` |
| `reflexes` | tactical reflexes of the side's units (evasion, return when out of air-to-air rounds, torpedo avoidance, smoke, facing the threat); active by default |

The AI's orders follow the same networks and the same delays as yours; an order to a unit out of reach of its network is lost for the AI (chapter 7, 7.5).

### 8.5.6 Which prevails: scenario or doctrine?

| Setting | Order of application | Result for an AI side |
|---|---|---|
| Side's air tactics | scenario at the start; the AI does not change a side setting of the scenario | the scenario prevails |
| Choice of armament, air-to-air refuelling (side) | equal to the default in both doctrines: no AI order | the scenario prevails |
| Continuous patrols, relief by the base (side) | scenario at the start; the AI does not change a side setting of the scenario, and logs “Scenario setting kept for the side: “{0}”” when its doctrine would set it otherwise | the scenario prevails |
| Air logistics of a scenario mission | mission setting, taking priority over that of the side | the scenario prevails |
| Automatic depth | scenario; the AI gives no depth order | the scenario prevails |
| Side's rule of engagement | scenario at the start, then weapons free at taking command (except cautious) | the AI prevails, except with the cautious profile |

:::conseil
To deprive an AI side of continuous patrols, set `relief = false` (and if need be `relief_pool = false`) in `[[air_logistics]]` for its side: the missions the AI creates follow this setting, and early warning and tanker racetracks then have a single aircraft. The doctrines' names are accepted too (`continuous_cap`, `air_refuel`, `auto_loadout`).
:::

## 8.6 Scenario missions of an AI side

A scenario can give missions (`[[mission]]`) to the units of a side given to the AI: standing patrols, a strike planned at a given time, resupply of bases, defence of a point. The AI respects them and relies on some of them.

### 8.6.1 What the AI does not touch

- The units of a scenario mission are outside its plan as long as the mission lasts: it assigns them to none of its missions, nor to its naval tasks.
- A mission **pending** a chaining (`after`, `after_on`, `after_delay_min`) keeps its units: they are held on the ground or in place until the trigger, and the AI does not take them.
- The links (`after`, `cancel_with`), coordination groups (`coord`, `[[coord_group]]`), strike flights (`flight_size`, `min_launch`) and times on target (`tot_min`) of a scenario mission are executed by the engine, without intervention by the AI. The launch and cancellation of a chained mission appear in the Engagement log.
- Once completed, failed or cancelled, a scenario mission releases its surviving units: the AI can then employ them.

:::attention
A mission delayed by `delay_min` assigns its units only at the stated time, but the AI already takes them as taken: it does not commit them to its own missions (an aircraft stays held on the ground at its base).
:::

### 8.6.2 What the AI draws from them

| Active scenario mission | What the AI does with it |
|---|---|
| Fighter patrol | can cover a threatened refuelling racetrack (no additional protection patrol) |
| Naval or anti-submarine patrol | receives a tanker on station 40 km behind; an anti-submarine patrol receives up to two dipping-sonar helicopters |
| Strike or suppression | its nearby GNSS jammers stay off as long as no air threat is present; its cyber teams target enemy radars within 150 km of the zone |
| Resupply of bases | the AI does not launch a second resupply towards the same base while a resupply is under way there |

### 8.6.3 Transports and escorts

Automatic escort of transports (chapter 6, 6.9) concerns only transports and support ships **without a mission**, under way towards a destination more than 5 km away. For a scenario convoy to be escorted by the AI, give its transports a route order (the unit's `goto` key) rather than a mission; for a fully scripted convoy, place transports and escorts in missions.

### 8.6.4 Carried infantry, helicopter lift, airdrop and landing

The AI sets down the infantry of its land vehicles and takes it back aboard (5.4.2), but it puts nobody aboard at the start and plans no air or amphibious transport. The scenario does it with three unit keys (volume 4, 5.2.9):

- `embarked_in` places a unit aboard its carrier at the start: a section in its personnel carrier, vehicles in an amphibious ship, a team in a helicopter;
- `disembark_at` makes the carrier set its units down at a point of its route: the carrier stops there, sets down, then goes on;
- `airdrop_at` makes an aircraft drop its units when passing a point.

An AI land vehicle that carries units at the start sets them down by itself near its destination or the enemy; a helicopter, an aircraft or a ship sets nothing down without `disembark_at` or `airdrop_at`. Give the carrier a destination or a route (`goto`, `route`, `patrol`) that passes through the set-down point: the AI does not take it there by itself.

## 8.7 Escalation, space and cyber

The AI **never** exceeds the authorised escalation level of its side: the engine restrains all its fire, and the AI gives up of its own accord the acts that would require it.

| Act | Level required |
|---|---|
| Defensive mining | 2 (limited conflict) |
| Satellite link jamming | 2 |
| Offensive mining | 3 (open conflict), and at least the level the location requires |
| Anti-satellite shot | 4 (deep strikes) |
| Artillery fire, cyber operations | level required by each target or operation |

Scenario settings to know:

- **`[geopolitics]`**: starting level of each side (`[[geopolitics.side]]`, `level` from 1 to 4 or its name), legitimacy threshold, political delay, cyber teams (`cyber = { blue = 2, red = 3 }`; 2 per side by default, 0: none), events. An AI side requests escalation according to its profile (the cautious one never); political decisions and cyber exist only at veteran and expert levels.
- **`[space]`**: the space rule of engagement (`roe = { red = "tout" }`, values `interdites`, `reversibles`, `tout`) governs the anti-satellite shot: the AI attempts it only at expert level and with the “tout” rule, which it never raises of its own accord. Concealment during passes and picture requests assume space is enabled (options and scenario).

## 8.8 Balancing a scenario against the AI

### 8.8.1 The levers

| Lever | Effect on the simulation | Direction |
|---|---|---|
| Difficulty | decision rhythm, reaction delay, number of options, coordination of packages, cyber and politics | recruit → expert: sharper, better coordinated |
| Profile | reserve, attack ratio, inertia, strikes of opportunity, escalation | aggressive: takes risks, exposes itself; cautious: solid, slow, leaves the initiative |
| Doctrine | style (chapter 6) | NATO: air-centred and precise; Russia: massed, surface-to-air defence |
| Value and order of objectives | where the effort falls | concentrates or disperses the AI |
| Phases | sequence of aims | scripts the offensive |
| Initial intelligence | what the AI believes at the start | deceives or informs the AI |
| Composition of forces | possible missions: without an early warning aircraft, no early warning; without a tanker, no racetrack; without fighters, strikes without escort | removes capabilities without touching the rules |
| Formations | only formations manoeuvre on the ground | an isolated unit stays motionless |
| Command posts and delays | orders delayed or lost outside the network | weighs as much on the AI as on you |
| Starting escalation | acts permitted | restrains or frees mines, jamming, anti-satellite |

### 8.8.2 Tips

:::conseil
**Start with cautious veteran.** It is the default setting: the AI coordinates its packages but does not expose itself. Switch to expert for a sharper AI (reaction in about 20 s instead of a minute, operational cycle of 30 s), to recruit for an AI that launches its missions in dispersed order.
:::

:::conseil
**Do not compensate for difficulty with means.** The AI has no performance or information advantage; a recruit AI given twice the forces is not an expert AI. To toughen a scenario, raise the difficulty and tighten the objectives; to soften it, lower it or disperse its objectives.
:::

:::conseil
**Check the attack ratio.** If the AI must attack, compare its strength that can be committed with your estimated strength and with its doctrine's threshold corrected by the profile (chapter 6, 6.3.1). A cautious Russian AI requires nearly 4 to 1: lacking sufficient forces, it will defer its attack indefinitely, and the log will say so (“Attack on … deferred”).
:::

:::conseil
**Give it the means for its missions.** An AI without fighters can neither patrol nor escort; with a cautious or methodical profile and a known air opponent, it will **hold back its strikes** for lack of escort. Provide at least the patrol and escort of its doctrine (4 fighters in addition to the attack aircraft).
:::

:::conseil
**Test with several seeds.** The AI's decisions are deterministic for a given seed (`seed` of the `[scenario]` header), but combats are not from one seed to another. The editor's **“Test 10 min”** button plays the first ten minutes, separately, with several seeds (5 by default) and gives the mean losses, their spread, the shots, the units that do not move and the tracks on the map.
:::

### 8.8.3 Common pitfalls

| Symptom | Probable cause |
|---|---|
| The AI does nothing | no objective in the current phase, or only “endure” objectives |
| Its land formations stay motionless | they are garrisons of a defensive sector, in reserve, or the attack is deferred for lack of force ratio |
| Its isolated land units do not act | fixed or support units (artillery, launchers, air defence), left to the artillery and the strikes |
| Its aircraft stay on the ground | no wanted mission for their role, or strike held back for lack of escort (cautious or methodical profile) |
| Its strikes do not leave | doctrine launch threshold (4 aircraft ready in Russian doctrine) |
| An important objective is never the main effort | it is beyond the first two (recruit) or four (veteran) of the phase |

## 8.9 AI against AI

Giving both sides to the AI serves to study a scenario, to compare doctrines and profiles, or to check that a scenario “runs” before playing it.

### 8.9.1 In the scenario

Declare two `[[ai]]` tables, one per side, each with its doctrine, profile, difficulty and initial intelligence:

```toml
[[ai]]
side = "red"
doctrine = "russie"
profile = "agressif"
difficulty = "veteran"

[[ai]]
side = "blue"
doctrine = "otan"
profile = "prudent"
difficulty = "veteran"
```

The two commanders share nothing: each sees only what its side sees. You watch the simulation as a spectator; switch to Ares mode to see both sides, both decision logs (each line carries its side) and the missions of each on the map and in the mission plan. The debriefing, at the end, gives the verdict and the intentions of both commanders.

### 8.9.2 In the editor

The editor's test (“Test 10 min”) offers the **“AI plays my side”** box: during the trial, the player's side (blue) is commanded by the AI at veteran level, with the doctrine and profile chosen next to it, unless the scenario already gives it to the AI. Without this box, your side receives no order during the trial. The result recalls it: “The AI played both sides: the player's side took its orders from the AI, like an opponent.”

### 8.9.3 Without display

The `storm` executable plays a scenario without display and reports on it:

```
storm scenario <base> <scénario.toml> [minutes]
```

With the environment variable `STORM_AI_LOG=1`, the report includes the whole decision log, line by line (time, side, level, text); without it, it gives the number of decisions, the number of orders lost outside the network and the final state of each mission.

### 8.9.4 What you can learn from it

| Experiment | What you compare |
|---|---|
| Same scenario, different profiles | reserve committed, deferred attacks, strikes of opportunity |
| Same scenario, doctrines swapped | suppression and patrols of defended zones (NATO) against grouped departures and security zones (Russia) |
| Same scenario, different difficulties | delay between the first sighting of a contact and the reaction (“… new contact(s) taken into the situation …” lines), coordination of packages |
| Same setting, different seeds | spread of losses: a scenario whose outcome changes completely from one seed to another is fragile |
| Initial intelligence modified | direction of the first strikes and of the first effort |

:::conseil
For a clean comparison, change only one setting at a time and keep the same seed: with an equal seed, any difference in decision comes from the setting changed.
:::

## Delegation to the AI during play

The **Command > Delegate to the AI** menu gives an AI commander components (air, sea, land) or allied nations of your side. You choose its **doctrine**, **profile** and **level** (NATO, methodical, veteran by default); to change them, take command back, then delegate again. Delegating and taking back are **orders of the journal**: a replay plays them again at the same moment. The delegated commander commands only the units given and its own missions; it counts the units you keep as **friends** (they cover a zone, support a sector, weigh in its force ratios) without ever ordering them.
