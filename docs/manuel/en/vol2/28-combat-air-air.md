## 2.8 Air-to-air combat

This sub-chapter gathers the rules that decide when an aircraft fires at another, and what becomes of its missile. They apply to every side, the AI included. They are STORM assumptions, chosen so that a well-prepared shot kills one time in two, and a badly prepared one (too far, on an inaccurate track) is not fired. The crews' reflexes (evasion, decoys, crank, notch, emission control) are in sub-chapter 2.5; the kinematic reach and the range circles in chapter 6.

### 2.8.1 When an aircraft fires

:::fiche Automatic air-to-air fire
**Trigger**: every second, for an airborne aircraft armed with air-to-air missiles, with weapons free against air (with weapons tight, on a contact identified or judged hostile by IFF), or on a contact it has been ordered to attack.
**What the unit does**: it judges the shot on the **aircraft behind the contact** (its distance, aspect and altitude), because its missile will be steered to it by datalink, and not on the contact's estimate. It fires when that aircraft is within a share of the shorter of its missile's published range and kinematic reach (6.2.2): 45 % if the aircraft is coming towards it, 25 % if it is going away. It does not fire:
- at a contact whose position is not **measured** (estimated position on a bearing), even on an attack order;
- at a contact whose position error exceeds **5 km**, even on an attack order: it waits for a better track;
- on its own, at an air contact born less than **5 s** ago (a contact born of a kill or of a chaff cloud is not worth a salvo);
- on its own, at an aircraft towards which an air-to-air missile of its side is already flying, whatever contact that missile was fired at: **one missile at a time per enemy aircraft**;
- while it is on the ground;
- on its own, once damaged: it aborts its mission, goes home and loses its attack order; an attack order given again after the hit makes it fire.
**Values**: 45 % of the reach on a closing target, 25 % on an opening target; track error 5 km at most; contact at least 5 s old (STORM assumptions). A firing distance set by the weapon employment doctrine against air replaces the 45 %, and the share against an opening target is reduced in the same proportion.
**Setting**: rules of engagement; Doctrine and ROE window › Weapon employment › air; attack order.
**AI**: identical.
**Log**: Unit reasoning: “Fires at an aircraft at {2} km ({3} % of its missiles' reach); the nearest contact, C{0}, is at {1} km.”; “{0} air contact(s) within firing distance but too imprecise (error above {1} km): waiting for a better track.”
**Limits**: a raid (several aircraft in one contact, 5.4.4) is judged on the aircraft it designates; the other aircraft of the raid get a missile only once their contact tells them apart.
:::

Example: a fighter at 10,000 m and 300 m/s carries AIM-120Cs, whose published range is 90 km and whose kinematic reach, in these conditions, is about 90 km too (6.2.2). Against an aircraft coming towards it at the same level, it fires at about 40 km (45 % of 90 km); against an aircraft going away, at about 22 km. A contact seen by a radar aircraft 250 km away, with 2.5 km of error, is enough: the missile is steered to the aircraft itself.

:::fiche Radar lit to fire
**Trigger**: an aircraft whose emission control by threat has switched its radar off (2.5.6), armed with air-to-air missiles, with weapons free or under an attack order.
**What the unit does**: it switches its radar back on when a hostile air contact enters 115 % of its firing distance (45 % of its reach), and keeps it on as long as a target stays within one and a half times that distance: the radar no longer switches on and off every few seconds as the contact's estimate moves.
**Values**: 115 % to switch on, 150 % to stay on (STORM assumptions).
**Setting**: “Silence by threat” tactic.
**AI**: identical.
**Log**: none of its own.
**Limits**: a radar you switched off stays off.
:::

### 2.8.2 The missile in flight: the flat rule

:::fiche Flat rule of air-to-air missiles
**Trigger**: an air-to-air missile fired by an aircraft at an air contact, or a radar-guided missile (active, semi-active, hit-to-kill) fired by a ship or a land unit at an air contact.
**What the unit does**: the missile is steered by datalink to the aircraft behind the contact. It locks onto it from the launch and keeps it: no decoy, no Doppler notch, no lost lock diverts it. If it reaches it, the outcome is drawn once: the aircraft is **shot down** one time in two, **damaged** one time in ten, unharmed otherwise. Decoys, notching and the target's manoeuvre are included in these figures.
**Values**: shot down 50 %, damaged 10 % (STORM assumptions).
**Setting**: automatic.
**AI**: identical.
**Log**: Engagement log: shot, then “shot down”, “damaged” or “missed”.
**Limits**: the missile flies according to its flight model: fired too far, or at an aircraft running away, it may run out of energy and never reach it. The detailed rules of sub-chapter 2.5 (decoys, Doppler notch, support by the shooter's radar) apply to the other cases: missile fired at a designated unit, infrared seeker of a surface-to-air missile.
:::

Outside this rule, a few settings complete the endgame of an air-to-air missile fired by an aircraft: its seeker searches a cone one and a half times wider than the database's; it still sees a target in the Doppler notch, less often (7 times in 10), and loses its lock there only at 15 % per second. Against a radar missile, each chaff release of an aircraft seduces it with a fixed 15 % chance.

:::conseil
Air-to-air fire depends on the **quality of the track** more than on the range shown by the circles. A radar aircraft behind your fighters gives them accurate tracks well beyond what their own sensors see; a contact known by its bearing allows no shot at all. Stay above the enemy and face it: 45 % of the reach head-on is almost twice as far as 25 % in a tail chase.
:::

### 2.8.3 Automatic air-to-ground fire and guns

:::fiche Automatic fire of an aircraft against surface and ground
**Trigger**: an aircraft fires on its own at a ship or a ground target (weapons free, strike mission).
**What the unit does**: it fires only at a contact whose position error does not exceed 1 km; a less accurate contact (a radar bearing, an old track) waits for a better track. An attack order overrides this: it is your choice.
**Values**: 1 km (STORM assumption).
**Setting**: rules of engagement; attack order.
**AI**: identical.
**Log**: Engagement log.
**Limits**: in a strike, the target must also be inside the mission's zone (2.3.6).
:::

**Guns.** A weapon without a flight model (gun, placeholder weapon) does not fire at a target already beyond its range: the rest of a burst stops when the target leaves it.

### 2.8.4 Aircraft against drones and cruise missiles

Three game rules set what your aircraft do against slow targets: cruise missiles, attack drones, decoys and reconnaissance drones. They are STORM simplifications, which model no real weapon; they apply to all sides.

:::fiche Aircraft against slow, low munitions
**Trigger**: an aircraft in flight, carrying an air-to-air missile or a gun, sees through its side a slow, low adverse munition.
**What the unit does**: it engages it like an air-defence unit (6.4.3), with its air-to-air missiles and its gun. It targets only cruise missiles and attack drones; never a ballistic or fast missile, a bomb, a rocket. A patrol on station closes on its own on the nearest slow target detected in its zone, for its gun.
**Values**: under 340 m/s and below 3,000 m altitude (STORM assumption).
**Setting**: the air “Rounds per target” doctrine caps the interceptors per munition, as for ships (6.4.3).
**AI**: identical.
**Log**: as for the defence against munitions (6.4.3).
**Limits**: an aircraft sees only what its side sees; a cruise missile hugging the ground outside radar cover is not engaged.
:::

:::fiche Air-to-air missile of an aircraft against a munition
**Trigger**: an air-to-air missile fired by an aircraft at a munition (cruise missile, attack drone) reaches it while its side still tracks it.
**What the unit does**: the munition is destroyed one time in two, whatever the missile and the munition, instead of the miss-distance computation of the defence against munitions (6.4.5).
**Values**: 50 % (game rule).
**Setting**: none.
**AI**: identical.
**Log**: “{0} from {1} shoots down {2} (miss distance {3} m)” or “{0} from {1} misses {2} (miss distance {3} m)”.
**Limits**: against a small weaving target, and with fast missiles overshooting it, the miss-distance computation would succeed only about one time in five; the flat rule makes the shot readable. It does not apply to surface-to-air and ship-to-air missiles, which keep the miss-distance computation (6.4.5).
:::

:::fiche Gun first against slow targets
**Trigger**: a fighter (an aircraft carrying an air-to-air missile and a gun) still has at least one gun burst and sees a slow air contact.
**What the unit does**: it fires no air-to-air missile at that contact; it closes in for the gun. The speed taken is that of the aircraft the contact names, or its top speed if it has just been shot down, otherwise that of the track. Once its rounds are spent, it goes back to its missiles. A burst fired within 500 m shoots the target down one time in four, half as often at night.
**Values**: contact under 100 m/s; burst of 20 rounds; 25 % per burst, 12.5 % at night (game rule, STORM assumptions).
**Setting**: rules of engagement.
**AI**: identical.
**Log**: the bursts of one shooter at one target are folded into one row (volume 1, 8.2).
**Limits**: fast aircraft remain a matter for missiles; a contact that gathers a slow decoy and a fast aircraft is judged on the aircraft it names.
:::
