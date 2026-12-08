# 1. What the STORM AI is

This volume explains how the side played by the computer thinks and decides. Volume 2 describes, domain by domain, what the AI does in the air, at sea, on land, in space and on the political chessboard; it gives the cards for each behaviour. This volume approaches the problem from the other end: where these behaviours come from, what information they rest on, at what pace they are decided, and what the profile and difficulty chosen by the scenario change.

The first five chapters form a whole:

| Chapter | Question |
|---|---|
| 1. What the STORM AI is | Who is in command, with what rights, and what does it refrain from? |
| 2. The situation picture | What does the AI know, and how does it keep it up to date? |
| 3. The three levels | How does it get from an objective to orders? |
| 4. Profiles and difficulty | What distinguishes a cautious commander from an aggressive one, a recruit from an expert? |
| 5. The AI by domain | What does it do in each environment, and how do you play against it? |

The reference chapters that follow detail the doctrines parameter by parameter, the decision log and how to hand a side over to the AI in a scenario.

The values quoted follow the conventions of volume 2: **STORM assumption** (a rule chosen for the simulation), **estimate** (a value calculated by a model), **database value** (a published value specific to a piece of equipment).

## 1.1 One commander per side

### 1.1.1 A single brain, not one AI per unit

Each side that the scenario hands over to the AI receives **one commander**, and only one. This commander is not the sum of individual intelligences: the aircraft, ships and vehicles of the side do not each have their own AI. Like yours, they have **crew reflexes** (evading a missile, firing on a target within range according to the rules of engagement, diving below the layer, holding a patrol with relief) that the engine applies to every unit of every side. The commander, for its part, does what you do in front of the map: it chooses where to place the effort, defines missions, assigns units to them, gives attack orders, switches jammers on or off, requests images from satellites, and calls on the political authority.

The scenario can hand one side to the AI, or both. A simulation in which the AI plays both sides is watched as a demonstration; it is also useful for comparing two settings.

Three settings define a commander:

| Setting | What it determines | Values | Default |
|---|---|---|---|
| **Doctrine** | the way a task is carried out: mission sizes, altitudes, force ratio required, artillery preparation, minelaying, escorts… | NATO, Russian | none (required) |
| **Profile** | temperament: appetite for risk, share held in reserve, attachment to the current plan, escalation | cautious, aggressive, methodical, opportunist | cautious |
| **Difficulty** | the quality of decisions: speed of reaction, finesse of coordination, number of plans compared, memory | recruit, veteran, expert | veteran |

The scenario can also give the commander **initial intelligence**: estimated enemy groups, with their approximate position, their environment, their number and the uncertainty on their position (chapter 2).

### 1.1.2 Three levels on the same map

The commander reasons on three levels, all of which read the same **situation picture** (chapter 2):

| Level | Question | Pace (recruit / veteran / expert) | Output |
|---|---|---|---|
| **Theatre** | Where to place the effort? | 60 / 30 / 15 min, or immediately on a surprise | a main effort, a secondary effort, a reserve |
| **Operational** | With which missions? | 180 / 60 / 30 s | missions created, repaired, chained, cancelled |
| **Tactical** | What to do right now? | every second | the engine's reflexes, common to all; a few reflexes of the commander (jammers, artillery, counter-battery) |

Chapter 3 describes each level in detail.

### 1.1.3 One reflection per second

The engine consults each commander **once per simulated second**, just after the sensors and the tactical picture have been updated, so that it always reads a fresh picture. At each consultation, the commander updates its situation picture, then examines what is due: naval tasks (once a minute), the theatre plan (at its own pace or on a surprise), missions (at their own pace), and each time its jammers, its artillery, its concealment from satellites and its political affairs.

The commander therefore does not “see” the world continuously: it rereads it every second, and only truly decides at its cycles. Between two operational cycles, its missions run on their own, like yours, and its units react through their reflexes.

### 1.1.4 Taking command

At its first reflection, the commander:

1. writes to the decision log: “Taking command: {0} units; {1} doctrine, {2} profile, {3} difficulty.”;
2. sets its side to **weapons free**, except with the cautious profile (the side then keeps the scenario's rules of engagement);
3. sets its side's air tactics and air logistics according to its doctrine, and logs each option it changes (“Side doctrine: air logistics "{0}" switched on.”);
4. treats as known from the outset all the contacts that its side's picture contains at that moment (the reaction delay applies only to contacts that appear afterwards).

It never touches the units that the scenario has placed in its own missions: these remain under the scenario's orders until the end of the mission.

## 1.2 The same rules as you

### 1.2.1 The same units, the same laws

The AI's units are drawn from the same equipment database as yours, with the same performance. They fly, sail, drive, consume, detect, fire and absorb damage according to the same models. No setting, and certainly not difficulty, gives them extra range, speed, accuracy, armour or munitions. Their crews have the same reflexes as yours, set in the same way (volume 2, 2.5 for air, 3.4.5 for submarine depth, 4.3 for direct fire, 6 for engagements).

### 1.2.2 The same orders

The commander has no lever that you do not have. It acts solely through the orders of the interface:

| Family | Orders used by the AI |
|---|---|
| Missions | define a mission, assign a unit to it, remove a unit from it, cancel it; chain a mission after another, cancel it with it; form a coordination group; set flights, launch threshold and time on target |
| Units | go to a point, stop, attack a contact, return to base, stay on the ground, cut or restore its emissions, keep or break radio silence, switch a jammer on or off, lay mines, replenish at sea, dip a sonar |
| Side | the side's rules of engagement, air tactics, air logistics, declaration of a channel through its minefields |
| Space | imaging request, designation of a satellite to an anti-satellite launcher |
| Geopolitics and cyber | escalation request, menu decision (statement, démarche, civilian measure), cyber operation, cyber defence posture |

It can neither create a unit, nor move a unit instantly, nor modify data, nor give an order to a unit of another side. Any order it tried to give outside its side is refused by the engine.

### 1.2.3 The same delays

The AI's orders follow exactly the same path as yours (volume 2, 8.1):

- whatever falls to the **staff** is immediate: defining, chaining, grouping, planning or cancelling a mission, setting the side's rules of engagement;
- an order addressed to a **unit** (including assignment to a mission) crosses the side's network, with the transmission delay, the echelon time with the “realistic” setting, and the delay added by a successful command jamming or by a reinforced cyber posture.

Only one difference in treatment exists, and it does not favour the AI: **an AI order addressed to a unit out of reach of its network is lost**, whereas yours is held until the link returns. The commander notices at the next cycle that the order has had no effect and decides again. So as not to waste its orders, it also checks, before most of its reflex orders (jammers, naval tasks, artillery, concealment, counter-battery), that the unit can be reached.

:::conseil
Cutting the adversary's links hampers it as much as it would hamper you. Jamming its communications, a command-jamming cyber operation or simply destroying its relays lengthens or cancels its orders: its missions already launched carry on, but it can no longer assign new isolated units to them.
:::

## 1.3 Honesty

The STORM AI is **honest**: it knows of the enemy only what its side knows. This is the rule that governs its entire architecture. The commander has only one door onto the world, its **side's view**, which contains what you would find on your screen in its place, and nothing else.

### 1.3.1 What it sees

| What the AI reads | Equivalent for you |
|---|---|
| Its own units, in full: position, fuel, munitions, state, mission, current orders, attack orders sent and not yet arrived | the unit card, the missions window |
| The **confirmed** contacts of its side's tactical picture, with their estimated position, their error, their environment, their classification | the map and the Contacts window |
| The **type** of a contact, only if it is **identified**, and then the weapon range of that type (public knowledge of equipment) | the card of the identified contact |
| Its **memories** of lost contacts (chapter 2) | what you remember yourself |
| The scenario's **initial intelligence** and its side's planned objectives (volume 2, 5.4.7) | the briefing, the planned objectives |
| The products of **its** satellites once delivered, the known passes of adversary satellites, its side's early warnings | the Space windows |
| Its objectives, its phase, the authorised escalation levels of both sides, its gauges, **detected** cyber intrusions | the Objectives and Geopolitics windows |
| Nautical chart depths, the positioning-jamming zones its side knows of, the adversary mines it has found | the map layers |

### 1.3.2 What it does not see

- The true position of your units: it has only the estimated position, with the error of its picture, and a lost contact is no more than a memory.
- Your units that none of its sensors has detected.
- The type of a contact that is only detected or classified: it then attributes to it a standard weapon range according to its environment (chapter 2, 2.6).
- Contacts of which its side knows only a bearing: without a position, they do not enter its situation.
- Your missions, your orders, your routes, your times on target, your rules of engagement, your weapon loadouts, your intentions.
- Your mines until it has found them; your cyber operations until it has detected them; your satellites whose elements are not public.

### 1.3.3 The honesty test

Honesty is not a promise: it is **verified**. STORM runs two identical simulations with a single difference: in the second, an extra enemy unit is placed out of reach of all the sensors of the AI's side (a ship several hundred kilometres away, an artillery battery 25 km behind high ground). Both simulations must produce **exactly the same decisions**, at the same instant, and leave the commander in **exactly the same internal state**, byte for byte, situation picture included. A single different decision, and the test fails.

The same test covers the situation picture (the commander that has seen only one ship must believe the same thing in both worlds) and the conduct of artillery (an enemy battery never seen must not change any fire).

Practical consequence: **if the AI does something, it is because it has seen it, remembers it or has learned it from its intelligence**. A strike that falls on one of your units you thought was hidden means that one of the adversary's sensors has detected it; the decision log and the adversary side's picture, in Ares mode, will tell you which.

### 1.3.4 The reaction delay

To honesty is added a constraint of realism: a new contact does not enter the commander's situation at the instant its side detects it. It needs time to read the report, believe it and weigh it. This **reaction delay** depends on difficulty (90 s on average for a recruit, 30 s for a veteran, 5 s for an expert) and it is drawn, for each contact, between half and one and a half times this average. Chapter 2 describes it in detail; chapter 4 compares it with the other effects of difficulty.

:::attention
The reaction delay concerns only the **commander's decisions**. The AI's crews, for their part, react with their reflexes in the same times as yours: an adversary fighter evades your missile and fires on your aircraft without waiting for its commander to have “taken account” of the contact.
:::

## 1.4 Determinism

### 1.4.1 Same causes, same decisions

With the same scenario, the same seed and the same orders on your part, the AI takes **the same decisions, at the same second**. It has no moods and does not roll dice in secret:

- it never uses the machine clock; its time is that of the simulation;
- its only randomness is a reproducible draw, calculated from the scenario seed, the side and the contact number: this is what sets the reaction delay for each contact;
- when two choices are equal (two aircraft at the same distance from a zone, two sectors with the same score), it always breaks the tie in the same way, by the lowest unit or objective number;
- the few “one in two” behaviours (a veteran's concealment during satellite passes) depend on the satellite and the time of the pass, not on chance.

### 1.4.2 Saves and replays

The commander's complete state (its memory, its plan, its missions, its naval tasks, its requests to satellites, the time of its last escalation request) is saved with the simulation. A reloaded simulation resumes exactly where it was: the commander does not “restart”, it does not lose its memories. A replay runs the commander again, which gives the same orders again at the same instant.

:::conseil
Determinism makes STORM a good learning tool. Replay a passage while changing just one of your orders: any difference in the adversary's reaction comes from that change. On the other hand, there is no point reloading in the hope that the AI will “get it wrong” this time: without any change on your part, it will do the same thing again.
:::

## 1.5 What the AI does not do

The STORM AI is deliberately restrained: it applies doctrinal methods to an honest situation. It is better to know its blind spots than to attribute intentions to it that it does not have.

**It does not cheat.** No hidden information, no bonus resources, no shortened delay, no unit appearing out of nowhere. Difficulty changes only the quality of its decisions.

**It does not read your intentions.** It reacts to what it sees and remembers; it does not extrapolate your manoeuvre, does not guess your next objective and is not wary of a quiet sector.

**It does not deceive.** No feints, no deliberate decoys, no false attacks, no diversionary movements.

**It does not manoeuvre finely on land.** It fixes and outflanks, holds a reserve it rebuilds, chains phases and withdraws (chapter 5, 5.4.1), but chooses no positions on the terrain: the flank waypoint ignores relief and roads, and its garrisons never leave their sector (volume 2, 4.6).

**It does not route around threats in the air.** Its aircraft follow the flight plan generated by the engine; it creates neither sweeps nor modified routes, does not impose weapon loadouts, and places its airborne early warning racetrack without taking your defences into account (volume 2, 2.7).

**It looks only at the current phase.** The objectives of later phases do not exist for it until the phase has changed; an “endure” objective is not a sector.

**It does not command the depth of its submarines.** That is the crews' automatic depth keeping, common to both sides (volume 2, 3.4.5).

**It never de-escalates of its own accord** and never exceeds the authorised escalation level (volume 2, 9.0.10).

**It does not learn from one simulation to the next.** Each simulation starts again from the same commander; it retains nothing of your previous simulations.

**It does not requisition the scenario's units.** Units placed by the scenario in a mission remain in that mission.

## 1.6 Where to read its decisions

Every decision at theatre and operational levels, and some of the tactical decisions, is written to the **decision log** with its reason: the sector chosen and the estimated forces, the mission created and the number of units, the chaining and its delay, the tanker and the fuel that was lacking, the artillery fire and the distance of the friendly unit supported.

In a normal simulation, the **AI decisions** window (Windows menu) remains empty: “The AI's intentions are shown only in Ares mode (View menu), then at the debriefing.” Ares mode reveals everything, the truth about units as well as the adversary's intentions; keep it for learning. At the debriefing, the complete log is available in chronological order.

A reference chapter, later in this volume, describes the log message by message.

:::conseil
After a lost simulation, read the log backwards from the event that cost you the simulation. The main effort line, the creation of the mission, the chaining and the time on target will tell you when the adversary decided, on what estimated forces, and how much time you had to react.
:::
