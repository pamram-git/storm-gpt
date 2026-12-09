## 5.1 Radar

Radar is STORM's central sensor: it gives a position, sees far, by day as by night and through cloud. It has two weaknesses: it reveals itself to all the opponent's radar warning receivers (5.2), and it suffers from terrain, sea and ground clutter, rain, the Doppler notch and jamming. This sub-chapter describes each of these effects.

### 5.1.1 The radar equation

STORM does not solve the radar equation term by term from power and gain. It starts from a **reference range** specific to each radar: the distance at which it has **an even chance per sweep** of detecting a **5 m²** target seen head-on. This range is:

- a **database value** when the manufacturer publishes a range against a declared target (it is then scaled to 5 m²);
- otherwise an **estimate**: for the radars of the rebuilt database, the published maximum range itself; for the others, 0.565 times the maximum range (median of the radars for which both figures are published).

Everything else is physics. The signal-to-noise ratio varies with the fourth power of the distance and in proportion to the target's radar cross-section (RCS):

S/N = S/N₅₀ × (R₅₀ / R)⁴ × (σ / 5 m²) × losses

where S/N₅₀ ≈ 18.9 (12.8 dB) is the ratio that gives 50 % detection at a false alarm probability of 10⁻⁶. Direct consequence: **range varies with the fourth root of the RCS**.

| Target RCS | Relative range (at 50 %) | Order-of-magnitude example |
|---|---|---|
| 0.01 m² | 0.21 | stealthy cruise missile |
| 0.1 m² | 0.38 | anti-ship missile |
| 1 m² | 0.67 | modern fighter head-on |
| 5 m² | 1 | reference target |
| 100 m² | 2.1 | transport aircraft |
| 1,000 m² | 3.8 | warship |

**RCS by aspect.** The database gives, when they are published, four values: front, side, rear, top. STORM interpolates linearly between front, side and rear according to the angle at which the radar sees the target, then blends in the top value according to the square of the sine of the elevation angle (an airborne radar looking down at a ship sees more of the deck). Without a published value, STORM takes a typical RCS for the domain: 5 m² for an aircraft, 10 m² for a vehicle, 1,000 m² for a ship.

### 5.1.2 Target fluctuation

A real target scintillates: its RCS changes from one sweep to the next. STORM applies the **Swerling 1** model (slow fluctuation, from one sweep to the next), which gives the probability of detection per sweep:

P_d = P_fa^(1 / (1 + S/N)), with P_fa = 10⁻⁶

| Distance / reference range | Probability per sweep |
|---|---|
| 0.5 | 96 % |
| 0.7 | 84 % |
| 0.8 | 75 % |
| 0.9 | 63 % |
| 1.0 | 50 % |
| 1.1 | 37 % |
| 1.2 | 26 % |
| 1.5 | 5 % |
| 2.0 | 0.2 % |

There is therefore no sharp “detection range”: a radar often sees a target a little beyond its reference range, and sometimes misses it well within it. For a contact to appear on your map, **three detections** are needed (5.4.2): at 1.2 times the reference range and one sweep every 10 s, allow several minutes.

:::fiche Radar detection
**Trigger**: at each sweep of a radar that is on, for each enemy target of a domain it sees, within its maximum range, above the horizon.
**What the unit does**: it computes the RCS seen at the current angle, the losses (rain, clutter), the jamming, then the probability of detection, and draws at random. A successful detection not masked by terrain gives a **position** (with its altitude), affected by an error.
**Values**: reference range (database value or estimate); maximum range (database value); sweep period (database value, otherwise template: 1 s for a multifunction radar, 2 s for an airborne radar, 4 s for a surveillance radar, 6 s for an acquisition radar, 10 s for a long-range early warning radar); position error: half of (range accuracy + distance × angular accuracy), at least 5 m per axis; template: 30 m and 0.25°.
**Setting**: the unit's emission posture (5.5). A radar that is off detects nothing.
**AI**: identical.
**Log**: no line; the contact appears in the Contacts window with “radar” in the Sensors column.
**Limits**: no radar saturation (unlimited number of tracks); no false alarms displayed (the 10⁻⁶ threshold only serves for the shape of the curve); no range resolution: two aircraft in close formation make a single echo (5.4).
:::

### 5.1.3 Radars and domains

The domain a radar sees depends on its role (database value):

| Radar type | Sees |
|---|---|
| Land air surveillance (surface-to-air defence), acquisition | aircraft (and munitions in flight) |
| Naval surveillance, volume search, multifunction radar | aircraft and ships |
| Airborne fire control, airborne early warning | aircraft and ships (but see the Doppler notch, 5.1.7) |
| Airborne maritime radar | aircraft and ships |
| Surface radar (target designation) | ships |
| Battlefield surveillance, airborne ground surveillance | ships and vehicles |
| Radar with a published “ground moving target” mode | in addition: **moving** vehicles |
| Radar with a published synthetic aperture mapping mode | in addition: **stationary** vehicles (5.1.7) |

**Navigation radar.** STORM calls a navigation radar a surface radar with a range of at most 60 km, unable to see aircraft. It stays on in the “navigation” posture (5.5).

### 5.1.4 The horizon

Radar waves and light bend slightly with the atmosphere. STORM applies the classic 4/3 Earth rule:

horizon (m) ≈ 4,120 × (√h₁ + √h₂), heights in metres

The heights used are:

| Carrier or target | Height |
|---|---|
| Aircraft | its altitude (at least 10 m) |
| Surface ship | 15 m above the water (mast, superstructure) |
| Vehicle or installation on the ground | 3 m |
| Submarine surfaced or at shallow depth | like a ship |

| Configuration | Horizon |
|---|---|
| Ship against ship | ≈ 32 km |
| Ship against aircraft at 100 m | ≈ 57 km |
| Vehicle against vehicle (flat terrain) | ≈ 14 km |
| Vehicle against aircraft at 9,000 m | ≈ 400 km |
| Ship against aircraft at 10,000 m | ≈ 430 km |

:::conseil
**Fly low.** An aircraft at 30 m is only seen by a ship's radar at about 38 km; an anti-ship missile skimming the sea at 5 m, at about 25 km. In STORM, the horizon is often the real limit of a surface radar against a low target, well before its nominal range. Conversely, an airborne early warning radar placed at 9,000 m sees everything flying within a radius of several hundred kilometres.
:::

### 5.1.5 Terrain and vegetation

Beyond the horizon, **terrain** can mask the target. STORM traces the segment between the sensor and the target over the curved Earth and compares it with the ground raised by the height of what covers it (trees, buildings).

| Rule | Value |
|---|---|
| When the test is performed | one of the two ends below 3,000 m and path longer than 2 km |
| No test | between two points at sea (ship against ship, aircraft low over the water against ship); islands therefore do not mask |
| Sampling (general case) | one point every 3 km, between 4 and 24 points; points above 2,500 m ignored |
| Between two ground units | fine profile, one point every 30 m; the first and last 40 metres ignored (a vehicle at a wood edge sees out) |
| Woods between two ground units | the view passes through up to 100 m of woodland before being blocked; ground and buildings block immediately |
| Smoke | a smoke screen cuts the view between two ground units |

The positions used by this test are rounded to a grid of about 450 m for the general case (about 8 m between two ground units): the result is the same for two units very close together.

:::fiche Terrain masking
**Trigger**: a detection that the draw would grant, by a sensor other than sonar.
**What the unit does**: nothing in particular; if terrain or vegetation cuts the line of sight, the detection is lost for this sweep.
**Values**: see the table above; eye height of a vehicle 2.5 m; height of a ground target: published height of hull and turret, otherwise 2.2 m.
**Setting**: by the placement of your units. An aircraft following the terrain at low altitude (2.5.8) takes full advantage of this masking.
**AI**: identical.
**Log**: none.
**Limits**: terrain is sampled at wide intervals on long paths (a narrow ridge can pass between two points beyond 72 km); no radar diffraction beyond a crest; no multipath.
:::

### 5.1.6 Clutter and rain

**Sea clutter.** A radar **without Doppler processing** (ship radars, airborne maritime radars, surface radars) loses **1.5 dB per degree of sea state** against a ship, and against an aircraft flying below 100 m above the sea. The sea state is that of the middle of the path (computed from the wind, 3.0.3).

**Ground clutter.** A radar without Doppler processing loses **10 dB** against a vehicle on the ground.

**Rain.** Rain attenuates waves, all the more as the frequency is high. STORM applies a two-way attenuation of:

attenuation (dB) = 2 × 10⁻⁴ × f² (GHz) × intensity (mm/h) × distance (km)

computed with the rain at the middle of the path. Snow does not attenuate.

| Radar | Rain of 5 mm/h over 50 km | Effect on range |
|---|---|---|
| S band (3 GHz) | 0.45 dB | −3 % |
| X band (10 GHz) | 5 dB | −25 % |
| Ka band (35 GHz) | 61 dB | blind |

A loss of L dB reduces the range in the ratio 10^(−L/40): 6 dB costs about 30 % of range, 12 dB about half.

:::fiche Clutter and attenuation
**Trigger**: permanent, at each sweep.
**What the unit does**: the loss is added to the computation of the signal-to-noise ratio.
**Values**: 1.5 dB per degree of sea state (STORM assumption); 10 dB of ground clutter (STORM assumption); rain attenuation according to the formula above (estimate); radar frequency: database value, otherwise X band for an airborne fire control radar, S band for the others.
**Setting**: none.
**AI**: identical.
**Log**: none.
**Limits**: no evaporation duct or super-refraction over the sea; clutter depends neither on the angle of incidence nor on the radar's resolution; no rain echo (attenuation only).
:::

### 5.1.7 The Doppler notch

Radars with **Doppler processing** (airborne fire control and multimode radars, airborne early warning radars) eliminate clutter by keeping only echoes that have a radial velocity. They suffer neither sea clutter nor ground clutter, but have a **notch**: when they look down, they lose targets whose radial velocity is too low.

| Situation | Rule |
|---|---|
| Doppler radar more than 300 m above an aircraft | the aircraft is invisible if its radial velocity is below **25 m/s** (≈ 49 kt) |
| Doppler radar against a ship | no notch: sea-search mode, sea clutter and a 3 dB loss |
| Doppler radar with “ground moving target” mode, against a vehicle | invisible below **2 m/s** of radial velocity (walking pace) |
| Doppler radar looking horizontally or upwards | no notch against an aircraft |

Radial velocity is the component of the target's velocity along the line of sight. An aircraft flying perpendicular to the beam (“beaming”, 2.5.5) cancels it, as does a hovering helicopter.

**Synthetic aperture mapping.** A radar that has a published mapping mode makes an image of the ground **every 60 s**, ahead of the aircraft (in a sector of ±60° around its heading) and out to 50 km. Stationary vehicles in it are detected with a 10 dB loss. Outside these images, they remain in the notch.

:::attention
Against ships, an airborne Doppler radar switches to its **sea-search mode**: no notch, but the sea clutter of a radar without Doppler and a 3 dB loss. A fighter or an airborne early warning aircraft therefore sees ships, somewhat less well than a maritime patrol radar.
:::

:::fiche Doppler notch
**Trigger**: at each sweep of a radar with Doppler processing, against a surface or land target, or an air target when the radar is more than 300 m above it.
**What the unit does**: if the target's radial velocity is below the threshold, the probability of detection is zero for this sweep (except for a mapping image against a vehicle).
**Values**: 25 m/s (STORM assumption); 2 m/s for the “ground moving target” mode (estimate); height margin 300 m (STORM assumption); mapping: one image per 60 s, sector ±60°, 50 km, loss 10 dB (STORM assumptions).
**Setting**: by the relative altitude of your fighter (staying above the enemy exposes it to the notch, staying level or below avoids it).
**AI**: identical; the AI's crews practise beaming like yours (2.5.5).
**Log**: none.
**Limits**: the threshold depends neither on the carrier's speed nor on the elevation angle; no selectable radar mode (a multimode radar does not switch to maritime search mode).
:::

### 5.1.8 Detection of munitions and identification

**Munitions in flight.** Each radar that is on and sees aircraft also sees enemy munitions in flight over sea or land, within its range and below its horizon, with the munition's RCS (database value, otherwise 0.1 m²). A munition seen in the last 3 seconds is a **known threat** to the side: it is to this that defences and evasion reflexes react. A sea-skimming missile stays below the horizon for a long time; it only appears at the last moment.

**Non-cooperative target recognition (NCTR).** A radar for which the database publishes a non-cooperative identification mode **identifies the type** of an aircraft (and not just its domain) when two conditions are met: it sees it within 30° of its nose (the air intakes are visible) and within half of its detection range against it.

**IFF.** All radar carriers are deemed to interrogate the aircraft they track. STORM simulates neither civil traffic nor neutrals: a **confirmed** air contact, whose position is known and which has been seen by a radar in the last 10 seconds, is declared **hostile** if it does not reply. The tooltip shows “hostile (no IFF reply)”. This is enough to fire under weapons tight rules of engagement, without knowing the type.

:::fiche Identification by radar
**Trigger**: at each radar detection of an aircraft.
**What the unit does**: NCTR: if both conditions are met, the contact becomes “identified”. IFF: the contact is judged hostile at every instant as long as its radar position is less than 10 s old.
**Values**: half-angle 30° around the nose (beyond it, the engine modulation disappears: A. French's thesis, UCL, 2010), half the detection range (STORM assumption); IFF freshness 10 s, one turn of the slowest search radar of the database (STORM assumption).
**Setting**: none.
**AI**: identical.
**Log**: none; the tooltip and the Class column change.
**Limits**: all radars have an interrogator of the same range; no spoofed IFF mode nor transponder failure; NCTR takes account neither of altitude nor of the type of air intake.
:::

### 5.1.9 Jamming

A **noise jammer** that is on drowns the echo in noise. The engine replaces the signal-to-noise ratio with a signal-to-(noise + jamming) ratio:

J/S = ERP × G × 4π × R⁴ / (P_t × G_t × σ × R_j² × G_p)

where ERP is the jammer's effective radiated power in the receiver's band (1 MHz), R the distance to the target, R_j that to the jammer, P_t and G_t the radar's peak power and gain, σ the target's RCS and G_p the radar's processing gain (pulse compression, integration: 30 dB), which the noise does not share.

- **Self-protection**: the jammer is on the target; it enters through the main lobe.
- **Escort jamming**: the jammer is on another unit; it enters through the main lobe if it is within 2° of the target as seen from the radar, otherwise through the sidelobes (−30 dB). It must be above the radar's horizon.

**Burn-through range.** Since jamming decreases as 1/R² and the echo as 1/R⁴, the radar eventually “burns through” the jamming as it closes in. Example: a 100 kW, 33 dBi radar against a 5 m² target protected by a 100 W jammer with 10 dB of gain, spread over 100 MHz (10 W in the radar's band): the 50 % range falls to about **20 km**, whatever the radar's nominal range.

The detailed jamming rules (switching on, communications jamming, effects on missiles) are in chapter 8.2.

### 5.1.10 Limits

- No range or angle resolution: close targets merge (5.4).
- No selectable radar modes; no low probability of intercept for radars.
- No multipath, atmospheric ducts or diffraction.
- No false tracks nor electronic decoys (deception): only noise jamming is simulated.
- Stores carried do not change an aircraft's RCS.
