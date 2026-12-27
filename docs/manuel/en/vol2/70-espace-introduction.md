# Space Domain

## 7.0 Overview

This chapter describes what satellites do in STORM: how they orbit the Earth and pass over the theater, how your imagery satellites capture the views you request, how signals intelligence and ocean surveillance satellites automatically gather what they hear and see, how early warning alerts detect ballistic missile launches, how communications and navigation satellites support your units and can be jammed, and what space weapons enable. The final subsection describes what the AI does with all this.

Satellites are not units that are moved: you do not give them route orders. Their position is entirely determined by their orbit and the time. What you command are their **sensors** (a tasking for an image) and, if the scenario allows, the **weapons** that target them.

The rules described here apply **equally to both factions**: a red satellite sees, hears, and warns according to the same laws as a blue satellite, and the AI only knows the passes you would know on its behalf (see 7.0.4 and 7.6).

### 7.0.1 What is simulated

| Domain | What STORM calculates | Subchapter |
|---|---|---|
| Orbits | Position of each satellite at all times, from public orbital elements or a reference orbit; passes over the theater for the next 24 hours | 7.1 |
| Pass Alerts | Announces each pass of a hostile intel satellite 10 minutes in advance; automatic stop on request | 7.1 |
| Imagery | Tasks on an area, satellite and pass selection, view quotas, day/night, clouds, forest cover, resolution, product delivery time | 7.2 |
| Electronic Listening | Transmitting radars, jammers, radios, and data links heard on each pass, per link budget | 7.2 |
| Ocean Surveillance | Ships detected by radar within a swath along the satellite's ground track | 7.2 |
| Early Warning | Detection of ballistic missile launches, track provided to missile defense, launch site localized | 7.3 |
| Communications | Coverage of military satellite terminals, Starlink, link jamming, private drone links returning | 7.4 |
| Navigation | GNSS quality based on visible satellites, jamming & spoofing, guided weapon precision, drift of drones and ships | 7.4 |
| Counter-Space | Rules of engagement “space weapons”, anti-satellite missile, dazzling laser, jamming of observation satellites, ground stations | 7.5 |
| AI | Stealth during hostile passes, image requests, product reading, jammers, counter-battery, anti-satellite fire | 7.6 |

### 7.0.2 Activating Space

Space is a domain that can be completely disabled.

- **Options › Settings… › Realism › Space (satellites)**: enabled by default. The setting applies to the **next** simulation, not the one currently running.
- Disabled, STORM calculates no space-related data: no satellites, no passes, no products, no early warning, no GNSS jamming or satellite link jamming. Satellite terminals work everywhere, and satellite-guided weapons retain their published accuracy.
- A scenario can enforce its own choice (scenario editor, General tab, “Space and GNSS Jamming” section: space per Options, forced on, or forced off).

By default, each faction receives the satellites of the nations it comprises and their allies; the scenario author can add or remove entire systems. A faction might thus have zero imagery satellites or zero early-warning satellites: those functions simply won't exist for them.

### 7.0.3 Magnitudes and Their Origin

As in other chapters, physical magnitudes are calculated in SI units and converted for display. Cited values have three origins (see 2.0.2):

- **database data**: a system-specific unpublished value (ground resolution of an imagery satellite, swath width, maximum altitude of an ASAT missile, range of a jammer);
- **STORM assumption**: a common rule chosen for gameplay when unpublished data is unavailable (number of views per pass, product delay, detection time of a ballistic launch);
- **estimate**: a value computed by a model from published data (what a SIGINT satellite hears from a radar, based on its power, antenna, and frequency).

Space is the domain with the most STORM assumptions: the actual performance of military satellites, their receivers, and processing chains is rarely published. Each data card specifies which category applies.

### 7.0.4 What Each Camp Knows

- Satellites with **public** orbital elements (public catalog) are known to both factions: the adversary forecasts passes of your public satellites, just as you forecast theirs.
- A satellite **without public elements** flies on a reference orbit drawn from the database; it is known only to its own faction. The adversary sees neither the satellite nor its passes, and the opposing AI cannot therefore hide from it or target it.
- In **Ares mode** (Display menu), everything is visible on both sides.

:::conseil
The most dangerous satellites for your movement are the ones you cannot see. A convoy stopping for a warned pass is still vulnerable to a non-public-element satellite: stealth only protects against known assets.
:::

### 7.0.5 How to Read the Data Cards

Data cards in this chapter follow the model described in 2.0.3: trigger, what the unit (or satellite) does, values, adjustment, AI, log, limits. Braced placeholders `{…}` in log lines are replaced by current values.

Cited lines come from three sources:

- the **Engagement Log**, **Space** filter: announced passes, image captures, received products, early warnings, GNSS and satellite link status of your drones and ships, anti-satellite shots;
- the **AI Decisions** window (readable in Ares mode during the match, then in the debrief): stealth, image requests, jammers, counter-battery, and anti-satellite fire by the AI;
- the **unit data card** (“GNSS” and “Satellite Link” states) and the **Space Product** window.

### 7.0.6 Where to See Space

- **Display › Space (satellites)**: the satellite layer, their ground tracks, and footprints; the map switches to a globe view (7.1).
- **Windows › Space (satellites)**: the Space window, with a **Satellites** tab (pass timeline, list, counter-space) and an **Intelligence** tab (requests and products).
- **Display › Jamming (GNSS and satellites)**: known jamming zones and the navigation status of your drones and ships (7.4).
- **Help › Space and satellites…**: built-in summary help.

### 7.0.7 What is Not Simulated

:::fiche General Limitations of the Space Domain
**Trigger**: N/A.
**What the unit does**: N/A.
**Values**: N/A.
**Adjustment**: N/A.
**AI**: Same limitations apply to the AI.
**Log**: None.
**Limitations**:
- satellites do not maneuver: no orbit changes, no station-keeping, no satellites launched during a match;
- no failures, no end-of-life, no atmospheric re-entry during a standard match;
- large commercial constellations are not simulated satellite-by-satellite: Starlink, for example, is assumed to cover globally (7.4);
- a destroyed satellite leaves no debris (7.5);
- no space weather (solar flares, ionospheric disturbances);
- “passes over the theater” are calculated for a single **reference point** of the theater (7.1), not for each individual unit; the Space window can only display, for information, the passes over the zone of one of your objectives (7.1.4).
:::
