## 7.5 Counter-space

Counter-space covers what one side can do against the other side's satellites: dazzle them, jam their links, destroy them, or attack the ground stations that receive their products. STORM handles it **at the level of simulation rules**: each means has a simple, predictable effect, framed by a rule of engagement specific to space.

### 7.5.1 The “space weapons” rule of engagement

Each side has a “space weapons” rule of engagement, separate from its ordinary rules of engagement.

| Level | What is allowed |
|---|---|
| **Forbidden** (default) | no space weapon |
| **Reversible** | dazzling laser (7.5.3), jamming of imaging satellites (7.5.4) |
| **Everything** | the reversible means, plus the anti-satellite missile (7.5.2) |

:::fiche “Space weapons” rule
**Trigger**: you, or the scenario.
**What the unit does**: the rule applies to the means of the side **that acts**: a laser or a jammer dazzles or jams a satellite only if the rule of its own side is at least “Reversible”; an anti-satellite launcher fires only if it is at “Everything”. An anti-satellite fire order given under a more restrictive rule is held until the rule allows it.
**Values**: three levels; “Forbidden” by default.
**Setting**: Space window, Satellites tab, **Counter-space** section: “Space weapons:” Forbidden, Reversible or Everything. In the scenario file, `[space]` block, key `roe` (for example `roe = { red = "tout" }`, with the values `interdites`, `reversibles` or `tout`).
**AI**: the AI never changes its rule: it applies the one the scenario gives it (7.6.8). With geopolitics active, it does not switch on its satellite link jammers while the allowed escalation level is below 2, and does not fire an anti-satellite missile below level 4.
**Log**: none for the rule itself.
**Limits**: the rule does not cover the effect of a satellite link jammer on nearby **terminals** (7.4.3): that effect applies as soon as the jammer is switched on, whatever the rule. It does govern the neutralisation of a telecommunications satellite by that jammer (7.4.3) and the loss of shots (7.5.4).
:::

### 7.5.2 The anti-satellite missile

The only anti-satellite missile in the database is the Russian Nudol, fired from the ground: in practice, only the red side has it.

:::fiche Anti-satellite fire
**Trigger**: you choose an enemy satellite for a launcher and click **Aim** (Space window, Satellites tab, Counter-space section).
**What the unit does**:
1. The order is refused if the launcher is destroyed or has no missile left, if it already has an order under way, if the satellite is already destroyed, belongs to your side or is unknown to you.
2. The order waits for the **next pass in reach**. Every 10 s, the launcher checks where the satellite will be **5 minutes later**, when the missile arrives: if it will then be below the missile's **ceiling** and more than **10°** above the launcher, the missile is fired. A waiting order can be cancelled.
3. 5 minutes after firing, the satellite is **destroyed** with a chance of 8 in 10; otherwise the missile misses it.
4. A destroyed satellite is destroyed **for both sides**: no more position, no more passes, no more imagery or eavesdropping, no more navigation or telecommunications coverage (recomputed at the next minute).
**Values**: 5-minute flight, based on the public test of November 2021; 80 % chance of destruction (estimate); ceiling: database value (480 km for the Nudol according to the database); one missile per launcher.
**Setting**: Counter-space section: list of the known enemy satellites (with their altitude), **Aim** button, **Cancel** button for a waiting order. The “Everything” rule is required to fire.
**AI**: only at Expert difficulty, with the “Everything” rule given by the scenario (7.6.8).
**Log**:
- order states: “Anti-satellite shot {0} at {1}: waiting for the next pass in reach”; “missile in flight, interception at …”; “satellite destroyed”; “missed”; “cancelled”; “impossible (launcher lost or satellite already destroyed)”;
- Engagement log, for the firing side: “{1}: anti-satellite missile fired at {0}”; “{1}: the anti-satellite missile missed {0}”;
- for everyone: “Satellite {0} destroyed by an anti-satellite missile”; the Counter-space section shows “Satellites destroyed: {0}”.
**Limits**: no debris and no risk to other satellites; no reloading of the launcher; no co-orbital weapon and no air-launched missile; the missile cannot be intercepted. With the Nudol's ceiling, geostationary satellites and high orbits are out of reach.
:::

:::attention
An anti-satellite shot can only target what your side knows. An enemy satellite without public elements does not appear in the list: you cannot aim at it.
:::

### 7.5.3 The dazzling laser

The dazzling laser in the database is the Russian Peresvet.

:::fiche Dazzling laser
**Trigger**: an **optical** satellite of another side takes a shot whose centre is less than **90 km** from the laser, while the laser is switched on and the “space weapons” rule of its side is at least “Reversible”.
**What the unit does**: if the satellite flies between **200 km** and the laser's ceiling, it is dazzled: the shot yields nothing and the request starts again at the next pass (7.2.2). The next pass is normal: dazzling does not damage the satellite.
**Values**: radius of 90 km around the laser (one complex covers an area about 180 km across according to open sources); floor of 200 km; ceiling: database value (1,100 km according to the database).
**Setting**: the laser is **switched off at the start of the simulation**; the **Jamming** button on the unit card (Tactic tab) switches it on or off (one line per family when the unit carries several jammers).
**AI**: the AI switches its lasers on one minute before the pass of an enemy imaging or listening satellite it knows of, only if its side's “space weapons” rule is at least “Reversible”, and off after the pass (7.6.5).
**Log**:
- for the side that requested the shot: “Shot by {0} lost: satellite dazzled by a laser (request {1}); new attempt at the next pass”; the product shows “Dazzled: nothing seen”;
- for the laser's side: “{1}: satellite {0} dazzled during its pass”.
**Limits**: no effect on radar, eavesdropping, ocean surveillance or early-warning satellites. No destruction or lasting damage. The distance is measured between the laser and the centre of the scene, without line of sight or weather.
:::

### 7.5.4 Jamming of imaging satellites

:::fiche Jamming of imaging satellites
**Trigger**: an imaging satellite (optical or radar) of another side takes a shot while a **satellite link jammer** (Tirada-2S in the database, for example) is switched on at a distance from the centre of the scene less than the scene's radius plus the jammer's range, and the “space weapons” rule of the jammer's side is at least “Reversible”.
**What the unit does**: the shot is lost; the request starts again at the next pass. For an optical shot, the laser is checked first: a dazzled shot is not counted as jammed.
**Values**: scene radius plus jammer range (database value, 25 km for the Tirada-2S according to the database).
**Setting**: **Jamming** button on the unit card.
**AI**: the AI switches on its satellite link jammers when facing a threat (7.6.5), which also protects its area from shots if its rule allows it.
**Log**:
- for the side that requested the shot: “Shot by {0} lost: satellite links jammed (request {1}); new attempt at the next pass”; the product shows “Jammed: nothing received”;
- for the jammer's side: “{1}: links of satellite {0} jammed during its pass”.
**Limits**: no effect on electronic intelligence, ocean surveillance or early warning.
:::

:::conseil
A satellite link jammer kept switched on next to a sensitive position protects it from enemy shots, but it also cuts your own nearby satellite terminals (7.4.3) and it can be heard. Switch it on for the passes, then switch it off.
:::

### 7.5.5 Ground stations

:::fiche Satellite ground stations
**Trigger**: the scenario places one or more “Satellite ground station” installations for a side.
**What the unit does**: the stations receive the side's products (imagery, electronic intelligence, ocean surveillance):
- all in working order: no effect;
- some destroyed or out of service: products arrive **2 h** later;
- all destroyed or out of service: the side receives nothing more. A shot is lost (“No station: lost”) and the request is closed; eavesdropping and ocean surveillance produce nothing more.
A side without a station in the scenario is not affected. Independently of the stations, a successful enemy cyber operation against a side's space products also delays them by 2 h.
**Values**: delay of 2 h (STORM assumption).
**Setting**: automatic; the stations are installations that can be struck.
**AI**: the AI has no specific behaviour towards ground stations.
**Log**: “Shot by {0} lost: no ground station left to receive it (request {1})”; the product shows “No ground station of the side can receive the images any more: the product is lost.”
**Limits**: the stations do not concern early warning, telecommunications or navigation. The delay is the same whatever the number of stations lost, as long as one remains.
:::

### 7.5.6 Limits

:::fiche Limits of counter-space
**Trigger**: not applicable.
**What the unit does**: not applicable.
**Values**: not applicable.
**Setting**: not applicable.
**AI**: same limits.
**Log**: none.
**Limits**:
- no orbital debris, no knock-on effect on other satellites;
- no cyber attack against the satellites themselves (only against the products, see the chapter on geopolitics and cyber);
- no jamming of navigation satellites in space: GNSS jamming acts on the receivers (7.4);
- no avoidance manoeuvre by targeted satellites;
:::
