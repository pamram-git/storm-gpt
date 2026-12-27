## 7.4 Satellite Communications and Navigation

Two families of satellites see nothing and hear nothing from the enemy, but your forces depend on them: **communications** satellites, which link large ships, command posts, and long-endurance drones to their network, and **navigation** satellites (GNSS), which provide position to drones, ships, and guided weapons. Both can be jammed, and this jamming affects everyone within range, including the jamming faction itself.

STORM handles these two types of jamming as a **simplified approximation**, not a radio-electromagnetic simulation: an intensity from 0 to 1 that decreases with distance, and thresholds.

### 7.4.1 The Jamming Curve

All jammers in this subsection, and all scenario jamming zones, follow the same curve:

| Distance to jammer | Intensity |
|---|---|
| up to 1/3 of max radius | 1 (full effect) |
| from 1/3 to max radius | drops linearly from 1 to 0 |
| beyond max radius | 0 |

A receiver is **lost** (terminal cut off, drone or ship without position) as soon as intensity reaches **0.5**, i.e., up to **two-thirds** of the max radius. Guided weapons, however, are degraded progressively (7.4.5). When multiple sources overlap, the strongest counts. Active sources are checked every 10 s.

### 7.4.2 Communications Satellites

Military comms satellites in the database include WGS, Skynet 5, Sicral 2, and Syracuse 4 for the blue faction, Blagovest and Meridian for the red faction. Allies pool their satellites: a blue terminal uses any blue-faction satellite.

:::fiche Military Satellite Terminal Coverage
**Trigger**: Automatic, for any unit carrying a military satellite terminal (large ships, command posts, long-endurance drones...).
**What the unit does**: The terminal links its unit to the faction's network as long as:
- a military communications satellite from its faction is at more than **10°** above the horizon;
- that satellite is not neutralized by enemy jamming (7.4.3);
- the terminal itself is not within the effective radius of a jammer (7.4.1).
Outside coverage, the unit loses this means but keeps others (radio).
**Values**: Minimum elevation 10°; coverage recalculated every minute on a 2° grid around the theater reference point (STORM assumptions).
**Adjustment**: Automatic. A faction **with no** military comms satellites in the scenario retains permanent coverage (its assets simply weren't included); nearby jammers still cut its terminals.
**AI**: Same rules.
**Log**: Unit data card shows **Satellite Link**: “established”, “cut off (out of coverage or jammed)” or “cut off, returning” (drone returning, 7.4.4).
**Limits**: Coverage is evaluated at the center of a 2° grid cell, not the terminal's exact position; the grid extends 8° latitude and 12° longitude around the reference point; border cells apply beyond that. No bandwidth or satellite saturation. Geostationary satellites lack coverage near the poles; over the Baltic, coverage is permanent.
:::

:::fiche Starlink Option
**Trigger**: Scenario option (editor, General tab), disabled by default.
**What the unit does**: 
- **option disabled**: All Starlink terminals function, everywhere and always; they cannot be jammed;
- **option enabled**: Only **blue faction** Starlink terminals function. Those of other factions are removed on load: a red drone depending on it reverts to its operator's radio link. Remaining blue terminals can be cut by a satellite link jammer (7.4.3).
**Values**: Assumed total coverage: constellation is not simulated satellite-by-satellite.
**Adjustment**: Scenario editor, General tab; `[space]` block key `starlink`.
**AI**: Same rules.
**Log**: None specific; see satellite-piloted drones (7.4.4).
**Limits**: No geographic cutoff, no saturation or usage restrictions by the operator.
:::

### 7.4.3 Jamming Satellite Links

:::fiche Satellite Link Jammer
**Trigger**: You turn on a unit's satellite link jammer (e.g., Russian Tirada-2S in the database, 25 km range), or the scenario places a **zone** of satellite jamming.
**What the unit does**: 
1. All military satellite terminals, and with Starlink option enabled, all Starlink terminals within the effective radius of the jammer or zone lose their link, **regardless of faction**;
2. If its side's “space weapons” rule allows at least reversible weapons, each **unit-based** jammer (not a zone) additionally neutralizes **one satellite**: the highest military communications satellite from another faction in its sky, provided it's >10°. No further terminals use that satellite: those without another friendly satellite in view lose the link, **even far from the jammer**;
3. Turned on during a hostile image capture scene, the same jammer can also spoil that view (7.5.4);
4. When on, it **radiates**: enemy electronic intelligence satellites can locate it (7.2.6).
**Values**: Radius: database data; curve and threshold from 7.4.1; one satellite neutralized per unit jammer (STORM assumptions).
**Adjustment**: **Jamming** line on unit data card (Tactic tab); a unit carrying several families of jammers (satellite link, GNSS, dazzling laser…) has an overall button and one button per family (8.2.1). Zones: `[[space.satcom_zone]]` block in scenario file (`name`, `center = [lat, lon]`, `radius_km`).
**AI**: AI turns jammers on against threats and off for its own drones (7.6.5).
**Log**: None for the jammer itself; drone cut-offs are logged (7.4.4).
**Limits**: You cannot choose which satellite is neutralized. The jammer has no effect on early warning or navigation satellites.
:::

:::attention
A satellite link jammer turned on near your own ships or command post cuts their link too. Check the **Display › Jamming (GNSS and satellites)** layer before pressing the button.
:::

### 7.4.4 Satellite-Piloted Drones

:::fiche Drone Deprived of Satellite Link
**Trigger**: A satellite-piloted drone (MQ-9 via military link, Magura via Starlink, etc.) loses its link: out of coverage, satellite neutralized, or terminal jammed.
**What the unit does**: 
1. Link cut for less than **2 minutes** then restored: drone continues as if nothing happened;
2. Link cut for **2 minutes**: it leaves its mission and returns to its base, or if none, to its starting point at max speed;
3. Link restored **within 2 minutes** during return: it resumes its mission, or previous task;
4. Cut a **second time**: upon new link restoration, it aborts and continues returning.
**Values**: 2 min cutoff before return, 2 min link required to resume; abort on second cutoff (STORM assumptions). Checks every 10 s.
**Adjustment**: Automatic.
**AI**: AI does not send drones on mission if deprived of link or returning due to link loss (7.6.6).
**Log** (Space filter):
- “{0}: satellite link cut off”;
- “{0}: satellite link cut off for 2 min, returning”;
- “{0}: satellite link restored”;
- “{0}: link restored, but cut twice: mission aborted, returning”.
**Limits**: No pre-programmed autonomous flight: a drone deprived of link never continues its mission alone. Map surrounds your non-linked drones with a purple ring.
:::

### 7.4.5 Satellite Navigation (GNSS)

Each faction uses its own constellations: in Baltic scenarios, GPS and Galileo for blue, GLONASS for red.

:::fiche Baseline Navigation Quality
**Trigger**: Automatic, every simulated minute.
**What the unit does**: STORM counts, for each faction and in each 2° grid cell around the reference point, navigation satellites from that faction at more than 10° above the horizon. Quality is:
- **good** with 6+ satellites;
- **medium** with 4 or 5 (reduced accuracy);
- **poor** with fewer than 4: no position, inertial navigation only.
**Values**: Thresholds 6 and 4 satellites; 2° cells; 10° elevation; recalculation every minute (STORM assumptions).
**Adjustment**: Automatic.
**AI**: Same rules.
**Log**: Unit data card shows **GNSS** status for drones, ships, and units under jamming; jamming layer colors medium-quality cells orange for your faction, poor-quality cells red.
**Limits**: No terrain/building masking, no multipath, no ionospheric effects. Medium quality doesn't hinder drone or ship navigation; it slightly degrades guided weapons (see guided weapon data card below).
:::

:::fiche GNSS Jammer
**Trigger**: You turn on a unit's GNSS jammer (R-330Zh or Pole-21 in the database, etc.), or the scenario contains a GNSS jamming zone.
**What the unit does**: The jammer disrupts **all receivers in its zone, from all factions**, including its own. It has two max radii: one larger for **in-flight** receivers (aircraft, drones, munitions), another for **ground/sea** receivers. A turned-on jammer **emits**: hostile listening sensors, ground and space-based (7.2.6), can detect it.
**Values**: Radii and power: database data; curve from 7.4.1. Jammers are off at start of match.
**Adjustment**: **Jamming** line on unit data card (Tactic tab; one button per family when the unit carries several). Zones: Kaliningrad baseline jamming (scenario option, no spoofing, editor General tab) and author-drawn zones (scenario file `[[space.gnss_zone]]` block).
**AI**: AI turns GNSS jammers on when hostile contacts approach and off for its own drones and strikes (7.6.5).
**Log**: None for the jammer itself.
**Limits**: No frequency band separation per constellation: a jammer disrupts GPS, Galileo, and GLONASS equally. No anti-jam antennas on drones/ships.
:::

:::fiche Satellite-Guided Weapon Under Jamming
**Trigger**: A satellite-guided weapon (JDAM, GMLRS, Excalibur…) flies toward a ground or sea target while its navigation is degraded.
**What the unit does**: **Degradation**, from 0 to 1, is the higher of two values: jamming intensity at the aimed point (“in-flight” radius) and baseline quality effect (1 without position, 0.25 medium quality, 0 good quality). It is reduced by a quarter per point of weapon **resistance** (0–3; weapons with terrain-lookup have it). Weapon accuracy slides from published accuracy toward its INS accuracy, which deteriorates with flight duration: 30 m circular error probable for 100 s flight, proportionally, never better than published accuracy.
Under **spoofing** (7.4.6), the weapon additionally targets a false point, offset by a random fraction of the spoofer's offset, also reduced by a quarter per resistance point.
**Values**: 30 m for 100 s flight (public JDAM data card: 5 m with GPS, 30 m INS-only for flights <100 s); 5 m default for weapons not publishing accuracy; quarter reduction per resistance point (STORM assumptions). Example: fully jammed JDAM after 60 s flight goes from 5 m to 18 m; half-jammed, 11.5 m.
**Adjustment**: Automatic.
**AI**: AI reinforces with aircraft a strike in full-jamming zones if its aircraft carry such weapons (7.6.6).
**Log**: None specific; hits and misses appear in Engagement Log.
**Limits**: Resistance is a global weapon rating; adaptive pattern antennas or detailed image-lookup are not modeled.
:::

:::fiche Drift of Positionless Drones and Ships
**Trigger**: Degradation (jamming + baseline quality) at the location of a drone (“in-flight” radius) or surface ship (“ground” radius) reaches **0.5**.
**What the unit does**: The unit switches to **inertial navigation** and drifts: every 10 s, it is moved by **1%** of distance traveled, always in the same direction (unique to each unit), proportional to degradation. Back under satellites, it resumes its route automatically.
**Values**: Threshold 0.5; drift of 1% of distance traveled, identical for all drones/ships (STORM assumptions).
**Adjustment**: Automatic.
**AI**: Same rules; AI does not send drones on mission over known jammed areas (7.6.6).
**Log** (Space filter): “{0}: no satellite position, inertial navigation”; “{0}: satellite position regained”. Map surrounds your positionless drones/ships with an orange ring.
**Limits**: Piloted aircraft, ground units, and submarines do not drift. No model-specific INS.
:::

### 7.4.6 Spoofing

:::fiche GNSS Spoofing
**Trigger**: A drone or ship enters the effective radius (intensity ≥0.5) of a source that **spoofs** (Pole-21 in database, etc.).
**What the unit does**: The unit believes its position is correct and is drawn off course at 10% of its speed, in a direction set once per source, up to the source's maximum offset. Every minute, its operator or crew can notice: the unit announces a **doubtful position** and switches to inertial navigation (7.4.5).
**Values**: 10% speed; max offset: database data; chance to notice 20% per minute for drone, 50% for ship (which has a secondary position source: navigational radar) (STORM assumptions).
**Adjustment**: Automatic. Kaliningrad baseline jamming does not spoof.
**AI**: Same rules.
**Log** (Space filter): “{0}: doubtful position (GNSS spoofing detected), inertial navigation”. Map surrounds your units in doubtful position with a red ring.
**Limits**: Until spoofing is detected, nothing signals to you that the unit is drifting. A spoofed weapon never notices.
:::

### 7.4.7 On the Map

The **Display › Jamming (GNSS and satellites)** layer shows:

- known GNSS jamming zones: full effect (dark), ground radius (light), in-flight radius (dashed); in blue your jammers, in red enemy-detected jammers, in purple scenario zones;
- satellite jamming zones (purple outline);
- degraded navigation quality cells for your faction (orange: medium, red: poor);
- an orange ring around your drones and ships without satellite position, red for doubtful position, purple around your non-linked drones.
