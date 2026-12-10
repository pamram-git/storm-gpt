## 3.2 Damage and survivability of vessels

A STORM ship is not reduced to a gauge of hit points. It is divided into compartments; a hit damages part of the hull and the systems located there, may start a fire or open a leak, and the crew then fights the fire and the water. The vessel may stay afloat but out of combat, or sink minutes after the hit.

This model applies to surface ships and to submarines. Land vehicles and installations have their own rules (other chapters).

### 3.2.1 Damage points and compartments

**Damage points.** Each vessel has a capacity to absorb punishment, its damage points, based on Beall's law (estimate from the displacement, a database value). With no value in the database: 500 points for a surface ship, 400 for a submarine (STORM assumptions). A weapon brings its own damage points, reduced if it explodes at a distance (mines, fragments).

**Sections and zones.** The hull is cut into four sections along its length, each above and below the waterline, giving eight zones:

| Section | Share of volume and damage points | What is located there |
|---|---|---|
| Fore | 20 % | hull or bow sonar (low), secondary radars and forward-facing launchers (high) |
| Centre | 30 % | first radar, operations room, launchers with a circular or symmetrical firing arc (high) |
| Machinery | 30 % | propulsion and power generation (low) |
| Aft | 20 % | towed or variable-depth arrays (low), aft-facing radars and launchers (high) |

Radars are distributed in order: the first in the centre, the second fore, the third aft, then the centre again. A launcher is placed in the fore, centre or aft section according to the side it covers most (from its published firing arcs).

**Power** (electricity generation) is a special system: its cables run along the centre and machinery sections, both high and low. A hit in any of these four zones can therefore deprive the ship of power, like HMS Sheffield, which lost power and its fire main from a single hit amidships.

### 3.2.2 Where the hit lands

The section hit depends on the bearing of the weapon as seen from the ship:
- weapon arriving within 35° of the bow: fore section;
- within 35° of the stern: aft section;
- on the beam: random draw, 15 % fore, 35 % centre, 35 % machinery, 15 % aft.

The level (above or below the waterline): torpedoes and mines strike below the waterline; a submarine is always hit “low”; a missile strikes low about one time in three (30 %), otherwise high.

### 3.2.3 Effects of a hit

:::fiche Hit on a vessel
**Trigger**: impact of a weapon (missile, shell, bomb, torpedo, mine) on a ship or a submarine.
**What the engine does**:
1. The damage points are removed from the vessel and from the section hit, at most the share of that section: beyond it, the blast is lost outside the hull.
2. The **severity** of the hit is the ratio between these points and the section's share. Each system in the zone, and to a lesser extent in neighbouring zones, may be put out of action or destroyed according to this severity.
3. Above the waterline, the hit may start a **fire**; below it, it opens a **leak**.
4. A severe hit may breach the section's **watertight bulkheads**, forward and aft.
5. A torpedo or a mine that explodes under the keel with enough charge **breaks the ship's back**.
6. A section that has lost its entire share is **destroyed**: all its systems are destroyed and its lower part floods (fast if the hit was below the waterline, slowly above it).

**Values** (STORM assumptions, calibrated on six historical cases: USS Stark, USS Samuel B. Roberts, INS Eilat, HMS Sheffield, Moskva, General Belgrano; each ends as it did in at least 70 % of the draws):

| Effect | Rule |
|---|---|
| Points removed | those of the weapon, at most the share of the section hit |
| Weight of the hit on a system | 1 in its zone; 0.4 in the neighbouring zone (same section other level, or same level neighbouring section); 0.2 diagonally |
| System put out of action | probability 2.5 × severity × weight (at most 1) |
| System destroyed | probability severity × weight (at most 1) |
| Fire (high hit) | probability 0.2 + 1.2 × severity (at most 95 %), initial intensity 0.2 + severity |
| Leak (low hit) | rate + 0.6 × severity per minute (torpedo, mine); + 0.15 × severity (missile striking low) |
| Bulkheads breached | if severity > 0.3, each bulkhead of the section with a probability equal to the severity |
| Back broken | torpedo or mine under the keel whose damage reaches 25 % of the vessel's points |
| Effect of a broken back | leak of 1.5 per minute in the lower part of the section hit, bulkheads of the section breached (the water reaches the neighbouring sections through them), buoyancy reserve reduced |

**Setting**: automatic.
**AI**: same rules for both sides.
**Log**: “{0}: {1} out of action” or “{0}: {1} destroyed” for each system hit on your units.
**Limits**: capsizing is not modelled; nor are list and trim. No distinction between charge types (armour-piercing or blast) beyond their damage points.
:::

**Effects of a lost system.**

| System | Out of action | Destroyed |
|---|---|---|
| Sensor | off until repaired | off permanently |
| Launcher | no longer fires until repaired | emptied (ready rounds and reserve lost) |
| Propulsion | maximum speed halved | maximum speed zero |
| Operations room | — | no fire-control channels left |
| Power | radars and active sonars off, damage control half as effective | same, permanently |

A system out of action comes back after **10 minutes**, provided that the vessel has kept more than 30 % of its damage points and that its zone is no longer on fire. Passive sensors stay in service without power; radars and active sonars come back on only with it.

### 3.2.4 Fires

:::fiche Firefighting
**Trigger**: a high zone on fire.
**What the unit does**: the crew attacks all fires, its effort shared between them, according to its capacity and the damage-control quality of its navy (3.2.5 bis). Each second, a fire grows by 0.2 % of its intensity (plus a small constant term) and recedes by the crew's effort. A fire above half its intensity may spread to a neighbouring high zone. A fire eats away at the vessel's damage points and may put the systems in its zone out of action.
**Values** (STORM assumptions):

| Quantity | Value |
|---|---|
| Growth | 0.2 % of intensity per second + 0.0005 |
| Extinguishing effort | 0.6 % per second × crew capacity, shared between fires |
| Crew capacity | share of remaining damage points × damage-control quality; halved without power |
| Spread (fire > 0.5) | 0.05 % × intensity per second towards a neighbouring high zone (new fire at 0.2) |
| Damage | 0.008 % of the vessel's points per second for a zone entirely on fire |
| Failure of a system in the fire | 0.1 % × intensity per second |

**Setting**: automatic.
**AI**: identical.
**Log**: failures caused by fire appear like the others (“{0}: {1} out of action”).
**Limits**: no magazine explosion; no evacuation of a zone; no crew reinforcement from another vessel.
:::

:::conseil
**What to remember.** An intact vessel puts out a moderate fire in one to two minutes. A vessel that has lost half its points **and** its power has only a quarter of its capacity left: a medium-intensity fire sustains itself there, then spreads. A zone entirely on fire costs about 0.5 % of the ship's points per minute, and a fire not under control reaches a neighbouring zone in about half an hour: a general fire destroys a vessel in a few hours. A vessel with a zone burning at more than half its intensity is out of combat. Protecting power means protecting damage control.
:::

### 3.2.5 Leaks and buoyancy

:::fiche Leaks, flooding and sinking
**Trigger**: a zone with an open leak.
**What the engine and crew do**: water fills the zone at the leak rate (share of the zone per minute); the crew gradually plugs the breach. Water passes into the lower part of the neighbouring section through a breached bulkhead, and into the upper part of a section whose lower part is full when flooding is already serious. A full zone (95 %) drowns its systems.
**Values** (STORM assumptions):

| Quantity | Value |
|---|---|
| Filling | leak rate ÷ 60 per second |
| Plugging | rate reduced by 0.0005 × crew capacity per second (0.03 per minute at full capacity) |
| Passage through a breached bulkhead | 0.05 % of the level difference per second, as soon as one side exceeds 30 %, multiplied by 1 − 2 × crew capacity (bulkheads shored: none from half capacity) |
| Rise into the upper part | 3 % per minute if the lower part is full and the back is broken or total flooding exceeds 25 % |
| Section destroyed | leak of at least 1 per minute in its lower part if the hit was below the waterline, 0.02 per minute above it |
| Total flooding | sum over the sections: share of volume × (80 % low level + 20 % high level) |
| Sinking | flooding ≥ 50 % (40 % with a broken back), or 1.5 times the damage points lost |

**Setting**: automatic.
**AI**: identical.
**Log**: “{0} sinks” on sinking. The card shows “flooding {0} %”.
**Limits**: flooding causes neither list nor capsizing; no counter-flooding and no towing; a flooded submarine does not perform an emergency surface and has no crush depth (3.4).
:::

**Speed of a flooded vessel.** The maximum speed is multiplied by the share of the buoyancy reserve that remains. A ship that has used up 60 % of its reserve makes only 40 % of its maximum speed (after any effect of damaged propulsion).

:::conseil
**Example: a mine under a frigate.** A 1,120 kg ground mine (MDM-1, database value) that fires under a 130 m frigate at the limit of its actuation range delivers a little more than half its damage (3.5). If this damage reaches a quarter of the frigate's points, its back breaks: the section hit floods at 1.5 per minute or more, its bulkheads give way, the water reaches the neighbouring sections as long as the crew does not shore them, and the buoyancy reserve falls to 40 % of the volume. Without a major breach, the same hit leaves the frigate afloat but slowed, and the crew has time to plug the leaks.
:::

### 3.2.5 bis Damage-control quality

The crew's effectiveness against fire and water (extinguishing, plugging, shoring the bulkheads) is multiplied by the vessel's **damage-control quality**, a database value: that of its class when a source describes it, otherwise that of its navy (the unit's country), 1 by default. The values are estimates (class E) drawn from documented cases:

| Navy | Quality | Reference cases |
|---|---|---|
| United States | 1.5 | USS Stark (1987) and USS Samuel B. Roberts (1988), saved by their crews |
| Russia | 0.7 | cruiser Moskva (2022), lost after two missiles |
| others | 1 | — |

### 3.2.6 Out of combat

A vessel is **out of combat** as soon as one of these conditions is met:
- its propulsion is destroyed;
- it has no power left;
- it has lost half its damage points;
- it has used up 80 % of its buoyancy reserve;
- one of its zones burns at half its intensity or more.

It remains a target and can still fire with what it has left, but it can no longer carry out its mission. A flight deck is closed as soon as the vessel has lost half its points (3.6).

An **unmanned surface vessel** is considered lost (“sinks”) as soon as its control system or its propulsion is destroyed: adrift or without a link, it can no longer reach its target.

### 3.2.7 What you see on the card

The **“State”** block of the unit card shows:
- an integrity bar (“integrity {0} %”) whose colour changes from green to red;
- fires (“fire ({0} zone)”, “fire ({0} zones)”) and flooding (“flooding {0} %”);
- the **“Compartments”** diagram, which draws the vessel's silhouette (with its island, masts, flight deck or fin) and colours the eight zones: hit, fire, flooded (with the water level), wrecked (hatching). Breached bulkheads are dotted (“bulkhead breached”), a broken back is shown by a zigzag line (“keel broken”). The section names are written below: fore, centre, machinery, aft. The legend shows only the states present. At the top of the diagram: “out of combat” where applicable. For a dived submarine, the surface is drawn above the fin with “submerged · {depth}”;
- the list of systems by group (Propulsion, Sensors, Weapons, Command), each “working”, “out of action” or “destroyed”.

The “To do” window lists your damaged units (“damage · {0} lost”), and an automatic stop can be set on “severe damage (over half)”.

### 3.2.8 Damage seen on an enemy

You never see the true state of an enemy vessel. The card of an identified contact shows a **“Damage seen”** block built only from what your own weapons and your own mines have produced:

| Level | Text | When |
|---|---|---|
| none | “no damage seen” | neither your munitions nor your mines have hit it |
| hit | “hit, effect unknown” | one of your munitions has reached it, or one of your mines has exploded under it |
| damaged | “damaged” | your hits have produced visible damage or put a system out of action |
| destroyed | “destroyed” | sunk or destroyed after your hits |

The systems your hits have struck are listed (“hit” or “destroyed”). A note reminds you: “What your side saw of its own weapons' hits; the unit's true state is not known.” The “Losses summary” follows the same rule; only the debriefing shows the umpire's truth.

:::attention
A mine of your side that explodes under an enemy ship counts as a hit by your weapons: the ship becomes “hit, effect unknown”, then “damaged” or “destroyed” according to the effects seen, as for a munition. The explosion is logged if you were tracking that ship (“A mine explodes under {0} ({1} m)”).
:::

### 3.2.9 Limits

- No capsizing, list, trim or dynamic stability.
- No exploding magazines, no specific effect of fuels.
- The fire, leak, bulkhead and back-breaking coefficients are STORM assumptions calibrated on six historical cases; they have no direct source. The damage-control quality applies to a whole navy, whatever the period, unless a class has its own value.
- The distribution of systems among the sections follows a general rule by type, not the actual plans of each class.
- A damaged submarine does not perform an emergency surface and does not settle on the bottom; it sinks through loss of buoyancy like a surface ship.
