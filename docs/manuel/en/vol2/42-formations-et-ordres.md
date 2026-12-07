## 4.2 Formations, orders and missions

STORM's land forces are commanded at three levels: the **vehicle**, the **formation** (an organised unit of the order of battle: platoon, company, battalion), and the **mission**, which assigns a task (attack, defend, delay, reconnoitre) to a set of units and conducts them on its own.

### 4.2.1 Formations

A formation is a real unit of the order of battle, taken from the database: its vehicles, sub-units included, are created together by the scenario and take their orders together. The first vehicle is the head of the formation.

At the start of the scenario, the vehicles are laid out behind the head, **in ranks of four**, 100 m apart within the rank and 200 m between ranks, facing the direction given by the scenario. Each vehicle is oriented in that direction.

| Scenario key (`[[formation]]`) | Role |
|---|---|
| `name` | displayed name; the vehicles are called “{name} 01 {equipment}”, “{name} 02 …” |
| `formation` | formation from the database (key or exact name, with `nation`) |
| `side`, `lat`, `lon`, `heading` | side, position of the head, facing direction (degrees) |
| `goto`, `speed_kt`, `delay_min` | initial destination, speed, delay before departure |
| `roe`, `emcon` | initial rules of engagement and emission posture |
| `replace` | vehicles to replace with another model (for example another tank) |

A formation is selected by clicking one of its vehicles (context menu “Select its formation”); the “Formations” palette and the **Formation view** panel present it as a table. Once selected, it is sent with a click on the map (“formation: {0} — click on the map to send it there”).

### 4.2.2 Orders to a formation

:::fiche Sending a formation to a point
**Trigger**: “go” order given to the formation (click on the map, scenario, mission).
**What the unit does**: the formation computes **a single route** from its head, for its most constraining vehicle: the lowest road speed of its members, the greatest mass (for bridges), and a tracked running gear only if all its vehicles are tracked.
- If there is a road route faster than the straight line, the vehicles follow it **in column**: the one closest to the road sets off first, each following one sets off the time it takes to cover 50 m after the previous one, all at the speed of the slowest.
- Otherwise, the formation advances **in line** across country: each vehicle receives its own arrival point, 100 m from its neighbour, on a line perpendicular to the direction of the objective and centred on it.
**Values**: column interval 50 m, line interval 100 m (STORM assumptions); speed of the slowest member, capped by the requested speed.
**Setting**: formation order; the formation's “roads” / “across country” choice (a single vehicle set to “across country” switches the whole formation to line).
**AI**: identical; the AI's land missions move its formations with this same order.
**Log**: unit card of each vehicle, “on road · {class}” or “under way · off road”.
**Limits**: the column is not kept on the move: each vehicle follows the route at its own pace, and a slowed vehicle (for example immobilised or stopped to fire) does not stop the others. Nor is the line held during the march: only the arrival points are aligned. Arrival points falling in water are moved to the bank.
:::

The other formation orders apply to each of its vehicles:

| Order | Effect |
|---|---|
| Stop | each vehicle stops and abandons its route |
| Attack a contact | each vehicle receives the attack order (4.2.4) on that contact; their shots are counted together, so as not to fire the necessary rounds twice |
| Roads / across country | the route choice of each vehicle |
| Rules of engagement | those of each vehicle |
| Smoke | each vehicle that still has some fires a salvo (4.3.6) |

A route or stop order given to a formation ends the attack orders of its vehicles.

:::fiche Order delay by echelon
**Trigger**: an order given to a formation or to a land vehicle, with “realistic” order delays.
**What the unit does**: on top of its transmission, the order waits for the echelon's execution time, counted from the number of vehicles in the formation.
**Values**: single vehicle 1 min; formation of 1 to 5 vehicles 2 min; 6 to 20, 5 min; above 20, 15 min (STORM assumptions).
**Setting**: Options › Realism › Order delays.
**AI**: identical; the AI suffers the same delays, and cyber jamming of command lengthens them by 5 min (9.1).
**Log**: Unit reasoning, “{0} order(s) waiting: unit out of reach of its network, sent as soon as the link is back.” when the link is missing.
**Limits**: the echelon is deduced from the strength, not from the real organisation: a formation of six vehicles counts as a company.
:::

### 4.2.3 Rules of engagement and postures by level

The rules of engagement (weapons free, weapons tight, weapons hold) and the emission posture can be set at formation level in the **Doctrine and ROE** window: “Each unit takes the closest rule: its own, then its formation's, its mission's, lastly its side's.” A rule by domain of contact (air, surface, subsurface, land) takes precedence over the general rule of the same level; for direct fire, the rule against **land** is the one that counts (4.3.3).

### 4.2.4 The attack order

:::fiche Attacking a contact
**Trigger**: “Attack” order on a contact of your side's tactical picture, given to a vehicle or a formation.
**What the unit does**: every 5 s, it compares the distance to the contact with the range of its weapons that can reach it. Beyond 80 % of that range, it heads towards it; within range, it stops and fires as soon as a weapon is ready. The attacked contact comes before all others, **whatever the rules of engagement**.
**Values**: closing to 80 % of the range, re-examined every 5 s.
**Setting**: radial or context menu “Attack”; “Cancel the attack”.
**AI**: the AI gives the same order, in particular to its artillery (4.6).
**Log**: Unit reasoning, “Attacking C{0}: within reach ({1} km), fires as soon as a weapon is ready.” or “Attacking C{0}: out of reach ({1} km for {2} km), closing in.”; unit card “Attacking”.
**Limits**: the order ends when the contact is lost, when no weapon can reach it any more, or when you give a route or stop order. Closing goes straight towards the known position of the contact, without looking for a covered position.
:::

:::attention
An attack order overrides the rules of engagement and, if geopolitics is active, the authorised escalation level: a shot ordered in this way may constitute a **breach** (9.0).
:::

### 4.2.5 Land missions

A land mission is defined in the missions window, like an air mission: a type, an area (circle or polygon), then the assigned units. If the assigned units are exactly the living vehicles of a single formation, the mission moves them with the formation order (column or line); otherwise, each vehicle receives its own order. The speed is that of the slowest unit. On entering an attack, defence or delaying mission, each unit switches to **weapons free**.

:::fiche Attack mission
**Trigger**: units assigned to an attack mission (code ATK).
**What the unit does**: they go to the centre of the area, weapons free. If they have all stopped before arriving, the order is renewed once a minute. The mission is complete when all the units are in the area.
**Values**: arrival counted within the radius of the area, at least 500 m.
**Setting**: missions window.
**AI**: the AI launches its attacks with this type of mission, with its artillery in preparation (4.6).
**Log**: unit card, mission “attack”.
**Limits**: to “take” the area is to be in it: the mission does not check that the enemy has been driven out. The units do not adopt an assault formation; they fight with automatic direct fire as they advance.
:::

:::fiche Defence mission
**Trigger**: units assigned to a defence mission (code DEF).
**What the unit does**: they go to the centre of the area, weapons free, and stay there. When stopped without orders, they turn their hull towards the enemy (4.3.7) and fire at whatever comes within range.
**Values**: not applicable.
**Setting**: missions window.
**AI**: the AI's garrisons hold their areas with this type of mission.
**Log**: unit card, mission “defence”.
**Limits**: the mission never ends on its own. The vehicles gather towards the centre of the area without spreading out or seeking firing positions.
:::

:::fiche Delaying mission
**Trigger**: units assigned to a delaying mission (code DELAY), with a forward area and a fallback point.
**What the unit does**: they go to the forward area, weapons free. As soon as your tactical picture shows a confirmed land contact less than 3 km from one of them, all fall back to the fallback point, and stay there.
**Values**: fallback triggered at 3 km (STORM assumption).
**Setting**: missions window.
**AI**: Russian doctrine pushes a delaying action 10 km ahead of its defences (4.6).
**Log**: unit card, mission “delaying action”.
**Limits**: a single bound: no withdrawal by successive echelons nor new delaying position. The fallback is triggered by what the side sees, not by fire received.
:::

:::fiche Land reconnaissance mission
**Trigger**: land units assigned to a reconnaissance mission (code RECCE).
**What the unit does**: they go to the area at the speed of the slowest, stay there 10 min once all have arrived, then the mission is complete.
**Values**: 10 min on station.
**Setting**: missions window.
**AI**: the AI entrusts its reconnaissance to aircraft.
**Log**: unit card, mission “reconnaissance”.
**Limits**: the vehicles do not sweep the area: they see what their sensors see from where they stop.
:::

A mission whose units have all been destroyed has **failed**.

### 4.2.6 Limits

- **No cohesion of land units**: a formation does not become disorganised under fire, has no morale and does not surrender; nor does it need to stay grouped to fight. Each vehicle sees, fires and takes hits for itself.
- No combat formations (wedge, echelon, diamond): only the column on road and the line across country exist, at the start of the movement.
- No liaison between neighbouring formations nor boundaries of areas of operation.
- No dismounting of infantry at the objective.
