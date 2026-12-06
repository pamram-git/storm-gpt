# Appendix B. A complete annotated scenario: “Raid on Sevastopol”

This appendix reproduces in full a scenario built into STORM, “Raid on Sevastopol”, with comments that explain its choices. In a little over three hundred lines, it shows most of the tables of a scenario: header, end, space, weather, bases, routes, AI and initial intelligence, objectives of both sides, units in all four domains, battery, planned target, delayed missions and escort.

**The situation.** A March night in 2027, calm sea. Ukraine (blue, the player) launches a raid on the Russian naval group anchored off Sevastopol: ten Magura V5 surface drones in three groups, setting out from the west and the south to arrive together; two Bayraktar TB2s orbiting offshore; a battery of Neptune coastal missiles on the Kinburn Spit; at T+30, two Su-24Ms firing Storm Shadows at the fleet command post, escorted by two MiG-29s. Russia (red, AI) defends with a frigate, a patrol ship, two landing ships, an S-400 battery, a Pantsir, a Bastion, Su-30SMs, Ka-52s and helicopters for fighting surface drones.

To study it in the editor, open a copy of it: on the home screen, choose “Raid on Sevastopol”, then Edit a copy. Not all of the comments below appear in the delivered file.

## B.1 The file

```toml
[scenario]
name = "Raid sur Sébastopol"
description = "Mars 2027, de nuit : drones de surface Magura, Neptune et TB2 ukrainiens contre la flotte russe de Sébastopol (IA)"
start = "2027-03-10T00:30:00Z"
seed = 20270310

# End: three hours of night. No other condition: the raid is judged at dawn.
[end]
hours = 3

# Space: only the blue Starlink terminals work (the Magura link), and they can be jammed.
[space]
starlink = true

# Weather: clear March night, calm sea, light north-easterly wind.
[weather]
wind_from = 40
wind_kt = 6
cloud_cover = 0.3
cloud_base_m = 3500
cloud_top_m = 4500
visibility_km = 15
temperature_c = 6

# Russian bases in Crimea (Saky, Kacha, Belbek) and Ukrainian base at Kulbakino.
[[base]]
name = "Saky"
lat = 45.093
lon = 33.596
elevation_m = 11
[[base]]
name = "Katcha"
lat = 44.785
lon = 33.555
elevation_m = 30
[[base]]
name = "Koulbakino"
lat = 46.935
lon = 32.100
elevation_m = 50
[[base]]
name = "Belbek"
lat = 44.688
lon = 33.576
elevation_m = 100

# Routes: TB2 orbits, helicopter patrols, Russian fighter patrol.
[[route]]
name = "Orbite TB2 sud"
points = [[44.50, 32.75], [44.80, 32.75]]
[[route]]
name = "Orbite TB2 nord"
points = [[44.80, 32.95], [44.80, 33.10]]
[[route]]
name = "Patrouille Ka-29"
points = [[44.70, 33.00], [44.62, 33.28]]
[[route]]
name = "Patrouille Ka-27"
points = [[44.66, 33.05], [44.58, 32.90]]
[[route]]
name = "CAP Crimée"
points = [[45.25, 32.80], [44.85, 32.70]]

# The fleet is given to a cautious Russian AI: it keeps the scenario's rules of engagement.
[[ai]]
side = "red"
doctrine = "russie"
profile = "prudent"
difficulty = "veteran"
# What the fleet expects before the first contact: surface drones coming from the west.
[[ai.intel]]
lat = 44.60
lon = 32.40
domain = "surface"
count = 4
error_km = 30

# Blue objectives: sink the landing ships (value 10), strike the escort and the HQ (5 each).
[[objective]]
side = "blue"
name = "Couler les navires de débarquement"
kind = "detruire"
zone = { lat = 44.63, lon = 33.30, radius_km = 25 }
platforms = ["dbs:surface:ropucha"]
value = 10
[[objective]]
side = "blue"
name = "Frapper l'escorte"
kind = "detruire"
zone = { lat = 44.63, lon = 33.20, radius_km = 30 }
platforms = ["dbs:surface:admiral-grigorovich", "dbs:surface:project-22160"]
value = 5
[[objective]]
side = "blue"
name = "Frapper le poste de commandement"
kind = "detruire"
zone = { lat = 44.616, lon = 33.525, radius_km = 5 }
platforms = ["dbs:facility:command-bunker"]
value = 5
# Red objectives: protect the two Ropuchas (10), deny the sky over Sevastopol (3).
[[objective]]
side = "red"
name = "Protéger les navires de débarquement"
kind = "proteger"
units = ["Ropoucha 1", "Ropoucha 2"]
value = 10
[[objective]]
side = "red"
name = "Interdire le ciel de Sébastopol"
kind = "interdire"
zone = { lat = 44.65, lon = 33.45, radius_km = 40 }
domains = ["air"]
value = 3

# --- Red (AI): the fleet at anchor and the defence of Sevastopol ---------------------------
[[unit]]
name = "Admiral Essen"
platform = "dbs:surface:admiral-grigorovich"
side = "red"
lat = 44.660
lon = 33.200
goto = [44.66, 33.21]
speed_kt = 4
roe = "libres"
[[unit]]
name = "Sergueï Kotov"
platform = "dbs:surface:project-22160"
side = "red"
lat = 44.600
lon = 32.950
goto = [44.60, 32.96]
speed_kt = 4
roe = "libres"
[[unit]]
name = "Ropoucha"
platform = "dbs:surface:ropucha"
side = "red"
count = 2
lat = 44.630
lon = 33.300
goto = [44.63, 33.31]
speed_kt = 3
roe = "libres"
[[unit]]
name = "Triumf"
platform = "dbs:ground:s-400-tel"
side = "red"
lat = 44.660
lon = 33.560
roe = "libres"
[[unit]]
name = "Grave Stone"
platform = "dbs:ground:92n6e"
side = "red"
lat = 44.665
lon = 33.570
emcon = "radars"
# The S-400 battery links the Grave Stone radar to the launcher.
[[battery]]
name = "Batterie S-400"
members = ["Grave Stone", "Triumf"]
[[unit]]
name = "Pantsir"
platform = "dbs:ground:pantsir-s1"
side = "red"
lat = 44.610
lon = 33.480
roe = "libres"
emcon = "radars"
[[unit]]
name = "Bastion"
platform = "dbs:ground:k-340p"
side = "red"
lat = 44.720
lon = 33.600
roe = "libres"
[[unit]]
name = "PC de la flotte"
platform = "dbs:facility:command-bunker"
side = "red"
lat = 44.616
lon = 33.525
[[unit]]
name = "Helix"
platform = "dbs:aircraft:ka-29"
side = "red"
count = 2
base = "Katcha"
patrol = "Patrouille Ka-29"
alt_m = 150
roe = "libres"
[[unit]]
name = "Helix ASM"
platform = "dbs:aircraft:ka-27pl"
side = "red"
base = "Katcha"
patrol = "Patrouille Ka-27"
alt_m = 300
roe = "libres"
[[unit]]
name = "Flanker"
platform = "dbs:aircraft:su-30sm"
side = "red"
count = 2
base = "Saky"
patrol = "CAP Crimée"
alt_m = 7000
roe = "libres"
[[unit]]
name = "Alligator"
platform = "dbs:aircraft:ka-52"
side = "red"
count = 2
base = "Belbek"
alt_m = 150

# --- Blue (player): surface drones, aerial drones, coastal missiles, air strike -------
[[unit]]
name = "Magura sud"
platform = "dbs:surface:magura-v5"
side = "blue"
count = 3
lat = 44.560
lon = 32.450
goto = [44.60, 32.96]
speed_kt = 22
roe = "libres"
[[unit]]
name = "Magura nord"
platform = "dbs:surface:magura-v5"
side = "blue"
count = 3
lat = 44.700
lon = 32.500
goto = [44.68, 33.15]
speed_kt = 35
roe = "libres"
# The east group sets out 20 minutes later to arrive with the other two.
[[unit]]
name = "Magura est"
platform = "dbs:surface:magura-v5"
side = "blue"
count = 4
lat = 44.300
lon = 33.300
goto = [44.63, 33.31]
speed_kt = 30
delay_min = 20
roe = "libres"
[[unit]]
name = "Bayraktar sud"
platform = "dbs:aircraft:bayraktar-tb2"
side = "blue"
lat = 44.600
lon = 32.700
patrol = "Orbite TB2 sud"
alt_m = 3000
roe = "hold"
[[unit]]
name = "Bayraktar nord"
platform = "dbs:aircraft:bayraktar-tb2"
side = "blue"
lat = 44.800
lon = 32.000
patrol = "Orbite TB2 nord"
alt_m = 3000
roe = "hold"
[[unit]]
name = "Neptune"
platform = "dbs:ground:uspu-360"
side = "blue"
count = 2
lat = 46.530
lon = 31.580
roe = "libres"
[[unit]]
name = "Fencer"
platform = "dbs:aircraft:su-24m"
side = "blue"
count = 2
base = "Koulbakino"
alt_m = 300
stores = [{ weapon = "dbs:munition:storm-shadow", count = 2 }]
[[unit]]
name = "Fulcrum"
platform = "dbs:aircraft:mig-29"
side = "blue"
count = 2
base = "Koulbakino"
alt_m = 3000

# Planned target: the command post, located by intelligence before the raid.
[[planned_target]]
side = "blue"
units = ["PC de la flotte"]

# At T+30, two Su-24Ms fire Storm Shadows at the HQ, escorted by two MiG-29s.
[[mission]]
side = "blue"
name = "Frappe PC"
kind = "frappe"
domains = ["terre"]
zone = { lat = 44.616, lon = 33.525, radius_km = 10 }
units = ["Fencer 1", "Fencer 2"]
alt = 300
delay_min = 30
[[mission]]
side = "blue"
name = "Escorte frappe"
kind = "escorte"
lead = "Frappe PC"
units = ["Fulcrum 1", "Fulcrum 2"]
delay_min = 30
```

## B.2 Annotated reading

### B.2.1 Header, end, space, weather

The header uses the date as the seed (`seed = 20270310`), a habit of the built-in scenarios: it is easy to find again. The description fits on one line and announces the opponent (“(AI)”).

The end is a simple duration, `hours = 3`: a night raid is judged at dawn. No end on objectives, because the red side has a “deny” objective that is only decided at the end (10.4); no end on losses, which would stop the simulation at the first ship sunk if the threshold were low.

The `[space]` section contains only `starlink = true`: with space active, only the blue Starlink terminals work, which gives the Magura their link and exposes them to jamming. Without space (a player option), all terminals work: the scenario remains playable.

The weather is a clear March night: light north-easterly wind, cloud cover 0.3, visibility 15 km. The date and time (00:30 UTC, i.e. 03:30 Moscow time, which is in force in Sevastopol) give the night: thermal cameras and night-vision systems decide the detection of the drones.

### B.2.2 Bases and routes

Four bases: three Russian ones in Crimea, which serve as home bases for the helicopters and fighters, and Kulbakino for the Ukrainian Su-24Ms and MiG-29s. None has a stock: the simulation lasts three hours, nobody rearms. None has a facilities template: the raid does not target the bases.

The routes form two-point racetracks: TB2 orbits offshore, helicopter patrols in front of the roadstead, the Su-30SM fighter patrol to the north-west.

### B.2.3 The AI and its intelligence

The red side is given to an AI of Russian doctrine, **cautious** and **veteran**. Being cautious, it keeps the scenario's rules of engagement instead of switching to weapons free; here, the red units already have `roe = "libres"`, one by one. The initial intelligence tells it of four surface drones coming from the west, to within 30 km: it will turn its vigilance to the west, whereas the third group of Magura will come from the south.

### B.2.4 The objectives

The blue side has three “destroy” objectives, each limited to specific platforms by `platforms`: the landing ships (value 10), the escort (5), the command post (5). The red side has a “protect” objective for the two Ropuchas (10) and a “deny” objective for the sky over Sevastopol (3).

The values answer each other: 20 for blue, 13 for red, and the two main objectives (10 against 10) concern the same ships. The total of the values is 33: a margin of less than 3.3 points gives a draw, a margin of at least 16.5 points a decisive victory (10.5). Two extreme outcomes:

- blue sinks both Ropuchas but misses the escort and the HQ, and the sky remains denied: blue 10 − 5 − 5 = 0, red −10 + 3 = −7; blue wins by 7 points, without a decisive victory;
- blue sinks nothing: blue −20, red 10 + 3 = 13; red wins by 33 points, decisive victory.

For a decisive victory, blue must therefore sink the landing ships and at least one of the other two objectives.

### B.2.5 The red forces

The ships are **at anchor**: each ship has a destination 0.01° from its position and a speed of 3 to 4 kt, which keeps them in place, ready to manoeuvre. The S-400 battery links the Grave Stone radar (emissions “radars”) to the Triumf launcher: the launcher fires through the battery's fire control channels (5.7). The Pantsir switches on its radars from the start; the Bastion waits.

The fleet command post is a facility (`dbs:facility:command-bunker`): it does not move. It is not designated as the side's command post (no `[[command]]`): its destruction counts for the blue objective, without cutting red orders.

The helicopters leave Kacha on their patrols, at 150 and 300 m: the two Ka-29s and the Ka-27PL patrol in front of the roadstead against surface drones, the Ka-29s with their guns. The Su-30SMs patrol to the north-west. The two Ka-52s at Belbek have **no orders**: they are free for the AI, which will employ them according to what it sees.

### B.2.6 The blue forces

The ten Magura form three groups (`count = 3`, `3` and `4`), launched towards three points of the roadstead at different speeds (22, 35 and 30 kt) to arrive together; the east group sets out 20 minutes later (`delay_min = 20`) because it is closer. This manual setting, speed and delay, replaces for ships the time on target of air missions.

The two TB2s start **in flight** on their orbit (`lat`, `lon` and `patrol`, without a base): they do not need to take off and will not return; the editor flags it (“aircraft without a base”), deliberately. Their rules of engagement are hold (`roe = "hold"`): they observe and relay their picture, they do not fire.

The Neptunes (`dbs:ground:uspu-360`) wait on the Kinburn Spit, weapons free: they will fire at the ships that the blue tactical picture shows them, thanks to the TB2s.

The Su-24Ms carry two Storm Shadows each (`stores`), instead of their default allocation. They fly low (`alt_m = 300`); the escorting MiG-29s at 3,000 m.

### B.2.7 Planned target and missions

The fleet command post is a **planned target** of the blue side: it is known from the very first second as an identified contact, which allows the strike to target it without detecting it.

The “HQ strike” mission (strike, domain `terre`, 10 km zone on the post, altitude 300 m) is given to the two Su-24Ms after 30 minutes (`delay_min = 30`): until then they wait on the ground at Kulbakino. The “Strike escort” mission cites the strike through `lead`, written just above, and sets out at the same moment.

## B.3 Variants

- **A common time on target.** Replace the delays with a coordination group: `coord = "Raid"` on the strike, `[[coord_group]]` with `tot_min = 45`. The Su-24Ms then take off at the calculated time to strike at T+45.
- **A sharper AI.** Set `difficulty` to `expert` and `profile` to `opportuniste`: the AI reacts in about twenty seconds and strikes what it sees.
- **Accurate intelligence.** Add a second `[[ai.intel]]` to the south (44.30° N, 33.30° E, `count = 4`): the surprise of the east group disappears.
- **Mines.** A red `[[minefield]]` at the entrance to the roadstead, with `ship_count = 2`, lets the first two drones through.
- **Weather.** A fog zone (11.1.4) over the roadstead hampers the cameras of both sides.
