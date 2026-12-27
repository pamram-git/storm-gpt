## 8.2 Electronic warfare

STORM simulates four families of jammers: **radar jammers** (noise), **communications jammers**, **satellite link jammers** and **GNSS jammers**. This subchapter gives their rules; GNSS jamming, which affects navigation and guided weapons, is detailed in 8.3. Passive detection of emissions, the defensive side of electronic warfare, is in chapter 5.2; decoys (chaff, infrared and towed decoys) in chapter 2.5.

### 8.2.1 Switching a jammer on

All of a unit's jammers start **off**. They are switched on and off with the “Jamming” line of the unit card, Tactic tab (“off — switch on” / “on — switch off”). A unit carrying several families of jammers has a general button (“all off — switch all on” / “on — switch all off”) and one button per family: radar jammer, communications jammer, GNSS jammer, satellite link jammer, dazzling laser. The order follows order delays (8.1).

**Dedicated jammers.** The database describes the jammers of electronic warfare platforms (the EA-37B Compass Call and its two jammers, radar and communications; the land systems Krasukha-4 against radars, Borisoglebsk-2 against HF, VHF and UHF communications, Murmansk-BN against short waves…) with their power, gain and band; when these values are not published, they are computed by a STORM model. A radar jammer is not a radar: it detects nothing. A communications jammer is recognised as such whatever its band.

| Family | Who is hampered | Your side too? |
|---|---|---|
| Radar jammer | enemy radars | no |
| Communications jammer | enemy links in its band | no |
| Satellite link jammer | **all** nearby satellite terminals, and one enemy satellite if the “space weapons” rule allows it | **yes** |
| GNSS jammer | **all** navigation receivers in its zone | **yes** |

Every jammer switched on is an **emitter**: a radar jammer is heard by all enemy emission detectors; a communications or GNSS jammer by those that intercept communications (5.2.1); a satellite link jammer only by electronic intelligence satellites (7.2.6). All of them are also heard by those satellites.

### 8.2.2 Radar jamming

A radar jammer emits noise. Its useful power is the **effective radiated power that falls within the radar receiver's band** (1 MHz): a jammer spreading 100 W over 100 MHz puts only one watt in a radar's band (multiplied by its antenna gain). The radar, for its part, benefits on its own echo from a **processing gain** of 30 dB that the noise does not share. The full formula is given in 5.1.9.

:::fiche Self-protection jamming
**Trigger**: radar jammer switched on aboard the target itself.
**What the unit does**: each enemy radar looking at it has its signal-to-noise ratio replaced by signal to (noise + jamming), the jamming entering through the main lobe. As it closes in, the radar eventually burns through the jamming: the jamming-to-signal ratio decreases as the square of the distance.
**Values**: power, gain and bandwidth of the jammer (database values); radar receiver band 1 MHz; processing gain 30 dB (STORM assumptions). Example from 5.1.9: 10 W in band bring the range of a 100 kW radar against a 5 m² target down to 50 %, at about 20 km.
**Setting**: “Jamming” button.
**AI**: the AI switches a unit's radar jammer on when an enemy aircraft or ship is within 100 km, and off otherwise (“Radar jammer switched on: enemy aircraft or ship within 100 km.”); it leaves to their mission the jammers of an escort that jams or of an electronic support.
**Log**: unit card: “Jamming: on”.
**Limits**: noise jamming only (no deception, false targets or range-gate pull-off); a jammer hampers all radars whatever their frequency; no power or sector management.
:::

:::fiche Escort jamming
**Trigger**: radar jammer switched on aboard a unit other than the target, above the radar's horizon.
**What the unit does**: the jamming enters through the radar's main lobe if the jammer is within 2° of the target as seen from the radar, otherwise through the sidelobes, 30 dB lower. It protects all friendly units watched by that radar, all the better as the jammer is close to their direction and to the radar.
**Values**: main lobe half-width 2°, sidelobes −30 dB (STORM assumptions).
**Setting**: “Jamming” button of the escort aircraft or ship; place it on the axis between the enemy radar and your strike aircraft.
**AI**: as above.
**Log**: none.
**Limits**: the jammer's direction counts, not its altitude; a jammer below the radar's horizon does not hamper it.
:::

An escort mission can also switch its aircraft's jammers on and off by itself according to where the escorted package is ("Escort jamming", 2.4.6).

**Missiles against the jammer.** A missile with a radar seeker (active, semi-active) targeting a unit whose jammer is on switches to **home-on-jam**: it measures only angles and its guidance noise is doubled. Jamming therefore hampers the missile, but does not stop it arriving. A jammer switched on does not attract anti-radiation missiles, which lock only onto radars.

**Detected munitions.** Jammed radars also see enemy munitions less well (5.1.8): the same computation applies.

### 8.2.3 Communications jamming

At each network recomputation, STORM evaluates for each link the jamming power received:

J = Σ ERP / d² of the enemy jammers switched on, whose band overlaps that of the means, and which are within the unit's radio horizon

The **jamming margin** of a link of length d is:

margin = J × d² / (P × G)

where P is the power of the weaker transmitter of the two ends (50 W for a radio, 200 W for a data link, 400 W for an HF set, 1 W for an FPV drone's radio) and G the processing gain of the means (20 dB if it is “jam-resistant”: frequency hopping, spread spectrum; 1 otherwise). The stronger jamming of the two ends is kept.

| Margin | Effect on the link |
|---|---|
| < 0.1 | none |
| 0.1 to 1 | **degraded**: one quality level lower (never below “general position”), delay doubled |
| ≥ 1 | **cut** |

**Radio-steered drones.** A drone steered by its operator's radio or FPV radio whose link is cut by jamming follows the lost-link procedure (2.1.4): it holds its position for 5 min, then returns to its base or to the point it was put to work from; it takes up its last order again if the link comes back.

**HF set.** A unit's HF link to the central node is evaluated as a 300 km link: a powerful HF jammer above the horizon cuts it.

**Satellite links.** They are not hampered by communications jammers, only by satellite link jammers (8.2.4).

**Optical fibre.** Neither jammed nor intercepted.

:::fiche Communications jamming
**Trigger**: communications jammer switched on; effect at each network recomputation (every 5 s, or within the second after switching on).
**What the unit does**: enemy links in its band and below its horizon are degraded or cut according to their margin. A long link is more fragile than a short one (the margin grows as the square of the length).
**Values**: effective radiated power and band of the jammer (database values; without a published band, all bands); antenna height of a land jammer 15 m (telescopic mast); thresholds 0.1 and 1; 20 dB gain of a resistant means (STORM assumptions).
**Setting**: “Jamming” button. The “Communication networks” layer shows known jammers and the links that hold.
**AI**: the AI switches a unit's communications jammer on when an enemy surface or land force is within 30 km, and off otherwise (“Communications jammer switched on: enemy force within 30 km.”); it leaves to its mission that of an electronic support aircraft.
**Log**: none; cut links disappear from the layer, isolated units are marked “isolated” on their card.
**Limits**: transmitter power is a STORM assumption per type of means; jamming does not take into account relief between the jammer and the unit; no jamming of weapon links.
:::

### 8.2.4 Satellite link jamming

This jamming exists only if the **space domain** is enabled. Active sources (jammers switched on and jamming zones drawn in the scenario) are surveyed every 10 s.

| Rule | Value |
|---|---|
| Intensity on a terminal | full up to one third of the jammer's radius, then linear decrease to zero at the radius |
| Terminal cut | intensity of 0.5 or more |
| Who is affected | **all** terminals in the zone, of all sides |
| Satellite neutralised | if its side's “space weapons” rule is at least “Reversible” (7.5.1), each jammer (not a zone) also neutralises the military communications satellite of another side highest in its sky (above 10°): no terminal goes through it any more |
| Starlink terminals | jammable only with the scenario's Starlink option |

With full intensity up to one third of the radius and a cut at 0.5, **a terminal is cut up to two thirds of the jammer's radius**.

:::fiche Satellite-steered drone without a link
**Trigger**: a satellite-steered drone (Starlink or military satellite) whose link is cut (jamming, out of coverage, satellite neutralised).
**What the unit does**: it continues its task for 2 minutes. If the link does not return, it leaves its mission and returns to its base (or to its starting point, failing a base). If the link returns and holds for 2 minutes, it resumes its task and its mission. At the **second** cut that sends it home, it abandons its mission and continues its return.
**Values**: 2 min of cut before returning, 2 min of link before resuming (STORM assumptions).
**Setting**: none; keep your satellite-steered drones out of known jamming zones (“Jamming (GNSS and satellites)” layer: violet outline, violet ring around a unit whose link is cut).
**AI**: identical.
**Log**: “{drone}: satellite link cut”; “{drone}: satellite link cut for 2 min, returning”; “{drone}: satellite link back”; “{drone}: link back, but cut twice: mission given up, returning”. Unit card: “Satellite link: up”, “cut (out of coverage or jammed)”, “cut, returning”.
**Limits**: no degraded control or autonomous navigation to the objective; the drone does not try to leave the jammed zone other than by returning.
:::

:::fiche Satellite link jammer (AI)
**Trigger**: each AI commander cycle, for each reachable unit carrying a satellite link jammer.
**What the unit does**: the AI switches it on as long as an enemy contact is known within 1.5 times its radius, and switches it off when there is none left. It leaves it off while its own satellite-steered drones operate within its radius, unless there is an airborne threat. With the geopolitics module, it does not switch it on below escalation level 2. A unit that also carries a GNSS jammer has one switch per family: each jammer follows its own rule.
**Values**: 1.5 times the radius (STORM assumption).
**Setting**: not applicable.
**AI**: this is an AI behaviour.
**Log**: AI decisions window: “Satellite link jammer switched on: enemy contact within {km} km.”; “… switched off: no enemy contact within {km} km left (it would also hamper our terminals).”; “… switched off: our satellite-steered drones operate within {km} km.”
**Limits**: the AI reasons only on the contacts in its picture.
:::

### 8.2.5 Other electronic actions

- **GNSS jamming**: chapter 8.3.
- **Jamming of imaging satellites and laser dazzling**: they make enemy shots fail during a pass; they belong to space intelligence and counter-space.
- **Cyber operations** (network cut, command jamming, radar neutralisation): chapter on geopolitics; their effects on networks and orders are summarised in 8.0.9 and 8.1.5.

### 8.2.6 Limits

- Noise jamming only: no radar deception, false targets, repeaters or active decoys other than towed decoys (2.5).
- A radar jammer hampers all enemy radars, whatever their band; it is heard by detectors as an X-band emitter.
- No jamming of weapon guidance links or of fibre-optic FPV drone links.
- The AI switches each jammer on by its own rule: radar against an enemy aircraft or ship within 100 km, communications against an enemy force within 30 km, GNSS and satellite links as in 8.3 and 7.4.
- A unit carrying several jammers has one button per jammer on its card, plus one for all.
