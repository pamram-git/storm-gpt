## 5.3 Optics and infrared

The eye, binoculars, day sights, targeting pods and thermal cameras radiate nothing: they see without giving themselves away. They give a precise position and, at close range, the exact type of the target. On the other hand, they depend on light (for the visible), on visibility, on cloud and on the heat of targets (for infrared). STORM handles all these sensors with a single model: **reference ranges** specific to the target, corrected by **physical factors**.

### 5.3.1 Reference ranges

Each target carries, for each of the four aspects (front, side, rear, top), four ranges measured **by day, in clear weather, with the naked eye**:

- visual **detection** range and visual **classification** range;
- infrared detection range and infrared classification range.

| Target | Visual detection | Classification | Origin |
|---|---|---|---|
| Equipment of the rebuilt database | height ÷ 2 minutes of arc (Johnson criterion: one cycle resolved across the critical dimension, at normal visual acuity) | a quarter of detection | estimate |
| Land vehicle | 600 m per size class | 30 % of detection | estimate |
| Aircraft without data | 7 km front and rear, 14 km side, 18 km top | 3 / 7 / 3 / 9 km | STORM assumption |
| Ship without data | 15 km front and rear, 25 km side, 30 km top | 6 / 10 / 6 / 11 km | STORM assumption |

Example of the Johnson criterion: a helicopter 4.5 m high is detectable with the naked eye at about 7.7 km, classified at about 2 km; a ship 30 m high, at about 50 km (but the horizon intervenes well before, 5.1.4). Land vehicles with a combat card take the size class rule (next line) instead of the Johnson criterion.

**Magnification.** A magnifying instrument (binoculars, sight, camera) multiplies these ranges by the **square root of its magnification**: one magnification for detection, another for classification.

| Land vehicle sensor | Magnification (detection / classification) | Maximum range |
|---|---|---|
| Naked eye (every crew) | 1 / 1 | 6 km |
| Day sight (armed vehicle) | 8 / 12 | 8 km |
| 1st generation thermal camera | 6 / 10 | 10 km |
| 2nd generation thermal camera | 8 / 14 | 10 km |
| 3rd generation thermal camera | 10 / 18 | 10 km |

A **targeting pod** has a magnification computed from its narrow field of view and the number of pixels of its detector (so that it discerns a target as finely as the eye at its own range, again according to the Johnson criteria); it only looks towards the ground and the sea, sweeps every 10 s and reaches 40 km in slant range.

**Slant range.** Optical sensors use the real three-dimensional distance: an aircraft at 9,000 m altitude sees a tank 3 km ahead of it at more than 9 km, not at 3 km.

### 5.3.2 From factor to probability

The reference range of the aspect presented is multiplied by the magnification, the light and the signature of the moment, then bounded by visibility (5.3.4). On the detection range so obtained, noted R_d:

| Distance | Probability per look |
|---|---|
| up to ½ R_d | certainty |
| ¾ R_d | ≈ 64 % |
| R_d | 10 % |
| beyond R_d | nothing |

If the target is **closer than the classification range** (corrected in the same way), it is **identified** (its exact type is known); otherwise, it is **classified** (its domain is known).

:::fiche Optical observation
**Trigger**: at each look of a visual or infrared sensor (every 2 s for vehicle sensors, according to the database for the others), against each target of a domain it sees, within its maximum range (30 km if the database does not publish one), above the horizon.
**What the unit does**: it computes the detection and classification range of the moment, draws at random, and obtains a precise **position** if terrain, smoke and cloud do not mask it.
**Values**: see 5.3.1 to 5.3.6; position error of vehicle sights: 100 m, 5 m with a laser rangefinder, 200 m with the naked eye, plus 0.1° of angular accuracy.
**Setting**: none; optical sensors work in all emission postures.
**AI**: identical.
**Log**: none; Sensors column: “visual” or “IR”.
**Limits**: no contrast or background (an aircraft against the sea and against the sky is seen the same way); no limited field of view nor search by sectors: the sensor looks everywhere each time; no dazzle by the sun.
:::

### 5.3.3 Light: sun and moon

The **visible** depends on the illuminance at the sensor's location, computed from the real position of the Sun and the Moon at the date and time of the scenario:

- **Sun above the horizon**: direct and diffuse illuminance model, more than 10,000 lux once the sun is about ten degrees up;
- **twilight**: decrease in steps, about 400 lux at sunset, 3.4 lux at the end of civil twilight (−6°), 0.008 lux at the end of nautical twilight (−12°), almost nothing beyond −18°;
- **Moon**: up to 0.27 lux at full moon high in the sky, in proportion to the illuminated fraction of the disc and to its height;
- **night sky background**: 0.0005 lux;
- **cloud**: illuminance is multiplied by 1 − 0.9 × (cover)^3.4: a half-overcast sky removes almost nothing, an overcast sky lets only 10 % through.

Illuminance is converted into a **range factor**: 0.3 + 0.175 × log₁₀(lux), bounded between 0.05 and 1.

| Situation | Illuminance | Range factor |
|---|---|---|
| Full daylight | ≥ 10,000 lux | 1 |
| Overcast day | ≈ 1,000 lux | 0.83 |
| Sunset | ≈ 400 lux | 0.75 |
| End of civil twilight | ≈ 3 lux | 0.39 |
| Full moon high | ≈ 0.27 lux | 0.20 |
| Quarter moon | ≈ 0.1 lux | 0.13 |
| Moonless night | < 0.01 lux | 0.05 |

**Thermal cameras do not need light**: their factor is always 1.

:::conseil
**The night belongs to thermal cameras.** On a moonless night, the naked eye can only see a tank at about a hundred metres; a 3rd generation thermal camera sees it out to its maximum range of 10 km, as in full daylight. A side equipped with thermal cameras has every interest in attacking at night. Check the sensor line of the unit card: “thermal camera gen. 1, 2 or 3”.
:::

### 5.3.4 Visibility and cloud

**Visibility.** The meteorological visibility at the middle of the path bounds the range. A visibility of 10 km or more in the scenario means “clear air” and counts as 40 km. A **thermal camera** sees **1.5 times further** than the visibility in haze or fog, but has no advantage in rain or snow.

The combination is not a simple minimum, but a smoothed minimum:

range = 1 / (R_lit⁻⁴ + visibility⁻⁴)^¼

When the lit range and the visibility are equal, the range is 84 % of each.

**Cloud.** A **thick** cloud layer (cover of 75 % or more) hides the target when the sensor and the target are on either side of the whole layer: one below its base, the other above its top. This applies to the visible as well as to infrared.

:::fiche Visibility and cloud
**Trigger**: at each optical look.
**What the unit does**: the range is reduced by the visibility at the middle of the path; detection is impossible through a thick layer.
**Values**: clear air 40 km (STORM assumption); ×1.5 for infrared outside precipitation (STORM assumption); thick layer: cover ≥ 75 % (STORM assumption).
**Setting**: scenario weather (zones, stages); consult the map's “Cloud and fog” layer.
**AI**: identical.
**Log**: none.
**Limits**: a sensor or target located **within** the cloud layer is not masked by it; cover of less than 75 % never masks; the illuminance used is that at the sensor's location (an aircraft above the clouds suffers the same reduction of light as on the ground).
:::

### 5.3.5 Thermal cameras and target heat

The reference infrared ranges are multiplied by a **heat factor** that depends on the state of the target: the range of a point source varies as the square root of its radiated intensity in the 3–5 µm band, computed with Planck's law. Each target is seen as two parts: hot parts, whose temperature changes with the power setting, and the rest, at ambient temperature.

**Aircraft.** Described in 2.5.7:

| Element | Rule |
|---|---|
| Hot parts and plume | 750 K at idle, 1,200 K at full dry power, 1,900 K with afterburner (larger plume) |
| Power setting | estimated by the square of the ratio between the speed and the maximum speed without afterburner |
| Skin | heated by speed: recovery temperature T × (1 + 0.164 M²) |
| Share of the hot parts | 30 % seen from the front, 90 % seen from the rear |
| Afterburner | range from the rear × 2.85 |

**Ships.**

| Element | Rule |
|---|---|
| Funnel gases | from 420 K at idle to 650 K at full power |
| Power | cube of the speed ratio (propeller law) |
| Shares | half funnel and plume, half hull at ambient temperature |
| Reference | database ranges valid at 20 % of power (about 60 % of maximum speed) |

**Land vehicles.**

| Element | Rule |
|---|---|
| Engine deck and exhaust | from 450 K at idle to 750 K at full load |
| Load | speed ratio |
| Share of the hot parts | 20 % seen from the front, 60 % seen from the rear (rear engine) |
| Reference | database ranges (1.3 times the visual ranges) valid at half load, driving on road |

Some resulting range factors:

| Target and state | Factor |
|---|---|
| Ship stationary | 0.85 |
| Ship at 60 % of its maximum speed | 1.0 |
| Ship at full speed | 2.2 |
| Vehicle stationary, seen from the front / rear | 0.91 / 0.70 |
| Vehicle at full speed, seen from the front / rear | 1.21 / 1.56 |
| Aircraft at half speed without afterburner, seen from the front / rear | ≈ 0.9 / ≈ 0.6 |

**The airframe of aircraft.** A thermal camera also sees an aircraft's **airframe** standing out against the cold sky, as far as the eye sees it against a clear sky. For an aircraft, the range of a thermal camera is therefore the greater of the two: that of the heat (engines and plume) and the visual reference range, without need of light. A missile's infrared seeker, on the other hand, only locks on to heat.

:::fiche Signature of ground targets
**Trigger**: at each optical or thermal look at a land vehicle.
**What the unit does**: the ranges are multiplied by a signature factor: ×1.5 if the target is moving (more than 1 m/s); ×0.6 if it is stationary under trees or among buildings; ×2 if it has fired in the last 10 seconds (cumulative).
**Values**: STORM assumptions above; for thermal cameras, the engine heat factor is added.
**Setting**: through your orders: stop your vehicles in woods, limit unnecessary firing, use smoke (a screen of 60 m radius for 2 min, which cuts the view of all ground units, thermal included).
**AI**: identical.
**Log**: none.
**Limits**: no camouflage nets nor thermal decoys; no solar heating of armour; smoke only obstructs views between two ground units.
:::

### 5.3.6 Seeing vehicles one by one

Optical and thermal sights separate each vehicle from its neighbours: when they see a column, each vehicle becomes a distinct contact (5.4.4). A ground surveillance radar, by contrast, may merge a tight column into a single contact.

### 5.3.7 Limits

- No contrast or background, no effect of the sun in the eyes.
- No field of view: an optical sensor looks all around itself at each look.
- The ranges of the rebuilt database rest solely on the height of the equipment; they take no account of colour or camouflage.
- Cloud only masks with thick layers and only when sensor and target are on either side.
- The moon gives no more light above the clouds; the illuminance is that at the sensor's location.
