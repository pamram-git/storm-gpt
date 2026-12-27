## 7.6 The AI and space

The STORM AI uses space with the same means and the same information as you. This subchapter describes what it does: hide from the enemy satellites it knows, request images and read them, control its jammers, choose its drones and aircraft according to jamming, retaliate on an early warning and, at the highest difficulty level, fire at a satellite.

### 7.6.1 Principles

- The AI knows only the satellites and passes that its side knows (7.0.4): yours if they have public elements, never those that have none.
- It receives from satellites only what its own satellites report, with the same delays, the same clouds and the same quotas as you.
- It gives the same orders as you (halt, radars off, radio silence, imaging request, jamming, attack, anti-satellite fire), and these orders reach only the units its network can reach.
- Difficulty changes only two space behaviours: concealment during passes and anti-satellite fire.

| Behaviour | Rate | Recruit | Veteran | Expert |
|---|---|---|---|---|
| Concealment during enemy passes (7.6.2) | at each AI reasoning cycle | never | one pass in two | every pass |
| Imaging requests (7.6.3) | at the start, then every minute | yes | yes | yes |
| Reading of products (7.6.4) | as soon as received | yes | yes | yes |
| GNSS and satellite link jammers, dazzling lasers (7.6.5) | at each reasoning cycle | yes | yes | yes |
| Drones and strikes in a jammed zone (7.6.6) | when missions are created | yes | yes | yes |
| Counter-battery on early warning (7.6.7) | within the second | yes | yes | yes |
| Anti-satellite fire (7.6.8) | every minute | no | no | yes |

### 7.6.2 Concealment during passes

:::fiche Concealment during an enemy pass (AI)
**Trigger**: a pass by an enemy **intelligence** satellite known to the AI (optical, radar, eavesdropping or ocean surveillance) over the theatre's reference point or over the zone of one of its side's objectives begins in less than a minute, or is under way. The decision is taken only once per pass:
- at **Expert**, at every pass;
- at **Veteran**, one pass in two (the choice depends on the satellite and the time of the pass, without chance);
- at **Recruit**, never.
**What the unit does**: each AI **land** unit that its network can reach, with no mission, no attack order and no enemy contact within 15 km:
1. halts if it was moving;
2. switches off its radars (emissions silent);
3. goes to radio silence.
It stays so until 30 s after the end of the pass. It resumes earlier if it receives a mission or if an enemy contact appears within 15 km. It then resumes its route towards the same destination at the same speed (if it has not received a mission in the meantime) and returns to its previous emission settings.
**Values**: one minute's notice; contact within 15 km; resumption 30 s after the end of the pass (STORM assumptions).
**Setting**: AI difficulty.
**AI**: not applicable.
**Log** (AI decisions, operational level):
- “Enemy imaging satellite passing: {0} ground units stop and fall silent (about {1} min)” — {1} is the time remaining until the end of the pass;
- “Pass over: {0} units take their route and emissions back”.
**Limits**: only land units hide: ships, aircraft and units engaged in a mission carry on. The AI does not look for cover (forest, relief): it halts where it is. It does not hide from satellites it does not know. The passes are those over the reference point and over the zones of the AI's objectives (one overflight seen from both counts once), not those over each unit. The log speaks of an “imaging satellite” even for an eavesdropping satellite.
:::

:::conseil
In Ares mode, the line “… stop and fall silent” tells you that the opponent has seen your satellite pass. If you own a satellite **without public elements**, request your images on its passes: the AI does not hide from it. And an enemy unit that halts and falls silent during your eavesdropping pass will not be heard: prefer imagery, with radar if the sky is overcast.
:::

### 7.6.3 Imaging requests

:::fiche Imaging requests (AI)
**Trigger**:
- at the **start** of the simulation, once: on the area of each of its objectives (hold, take, deny, destroy);
- then **every minute**: on each enemy group in its situation picture that it has not seen again for about **6 h**, from the oldest to the most recent.
**What the unit does**: the AI sends requests of **Priority** priority, on a circle of **10 km** radius, skipping any target located within 20 km of a request already waiting. It never keeps more than **4 waiting requests**. Its requests are then planned and served like yours (7.2.2).
**Values**: 6 h (minus two minutes) without news of a group; 10 km radius; 4 waiting requests at most; 20 km spacing between two requests (STORM assumptions).
**Setting**: automatic; nothing if the side has no imaging satellite.
**AI**: not applicable.
**Log** (AI decisions, operational level): “{0} picture requests to the satellites”.
**Limits**: the AI never makes an Urgent or Routine request. It does not request its objectives again after the start. It does not look for your forces where it has never seen them: it only revisits what it already knows.
:::

### 7.6.4 Reading of products

:::fiche Reading of space products (AI)
**Trigger**: a product of the AI's side is received (imagery, electronic intelligence or ocean surveillance).
**What the unit does**: each object in the product becomes an **estimate** in the AI's situation picture, at the position and with the error given by the product, like any observation; the object's type is known only if it was identified. It is not a tactical track: the estimate ages like the AI's other memories.
**Values**: those of the product (7.2).
**Setting**: automatic.
**AI**: not applicable.
**Log**: none of its own; the AI's products are visible in Ares mode in the Space window.
**Limits**: the AI dates the estimate from the time of the **shot**, not from the time the product is received: with the 1 h delay of its requests, the estimate is already an hour old when it arrives, and ages accordingly.
:::

### 7.6.5 Jammers

:::fiche GNSS jammers (AI)
**Trigger**: at each AI reasoning cycle, for each of its units carrying a GNSS jammer that its network can reach.
**What the unit does**: the AI switches the jammer on as soon as a known **enemy contact**, in any domain, is within **1.5 times** its “airborne” radius, and switches it off when there is none left (the jammer would also hamper its own forces). It leaves it off while its own GNSS-dependent **drones** are flying within that radius, or while its own **strikes** (strike, suppression of defences) target an area within that radius, unless the threat is **airborne** (an air contact within reach).
**Values**: 1.5 times the jammer's “airborne” radius (STORM assumption).
**Setting**: automatic.
**AI**: not applicable.
**Log** (AI decisions, tactical level), {0} being 1.5 times the radius in kilometres:
- “GNSS jammer switched on: enemy contact within {0} km.”;
- “GNSS jammer switched off: no enemy contact within {0} km left (it would also hamper our forces).”;
- “GNSS jammer switched off: our drones or strikes operate within {0} km, with no airborne threat.”
**Limits**: the AI does not tune its jamming to your guided weapons or your drones; it reacts to any nearby enemy presence.
:::

:::fiche Satellite link jammers (AI)
**Trigger**: at each AI reasoning cycle, for each of its units carrying a satellite link jammer that its network can reach.
**What the unit does**: same rule as for GNSS, with the jammer's range: switched on when an enemy contact is within 1.5 times the range, switched off when there is none left, left off while its own **satellite-steered drones** are within range, unless there is an airborne threat. With geopolitics active, it stays off while the allowed escalation level is below 2. A unit carrying both kinds of jammer has one switch per family: each follows its own rule.
**Values**: 1.5 times the range (STORM assumption).
**Setting**: automatic.
**AI**: not applicable.
**Log** (AI decisions, tactical level):
- “Satellite link jammer switched on: enemy contact within {0} km.”;
- “Satellite link jammer switched off: no enemy contact within {0} km left (it would also hamper our terminals).”;
- “Satellite link jammer switched off: our satellite-steered drones operate within {0} km.”
**Limits**: the AI does not switch on its jammer specifically for a pass of your imaging satellites; it hampers your shots only if the jammer is already on in the face of a threat and its “space weapons” rule allows it (7.5.4).
:::

:::fiche Dazzling lasers (AI)
**Trigger**: at each AI reasoning cycle, for each of its units carrying a dazzling laser that its network can reach.
**What the unit does**: the AI switches the laser on when a pass of an enemy intelligence satellite it knows of (the same as for concealment, 7.6.2) begins in less than a minute or is under way, and only if its side's “space weapons” rule is at least “Reversible”; it switches it off afterwards.
**Values**: one minute's notice (STORM assumption).
**Setting**: automatic; “space weapons” rule given by the scenario.
**AI**: not applicable.
**Log** (AI decisions, tactical level): “Laser {0} switched on: an enemy imaging or listening satellite is passing.”; “Laser {0} switched off: no enemy pass any more (or space weapons not allowed).”
**Limits**: the laser dazzles only optical satellites (7.5.3); switched on for a radar or listening satellite, it achieves nothing. Lasers start the simulation switched off.
:::

### 7.6.6 Drones and strikes in a jammed zone

:::fiche Choice of aircraft according to jamming (AI)
**Trigger**: the AI creates an air mission and chooses its aircraft.
**What the unit does**: the AI assesses the GNSS jamming **that it knows** over the mission area: the scenario's zones, its own jammers switched on and the enemy jammers it has located.
- Jamming of at least 0.5 (“airborne” radius): it sends **no GNSS-dependent drone** there; a piloted aircraft replaces it, or the mission waits.
- Strike or suppression of defences in a **full effect** zone (intensity 1), with aircraft carrying **satellite-guided weapons**: it adds **one aircraft** to the mission, these weapons being less precise there.
- A drone whose satellite link is cut, or which is returning for lack of a link, is never chosen.
**Values**: thresholds of 0.5 and 1; one more aircraft (STORM assumptions).
**Setting**: automatic.
**AI**: not applicable.
**Log** (AI decisions, operational level):
- “Mission {0}: jammed zone, drones kept out.”;
- “Mission {0}: full jamming zone, one more aircraft (satellite-guided weapons less precise).”
**Limits**: the AI does not take the background navigation quality (number of satellites) into account in this choice, only known jamming.
:::

### 7.6.7 Counter-battery on early warning

:::fiche Counter-battery on early warning (AI)
**Trigger**: the AI's side has just been warned of a ballistic missile launch (7.3.1).
**What the unit does**: for each warning, the AI chooses, among its land units that its network can reach, that do not already have an attack order and that can attack the launch point contact, the one **closest** to that point, and orders it to attack. A given unit receives only one warning at a time.
**Values**: none.
**Setting**: automatic.
**AI**: not applicable.
**Log** (AI decisions, tactical level): “Counter-battery on the launch point of a ballistic missile (contact {0}, {1} km away)”.
**Limits**: the retaliation goes to the estimated point, within 2 km (7.3.3). The AI does not use aircraft for this retaliation. If no land unit can reach the point, the warning goes unanswered.
:::

### 7.6.8 Anti-satellite fire

:::fiche Anti-satellite fire (AI)
**Trigger**: every minute, at **Expert** difficulty only, if the scenario gives the AI's side the “space weapons” rule **Everything** (the AI never raises it by itself) and, with geopolitics active, if the allowed escalation level is at least **4**.
**What the unit does**: each AI anti-satellite launcher that has a missile, no order under way and that its network can reach is given as target the known, undestroyed enemy **intelligence** satellite that will pass below the missile's ceiling within 6 hours and that passes over the theatre (reference point and zones of its objectives) **most often** within 24 hours. The fire then follows the rules of 7.5.2.
**Values**: 6 h horizon for the ceiling, 24 h for counting passes (STORM assumptions).
**Setting**: Expert difficulty; “Everything” rule in the scenario.
**AI**: not applicable.
**Log** (AI decisions, theatre level): “Anti-satellite shot ordered at the most frequent enemy imaging satellite: {0}”.
**Limits**: the AI does not target early-warning satellites, nor navigation or telecommunications satellites. It targets only your satellites with public elements.
:::

:::attention
Against an Expert AI equipped with an anti-satellite launcher and allowed everything, your intelligence satellite most present over the theatre is in danger from the start. Satellites without public elements are safe.
:::

### 7.6.9 Reading the decision log

The lines quoted in the cards above can be read in the **AI decisions** window, in Ares mode during the simulation, then in the debriefing; their level (theatre, operational, tactical) is given in each card. The AI's shots, products, anti-satellite fires and warnings also appear in the Engagement log read in Ares mode.

### 7.6.10 Limits

In addition to the limits specific to each card, the AI does not move its units to take advantage of the gaps between your passes (it merely halts during those it knows), never changes its “space weapons” rule, has no specific behaviour towards your ground stations, and neither its ships nor its aircraft hide from satellites.
