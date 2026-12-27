## 3.0 Naval and submarine domains: overview

This chapter describes what STORM's surface ships, submarines, underwater drones and anti-submarine warfare helicopters do, why they do it, what you can set and what the AI does with them. It follows the order in which a naval commander meets the problems: moving the ships (3.1), keeping them afloat (3.2), hearing and not being heard (3.3), handling a submarine (3.4), laying and clearing mines (3.5), replenishing and escorting (3.6), and finally understanding what the AI decides at sea (3.7).

### 3.0.1 Common principles

**One physics for all.** Your units and those of the AI obey the same rules. An AI submarine does not see better below the layer than yours; an AI mine does not choose its victim better than yours. The automatic behaviours of crews (evading a torpedo, a submarine's choice of depth, mine hunting by a slowed-down minehunter) apply to both sides, unless you switch them off.

**Physical units.** The engine computes in metres, seconds, kilograms and decibels. The interface converts for display: knots (kt), nautical miles, tonnes. The values quoted in this chapter follow naval usage (knots, nautical miles) when that is more meaningful.

**Three origins for each figure.** In this manual:
- a **database value** comes from STORM's equipment database, reconstructed from open sources (maximum speed, published range, operational depth, charge of a mine, source level of a sonar…);
- an **estimate** is an unpublished quantity that STORM computes from a physical model and database values (radiated noise of a submarine, energy of a battery, acoustic propagation loss);
- a **STORM assumption** is a setting chosen so that the behaviour is plausible for lack of a source (battery threshold that triggers snorkelling, neutralisation time of a mine, fire coefficients). STORM assumptions are flagged as such; they may change.

**Time.** The simulation advances in steps of 10 ms; ships and submarines are moved once per second, naval operations (mines, replenishment, dipping sonar) are processed once per second, damage once per second, submarine depth choice every 10 seconds, the AI's naval decisions once per minute.

### 3.0.2 The maritime theatre

STORM knows the real sea where it has oceanographic data: a monthly climatology of sound speed, temperature and salinity profiles, averaged over ten years of reanalyses, on a grid of about 5 km and 25 levels. These data cover the Baltic and the Black Sea. They serve three purposes:

1. the **acoustic propagation** of sonars (chapter 3.3);
2. the **bottom depth**, which limits submarine depth (3.4) and decides where a mine can be laid (3.5);
3. the **layer** (depth at which the sound speed is maximum near the surface), below which a submarine can hide from hull-mounted sonars.

Without oceanographic data (theatre not covered, geographic package missing), STORM uses a fictitious sea 100 m deep with constant sound speed. In that case, this fictitious bottom does not limit submarines, and the absence of a real layer is reported in the decision log.

You can view the sea under any point: right-click on the map, then **“Water or ground here”**. The window displays the sound speed profile for the current month (“Sound speed — {month}”), the speed of sound and temperature at the surface and the bottom depth (“surface {0} m/s · {1} °C · bottom {2} m”), the sound speed minimum (“minimum {0} m/s at {1} m”) and the thermocline if it is marked (“thermocline at about {0} m ({1} °C/m)”), otherwise “no marked thermocline”.

:::attention
The “thermocline” in this window is where the temperature drops fastest. Submarines, for their part, reason on the **layer depth**: the depth at which the sound speed reaches its maximum near the surface. The two are often close in summer, but not always. The decision log writes “thermocline” to refer to this layer depth.
:::

### 3.0.3 Sea state

Sea state is computed from the 10 m wind of the scenario weather, at the location of each unit. The significant wave height is the smaller of two values: the fully developed sea (Pierson–Moskowitz formula) and the fetch-limited sea (JONSWAP formula). The fetch is the stretch of sea over which the wind blows to raise the waves: the longer it is, the rougher the sea for the same wind. STORM keeps one per basin: 250 km in the Baltic, 400 km in the Black Sea, 2,000 km in the open sea (STORM assumptions for the last two). It is converted to the Douglas scale (0 to 9) with the classic bounds: 0.1 m, 0.5 m, 1.25 m, 2.5 m, 4 m, 6 m, 9 m, 14 m.

| Wind at 10 m | Significant height | Sea state (Douglas) |
|---|---|---|
| 0 m/s | 0 m | 0 |
| 7 m/s (force 4) | ≈ 0.9 m | ≈ 3 |
| 19 m/s (force 8) | ≈ 4.8 m | between 5 and 6 |

Sea state acts on:
- the **speed** of short hulls on the surface (3.1);
- the **ambient noise** and surface losses of sonars (3.3);
- **deck landings and take-offs** from a flight deck (3.6).

### 3.0.4 What you see and where

| Where | What concerns the sea |
|---|---|
| **Unit card** | speed, heading, current and ordered depth, fuel and battery, fuel cargo of a tanker, state of the dipping sonar, mines left to lay, state of the compartments, automatic depth setting of a submarine |
| **Doctrine and ROE window** | emissions (including active sonar), automatic depth of the side's submarines |
| **Radial menu on the map** (right-click) | “Lay mines here”, “Dip the sonar here”, “Replenish {0} ship(s) alongside”, quick depths (surface, periscope, 100 m, 200 m) |
| **Engagement log** | mines laid, exploded, neutralised, detected; damage; sinkings; replenishments |
| **AI decisions** | submarine depth choices and the AI's naval missions (visible in Ares mode and at the debriefing) |
| **Map** | your mines and known enemy mines (“Mines” legend), minelaying zones in progress (“minelaying”) |

### 3.0.5 What this chapter does not cover

The weapons themselves (anti-ship missiles, torpedoes, decoys), firing and automatic engagement, rules of engagement and the handling of embarked aircraft are dealt with in other chapters of this volume. They are revisited here only where they bear directly on naval behaviour: point of impact of a weapon on the hull, evading a torpedo, flight deck operations seen from the ship.

### 3.0.6 General limits of the naval domain

- Surface ships do not run aground: no collision with the coast or the bottom is modelled for them. It is up to you to plot routes in open water.
- There is no replenishment in port: a ship refuels only from a tanker at sea.
- Fetch and shipping noise depend on three roughly drawn basins (Baltic 53–66° N, 9–31° E; Black Sea 40.5–47.5° N, 27–42° E; open sea elsewhere). An enclosed sea outside these two boxes (Mediterranean, North Sea) is treated as open sea.
- The bottom depth used by the engine (submarine limit, choice of mine locations) is that of the profile at the centre of a cell of about 25 km (0.25°), coarser than the grid of the “Water or ground here” window. The two bottom values may therefore differ.
