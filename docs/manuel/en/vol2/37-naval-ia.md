## 3.7 The AI at sea

The STORM AI commands its naval forces through the same orders as you (go here, lay mines, replenish, dip the sonar) and is subject to the same physical rules. This chapter describes what it does at sea, what doctrine sets, and how to read its decisions.

### 3.7.1 Organisation

Once a minute, before planning its missions, the AI commander reviews its naval assets and assigns them **naval tasks**: minelaying, mine hunting, replenishment, dipping, escort. A unit that receives a naval task is withdrawn from the plan's missions for as long as the task lasts (if it was in an AI mission, it leaves it first). Units of missions written by the scenario are never requisitioned.

Each task can be enabled by the side's **doctrine**. Two doctrines are provided:

| Behaviour | Doctrine key | NATO | Russia |
|---|---|---|---|
| Defensive mining of sea zones to deny, with a channel | `defensive_mining` | yes | yes |
| Offensive mining of enemy waters, according to escalation | `offensive_mining` | yes | yes |
| Hunting of known or suspected mines | `mine_hunting` | yes | yes |
| Replenishment at sea rather than return to port | `replenish_at_sea` | yes | yes |
| Dipping-sonar helicopters around anti-submarine patrols | `dipping_sonar` | yes | yes |
| Escorts per transport under way | `convoy_escorts` | 1 | 2 |
| Mine clearance and escort given as missions (mine clearance, convoy) rather than orders | `naval_missions` | no | no |

Russian doctrine grants two escorts per transport (close protection of the bastion's supply lines); like NATO, it emphasises defensive mining of the approaches. The AI's profile (cautious, aggressive…) and difficulty do not change these naval behaviours.

The depth of AI submarines is not a decision of the commander: it is the crews' automatic depth (3.4.5), common to both sides.

### 3.7.2 Defensive mining

:::fiche Defensive mining (AI)
**Trigger**: an objective of the current phase that requires **denying** a zone to the surface or subsurface domains (never a “protect” objective), whose centre is at sea with a known depth, with no field already ordered for it. With geopolitics active, the side must be authorised at least at level 2 (“limited conflict”).
**What the AI does**: it chooses the nearest free naval unit carrying mines whose operating depths suit the depth at the centre of the zone, and orders it to lay a field: at most 20 mines (or its stock), within a radius equal to half that of the zone (between 500 m and 5 km). It declares a **channel** 600 m wide through the field, in the direction of its other ships (its sea route), extended by 2 km on either side.
**Values**: 20 mines, half the zone radius (500 m to 5 km), 600 m channel, 2 km margin, escalation level 2 (STORM assumptions).
**Setting**: doctrine (`defensive_mining`).
**Log**:
- “Sea zone to deny {1}: unit {0} lays a defensive field of {2} mines, radius {3} km.”
- “A channel {0} m wide is left through the field of {2}, bearing {1}° (the side's own sea route).”
**Limits**: the AI uses only minelaying ships and submarines, never aircraft. Only one field per objective.
:::

### 3.7.3 Offensive mining

:::fiche Offensive mining (AI)
**Trigger**: an offensive **destroy** objective whose zone is centred at sea (in the absence of port data, these are the enemy's sea approaches) and where the depth is known. With geopolitics active, the authorised level must be at least 3 (“open conflict”) and at least the level that the act requires at that location (a field in adversary territorial waters requires 3).
**What the AI does**: as for defensive mining (nearest free minelayer, at most 20 mines, half the zone radius), but **without a channel**. If the escalation level does not allow it, the minelaying is put off and the refusal logged only once; the AI tries again every minute.
**Values**: level 3 at least (STORM assumption).
**Setting**: doctrine (`offensive_mining`); authorised escalation level (“Geopolitics” window).
**Log**:
- “Enemy waters {1}: unit {0} lays an offensive field of {2} mines, radius {3} km (escalation level {4} allows it).”
- “Offensive mining of {0} put off: it needs escalation level {1}, level {2} allowed.”
**Limits**: the AI lays mines only where its charts (the ocean data) give a depth. It does not look for the routes of your ships: it mines the zones of its objectives.
:::

:::conseil
If the scenario has geopolitics, watch the adversary's escalation level: its move to “open conflict” allows it to mine your approaches. A log in Ares mode showing “Offensive mining … put off” tells you precisely which zones it is aiming at.
:::

### 3.7.4 Mine hunting

:::fiche Mine hunting (AI)
**Trigger**:
- a mine of another side **known** to the AI, within 20 km of one of its ships or one of its sea zones;
- an AI ship hit by a mine in the last 6 hours: the location becomes a **suspect zone**.
**What the AI does**: it sends the nearest free mine countermeasures vessel (mine-hunting sonar; a side-scan sonar vehicle is never chosen). The vessel steams at full speed to within 3 km of the zone, then advances at 2.5 m/s (below the hunting speed of 6 kt):
- on a known mine, it approaches and stops within 400 m: neutralisation then takes place by itself (15 min per mine, 3.5.6);
- on a suspect zone with no known mine, it searches it in six legs on a circle of 900 m radius (60 % of a 1.5 km zone). Mines found on the way are then dealt with.
The zone is declared cleared when there is no known mine left and the search is finished; a cleared suspect zone is not searched again for 6 hours.
**Values**: 20 km margin, 6 h memory, approach to 3 km, 2.5 m/s, stop at 400 m, 1.5 km zone, six legs (STORM assumptions).
**Setting**: doctrine (`mine_hunting`).
**Log**:
- “Unit {0} sent to clear {2} known mine(s) {1} km away, where the side's ships go.”
- “A ship was hit by a mine: unit {0} sent to search the area, {1} km away.”
- “Unit {0}: area cleared, mine hunting ended.”
**Limits**: the AI does not sweep. The suspect zone is placed at the point of the explosion.
:::

### 3.7.5 Replenishment at sea and tankers

:::fiche Replenishment at sea (AI)
**Trigger**:
- an AI surface ship, free or in an AI mission, below 40 % fuel, with a tanker of the side within 300 km;
- an active AI surface or anti-submarine patrol.
**What the AI does**:
- it sends the ship to replenish from the nearest tanker (3.6.1) instead of sending it back to port;
- it assigns a free tanker to each patrol and keeps it on station 40 km from the patrol's ships, on the side where it is (astern), repositioning it when it strays more than 15 km, never while a ship is replenishing from it;
- a stopped tanker with ships coming alongside gets under way at 12 kt for 50 km on its heading, for an under-way replenishment.
**Values**: threshold 40 %, radius 300 km, station at 40 km, tolerance 15 km, 12 kt, 50 km (STORM assumptions).
**Setting**: doctrine (`replenish_at_sea`).
**Log**:
- “Ship {0} at {1} % of its fuel replenishes at sea from tanker {2} ({3} km) rather than going home.”
- “Tanker {0} keeps station {2} km behind the ships of mission {1}.”
**Limits**: only fuel is transferred. Tankers and unarmed ships are kept out of patrols.
:::

### 3.7.6 Dipping sonar

:::fiche Dipping sonar stations (AI)
**Trigger**: an active AI anti-submarine patrol.
**What the AI does**: up to two dipping-sonar helicopters without a mission, airborne with at least 60 % fuel or landed (deck, base) within 150 km, are assigned to the patrol. They dip on a 15 km ring around the centre of the ships, on six stations spaced 60° apart; the two aircraft start on opposite stations and move to the next station every 10 minutes (transit time included). Below 30 % fuel, or when the patrol ends, the helicopter returns.
**Values**: 2 helicopters, 15 km ring, 6 stations, 10 min per station, return below 30 %, departure above 60 % (STORM assumptions).
**Setting**: doctrine (`dipping_sonar`).
**Log**:
- “Helicopter {0} dips its sonar on a ring of {2} km around the ships of mission {1}.”
- “Helicopter {0} at {1} % of its fuel ends its dips and goes home.”
**Limits**: a landed helicopter takes off when its turnaround ends. Transit between two stations is taken out of the 10 minutes.
:::

### 3.7.7 Escort of transports

:::fiche Convoy escort (AI)
**Trigger**: an AI transport under way: an unarmed surface ship (no mines, no mine-hunting sonar) or one carrying a fuel cargo, without a mission, ordered to a point more than 5 km away and making more than 2 kt (excluding tankers on station and ships being replenished).
**What the AI does**: it assigns it the number of escorts set by doctrine, from among its free armed surface ships within 150 km, taking anti-submarine vessels first if enemy submarines are known. The escorts take station 3 km ahead of the transport; several escorts spread across its bow (dead ahead, then at about ±30° and ±60°). Far from their station, they go there at full speed; close to it, at the transport's speed plus 2 kt. The escort ends when the transport arrives or is lost.
**Values**: 1 (NATO) or 2 (Russia) escorts, search radius 150 km, station at 3 km, minimum journey 5 km (STORM assumptions).
**Setting**: doctrine (`convoy_escorts`, 0 for no escort).
**Log**:
- “Unit {0} escorts transport {1} under way ({2} km away): anti-submarine escort (enemy submarines known).”
- “Unit {0} escorts transport {1} under way ({2} km away): surface escort.”
- “Unit {0}: transport {1} arrived or lost, escort ended.”
**Limits**: no circular screen and no rear escort; the station is recomputed once a minute.
:::

**Option `naval_missions`.** With this doctrine option (absent from the doctrines supplied), the AI gives the known mines near its ships or its sea zones to a **mine clearance mission** (a zone covering the known mines within 5 km of one another, 1 km of margin, the nearest free minehunter) instead of sending the minehunter there by orders; and a transport under way gets a **convoy mission** to its destination, with the doctrine's number of escorts, loss threshold 50 % (3.5.8, 3.6.4). Log: "Mission {0}: unit {1} clears {2} known mine(s) ({3} km away)." and "Mission {0}: transport {1} sails in convoy with {2} escort(s) ({3} km to go)."

### 3.7.8 AI submarines

AI submarines are employed in the plan's missions (patrols, strikes) like ships. Their depth, snorkelling, silent running under threat and radio schedules fall under automatic depth (3.4.5), with exactly the same rules as for your submarines. It relies only on the AI side's tactical plot: an AI submarine does not dive below the layer because of a ship it does not know about.

### 3.7.9 Reading the decision log

The **“AI decisions”** window lists the commanders' decisions (theatre, operational, tactical levels). It can be read only in **Ares mode** (View menu: “Ares mode (the truth, all units)”); outside this mode, it shows “The AI's intentions are shown only in Ares mode (View menu), then at the debriefing.” The debriefing repeats these decisions under “AI intentions”, filterable by level (All, Theatre, Operational, Tactical).

Naval decisions appear at the **operational** level (mines, hunting, replenishment, dipping, escort); the return of a helicopter and submarine depth choices at the **tactical** level. Units are designated there by their **number**, zones and missions by their name.

The depth choices of **your** submarines are written in the same log: that is where, in Ares mode or at the debriefing, you read why a submarine dived or came up.

:::conseil
**Reading a sequence.** In Ares mode, a sequence such as:
- “A ship was hit by a mine: unit 41 sent to search the area, 18 km away.”
- “Unit 41: area cleared, mine hunting ended.”
- “Ship 12 at 37 % of its fuel replenishes at sea from tanker 30 (64 km) rather than going home.”

tells you that the adversary has lost a ship on a field, that it has searched the zone (and may have cleared it: check the map, are your mines still there?), and that one of its vessels will stay on station thanks to a tanker located 64 km away: a high-value target.
:::

### 3.7.10 Limits

- The AI does not use minelaying aircraft and does not sweep.
- It does not organise coordinated anti-submarine searches beyond patrols and dipping stations (no sonobuoy barrier, no hunt on a specific contact by several units as a naval task).
- It does not resupply its minelayers and has no notion of a port.
- It reacts to the mine risk only after the fact (mine found or ship hit); it does not avoid probably mined zones of its own accord.
- Landed helicopters are not used for dipping.
