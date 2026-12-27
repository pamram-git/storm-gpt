# 5. The AI by domain

This chapter surveys what the AI does in each environment, linking it to the mechanisms of the previous chapters. It does not replace volume 2, which describes each behaviour with a complete card: each section refers to it. It ends with advice on playing against the AI, drawn from how it actually works.

| Domain | What the commander decides | What falls to the engine's reflexes | Volume 2 |
|---|---|---|---|
| Air | missions, sizes, chaining, tankers, airborne early warning, opportunities, resupply of bases | flight, evasion, tactics, reliefs, air-to-air refuelling | 2.7 |
| Sea | naval patrols, launchers, minelaying, mine hunting, replenishment at sea, dipping sonar, escorts | navigation, engagement, damage | 3.7 |
| Subsurface | use in patrols and strikes | depth, snorkelling, radio schedules | 3.4.5, 3.7.8 |
| Land | garrisons, delaying action, effort, reserve, attack, artillery, set-down of infantry | direct fire, smoke, conduct of missions | 4.6, 4.7.7 |
| Space and jamming | concealment, imaging, jammers, counter-battery on warning, anti-satellite fire | trajectories, passes, products | 7.6 |
| Geopolitics and cyber | escalation, decisions, cyber operations, posture | capping of fire, gauges | 9.0.10, 9.1.6 |

## 5.1 Air

Aviation is the domain in which the AI commander has the most decisions to take. Everything starts from the **main effort** (chapter 3, 3.2):

- **over the effort**, a permanent combat air patrol and, if surface or ground targets are known there, a package: suppression of defences (NATO doctrine, when an enemy air defence, surface-to-air or naval, reaches an aircraft there), strike, long-range launchers, and escort if the adversary has aircraft;
- **over each land sector** where enemy ground forces are located, a support strike without escort (close air support), unless the sector already has its strike; its attack helicopters fight there with their direct-fire kit;
- **over the other defended zones** (NATO doctrine), a patrol as soon as the adversary has known aircraft or an anti-ship weapon within 300 km;
- **behind the effort**, an airborne early warning racetrack 150 km back towards its bases;
- **along the route**, tanker racetracks sized by the fuel its missions lack, pulled back outside known surface-to-air defences, protected by a patrol if an enemy aircraft approaches;
- **over the land sectors of the main and secondary efforts**, and the others its sensors do not cover, a reconnaissance aircraft renewed continuously;
- **everywhere**, with an aggressive or opportunist profile, two-aircraft strikes on enemy ships seen within range.

Aircraft are chosen by role and by proximity, except those at their bingo and drones whose satellite link is cut; those with nothing to do return and stay on the ground for 2 h. The doctrine sets the sizes, the altitudes, the chaining of the strike after the suppression, the two-aircraft flights and the launch threshold; difficulty decides whether the package is coordinated (chapter 4, 4.3.6); the profile decides whether the strike waits for its escort (chapter 3, 3.3.6).

Once launched, missions are conducted by the engine, like yours: flight plan, evasion, fire then break away, beaming, emissions according to the threat, attack profiles, continuous patrol, relief from the base, air-to-air refuelling. All the AI's bases are resupplied by its transport aircraft when a stock falls below half of its allocation.

**See** volume 2: 2.7 (AI missions, tankers, airborne early warning, coordination), 2.5 (reflexes and tactics), 2.6 (air logistics), 2.3.2 (transport).

## 5.2 Sea

At sea, the commander acts at two levels:

- **the plan**: each defensive maritime sector (zone to deny, units to protect) receives a patrol of two ships, surface or anti-submarine depending on the objective; its ships and submarines armed with long-range missiles join the main-effort strikes as launchers (four at most, firing from their position); enemy ships seen draw strikes of opportunity from an aggressive or opportunist commander;
- **naval tasks**, reviewed every minute before the plan: defensive minelaying of zones to deny with a channel for its own ships, offensive minelaying of enemy waters when escalation allows, hunting of known or suspected mines on its routes, replenishment at sea of ships below 40 % fuel, oilers on station behind the patrols, dipping-sonar helicopters around anti-submarine patrols, escort of transports en route (one escort NATO, two Russian).

Naval tasks depend on the doctrine alone: neither profile nor difficulty modifies them. Transport ships and oilers are never put on patrol; the units of scenario missions are never requisitioned.

**See** volume 2: 3.7 (minelaying, mine hunting, replenishment at sea, dipping sonar, escorts), 3.5 (mine warfare), 3.6 (naval support).

## 5.3 Under the sea

For the commander, an armed submarine is a ship like any other: it can be taken into a naval patrol or used as a cruise missile launcher in a strike. It does **not** command its depth. That falls to the crews' **automatic depth keeping**, common to all sides: launch depth in a strike, deep dive and silent speed under an anti-submarine threat, snorkelling when the battery runs low, diving below the layer near surface ships, periodic return to shallow depth for radio schedules, and patrol depth otherwise. These decisions are written to the decision log at tactical level, for your submarines as for its own.

Automatic depth keeping reads only the side's picture: an AI submarine does not dive to escape a frigate its side does not know about.

**See** volume 2: 3.4.5 (automatic depth keeping), 3.4.6 (communications when submerged), 3.7.8 (AI submarines).

## 5.4 Land and artillery

On land, the commander thinks in **formations**:

- the formations that were in a defensive land sector at the taking of command become its **garrison**: they defend it (within a radius of 3 km at most) and never leave it; with the Russian doctrine, the first garrison of a sector that has several conducts a **delaying action** 10 km forward when the enemy approaches;
- the other formations **manoeuvre**: those nearest the main effort are committed to it (defence if it is defensive, attack if it is offensive and the estimated force ratio reaches the one required by its doctrine and profile), the furthest remain in **reserve**;
- an attack that the force ratio does not allow is **deferred**, and the log says so once with the estimated ratio.

### 5.4.1 Operational manoeuvre

Each behaviour below is set in the doctrine (`data/doctrines`); both doctrines supplied switch them all on. Each decision is written to the decision log, at the operational level, with its reason.

- **Fix and outflank.** A ground offensive is split in two: the fixing group (the formations nearest the objective, half rounded down, at least one) attacks at once; the main effort (the others, those lying most on the chosen side) first goes by a flank waypoint 5 km (NATO) or 8 km (Russia) beyond the edge of the objective's zone, then converges on the objective; that waypoint is put on the nearest road when there is one within 2 km. The flank chosen is the one where the side's picture shows the weaker enemy; when alike, the one with the better going (land cover along the way, and the map's roads within 500 m of it), and the right if the going is alike too: the log says which and why. When the formations already come from directions more than 90° apart (pincer), the main axis (the one with the most formations within 45° of one another) still outflanks, and the formations of the other axes fix from their own directions; when each axis has a single formation, or the main axis is already at the objective, nobody outflanks.
- **Phases.** An operation has phases: 1 assault; 2 exploitation once the objective is taken (the fixing group consolidates it, the main effort and the reserve go on to the nearest next offensive objective); 3 operational pause once the attack has lost 30 % (NATO) or 50 % (Russia) of its power, or lasted 120 min (NATO) or 90 min (Russia): each formation holds where it stands, then the operation starts again (new split) after the same time. The pause lasts at most a quarter of the time left to the end of the scenario (never less than 15 min); formations joining the operation during the pause gather on those holding, and the pause ends as soon as they bring at least half of the power the attack has left, all within 8 km of the gathering point (after at least 15 min of pause). After 2 pauses (NATO) or 3 (Russia) on the same objective without taking it, the attack has reached its **culminating point**: it does not start again, and its formations hold where they stand until the operation ends (main effort or scenario phase changed, attack called off).
- **Reserve.** The doctrine's reserve share, adjusted by the profile, is held 5 km behind the edge of the zone. It is committed to **plug a breach** of a defended zone (recent enemy penetration, stronger enemy at its edge, garrison halved or fallen back) or to **exploit** success. Once it is committed, a **new reserve** is formed: from the formations new to the operation, else from the rearmost fixing formation (two formations always stay fixing); a zone already plugged gets no second reserve.
- **Reserve without a ground operation.** When the main effort is not on land, or the attack is deferred or called off, the commander still keeps a reserve among its free formations, where they stand, and commits it to plug a breach; the formations sent stay in the zone they hold.
- **Withdrawal.** A formation whose local force ratio (5 km) falls below the doctrine's threshold (1 to 2 NATO, 1 to 4 Russia) falls back 8 km (NATO) or 5 km (Russia) and defends there; it rejoins at least 20 min later, the ratio back at twice the threshold. The threshold follows the **profile** (cautious × 1.4, aggressive × 0.6, opportunist × 0.8) and is multiplied by 0.7 for a formation in a defended zone (the defender holds at a worse ratio); the log gives the calculation.

Values marked H (hypotheses to be validated): profile and defender factors, two formations kept fixing, going compared within 5 %, axes at 45°, roads at 500 m and 2 km, number of pauses before the culminating point, pause of at least 15 min, reinforcement of half the remaining power, gathering within 8 km.


Field **artillery** and rocket launchers (up to 100 km range; beyond that, theatre missiles go to strikes) are directed every second by attack orders, in this order of priority:

1. **support** of units in contact: an enemy land unit seen within 3 km (NATO) or 5 km (Russian) of a friendly unit receives fire from the nearest available battery;
2. **counter-battery** on **identified** enemy artillery;
3. **preparation** of attacks: for 10 min (NATO) or 30 min (Russian) after the start of an attack, the enemies in its zone are engaged.

A battery fires only within three quarters of its range, never within 400 m of a friendly unit, never on a contact known to no better than 500 m, only one battery per contact at a time, and never above the authorised escalation level. The launch point of a ballistic missile reported by early warning is engaged by the nearest land unit that can reach it.

### 5.4.2 Carried infantry

The AI's land vehicles that have infantry aboard set it down by themselves, and take it back afterwards:

- **set-down**: when the vehicle's destination is within 1.5 km, or a confirmed contact of the side's picture is within 2 km, the vehicle is ordered to disembark; its units get off as soon as it is stopped, after the disembarking delay (1 min);
- **re-boarding**: when that vehicle is stopped again with no confirmed contact within 2 km, the units it set down that wait with no order, within 500 m, board again.

It is an engine reflex on the commander's behalf, examined once a second; it is not written to the decision log, but each boarding and each disembarking appears in the Engagement log. The distances are STORM assumptions; neither doctrine nor profile changes them.

The AI makes **no helicopter assault, no airdrop and no amphibious landing**, and never takes aboard a unit it did not set down itself. To give it carried infantry, an air transport or a landing, the scenario places the units aboard and sets the set-down point (chapter 8, 8.6.4).

**See** volume 2: 4.6 (garrisons, delaying action, reserve, attack, artillery, concealment), 4.7 (transport and infantry), 4.2.5 (land missions), 4.4 (indirect support).

## 5.5 Space and jamming

When space is active, the commander:

- **hides**: at the pass of a known adversary observation or signals satellite, its land units with no mission, no attack order and no contact within 15 km stop, switch off their radars and keep radio silence, then resume their route and their emissions (at every pass for an expert, one in two for a veteran, never for a recruit);
- **requests images**: of its objectives at the start, then of the enemies it has had no news of for nearly six hours, with at most four requests pending;
- **reads the products** delivered and adds them to its situation picture (chapter 2, 2.5);
- **commands its jammers**: positioning and satellite-link jammers switched on as long as an enemy contact is known within 1.5 times their radius, switched off when its own drones or strikes would need them (unless there is an air threat), never above the escalation level permitted for satellite links;
- **adapts its missions to known jamming**: drones kept away from zones of full jamming, one extra aircraft for strikes armed with satellite-guided munitions;
- **responds to early warnings** with counter-battery;
- **fires on a satellite**, as an expert only, if the scenario allows it and at escalation level 4: on the adversary observation satellite that passes most often over the theatre.

**See** volume 2: 7.6 (the AI and space), 8.2 (electronic warfare), 8.3 (satellite navigation).

## 5.6 Geopolitics and cyber

When geopolitics is active:

- **escalation**: every 3 min, if its side is in contact (an enemy within 100 km of one of its units), below level 4, with no request pending and with sufficient legitimacy, the commander requests the next level or not according to its profile (chapter 4, 4.2.1); it never de-escalates of its own accord;
- **never an overstep**: the engine caps all its fire, attack orders and offensive missions at the authorised level; its artillery spares targets that are too “costly”; its offensive minelaying waits for the level that allows it;
- **decisions** (veteran and expert), every 10 min: a statement when public opinion falls, a diplomatic démarche when legitimacy approaches the threshold or cohesion weakens, a civilian measure when public opinion is low;
- **cyber operations** (veteran: one at a time; expert: all its teams), every 5 min, at most at the authorised level and never twice on the same target in 24 h: neutralisation of air defence radars near its strike zones, command jamming, paralysis of an air base (level 3) while it knows enemy aircraft, satellite products against an enemy ground station, network cut of an enemy in contact, reconnaissance of an enemy lost for an hour;
- **cyber posture**, every 5 min: reinforced after a detected intrusion, highest (expert) after two, normal after 12 h without intrusion.

**See** volume 2: 9.0.10 (escalation and decisions), 9.1.6 (cyber), 8.1.5 (delays due to cyber).

## 5.7 How to play against the AI

The following advice rests on no assumptions: each item follows from a mechanism described in this volume. They are grouped according to what they exploit.

### 5.7.1 What it sees

**Stay unidentified, or get yourself identified on purpose.** A contact that is only detected receives a standard weapon range (2.6): an unidentified ship is assumed to strike ships at 150 km and weighs 3.5 in the forces. A lightly armed vessel gains by staying unidentified; a very well armed vessel gains by not being identified, because the AI will underestimate its range.

**Control your emissions.** The AI counts only confirmed and located contacts. A bearing alone does not enter its situation: a ship that is heard only by a passive sonar weighs nothing in its estimates until it is located.

**Disappearing is more effective against a recruit.** It uses nothing older than 30 min. A veteran or an expert keeps your forces in memory for 6 h, increasingly blurred; your aircraft are forgotten by all after 30 min.

**A memory draws fire.** A remembered enemy in a sector's zone is enough to justify a strike on that sector. A position vacated after being seen may receive a strike that will find nothing: that many adversary aircraft that will not be elsewhere.

**Each new contact costs it time.** The reaction delay (90, 30 or 5 s on average) is added to the wait for its cycle (180, 60 or 30 s). A quick, brief action carried out from an undetected position can be over before its staff has decided anything at all; its crews, for their part, will defend themselves from the very first second.

### 5.7.2 What it decides

**Play on the surprise thresholds.** The plan is reopened when the estimated enemy forces in a sector gain at least 1 and at least 50 %. Reinforcing a sector in small increments, below these thresholds, leaves the adversary's plan in place until the next theatre cycle (up to 60 min against a recruit). Conversely, a sudden massive appearance triggers a reorientation, which you can provoke on purpose.

**Draw its effort onto a defensive sector.** The score of a defensive sector rises with the enemy forces threatening it. Showing forces in front of a zone it must hold draws its main effort there, and therefore its manoeuvre formations, its combat air patrol and its strikes, to the detriment of its other sectors. The cautious profile is the most susceptible to this, the aggressive the least; inertia (10 % methodical, 50 % cautious) tells you how much you need to show to make it change its mind.

**Show yourself to deter, hide to draw it in.** A land attack is launched only if the estimated force ratio reaches its threshold (from 1.4 to 3.9 to 1 depending on doctrine and profile). Visible forces in the sector cause it to be deferred; well-hidden forces cause it to leave too early, against a defence it has not counted.

**Exploit the order of its objectives.** A recruit compares only its first two objectives, a veteran its first four. The following ones will never receive its main effort, only their garrisons and their patrols.

**Its reserve will come once.** It is committed to the first defended zone threatened (an enemy stronger than its forces within 5 km of the edge), broken into or whose garrison gives way, or to exploit success; after that it is spent. Showing strength before a secondary zone may draw it there before your real effort. Its garrisons never leave their sector.

**Its attacks are frontal.** Its formations go to the centre of the objective's zone. Prepare your defence around that centre, and expect an artillery preparation before the assault (10 min NATO, 30 min Russian).

### 5.7.3 Its air packages

**Shoot down the suppression, and the strike falls with it.** At veteran and expert level, the strike is chained to the suppression and cancelled with it; the escort follows its strike. Destroying or causing the suppression mission to fail cancels the whole package: the log will write “linked cancellation”.

**Read the time on target.** When the package includes long-range launchers, missiles and aircraft are set to the same time: that of the transit of the furthest aircraft plus 10 min (NATO) or 15 min (Russian). A raid detected at departure leaves you that time to prepare for a concentrated arrival.

**A recruit attacks piecemeal.** Its strike leaves with its suppression instead of following it, its escort does not wait for it, its aircraft take off one by one: you can defeat them separately.

**The launch threshold holds its aircraft back.** A Russian strike waits for four aircraft to be ready: as long as its base cannot prepare them, nothing leaves. Striking the base or its depots delays the entire package.

**An aggressive or opportunist commander takes the bait.** Any enemy ship seen within 400 km of one of its free attack aircraft receives a two-aircraft strike. A well-defended ship, shown on purpose, can wear down its attack aircraft; a cautious or methodical commander will not react to it.

**Its idle aircraft stay on the ground.** Aircraft without a mission return and stay on the ground for 2 h: its bases are full of waiting aircraft, which you can strike on the apron.

### 5.7.4 Its logistical and space weak points

**Its tankers flee only what it knows about.** A racetrack pulls back out of range of **known** surface-to-air defences plus 30 km, and is protected only if an enemy aircraft is known within 250 km. An undetected defence or a patrol that has arrived outside its sensors can surprise unescorted tankers.

**Its airborne early warning takes no account of your defences.** The racetrack is placed 150 km behind the effort, towards its bases, without looking at your surface-to-air systems or your patrols.

**Its concealment has gaps.** A recruit never hides from satellites, a veteran one time in two; and even an expert hides only its free land units: units on a mission, attacking or in contact carry on as if nothing were happening.

**Its artillery has fixed rules.** It does not fire within 400 m of its own units: hugging its positions puts you out of reach of its guns. It does not fire on a poorly located contact (more than 500 m error): the discretion of your units also protects against fire. Its counter-battery targets only **identified** artillery: firing then relocating before being identified spares you.

**Its links are a target.** An AI order to a unit out of reach of its network is lost. Jamming its communications, cutting its command with a cyber operation or destroying its relays prevents it from assigning units to its missions.

### 5.7.5 Escalation

**It will never cross the line first.** Until you authorise it, through the political authority or through an overstep on your part, the AI does not strike your territory, your bases or your satellites beyond what its level allows. A cautious commander never asks to go up; an opportunist follows you as soon as you go up; an aggressive one goes up of its own accord as soon as it is in contact.

**A recruit neglects its gauges.** It takes no political decisions and launches no cyber operations: its legitimacy and its public opinion drift without correction.

### 5.7.6 Learning from it

**Replay.** The AI is deterministic: identical orders, identical reactions. Replaying a passage while changing just one of your orders isolates the effect of that change.

**Read the debriefing.** For each of the adversary's choices, the decision log gives the forces it thought it saw, the force ratio it required, the mission created and its time. It is the best way to understand what it knew about you, and therefore what your sensors, your emissions and your movements taught it.

## 5.8 What the AI cannot do

In summary, here are the current limits of the AI, all described above or in volume 2:

| Domain | Limit |
|---|---|
| General | no feints or deliberate decoys; no anticipation of your manoeuvre; only the current phase; no learning from one simulation to the next |
| Situation | estimates by environment, without distinguishing types within an environment; an enemy redetected under a new number may count twice; no deliberate search for a lost enemy apart from imaging; sensor coverage directs no decision |
| Theatre | the secondary effort directs no mission; a surprise that does not change the effort is not written to the log |
| Air | no sweeps, no modified flight plan, no imposed weapon loadout; airborne early warning placed without looking at your defences; tankers protected only against known aircraft |
| Sea | no minelaying by aircraft; only one field per objective; offensive minelaying only on offensive sectors at sea |
| Subsurface | no depth decisions of its own (common reflex) |
| Land | no outflanking or envelopment; reserve committed only once; static garrisons; no choice of positions on the terrain; counter-battery only on identified artillery |
| Transport | only the set-down and re-boarding of the infantry of its land vehicles; no helicopter assault, airdrop or amphibious landing, left to the scenario |
| Space | concealment limited to free land units; anti-satellite fire reserved for the expert |
| Geopolitics | never de-escalates of its own accord; decisions in reaction to gauges, without anticipation; neither base paralysis nor operations against space products in cyber |
