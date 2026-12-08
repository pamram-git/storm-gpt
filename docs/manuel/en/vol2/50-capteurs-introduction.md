# Sensors and tactical picture

## 5.0 Overview

This chapter describes how STORM's units see, hear and intercept the enemy, and how these observations become your side's **tactical picture**: the list of contacts you see on the map and in the Contacts window, and on which your units and those of the AI decide to fire.

It follows the path of a piece of information: the sensor that detects (radar in 5.1, passive detection of emissions in 5.2, optics and infrared in 5.3), the fusion of detections into contacts (5.4), then the way you control what your own units radiate (5.5). Sonar, which obeys a physics of its own, is covered in chapter 3.3. The transport of detections from a unit to its side's picture, through the networks and with their delays, is covered in chapter 8.

### 5.0.1 Common principles

**The side knows only what it measures.** STORM never gives a side the true position of an enemy unit. Each detection is a **noisy measurement**: a position affected by error (radar, optics, active sonar) or a mere direction (radar warning receiver, passive sonar). The side's picture is reconstructed from these measurements alone; the association of a measurement with a contact does not know which object it comes from. Two aircraft in close formation may form a single contact, and a contact may switch from one object to another.

**The same physics for both sides.** The AI reads the same tactical picture as you, with the same confirmed contacts and the same errors. It does not see through the fog of war (see 5.4.7).

**One draw per sweep.** Each sensor sweeps at its own rate (database value: rotation period of a radar, for example; 1 s minimum). At each sweep, the engine computes for each target within range a **probability of detection** from the sensor's physics, then draws at random. The sweeps of the different sensors are spread over time: two radars with the same period do not sweep in the same second.

**Physical units.** Distances in metres, powers in watts and decibels, radar cross-sections in square metres. The interface converts according to your options.

### 5.0.2 What a sensor can see

Before any physics, four filters apply in this order:

1. **the target's domain**: each sensor sees only certain domains (air, surface, land; subsurface for sonar alone). An air surveillance radar does not see tanks; a targeting pod only looks towards the ground;
2. **the maximum range** of the sensor (database value): beyond it, nothing, whatever the target;
3. **the horizon**: except for sonar, the target must be above the radio or optical horizon (5.1.4);
4. **terrain masking**: the terrain and what covers it (forests, buildings) can hide the target. This costly test is only performed for a detection that the draw would have granted.

Never detected as units:
- a **submarine deeper than 2 m** by any sensor other than sonar;
- an **aircraft parked at its base**: it is part of the base and is not an air target.

A submarine deeper than 20 m uses only its sonars and its radar warning receiver (3.3.7). An aircraft on the ground detects nothing.

### 5.0.3 Quantities and their origin

As in the previous chapters, each figure quoted has one of three origins:

- **database value**: a published value specific to an item of equipment (range of a radar against a given target, peak power, rotation period, accuracy of a radar warning receiver, radar cross-section of an aircraft…);
- **estimate**: an unpublished quantity that STORM computes with a model from published data (visual detection range of an object from its height, infrared signature of an aircraft from its thrust, antenna gain from its diameter);
- **STORM assumption**: a common rule chosen for lack of a source (width of the Doppler notch, clutter losses, contact fusion thresholds).

When the database does not publish a characteristic of a sensor, STORM uses a **template by type** (airborne fire control radar, naval surveillance radar…); these templates are estimates, flagged as such in the sub-chapters.

### 5.0.4 How to read the cards

The cards in this chapter follow the volume's format: trigger, what the unit does, values, setting, AI, log, limits. Many sensor behaviours are **permanent** and write no log line: their effect can be read in the **Contacts** window, in a contact's tooltip on the map and on the **unit card** (sensor line, “Emissions” line).

### 5.0.5 Where to read the tactical picture

| Where | What you find there |
|---|---|
| **Map** | your side's confirmed contacts, their uncertainty area (legend “Contact uncertainty area”) and, for a contact without a position, its bearing (“Passive bearing (direction only)”) |
| **Contact tooltip** | “Contact C{n}”, the level (“detected”, “classified”, “identified”) and the type or domain, “hostile (no IFF reply)” where applicable, the error, the speed and heading, the sensors that saw it at the last sweep, “seen … ago” |
| **Contacts window** | sortable table: No., Type, Class, Speed · heading, Error, Sensors, Age (“live” if seen less than 5 s ago) |
| **Unit card** | the unit's sensors (on, off, emitting), the “Emissions” line and its four buttons, the inherited posture (“posture: {posture} ({level})”) |
| **Options › Display › Ranges shown** | range circles of weapons, sensors or both |

### 5.0.6 What this chapter does not cover

- **Sonar** and underwater acoustics: chapter 3.3.
- **The transport of detections** over the networks (delays, isolated units, radio silence): chapter 8.
- **Decoys** (chaff, infrared flares, towed decoys) and missile guidance: chapter 2.5.
- **Space intelligence** (imagery, electronic intelligence by satellite): its products arrive in their own window and do not enter the tactical picture.
- **Offensive electronic warfare** (jamming): chapter 8.2, with its effects on radar summarised in 5.1.9.
