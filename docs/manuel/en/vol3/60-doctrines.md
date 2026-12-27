# 6. The NATO and Russian doctrines

## 6.1 What a doctrine is in STORM

A doctrine says **how** a side commanded by the AI carries out a task: what share of its formations it keeps in reserve, from what force ratio it attacks, whether it suppresses air defences before striking, how many aircraft it puts in a patrol, how long its artillery prepares an attack, how many escorts it gives a transport. It does not say **what** to do: the scenario's objectives set the goal (chapter 3), and the profile and difficulty modulate the way decisions are taken (chapter 4).

STORM ships two doctrines, **NATO** and **Russian**. Each is a set of named settings, presented key by key in this chapter. The values are **STORM assumptions**: they translate into parameters principles drawn from open sources (allied joint doctrine for air and land operations for NATO; echelonment, strong reserves, massed fires and bastion defence for Russia), without claiming to reproduce any real regulation.

### 6.1.1 How the doctrine is applied

| Moment | What the doctrine does |
|---|---|
| Taking of command (first second) | It sets the side's **air tactics** and **air logistics** where they differ from the engine's default setting; each change is written to the log (“Side doctrine: …”) |
| Each theatre cycle | The reserve and the attack force ratio, corrected by the profile, enter into the choice of effort and the decision to attack |
| Each operational cycle | Sizes, altitudes and chaining of air missions; airborne early warning and tankers; delaying action forward of a defended zone |
| Every minute (naval cycle) | Minelaying, mine hunting, replenishment at sea, dipping sonar, escort of transports |
| Every second | Artillery support, counter-battery, preparation of attacks |

The doctrine is the same whatever the difficulty. Difficulty changes the **quality** of the decision (number of options compared, pace, reaction delay, coordination of packages); it affects none of the values in this chapter, with one exception: at recruit level, the chaining, coordination groups and launch thresholds provided for by the doctrine are not applied (6.5 and chapter 4).

:::attention
A scenario chooses a side's doctrine (`otan` or `russie`); it cannot modify its values one by one. It can, however, set air tactics, air logistics and automatic submarine depth keeping for a side or a unit (chapter 8). See 8.5 for the order in which these settings and those of the doctrine are applied.
:::

### 6.1.2 How to read the tables

Each table gives, for a family of settings:

- the **setting**, under a readable name, followed by its key in `code`;
- its **effect in the simulation**, as the engine applies it;
- the **NATO** value and the **Russian** value.

Distances are in kilometres, altitudes in metres, durations in minutes. “yes” and “no” denote a behaviour that is switched on or off. A value in *italics* is the one the engine uses because the doctrine does not specify it.

## 6.2 Two styles of command

### 6.2.1 NATO: air superiority first, defence on the line

The NATO doctrine relies on air power and on precision. Before striking a zone defended by surface-to-air missiles, it sends a **suppression of defences** mission and launches the strike five minutes after it ends; it **covers with a fighter patrol** each of its defended zones as soon as an air threat exists; it launches its strikes **in pairs**, as soon as two aircraft are ready, to keep up a continuous flow.

On land, it is prepared to attack at **2 to 1** and keeps **20 %** of its free formations in reserve. It defends **on the line**: the garrison holds the zone itself, without any delaying action forward. Its artillery supports units **already in contact** (enemy within 3 km of a friendly unit) and prepares an attack for only **10 minutes**, most fire being provided on call and by aviation.

At sea, each transport receives **one** escort.

### 6.2.2 Russia: mass, echelonment and fires

The Russian doctrine relies on mass and on stand-off fires. It **does not provide for dedicated suppression**: its strikes count on numbers and on weapons fired from a safe distance (naval and land-based cruise missiles, which it integrates into the package as NATO does). It launches a strike only **once four aircraft are ready**, so as to arrive concentrated rather than in dribs and drabs, and allows a longer planning margin (15 minutes instead of 10) before the time on target, reflecting a more centralised command.

It does **not place fighter patrols** over its defended zones: their air defence rests first and foremost on surface-to-air systems, with fighter aviation covering the main effort.

On land, it attacks only at **3 to 1**, the classic ratio at the point of main effort, and keeps **30 %** of its free formations in reserve (second echelon). It sets up a **security zone**: the first garrison of a threatened sector conducts a delaying action up to **10 km** forward of the main defence. Its artillery engages the enemy that **is approaching**, from 5 km of a friendly unit (destruction by fire before contact), and prepares an attack for **30 minutes**.

At sea, each transport receives **two** escorts (close escort of the bastion's supply lines). Mine warfare holds the same place as for NATO: defensive fields with a channel, offensive minelaying as soon as the escalation level allows.

### 6.2.3 What the two doctrines share

Both doctrines use in the same way airborne early warning (racetrack 150 km behind the effort, at 9,000 m), tankers (planned according to actual need, protected by fighters), air logistics (choice of loadout, continuous patrols, air-to-air refuelling, relief by aircraft of the base), long-range launchers in strikes, mine hunting, replenishment at sea, dipping sonar and counter-battery. They leave the four crew air tactics switched on.

### 6.2.4 Summary

| Trait | NATO | Russian |
|---|---|---|
| Land reserve | 20 % | 30 % |
| Force ratio to attack | 2 to 1 | 3 to 1 |
| Delaying action forward | none | up to 10 km |
| Suppression before the strike | yes | no |
| Patrols over defended zones | yes | no |
| Altitude of patrols / of strikes | 9,000 / 6,000 m | 8,000 / 5,000 m |
| Strike departure | from 2 aircraft ready | from 4 aircraft ready |
| Time on target margin | 10 min | 15 min |
| Artillery support | enemy within 3 km of a friendly unit | enemy within 5 km |
| Artillery preparation | 10 min | 30 min |
| Escorts per transport | 1 | 2 |

:::conseil
Against NATO, expect to see the suppression of defences arrive **before** the strike: the suppression mission gives away the target. Against Russia, the absence of suppression and the concentrated departure of four aircraft produce fewer but denser raids; the absence of patrols over its defended zones leaves their airspace to surface-to-air defence alone.
:::

## 6.3 Theatre and land forces

| Setting | Effect in the simulation | NATO | Russian |
|---|---|---|---|
| Reserve `reserve` | Share of free land formations (excluding garrisons) kept in reserve instead of being committed to the main effort. The number of formations in reserve is rounded; with at least two free formations and a share of at least 0.2, there is at least one. A formation in reserve receives no mission | 0.2 | 0.3 |
| Attack force ratio `attack_ratio` | Minimum ratio between friendly power (already in the sector, plus the formations that would be committed) and estimated enemy power (at least 0.5) to launch an attack on an offensive objective. Below it, the attack is deferred and the log says so once | 2.0 | 3.0 |
| Delaying action forward `delay_ahead_km` | Distance at which the first garrison of a threatened defensive sector goes to delay the enemy, towards the nearest known enemy land unit. The delaying point is never beyond half the distance to that enemy; the mission falls back on the centre of the sector. Applies only if the sector has at least two garrisons. 0: the garrison holds the zone itself | 0 | 10 |

### 6.3.1 Reserve and force ratio according to profile

The commander's profile corrects the doctrine's reserve and attack ratio (profiles are detailed in chapter 4). The reserve never exceeds 0.6.

| Profile | Reserve | Attack ratio | NATO reserve | NATO ratio | Russian reserve | Russian ratio |
|---|---|---|---|---|---|---|
| Aggressive | × 0.4 | × 0.7 | 0.08 | 1.4 | 0.12 | 2.1 |
| Cautious | × 1.5 | × 1.3 | 0.3 | 2.6 | 0.45 | 3.9 |
| Methodical | unchanged | unchanged | 0.2 | 2.0 | 0.3 | 3.0 |
| Opportunist | unchanged | unchanged | 0.2 | 2.0 | 0.3 | 3.0 |

:::attention
With an aggressive profile, the reserve share falls below 0.2: the “at least one formation in reserve” rule no longer applies, and an aggressive commander may commit everything. A cautious commander of Russian doctrine attacks only at nearly 4 to 1.
:::

### 6.3.2 What the doctrine does not set on land

Garrisons are fixed once and for all at the taking of command: any formation whose centre is in a defensive land sector (or within 5 km of its edge) defends it, within a radius of at most 3 km around its centre. The other formations manoeuvre towards the main effort or remain in reserve. These rules, common to both doctrines, are described in volume 2 (4.6).

On land, the AI plans by **formations**. An isolated land unit, attached to no formation in the scenario, is treated as a formation of its own (garrison, effort or reserve, named “#number” in the log), except a fixed or support unit (artillery, long-range launchers, air defence), left to the artillery and the strikes.

## 6.4 Air missions

| Setting | Effect in the simulation | NATO | Russian |
|---|---|---|---|
| Suppression first `sead_first` | A suppression of air defences is added to the main-effort strike when a known or presumed surface-to-air defence covers the centre of the sector | yes | no |
| Escort strikes `escort_strikes` | A fighter escort accompanies the strike as soon as an enemy aircraft is known (anywhere in the theatre). With a cautious or methodical profile, the strike waits until it has enough free fighters for the patrol **and** the escort | yes | yes |
| Patrols over defended zones `cap_defended` | A fighter patrol over each defensive sector other than the main effort, as soon as an enemy aircraft, or an enemy unit armed against ships, is known within 300 km of the sector | yes | no |
| Aircraft per patrol `cap_size` | Size of fighter patrols (main effort and defended zones); also enters into the calculation of the fighters needed before an escorted strike | 2 | 2 |
| Aircraft per strike `strike_size` | Size of the main-effort strike (one extra aircraft if the zone is under full GNSS jamming and the strike carries satellite-guided weapons) | 4 | 4 |
| Aircraft per escort `escort_size` | Size of the escort; also enters into the calculation of the fighters needed | 2 | 2 |
| Aircraft per suppression `sead_size` | Size of the suppression mission | 2 | 2 (never used) |
| Patrol altitude `cap_alt` | Altitude of fighter patrols, including the one protecting a refuelling racetrack | 9,000 | 8,000 |
| Strike altitude `strike_alt` | Altitude of strikes, suppressions, strikes of opportunity and launcher missions | 6,000 | 5,000 |
| Mutual support `mutual_support`, `mutual_support_km` | A patrol under way outnumbered by the enemy aircraft seen over its zone (and 50 km around) gets, at each operational cycle, one airborne aircraft from the nearest patrol within 150 km that is not threatened and keeps at least one; the log says so | no | no |

### 6.4.1 Common values, not settable by the doctrine

| Element | Value |
|---|---|
| Zone of the main-effort patrol | sector zone, at least 30 km radius |
| Strike and suppression zone | sector zone enlarged by 20 km |
| Support strike (close air support) | size of a strike (`strike_size`), without escort, over each land sector where enemy ground forces are located (zone enlarged by 20 km) and that has no strike yet |
| Reconnaissance | 1 aircraft, zone enlarged by 15 km, renewed continuously, over the land sectors of the main and secondary efforts, and over the other land sectors the side's sensors do not cover |
| Naval patrol of a zone to deny at sea | 2 ships |
| Strike of opportunity (aggressive and opportunist profiles) | 2 aircraft on any enemy ship seen within 400 km of a free attack aircraft |
| Long-range launchers in a strike | 4 at most |
| Aircraft with nothing to do | sent back to their base, then kept on the ground for 2 h |

## 6.5 Strike packages

| Setting | Effect in the simulation | NATO | Russian |
|---|---|---|---|
| Strike delay after suppression `strike_after_sead_min` | The strike waits for the end of the suppression in the same sector, then this delay; it is cancelled if the suppression fails or is cancelled. Has an effect only when a suppression is planned | 5 | 3 (never used) |
| Aircraft per strike flight `strike_flight_size` | The aircraft of a strike or suppression leave in flights of this size (applied as soon as the mission has at least two aircraft) | 2 | 2 |
| Launch threshold `strike_min_launch` | Number of aircraft ready before the first flight takes off, never more than the mission's aircraft. Lowered automatically if aircraft are lost while waiting | 2 | 4 |
| Launchers in strikes `launcher_strikes` | Free ships, submarines and land units whose long-range weapons reach the sector join the strike and fire from their position; they follow the chaining of the strike | yes | yes |
| Time on target margin `package_tot_margin_min` | A package that includes launchers and is waiting for no other mission receives a common time on target: flight time of the furthest aircraft (including take-off), plus this margin. 0: no time chosen | 10 | 15 |

:::attention
The **recruit** level applies none of these coordination measures: the strike leaves at the same time as its suppression instead of waiting for it, the escort does not wait with its strike, the missions of a sector do not form a coordination group and do not receive a common time, and the launch threshold is zero (aircraft leave as soon as they are ready). The log says so each time (“… (recruit level)”). The size of strike flights, however, is still applied.
:::

:::conseil
With NATO doctrine, a strike chained to its suppression does **not** receive a common time on target, even if launchers accompany it: the chaining takes the place of synchronisation. The common time is seen mainly with Russian doctrine, or with NATO when the zone has no known air defence.
:::

The workings of flights, the launch threshold, coordination groups and times on target are described in volume 2 (2.3.3 and 2.3.4).

## 6.6 Crew air tactics

These four settings control automatic crew behaviours, described in volume 2 (2.5). They are switched on by default for all sides. Both doctrines shipped write them, all `true`, so that they can be seen; a doctrine can only **switch them off** for its side.

| Setting | Effect in the simulation | NATO | Russian |
|---|---|---|---|
| Shoot and crank `crank` | After firing, the aircraft turns to keep its target at the edge of its radar's field of view for as long as the missile needs it | *yes* | *yes* |
| Beaming `notch` | The aircraft places itself abeam of the radar guiding a missile onto it | *yes* | *yes* |
| Emissions by threat `emcon_threat` | Radars switched off inside a known threat when they are not in use, switched back on to fire | *yes* | *yes* |
| Attack profile `attack_profile` | Low-altitude penetration, routing around known defences and final pull-up of strikes | *yes* | *yes* |

If a doctrine switched one of them off, the AI would write it to the log at its taking of command: “Side doctrine: air behaviour "{0}" switched off.”

The two **air game rules** (“batteries known by their radar” and “flight plan before the release line”, volume 2, 2.5.9) are not in the doctrines: off by default, they are switched on only by the scenario (keys `radar_battery` and `plan_first` of `[[air_tactics]]`, 8.5.1) or by the player for their side.

:::attention
In a scenario, the same settings are called `crank`, `notch`, `emcon` and `profile` (table `[[air_tactics]]`, chapter 8). Both names are accepted on both sides: `emcon` and `profile` in a doctrine, `emcon_threat` and `attack_profile` in a scenario.
:::

## 6.7 Air logistics

These settings control the squadrons' automatic behaviours described in volume 2 (2.6). The engine has its own default values (choice of loadout: yes; continuous patrols: no; air-to-air refuelling: yes; relief from the base: no). At its taking of command, the AI sends the corresponding order for each setting where its doctrine differs from this default, and writes it to the log.

| Setting | Effect in the simulation | NATO | Russian |
|---|---|---|---|
| Choice of loadout `auto_loadout` | Each aircraft rearming for a mission takes the published loadout that suits it. Identical to the default: no order is sent | yes | yes |
| Continuous patrols `continuous_cap` | Patrols, airborne early warning and refuelling racetracks held continuously: half the aircraft on station, the others on the ground ready to relieve them before their bingo fuel. Differs from the default: order sent at the start (“air logistics "continuous patrols" switched on”). Also doubles the size of airborne early warning missions (2 aircraft instead of 1) and the number of tankers of a racetrack serving a patrol | yes | yes |
| Air-to-air refuelling `air_refuel` | An aircraft short of fuel refuels from a tanker on station rather than returning. Identical to the default as far as the order is concerned; without it, the AI plans **no** refuelling racetrack | yes | yes |
| Relief from the base `relief_pool` | A continuous patrol with no reserve left borrows an aircraft of the same type, with no mission, from the same base. Differs from the default: order sent at the start (“air logistics "relief by aircraft of the base" switched on”) | yes | yes |

:::attention
Both doctrines switch on continuous patrols and relief from the base. An initial setting of the scenario for the side (`[[air_logistics]]`, `[[air_tactics]]`) wins over the doctrine: the AI does not change it, and logs it when its doctrine would set it otherwise (“Scenario setting kept for the side: “{0}””). The number of early warning aircraft and tankers then follows the side's setting. The names of the scenario's tables are accepted in a doctrine too: `loadout` for `auto_loadout`, `relief` or `continuous` for `continuous_cap`, `aar` or `refuel` for `air_refuel`.
:::

## 6.8 Airborne early warning and tankers

| Setting | Effect in the simulation | NATO | Russian |
|---|---|---|---|
| Airborne early warning `aew` | If the side has early warning aircraft and a main effort, an airborne early warning mission flies a racetrack behind the effort, towards the bases | yes | yes |
| Early warning standoff `aew_standoff_km` | Distance of the racetrack from the edge of the effort's zone, towards the barycentre of the bases; never more than eight tenths of the distance between the centre of the effort and the bases | 150 | 150 |
| Early warning altitude `aew_alt` | Altitude of the early warning racetrack | 9,000 | 9,000 |
| Simple refuelling threshold `aar_far_km` | Former tanker placement rule: one racetrack for each patrol further than this distance from the bases. Used only if tanker planning is switched off, which no shipped doctrine does | 300 (no effect) | 300 (no effect) |
| Tanker altitude `tanker_alt` | Altitude of refuelling racetracks | 8,000 | 8,000 |
| Tanker planning `tanker_planning` | The AI calculates the fuel its patrols, strikes, suppressions and escorts lack over their whole mission, groups nearby refuelling points (150 km), sizes each racetrack (tankers on station and relief) and pulls it back out of range of known surface-to-air defences. A tanker mission under way follows its need: free tankers join it when it lacks some (tanker lost, need grown), those beyond its need leave it (receivers gone), those on the ground first | yes | yes |
| Tanker protection `tanker_protect` | A threatened racetrack (enemy aircraft known within 250 km) is covered by an existing patrol whose zone passes within 100 km of it; failing that, a patrol is requested over it | yes | yes |
| Protection size `tanker_escort_size` | Aircraft of the patrol requested over a threatened racetrack (30 km zone, patrol altitude) | 2 | 2 |

The rules for calculating fuel requirements (one hour on station for a patrol, a quarter of an hour of combat for a strike, a reserve of 10 % of the tanks) are common to both doctrines and described in volume 2 (2.7.3).

## 6.9 Naval missions

| Setting | Effect in the simulation | NATO | Russian |
|---|---|---|---|
| Defensive minelaying `defensive_mining` | Each maritime zone to deny in the phase receives a field (20 mines at most, radius equal to half that of the zone, between 500 m and 5 km), laid by the nearest free unit whose mines suit the depth. A 600 m channel is left along the route of the side's ships. With geopolitics, requires escalation level 2 | yes | yes |
| Offensive minelaying `offensive_mining` | Each offensive sector at sea (destroy objective including ships) receives a field, without a channel, only at escalation level 3 and at the level required by the location; otherwise minelaying is deferred and the log says so once | yes | yes |
| Mine hunting `mine_hunting` | Free mine hunters go to neutralise known mines within 20 km of the side's ships or maritime zones, and to search the places where a ship of the side struck a mine in the last 6 hours | yes | yes |
| Replenishment at sea `replenish_at_sea` | A surface ship below 40 % of its fuel replenishes from the nearest friendly oiler (300 km at most) instead of returning; an oiler stays 40 km behind each active naval patrol | yes | yes |
| Dipping sonar `dipping_sonar` | Up to two free helicopters dip their sonar on a 15 km circle around the ships of each active anti-submarine patrol (6 stations of 10 min); they return below 30 % fuel. As long as the side has a subsurface sector, these helicopters are not sent back to their base | yes | yes |
| Escorts per transport `convoy_escorts` | Number of escorts given to each transport or support ship en route (free armed ships within 150 km, anti-submarine ships first if enemy submarines are known), held 3 km ahead of it. 0: none | 1 | 2 |

These behaviours are detailed in volume 2 (3.7). Units taken for a naval task are withdrawn from the AI's other missions for as long as the task lasts; units in scenario missions are never taken.

:::conseil
The Russian doctrine doubles the escorts of each transport: against it, an isolated transport draws two armed vessels. This is an opportunity to tie down part of its surface fleet far from your zones.
:::

## 6.10 Artillery

| Setting | Effect in the simulation | NATO | Russian |
|---|---|---|---|
| Support of units in contact `artillery_support` | A visible enemy land contact within support distance of a friendly land unit is engaged by the nearest ready battery that can reach it | yes | yes |
| Support distance `artillery_support_km` | Distance between the enemy and the friendly unit from which support is triggered | 3 | 5 |
| Preparation of attacks `artillery_preparation` | During the preparation period following the launch of an AI land attack, enemy contacts in the attacked zone (enlarged by 2 km) are engaged, each by the nearest ready battery | yes | yes |
| Preparation duration `artillery_prep_min` | Preparation window after the start of the attack | 10 | 30 |
| Counter-battery `artillery_counter_battery` | An enemy contact identified as carrying artillery or rocket launchers is engaged by the nearest ready battery | yes | yes |

Without any specification from the doctrine, the engine would use a support distance of *4 km* and a preparation of *15 min*; both shipped doctrines set their own values.

### 6.10.1 Common artillery rules

| Rule | Value |
|---|---|
| Order of priority within the same second | support, then counter-battery, then preparation |
| Range used | three quarters of the battery's range |
| Fire too close to friendly units | no fire on a contact within 400 m of a friendly unit |
| Accuracy required | no fire on a contact located to no better than 500 m |
| Admissible targets | contacts seen at that instant (neither memories nor initial intelligence) |
| One battery per contact | a contact already targeted by an attack order of the side receives no other |
| Escalation | fire that would require an escalation level above the authorised level is withheld; in preparation, the log reports it once per operational cycle |

There is no artillery-locating radar: an enemy battery is counter-battered only if the side's sensors see and identify it. Volume 2 (4.6.6) details the AI's artillery.

## 6.11 What the doctrine does not set

Several AI behaviours depend on no doctrine key. They are identical in NATO and Russian doctrine, and vary only with the profile, the difficulty or the scenario options.

| Domain | What sets it | Reference |
|---|---|---|
| Weapons free at the taking of command | profile (except cautious) | chapter 4 |
| Choice of main effort, inertia, offensive weight | profile and difficulty | chapters 3 and 4 |
| Complete plans (waiting for the escort) and strikes of opportunity | profile | chapter 4 |
| Reaction delay, pace of cycles, memory of the enemy, coordination of packages | difficulty | chapter 4 |
| Submarine depth | engine crew reflex, for all sides; scenario switch `[[sub_reflex]]` | volume 2, 3.4.5; chapter 8 |
| GNSS and satellite-link jammers | common rule: switched on if an enemy is known within one and a half times their radius, switched off if friendly drones or strikes would suffer without an air threat | volume 2, 8.2.4 and 8.3 |
| Counter-battery on a ballistic missile launch warning | common rule: the nearest free land unit that can reach it fires on the launch point | volume 2, 7.3 |
| Concealment during adversary satellite passes | difficulty (expert: every pass; veteran: one in two; recruit: never) | volume 2, 7.6 |
| Imaging requests, anti-satellite fire | difficulty and the scenario's space rule of engagement | volume 2, 7.6 |
| Escalation requests | profile | volume 2, 9.0; chapter 4 |
| Political decisions, cyber operations, cyber posture | difficulty (veteran and expert) | volume 2, 9.0 and 9.1 |
| Resupply of bases by transport aircraft | common engine rule | volume 2, 2.3.2 |

:::conseil
As neither space, nor geopolitics, nor cyber has a doctrine key, a Russian side and a NATO side with the same profile and the same difficulty behave in exactly the same way in these domains. What distinguishes them there comes from the scenario: satellites available, starting escalation level, cyber teams.
:::

## 6.12 Settings with no effect, misleading or poorly named

All the settings of both doctrines are read by the AI, but several have, with the shipped values, no visible effect in the simulation. Knowing them saves you from looking during a simulation for a behaviour that will not occur.

| Setting | Situation | Consequence |
|---|---|---|
| `aar_far_km` | used only without tanker planning (`tanker_planning = false`); both doctrines keep it switched on, as the file's comment says | no effect |
| `strike_after_sead_min`, `sead_size` (Russia) | used only with a suppression; the Russian doctrine plans none (file comment) | no effect in the Russian doctrine |
| `auto_loadout`, `air_refuel` | equal to the engine's default: no order is sent at the start | `air_refuel` keeps an effect: without it, no racetrack is planned; `auto_loadout` would act only if switched off |
| `continuous_cap` | a single engine option (`relief`) for patrols, early warning and tanker racetracks; doubles the size of early warning missions | wider effect than the name, stated by the file's comment |

Reading rules: a file containing the `name` key is refused; the four air tactics are written in both files; the scenario's names are accepted in the doctrines and the other way round; `cap_defended` reacts only to enemy aircraft and ships within 300 km of the zone; the scenario's initial settings for the side are not replaced by the doctrine.
