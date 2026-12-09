# Space and satellites

Satellites exist in STORM: you see your own side's satellites pass and, if they are public, the enemy's. You can **observe** orbits and passes, receive alerts and **request imagery** from your imaging satellites. Further down: satellite navigation and its jamming, satellite communications, early warning of ballistic launches, counterspace and what the AI does.

The built-in scenario **"Space over the Baltic"** brings all of this together around Kaliningrad: passes and concealment of the red column, clouds, GNSS jamming, an Iskander launch, an anti-satellite missile, a laser and a drone cut off by jamming.

## Turning space on

- **Options › Options… › Realism › Space (satellites)**: on by default. The setting applies to the **next** simulation. When it is off, STORM computes nothing in space.
- Orbits come from CelesTrak's public elements, which you download at first start or in Options › Space (“Update orbits”, at most once every two hours); without them every satellite flies its reference orbit, offline. Military satellites without published elements (CSO, SARah, CERES, KH-11, some of the SAR-Lupe) always fly a reference orbit. A save keeps its orbits.

## On the map

- **View › Space (satellites)** turns the layer on. The map then becomes a **globe**: zoom out to see the whole Earth and the orbits. The names of countries and cities are faded so that the satellites can be read. When the layer is off, the map becomes flat again, limited to the theatre.
- Each satellite is a dot in the colour of its side (grey: no side). Filled: it is above the theatre right now.
- The **ground tracks** (dotted) show the last 10 minutes and the coming revolution.
- **Click on a satellite**: its card opens in the "Unit card" window, and the map shows
  - in grey, the **area it sees** more than 10° above the horizon;
  - in yellow, the **strip it covers** during the next 10 minutes, when its swath is known.

## The Space window

**Windows › Space (satellites)** menu.

The window has two tabs: **Satellites** (below) and **Intelligence** (next section).

- **Families**: Intelligence (optical, radar, signals), Early warning, Navigation, Telecoms. By default, intelligence and early warning only; the choice also applies to the map.
- **Side**: all, blue or red.
- **Only on the map** (ticked by default): keep only the satellites that see the part of the Earth shown on the map, or whose track crosses it. Untick to see everything.
- **Timeline**: one line per satellite, one bar per pass over the theatre (more than 10° elevation), from one hour back to 24 h ahead; the white line is the current time. Hover over a bar for its times.
- **List**: system, side, altitude, next pass. "permanent": a geostationary satellite always in view. ◆: satellite without public elements, unknown to the enemy.
- A click on a line selects the satellite, opens its card and centres the map on it.

## Space intelligence

**Intelligence** tab of the Space window.

1. Choose the **priority**: *Urgent* (product 15 min after the image is taken), *Priority* (1 h) or *Routine* (4 h). Urgent requests go ahead of the others when the satellites are busy. With **Options › Realism › Space product delay: none**, the product arrives as soon as the image is taken, whatever the priority (setting applied at the next simulation).
2. **Designate an area on the map…**: click at the centre of the area and drag for its radius (a single click: 5 km, from 0.5 to 50 km). Escape cancels.
3. STORM chooses the first satellite of your side that will pass high enough over the area (45° for optical, 35° for radar) and still has a free image on that pass (**3 optical or 2 radar images per satellite and per pass**). The request shows the planned satellite and time. No satellite within 24 h: the request is refused.

What the satellite sees:

- **Optical**: by day. **At night, only satellites with an infrared channel** (CSO, KH-11) take the image, at a coarser resolution (2.2 m for CSO instead of 0.35 m). **Clouds** (more than half the sky covered) spoil any optical image: the log reports it and the request moves to the next pass. An enemy laser or jammer can also cause an image to be lost (see "Counterspace"): the product then reads **Dazzled** or **Jammed**; **No station** if the side no longer has a ground station to receive the images.
- **Radar**: by day and by night, through the clouds; a moving vehicle is only detected.
- The scene covers at most the satellite's swath: a larger requested area is only seen at its centre.
- An object is **detected**, **recognised** (tank, truck, ship…) or **identified** (its exact type) depending on the resolution; under trees, optical imagery misses it most of the time. Its position is given with an error of a few metres to a few tens of metres.

The product arrives after its delay:

- the log announces it ("Space" filter);
- on the map, the scene is a yellow circle and the objects are dots (cyan detected, orange recognised, red identified); pending requests are dotted circles;
- a click on an object, or on the line of the product, opens the **Space product** window: the report, the list of objects and a **composite image** of the scene, blurred to the resolution of the image (grey and grainy for a radar, "hot" objects in white for night infrared). Zoom into the image to see the objects. The image follows the **season** and the **snow** at the time it was taken (ploughed fields in autumn, bare in winter, white ground in snowy weather) and uses the WorldCover land cover installed with the theatre data.

**Signals intelligence satellites** (CERES, Lotos-S1) need no request: on each pass, they hear the **radars, jammers, radios and data links that are transmitting** on the other sides, according to a link budget (power, antenna and frequency of the emitter, distance to the satellite; a radar only sends its sidelobes towards a satellite high in the sky). A radar is recognised by its signal (the kind of platform carrying it is shown), a radio only detected. The position is given to within 1 to 10 km depending on the strength of the signal; product after one hour. **Switching off your radars and going to radio silence before their pass is how you escape them.**

The Russian **ocean surveillance satellite** Pion-NKS listens in the same way and also looks for **ships by radar**, by day and by night and in all weather, in a 500 km strip along its track: the bigger the ship, the more surely it is detected; position to within 1 km. It only makes a product if it has found ships.

Products are not tactical contacts: they stay on the map like a photograph taken at a given moment, which ages.

## Alerts

- The **engagement log** announces each pass of an enemy intelligence satellite **10 minutes ahead** ("Space" filter).
- **Time › Automatic stops › Hostile satellite** pauses the simulation at each alert. Off by default: there are several dozen a day.

## What each side knows

- The public catalogue is known to both sides: the enemy predicts the passes of your public satellites, as you predict theirs.
- A satellite without public elements is only known to its side. The enemy AI does not see it either.
- In **Ares mode**, you see everything, on both sides.

## Satellite navigation and jamming (GNSS)

STORM treats GNSS jamming as a **simulation approximation**, not as a radio-frequency simulation.

- **Background quality**: each side uses its own constellations (GPS and Galileo for the blue side, GLONASS for the red side in the Baltic scenarios). Depending on the number of satellites in view, the quality is **good**, **fair** (reduced accuracy) or **poor** (no position: inertial navigation). It is recomputed every minute.
- **Jammers** (R-330Zh, Pole-21): the **Jamming** button of the unit card switches them on. Full effect up to a third of the radius, then decreasing up to the maximum radius; the radius is larger against airborne receivers (aircraft, munitions) than against those on the ground. **A jammer disturbs all sides**, its own included. A jammer that is on is transmitting: enemy signals intelligence, on the ground and from space, can detect it.
- **Scenario zones**: the background jamming of Kaliningrad (scenario option, without spoofing) and zones drawn by the scenario author.
- **Satellite-guided weapons** (JDAM, GMLRS, Excalibur…): under jamming, or without a position, their accuracy slides towards that of their inertial unit, all the more so as the flight is long (30 m per 100 s of flight). Weapons with terrain-based updating resist better.
- **Drones and ships**: without a satellite position, they continue on inertial navigation and drift (1 % of the distance travelled); they resume their route by themselves when the signal returns. The log announces it ("Space" filter).
- **Spoofing** (Pole-21): a spoofed drone or ship is led off its route without knowing it. Its crew or operator eventually notices (about one chance in five per minute, one in two for a ship): the log then announces a **doubtful position** and the unit goes to inertial navigation. A spoofed weapon aims at a false point, at a random distance.

**On the map**, the **View › Jamming (GNSS and satellites)** layer shows:
- the known jamming zones: full effect (dark), ground radius (light), airborne radius (dashes); blue for your jammers, red for detected enemy jammers, purple for scenario zones;
- the cells of degraded quality for your side (orange: fair, red: poor);
- an orange ring around your drones and ships without a satellite position, red in the case of a doubtful position.

The unit card shows the **GNSS** state of drones, ships and units under jamming.

**The AI** only knows what you would see in its place: the scenario zones, its own jammers and the enemy jammers it has detected. It:
- switches its jammers on when an enemy contact approaches, and off as soon as it moves away;
- leaves them off while its own drones are flying or its strikes are under way within range, except under air threat;
- does not send a drone on a mission over a known jammed zone (a piloted aircraft replaces it, or the mission waits);
- adds an aircraft to a strike in the full-effect zone of a jammer, if its aircraft carry satellite-guided weapons (they are less accurate there).

**Scenario editor**: General tab, "Space and GNSS jamming" section (space according to the Options, on or off; background jamming of Kaliningrad). Drawn zones are entered in the file (`[[space.gnss_zone]]` block). The built-in scenarios "Storm over the Baltic" and "Space over the Baltic" use the Kaliningrad background.

## Satellite communications

- **Telecommunication satellites**: WGS, Skynet 5, Sicral 2 and Syracuse 4 for the blue side; Blagovest and Meridian for the red side. Allies pool their satellites.
- **Military satellite terminal** (large ships, command posts, MALE drones): it links its unit to the side's network only if a telecommunication satellite of its side is more than 10° above the horizon. Out of coverage, the unit keeps its other means (radio). Over the Baltic, coverage is permanent; it is lacking near the pole for geostationary satellites.
- A side without telecommunication satellites in the scenario keeps permanent coverage.
- **Starlink** (scenario option): off, all Starlink terminals work normally; on, only those of the blue side work, everywhere. A red drone deprived of Starlink falls back on its operator's radio link.

### Jamming of satellite communications

- **Jammers**: some platforms in the database carry one (Russian Tirada-2S, range 25 km). **Jamming** button of the unit card to switch it on or off (one line per jammer if the unit carries several). When it is on, it transmits: signals intelligence satellites can detect it. The scenario can also place satellite jamming **zones**.
- Up to two thirds of the range of a jammer or zone (where its intensity reaches 0.5), **military satellite terminals** and, with the Starlink option, **Starlink terminals** lose their link.
- If its side's "space weapons" rule allows reversible weapons, each unit jammer also neutralises **one satellite**: the enemy military telecommunication satellite highest in its sky. Terminals that no longer have another satellite of their side in view lose the link, even far from the jammer.
- **Satellite-guided drones** (MQ-9, Magura…): link cut for **more than 2 minutes**, the drone leaves its mission and returns to its base, or to its starting point if it has none. Once the link has been back **for 2 minutes**, it resumes its mission. Cut a **second time**, it gives up and keeps returning. The log announces it ("Space" filter).
- **Map**: the **View › Jamming (GNSS and satellites)** layer also shows satellite jamming zones (purple outline) and a purple ring around your drones without a satellite link. The unit card shows the state of the **satellite link**.
- **The AI** switches its satellite jammer on when an enemy contact approaches (1.5 times the range), leaves it off while its own satellite-guided drones are within range (except under air threat) and does not send a drone without a link on a mission.
- **Editor**: General tab, choice of the Starlink option. Zones are entered in the file (`[[space.satcom_zone]]` block: `name`, `center = [lat, lon]`, `radius_km`).

## Early warning of ballistic launches

- **Early warning satellites**: SBIRS (blue side, geostationary) and EKS Kupol (red side, Tundra orbits). They only see **ballistic missiles** (Iskander, ATACMS…): neither rockets, nor artillery, nor surface-to-air missiles.
- **Detection**: 30 s after the missile's launch, each side that has an early warning satellite more than 10° above the launch point is warned. Coverage is real, with its possible gaps (over the Baltic, both sides are covered permanently).
- **Cueing of missile defence**: the missile becomes a track of the side until its impact. A Patriot, a SAMP/T or an S-400 can fire before its own radar sees it, even with its radar off for seeker-guided missiles. Against a ballistic missile, the defence fires within **40 % of the range** of its interceptor (a shot from too far misses).
- **Launch point**: located to within about **2 km**; it becomes a land contact of your side, which you can strike (attack order: counter-battery). The log announces it ("Space" filter).
- **Time › Automatic stops › Ballistic launch detected** pauses the simulation at each alert (on by default).
- **The AI** answers an alert with counter-battery fire: the nearest land unit able to reach the launch point (artillery, rockets, missiles) is ordered to strike it, if it can be reached through the network.

## Counterspace

- **"Space weapons" rule of engagement** (Space panel, Counterspace section; in the scenario: `[space]` then `roe = { red = "tout" }`): **prohibited** (default), **reversible only** (dazzling laser, jamming of observation satellites), **all** (anti-satellite missile as well).
- **Anti-satellite missile** (Nudol, red side only): choose the satellite and click **Aim**. The launcher fires by itself at the next pass within range (satellite below 480 km altitude and more than 10° above the launcher when the missile arrives, 5 min after launch). If hit (8 chances in 10), the satellite is **destroyed** for both sides: no more passes, no more images, no more coverage. One missile per launcher. Debris is not simulated.
- **Dazzling laser** (Peresvet), off at the start of the simulation: an optical satellite (200 to 1,100 km altitude) that takes an image less than **90 km** from the laser reports nothing; that pass is lost and the request is rescheduled. The **Jamming** button of the card switches it on or off; the AI switches it on for the enemy passes it knows of if its rule allows.
- **Jamming of observation satellites**: a satellite communications jammer that is on (Tirada-2S) within the scene of an image (radius of the scene plus its range) causes that pass to be lost, radar as well as optical.
- **Ground stations** ("Satellite ground station" installation placed by the scenario): if some of a side's stations are destroyed or out of action, its products (images, signals intelligence, ocean surveillance) arrive **2 h** later; if all of them are, it receives none. A side without a station in the scenario is not affected.
- The log ("Space" filter) announces the launches, the satellites destroyed and the images lost.

## The AI and space

- **Concealment**: during the pass of an enemy observation or signals satellite that it knows of, the AI stops its land units that have no mission or contact and switches off their radars and radios, then gives them back their route and emissions. At Expert difficulty on every pass, Veteran one pass in two, Recruit never.
- **Imagery**: the AI requests images of its objectives at the start, then of enemy groups it has not seen again for about 6 h (4 pending requests at most). It reads the products as the player does.
- **Jammers**: it switches its GNSS and satellite communications jammers on against a threat, and off for its own drones.
- **Strike in a jammed zone**: it adds an aircraft to a strike in a zone of full GNSS jamming only if its aircraft carry satellite-guided weapons.
- **Anti-satellite**: only at Expert difficulty and if the scenario allows "all" for its side; it aims at the enemy observation satellite that passes most often over the theatre.
