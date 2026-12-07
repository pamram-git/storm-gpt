## 8.1 Order delays

In STORM, an order is not teleported: when order delays are enabled, it leaves the command post, follows the network to the unit, and the echelon that receives it takes a certain time to carry it out. This subchapter describes these delays, what escapes them and how to set them.

### 8.1.1 The three settings

| Setting | Delay of an order |
|---|---|
| **none** | none: the order is applied at the next step |
| **simplified** | the transmission delay of the path from the network root (the command post) to the unit |
| **realistic** | that transmission delay, plus the time of the executing echelon (8.1.3) |

The setting is chosen in Options › Realism › “Order delays”: “as in the scenario”, “none”, “simplified”, “realistic”. “As in the scenario” takes the author's choice; with no indication, it is “none”. Like the network setting, it is fixed when the simulation starts and saved with it. The unit card recalls the setting in force (“Order delays”).

Order delays exist only if networks are active: with “Command networks: off”, all orders are immediate.

### 8.1.2 The transmission delay

This is the **path delay** computed for the unit in its side's network (8.0.5): the sum of the hop delays between the root and the unit, plus 30 s if the unit belongs to a group outside the main network. It is shown on the unit card (“linked · {quality} · {delay} s”).

| Example path | Delay |
|---|---|
| Near-instantaneous data link, one hop | 4 s |
| Two fast-link hops | 24 s |
| One voice radio hop | 60 s |
| HF set with normal latency (60 s split on either side of the node), then one voice hop | 120 s |
| Company on its voice net, outside the main network | 30 s + its hops |

:::fiche Held order
**Trigger**: an order given to a unit out of reach of its side's network (isolated, deep submarine, unit out of service), with a delay setting other than “none”.
**What the unit does**: nothing as long as it is out of reach. The order is **held**; every second, STORM checks whether the unit has rejoined the network, and then sends it with its current delay.
**Values**: check every second.
**Setting**: “Order delays”.
**AI**: different: an AI order to a unit out of reach is **lost**; the commander sees that it has not been carried out and decides again at the next cycle. The AI also checks that a unit can be reached before entrusting it with certain tasks (jammers, counter-battery, concealment during satellite passes).
**Log**: “Unit reasoning” window: “{n} order(s) waiting: unit out of reach of its network, sent as soon as the link is back.”
**Limits**: a held order is applied as it stands on arrival, even if the situation has changed; there is no expiry.
:::

### 8.1.3 The echelon's time

With the “realistic” setting, the time the receiving echelon takes to understand, prepare and launch the order is added:

| Recipient | Time added |
|---|---|
| Formation of more than 20 vehicles (battalion) | 15 min |
| Formation of 6 to 20 vehicles (company) | 5 min |
| Formation of 1 to 5 vehicles (platoon) | 2 min |
| Single land vehicle | 1 min |
| Aircraft, ship, submarine, other single unit | none |

For an order to a formation, the transmission delay is that of the formation's first living vehicle.

:::fiche Delay of an order
**Trigger**: any order to a unit or formation of a linked side, with a setting other than “none”.
**What the unit does**: it carries out the order when it reaches it: transmission delay, plus the echelon's time with the “realistic” setting, plus cyber delays (8.1.5).
**Values**: see the tables above (STORM assumptions for the echelon times).
**Setting**: Options › Realism › “Order delays”; key `delays` of the scenario's `[[command]]` table (`none`, `simplified`, `realistic`), with the side's command post (key `post`).
**AI**: identical: the AI's orders are subject to the same delays.
**Log**: the unit card shows “order sent: applied when time resumes if the simulation is paused”; the order is logged when it is applied.
**Limits**: the echelon's time depends only on the size of the formation, not on its nature or its training; an order in transit cannot be caught up or cancelled.
:::

### 8.1.4 What escapes the delays

Everything that falls to the **staff** is immediate, whatever the setting:

- defining, modifying or cancelling a mission, its links, its planning, its flight plan, its logistics;
- setting the rules of engagement of the side, a domain, a mission or a formation;
- setting an emission posture at a level (side, mission, formation);
- defining objectives.

Also exempt from delays:
- orders given to a unit carrying **no** means of communication (it obeys as if networks did not exist);
- all orders of a side that has no means in the scenario;
- orders scheduled by the scenario.

On the other hand, the following are subject to delays: orders to move, halt, change altitude or depth, fire, attack, a unit's rules of engagement, its emission posture, its jamming, its radio silence, and the **assignment** of a unit to a mission (2.0.5).

:::conseil
**Plan while paused, delegate to missions.** A well-defined mission steers its units second by second, without delay: only the assignment order travels. With the “realistic” setting, prefer missions and routes prepared in advance to movement orders given as you go, especially for battalions (15 min per order).
:::

### 8.1.5 Delays caused by cyber operations

When the geopolitics module is active, two cyber effects add to the delay of an order:

| Cause | Delay added |
|---|---|
| Successful enemy “command jamming” operation against your side, for its duration | 5 min |
| Your cyber defence posture “Reinforced” | 1 min |
| Your cyber defence posture “Maximum” | 3 min |

These delays apply only when order delays are enabled. The cyber operations themselves are described in the chapter on geopolitics.

### 8.1.6 Limits

- No loss or distortion of an order in transit.
- An order does not expire: a held order is applied as it stands when the link returns.
- The echelon's time concerns only land units; a ship or aircraft carries out an order as soon as it reaches it.
- A formation's delay is that of its first living vehicle, not that of the worst-linked one.
