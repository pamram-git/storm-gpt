# 7. Reading the AI's decisions

## 7.1 Where the AI explains itself

The STORM AI writes each of its decisions, with its reason, in a **decision log**. This log is the referee's truth: it reveals the opponent's intentions. It therefore cannot be read during a normal simulation, only in **Ares mode** and at the **debriefing**.

Four windows report what the units are doing; they do not show the same thing.

| Window | Access | What it shows | Visible without Ares mode |
|---|---|---|---|
| **Engagement log** | Windows, F4 | Shots, hits, losses, decoys, departures of a strike's flights, launch and cancellation of chained missions; seen from your side | yes (your side); in Ares mode, both sides |
| **AI decisions** | Windows, F5 | The last 80 lines of the decision log, all sides together | no |
| **Unit reasoning** | Windows, F10, and unit card | What each selected unit is doing right now and why it fires or does not fire | yes |
| **Debriefing**, “AI intentions” tab | STORM menu, Debriefing | The whole decision log since the start, all sides, with a filter by level | yes (see 7.6) |

The decision log does not contain only the decisions of the AI commander. The engine also writes into it the automatic decisions of the crews and squadrons of **all sides**, including yours: air tactics and air logistics (volume 2, 2.5 and 2.6), automatic depth of submarines (volume 2, 3.4.5), departures and returns of strike aircraft and the end of these missions (7.8.16), escort jamming, resupply of bases by transport aircraft of an AI side. The lines specific to air tactics and air logistics are described in volume 2; this chapter catalogues all the others (7.8).

:::conseil
**Automatic decisions of your units.** The automatic lines of **your** units (air tactics, air logistics, submarine automatic depth, resupply of bases) can also be read without Ares mode, in the **engagement log** (F4), filter "automatic". They name your units by their names and the contacts as "C12", as on the map. The opponent's lines and the AI's intentions stay for Ares mode and the end of the simulation.
:::

## 7.2 Ares mode

Ares mode shows the truth of the theatre: every unit of both sides, at its real position, and the AI's intentions. It is reserved for checking, refereeing and learning.

### 7.2.1 Turning it on and leaving it

| Means | Effect |
|---|---|
| View menu, “Ares mode (the truth, all units)” | toggles the mode |
| AI decisions window (F5), “Switch to Ares mode” button | requests the mode; the “Leave Ares mode” button in the same window leaves it |
| Opening the AI decisions window outside Ares mode | opens the window and requests the mode at once |
| “ARES” indicator in the status bar | reminds you that the mode is active; a click leaves it |

At the first request of the session, a “RESTRICTED ACCESS — ARES MODE” screen asks for an **access code**. Once the code is accepted (“ACCESS GRANTED”), it is not asked for again until the application is closed. A wrong code displays “CODE REFUSED”.

### 7.2.2 What Ares mode reveals

| Element | Outside Ares mode | In Ares mode |
|---|---|---|
| Map | your units and your contacts | every unit of both sides |
| “Missions” layer (View menu) | the zones of your missions | the mission zones of both sides, the AI's included, with their state (pending or active) |
| Mission plan | your missions | the missions of all sides, each line marked with the colour of its side |
| AI decisions | “The AI's intentions are shown only in Ares mode (View menu), then at the debriefing.” | the last 80 decisions |
| Engagement log | seen from your side | both sides, marked “Ares mode” |
| Intelligence, Geopolitics, Space windows | your side | both sides, marked “Ares mode” |

:::attention
Ares mode changes nothing in the simulation: the AI does not know you are watching it, and its decisions are identical with or without it. On the other hand, it distorts your simulation: what you see there, your side does not know. To learn to read the AI, play a simulation in Ares mode, or replay a finished one.
:::

## 7.3 The “AI decisions” window

The window displays the **last 80 lines** of the decision log, the most recent at the top, refreshed every two seconds. The header gives the number of lines displayed. Each line starts with the simulation time and the side, followed by the text of the decision.

**Theatre**-level lines stand out in bolder characters; those of the operational and tactical levels are in normal text. The window has no filter: to sort by level or go back beyond the last 80 lines, use the debriefing (7.6).

### 7.3.1 The three levels

| Level | Rhythm | What you read there |
|---|---|---|
| **Theatre** | at each theatre cycle (60, 30 or 15 min depending on difficulty), immediately on a surprise or a change of phase; political decisions every 10 min | taking command, doctrine settings, choice and change of main effort, absence of objective, escalation requests, political decisions, cyber posture, anti-satellite shot |
| **Operational** | at each operational cycle (180, 60 or 30 s); naval tasks every minute; resupply of bases every 10 min | missions created, repaired, cancelled; links, groups, times on target; airborne early warning and tankers; deferred attacks; naval tasks; artillery preparation; concealment from satellites; cyber operations; air logistics of the squadrons |
| **Tactical** | every second, as events occur | jammers switched on or off, artillery support and counter-battery, helicopter going home, submarine depth, crews' air tactics |

### 7.3.2 How the AI names things

- **Missions**: by their code followed by a number (CAP-12, STRIKE-14, SEAD-13, ESCORT-15, AEW-3, AAR-4, RECCE-2…). Base resupply missions are called LOG-n.
- **Coordination groups**: “ia:” followed by the name of the sector (for example “ia:Prendre le couloir de Suwałki”).
- **Sectors**: by the name of the scenario objective that defines them.
- **Units**: in the naval, artillery and submarine lines, by their **number** and not by their name (“unit 37”, “battery 112”).
- **Contacts**: by their number alone (“contact 12”), whereas the Engagement log and the Reasoning window write “C12”.
- **Forces**: in units of estimated strength, with one decimal place. An aircraft counts 1, a surface ship 3, a submarine 2, a land unit 0.5; a non-air unit armed against aircraft at more than 20 km counts 0.5 more. These figures are **estimates** based on what the side sees and remembers, not the truth.
- **Score**: the score of a sector in the choice of effort (chapter 3).

## 7.4 The “Unit reasoning” window

The Reasoning window (Windows, F10) explains what the selected units are doing, up to twelve at a time; the same block appears in the card of your units. It does not read the decision log: it queries the state of the unit at that instant. It is the tool for understanding why **your** unit is not firing; it does not reveal the AI's intentions.

Each line has a colour: information, favourable action in progress (it is firing or about to fire), or impediment.

| Line | Meaning |
|---|---|
| “Destroyed.” | the unit no longer exists |
| “{0} order(s) waiting: unit out of reach of its network, sent as soon as the link is back.” | orders are waiting for the link |
| “Going home: fuel at the return threshold (bingo).” / “… battery at the return threshold (bingo).” / “Going home.” | return to base, and why |
| “Evading a missile: hard turn at full speed.” | evasion reflex in progress |
| “On the ground, refuelling: off again in {0} min.” | turnaround at the base |
| “Mission {0} ({1}): on the way to the zone.” / “… on station.” / “… going home or done.” | mission stage |
| “Attacking C{0}: within reach ({1} km), fires as soon as a weapon is ready.” / “Attacking C{0}: out of reach ({1} km for {2} km), closing in.” | attack order in progress |
| “Out of rounds: cannot fire any more.” | nothing left to fire |
| “No contact within reach of its weapons; the nearest, C{0}, is {1} km away.” / “No known contact its weapons can reach.” | nothing to engage |
| “Weapons free: engages the {0} contact(s) within reach.” | automatic engagement |
| “Its {1} fire-control channels are already guiding rounds ({0} in flight): the next shot waits for a free channel.” / “Its missiles need fire control (illumination) and no channel is available (fire-control radar off or destroyed).” | fire-control limit |
| “Last shot: {0} at C{1}, {2} s ago (…).” / “Last shot: {0}, {1} s ago.” | last shot of the last two minutes |
| “Weapons tight: {0} contact(s) within reach but not identified, no fire (…).” / “Weapons tight: {0} contact(s) within reach; fires only on order (Attack, Fire).” / “Weapons hold: {0} contact(s) within reach, no fire but on an attack order.” | rules of engagement holding fire back |
| “Radars off (reduced emissions): sees through its passive sensors and its side's link.” | emissions cut |
| “Automatic depth: {0} m, …” (launch, anti-submarine threat, snorkel, below the layer, hidden, radio schedule, patrol) | reason of the depth chosen by a submarine's automatic depth |
| “Automatic depth off for this submarine (depth order or its card's setting). To switch it back: …” / “Automatic depth off for the side (Doctrine) …” | automatic depth no longer steers this submarine |
| “Nothing to report.” | none of the situations above |

## 7.5 What the log does not say

- The **estimates** quoted (forces, distances, contacts) are those of the AI side at the moment of the decision: they may be wrong, out of date or based on the scenario's initial intelligence.
- The log records decisions **taken**, not orders **executed**. An AI order follows the network and order delays of its side; an order intended for a unit out of reach of its network is **lost** (the AI does not keep it waiting as you do) and will be given again only at the next cycle if the situation still calls for it.
- Many decisions are written only once: a renewed reconnaissance mission is announced only at its creation, a deferred attack once until it goes, an offensive mining held back by escalation once per sector.
- Keeping the main effort on the same sector is **not** written (unless it resists a better sector through inertia): the absence of a theatre line means the plan holds.

## 7.6 The debriefing and the intentions revealed

The debriefing (STORM menu, Debriefing) opens by itself at the end of the scenario, and at any time from the menu. Its **“AI intentions”** tab shows the whole decision log since the start of the simulation, in chronological order, all sides together, with a filter:

| Button | Lines displayed |
|---|---|
| All | the whole log |
| Theatre | theatre decisions (effort, escalation, cyber posture…) |
| Operational | missions, links, naval tasks, artillery preparation… |
| Tactical | jammers, support and counter-battery, submarines, air tactics |

When there is no decision: “No AI decision recorded.” The footer of the window reminds you that the debriefing shows the referee's truth, both sides included: losses, objectives and AI decisions.

:::attention
Opened while the simulation runs with Ares mode off, the debriefing does not show the decision log: the "AI intentions" tab says they are revealed at the end of the simulation (or in Ares mode), and the other tabs keep to what your side knows.
:::

### 7.6.1 Reading method

1. **Filter on Theatre** to find the backbone of the simulation: where the AI placed its effort, when it changed it, and why (estimated forces, surprise).
2. **Spot the deferred attacks** (“Attack on … deferred: estimated force ratio … against … required.”): they show what the AI wanted to do and what prevented it. Often, it is your estimated strength, not your real strength.
3. **Follow a mission by its name** with the Operational filter: creation, chaining, group, launch threshold, then end (completed, failed, cancelled).
4. **Compare with the Engagement log**: the creation time of a strike and the time of its first shots give its real delay (take-off, transit, waiting for the threshold).
5. **Read the “… new contact(s) taken into the situation …” lines**: they show how long the AI took to react to what it saw.

## 7.7 Reading during a simulation (Ares mode)

| You see | What it announces |
|---|---|
| “Main effort: …” or “Change of main effort: …” | the missions of the following cycles concentrate on this sector |
| “Mission SEAD-n …” then “Mission STRIKE-n chained after suppression …” | a strike will follow the suppression by a few minutes, on the same zone |
| “Group …: time on target in {1} min …” | common arrival time of the aircraft and missiles of the package |
| “Mission …: flights of 2 aircraft, leaving once 4 aircraft are ready.” | nothing takes off before four aircraft are ready |
| “Preparation of attack …” | a ground attack has just begun; the fires last 10 or 30 min |
| “Enemy imaging satellite passing: … stop and fall silent” | the AI knows when your satellites pass over |
| “Asks the political authority for level …” | the opponent is seeking to raise the escalation by one notch |

## 7.8 Catalogue of log lines

The elements between braces `{…}` are replaced by the values of the moment. The “Lvl” column gives the level: **T** theatre, **O** operational, **Ta** tactical.

### 7.8.1 Words inserted in the lines

These words do not form a line on their own; they complete other lines.

| Word | Use |
|---|---|
| “NATO”, “Russian” | doctrine, in the taking-command line |
| “aggressive”, “cautious”, “methodical”, “opportunist” | profile, same line |
| “recruit”, “veteran”, “expert” | difficulty, in the taking-command line and the reaction line |
| “offensive”, “defensive” | nature of the sector chosen as main effort |
| “anti-submarine escort (enemy submarines known)”, “surface escort” | reason for the choice of a transport escort |

### 7.8.2 Interface texts

| Text | Where |
|---|---|
| “The AI's intentions are shown only in Ares mode (View menu), then at the debriefing.” | AI decisions window outside Ares mode |
| “No decision” | AI decisions window, empty log |
| “Switch to Ares mode” | button of the AI decisions window |
| “Leave Ares mode” | button of the AI decisions window in Ares mode |

### 7.8.3 Taking command and reaction

| Lvl | Line | What triggers it |
|---|---|---|
| T | “Taking command: {0} units; {1} doctrine, {2} profile, {3} difficulty.” | first second of the commander; {0} is the number of living units of the side |
| T | “Side doctrine: air behaviour "{0}" switched off.” | the doctrine switches off an air tactic (no supplied doctrine does so) |
| T | “Side doctrine: air logistics "{0}" switched on.” | the doctrine switches on an air logistics function that the engine leaves inactive by default; with the supplied doctrines: “continuous patrols” and “relief by aircraft of the base” |
| T | “Side doctrine: air logistics "{0}" switched off.” | the doctrine switches off an air logistics function active by default (no supplied doctrine does so) |
| O | “{0} new contact(s) taken into the situation (mean reaction delay {1} s, {2} level).” | once per operational cycle, if contacts seen for the first time since the previous cycle have entered the AI's situation; each contact enters it after a delay drawn between half and one and a half times the mean of the difficulty (90, 30 or 5 s) |

### 7.8.4 Theatre: the main effort

| Lvl | Line | What triggers it |
|---|---|---|
| T | “Main effort: {0} ({1}; estimated forces {2} friendly against {3} enemy).” | first choice of effort, or choice after a period without effort; {1} is “offensive” or “defensive”; estimated forces around the sector (zone enlarged by 20 km) |
| T | “Main effort: {0} (surprise: the enemy is reinforcing at {4}) ({1}; estimated forces {2} friendly against {3} enemy).” | same case, plan reopened by a surprise: the estimated enemy strength in a sector has gained at least 1 and at least half since the last plan |
| T | “Change of main effort: {0} → {1}. Estimated forces in the sector: {2} friendly against {3} enemy; score {4} against {5}.” | another sector wins over the current effort beyond the profile's inertia, or a change of phase; {4} is the score of the new effort, {5} that of the old one |
| T | “Change of main effort: {0} → {1} (surprise: the enemy is reinforcing at {6}). Estimated forces in the sector: {2} friendly against {3} enemy; score {4} against {5}.” | same case, triggered by a surprise |
| T | “Main effort kept on {0} despite {1} (score {2} against {3}, profile inertia).” | a better-scored sector exists, but not enough to overcome the profile's inertia; repeated at each theatre cycle as long as the situation lasts |
| T | “Main effort kept on {0}.” | intended for a plan confirmed without change; in practice never written, as the AI writes only changes |
| T | “Main effort kept on {0} (surprise: the enemy is reinforcing at {1}).” | intended for a surprise that confirms the current effort; in practice never written |
| T | “No objective left in this phase: forces stay where they are.” | the current phase no longer has a usable objective (no objective, only “endure” objectives, or units to protect all lost) while an effort existed; aircraft with no employment return to their base |

### 7.8.5 Land forces

| Lvl | Line | What triggers it |
|---|---|---|
| O | “Attack on {0} deferred: estimated force ratio {1} against {2} required.” | offensive effort whose ratio (friendly forces in the sector plus formations that can be committed, against estimated enemy forces) is below the doctrine threshold corrected by the profile; written once, until the attack goes |

### 7.8.6 Missions: creation, repair, cancellation

| Lvl | Line | What triggers it |
|---|---|---|
| O | “Mission {0}: {1} unit(s) for {2}.” | mission created for a sector; {2} is the name of the objective |
| O | “Mission {0}: {1} unit(s).” | mission created outside a sector, for example a strike of opportunity on a ship |
| O | “Mission {0} completed.” | a wanted mission has ended; it is replaced in the same second |
| O | “Mission {0} failed.” | a wanted mission has failed; it is replaced |
| O | “Mission {0} stopped.” | a wanted mission has ceased for another reason (cancelled by the engine, with no linked mission involved); it is replaced |
| O | “Mission {0} cancelled: it no longer serves the plan.” | an active mission no longer matches the plan (effort moved, objective achieved, threat gone). Strikes, suppressions, escorts, strikes of opportunity and launchers in progress are left to finish |

### 7.8.7 Links, packages and coordination

| Lvl | Line | What triggers it |
|---|---|---|
| O | “Mission {0} chained after suppression {1}: leaves {2} min after its end, cancelled with it.” | a strike is created while a suppression exists on the same sector (veteran and expert levels) |
| O | “Mission {0}: leaving without waiting for the end of suppression {1} (recruit level).” | same case at recruit level: no chaining |
| O | “Escort {0}: waits for {1} to start, cancelled with it.” | the escort of a chained strike waits for the same trigger as its strike (veteran and expert) |
| O | “Coordination group {0}: {1} (common time on target).” | at least two strike or suppression missions of the same sector leave together; their escorts join the group |
| O | “Sector {0}: missions {1} sent each on its own, without coordination group nor common time on target (recruit level).” | same case at recruit level |
| O | “Group {0}: time on target in {1} min (farthest aircraft {2} min away, margin {3} min).” | group including long-range launchers and waiting for no other mission; doctrine margin |
| O | “Mission {0}: flights of {1} aircraft, leaving once {2} aircraft are ready.” | strike or suppression of at least two aircraft; at recruit level, {2} is 0 (aircraft leave as soon as they are ready) |
| O | “Mission {0}: launch threshold lowered to {1} aircraft (losses while waiting).” | aircraft were lost before departure and the threshold can no longer be reached |
| O | “Mission {0}: {1} long-range launcher(s) fire from where they are, with {2}.” | free ships, submarines or land units whose weapons reach the sector join strike {2}; they follow its chaining |
| O | “Mission {0}: {1} long-range launcher(s) strike {2} from where they are (no aircraft available).” | same case without an air strike; {2} is the sector |
| O | “Mission {0} cancelled with {1} (linked cancellation).” | mission {1}, to which it was linked, has failed or been cancelled; it will be replaced if it is still wanted |
| O | “Mission {0} cancelled: its trigger can no longer fire.” | mission waiting for a chaining that will no longer happen; cancelled, then replaced if it is still wanted |

### 7.8.8 Airborne early warning and tankers

| Lvl | Line | What triggers it |
|---|---|---|
| O | “Mission {0}: early warning racetrack behind sector {1}, {2} km back from its centre towards the bases.” | creation of an airborne early warning mission |
| O | “Mission {0}: the {1} mission(s) of {2} lack {3} kg of fuel over their mission ({4} aircraft; up to {5} kg burnt each for {6} kg of tanks); {7} tanker(s) on station ({8} kg to give each), {9} with the relief; racetrack {10} km from the bases.” | creation of a refuelling racetrack by planning: calculated need, tankers required, location |
| O | “Mission {0}: {1} tanker(s) wanted, {2} free.” | the side does not have enough free tankers for this racetrack |
| O | “Mission {0}: racetrack moved {1} km back towards the bases, out of reach of a known air defence ({2} km).” | the planned location was within reach of a known surface-to-air defence (plus a 30 km margin) |
| O | “Mission {0}: enemy aircraft {1} km from the racetrack; covered by the patrol of {2}.” | air threat at less than 250 km, already covered by an existing patrol |
| O | “Mission {0}: enemy aircraft {1} km from the racetrack and no patrol covering it; a patrol is asked over it.” | same threat, without cover |
| O | “Mission {0}: patrol over the tanker racetrack of {1} (enemy aircraft {2} km away).” | creation of the requested protection patrol |
| O | “Mission {0}: a patrol {1} km from the bases (beyond {2} km) gets a tanker racetrack {3} km from the bases.” | old placement rule, used only without tanker planning; never written with the supplied doctrines |

### 7.8.9 Jammers and satellite navigation

| Lvl | Line | What triggers it |
|---|---|---|
| Ta | “GNSS jammer switched on: enemy contact within {0} km.” | an enemy contact is known at less than one and a half times the jammer's airborne radius of action |
| Ta | “GNSS jammer switched off: no enemy contact within {0} km left (it would also hamper our forces).” | no contact left within this radius |
| Ta | “GNSS jammer switched off: our drones or strikes operate within {0} km, with no airborne threat.” | satellite-guided drones or an active friendly strike operate within the radius, with no nearby enemy air contact |
| Ta | “Satellite link jammer switched on: enemy contact within {0} km.” | same rule for a satellite link jammer (never below escalation level 2 when geopolitics is active) |
| Ta | “Satellite link jammer switched off: no enemy contact within {0} km left (it would also hamper our terminals).” | no contact left within the radius |
| Ta | “Satellite link jammer switched off: our satellite-steered drones operate within {0} km.” | friendly satellite-steered drones operate within the radius, with no air threat |
| O | “Mission {0}: full jamming zone, one more aircraft (satellite-guided weapons less precise).” | strike or suppression towards a known jammed zone, with satellite-guided weapons on board |
| O | “Mission {0}: jammed zone, drones kept out.” | drones that would lose their navigation in the zone are excluded from the mission |
| Ta | “Radar jammer switched on: enemy aircraft or ship within {0} km.” | an enemy aircraft or ship is known within 100 km of a unit carrying a radar jammer (except an escort that jams or an electronic support) |
| Ta | “Radar jammer switched off: no enemy aircraft or ship within {0} km any more.” | none left within this radius |
| Ta | “Communications jammer switched on: enemy force within {0} km.” | an enemy surface or land force is known within 30 km |
| Ta | “Communications jammer switched off: no enemy force within {0} km any more.” | none left within this radius |
| Ta | “Aircraft {0} (escort {1}): radar jammer on, the escorted package enters a known air defence (track {2}).” | escort jamming of an escort, of every side, yours included (volume 2, 2.4.6) |
| Ta | “Aircraft {0} (escort {1}): radar jammer off, the escorted package is no longer inside a known air defence.” | the package has left the known defences and its last munitions have arrived; the line names the escort even once it has ended |

### 7.8.10 Naval missions

| Lvl | Line | What triggers it |
|---|---|---|
| O | “Sea zone to deny {1}: unit {0} lays a defensive field of {2} mines, radius {3} km.” | defensive mining of a zone to deny at sea |
| O | “A channel {0} m wide is left through the field of {2}, bearing {1}° (the side's own sea route).” | channel opened in a defensive field, along the axis of the side's other ships |
| O | “Enemy waters {1}: unit {0} lays an offensive field of {2} mines, radius {3} km (escalation level {4} allows it).” | offensive mining of an offensive sector at sea |
| O | “Offensive mining of {0} put off: it needs escalation level {1}, level {2} allowed.” | the authorised escalation level is insufficient; written once per sector |
| O | “Unit {0} sent to clear {2} known mine(s) {1} km away, where the side's ships go.” | known mines within 20 km of the side's ships or sea zones |
| O | “A ship was hit by a mine: unit {0} sent to search the area, {1} km away.” | a ship of the side struck a mine in the last 6 hours |
| O | “Unit {0}: area cleared, mine hunting ended.” | no known mine left in the zone, or search completed |
| O | “Ship {0} at {1} % of its fuel replenishes at sea from tanker {2} ({3} km) rather than going home.” | surface ship below 40 % fuel, friendly tanker within 300 km |
| O | “Tanker {0} keeps station {2} km behind the ships of mission {1}.” | a free tanker is assigned to an active naval patrol |
| O | “Helicopter {0} dips its sonar on a ring of {2} km around the ships of mission {1}.” | free dipping-sonar helicopter assigned to an active anti-submarine patrol |
| Ta | “Helicopter {0} at {1} % of its fuel ends its dips and goes home.” | fuel below 30 % |
| O | “Unit {0} escorts transport {1} under way ({2} km away): {3}.” | transport or support ship under way without its number of escorts |
| O | “Unit {0}: transport {1} arrived or lost, escort ended.” | the transport has arrived or been lost |

### 7.8.11 Submarines: automatic depth

These lines are written by the crews' **depth reflex**, for the submarines of **all sides**, yours included. A line is written only when the reason changes or the depth varies by more than 10 m. The detail of the rules is in volume 2 (3.4.5).

| Lvl | Line | What triggers it |
|---|---|---|
| Ta | “Submarine {0}: depth {1} m to launch its missiles.” | submarine in an active strike with long-range missiles: launch depth (30 m) |
| Ta | “Submarine {0}: deep at {1} m and quiet speed, {2} anti-submarine threat(s) known.” | known anti-submarine threat within reach (plus 20 km): 80 % of the operational depth, 5 knots outside a mission |
| Ta | “Submarine {0}: periscope depth {1} m to snorkel and recharge (battery {2} %).” | battery of a conventional submarine below 30 %: 15 m until 90 % |
| Ta | “Submarine {0}: depth {1} m, below the layer (at {2} m), out of the hull sonars.” | known enemy surface ship within 60 km: 30 m below the layer |
| Ta | “Submarine {0}: depth {1} m, below the layer assumed at {2} m (no ocean data).” | same case without ocean data: layer assumed at 50 m |
| Ta | “Submarine {0}: depth {1} m to hide from surface ships (no layer used).” | same case, ocean data without a layer: half the operational depth |
| Ta | “Submarine {0}: depth {1} m to copy the broadcast (last window {2} h ago).” | networks active, no passage above 20 m for 2 h: 18 m for 10 min |
| Ta | “Submarine {0}: patrol depth {1} m.” | none of the previous reasons: scenario depth or last order, otherwise 50 m |
| Ta | “Submarine {0}: depth limited to {1} m by the sea floor ({2} m).” | the wanted depth is cut by the sea-floor limit |
| Ta | “Submarine {0}: depth {1} m ordered, automatic depth off for it until switched back on.” | an explicit depth order (player or scenario) switches off the reflex for this submarine |

### 7.8.12 Artillery

| Lvl | Line | What triggers it |
|---|---|---|
| Ta | “Support of the units in contact: battery {0} fires at contact {1}, {3} km from friendly unit {2} ({4} km shot).” | enemy land contact within the doctrine's support distance (3 or 5 km) of a friendly land unit |
| Ta | “Counter-battery: battery {0} answers the enemy artillery located (contact {1}, {2} km shot).” | enemy contact identified as artillery or rocket launcher |
| O | “Preparation of attack {0}: battery {1} fires at contact {2} ({3} km shot, {4} min of preparation left).” | enemy contact in the zone of an AI ground attack, during the preparation window |
| O | “Preparation of attack {0} held back on contact {1}: this fire needs escalation level {2}, level {3} allowed.” | preparation fire held back by escalation; once per operational cycle |
| Ta | “Counter-battery on the launch point of a ballistic missile (contact {0}, {1} km away)” | early warning of a ballistic launch located by the side's satellites; the nearest free land unit that can reach it fires |

### 7.8.13 Space

| Lvl | Line | What triggers it |
|---|---|---|
| O | “Enemy imaging satellite passing: {0} ground units stop and fall silent (about {1} min)” | imminent pass of an enemy imaging or listening satellite; land units with no mission and no contact within 15 km (expert: every pass; veteran: one in two) |
| O | “Pass over: {0} units take their route and emissions back” | end of the pass, or unit that receives a mission or a contact |
| O | “{0} picture requests to the satellites” | requests at the start on the objectives, then on enemy groups not seen for nearly 6 h (at most 4 pending requests) |
| T | “Anti-satellite shot ordered at the most frequent enemy imaging satellite: {0}” | expert level, space rule of engagement “tout” given by the scenario, and escalation level 4 if geopolitics is active |

### 7.8.14 Geopolitics and cyber

| Lvl | Line | What triggers it |
|---|---|---|
| T | “Asks the political authority for level {0}” | escalation request according to the profile, only in contact with the enemy and with sufficient legitimacy (chapter 4) |
| T | “Statement to support the opinion” | opinion has lost 10 points since the start (veteran and expert) |
| T | “Diplomatic step for legitimacy and cohesion” | legitimacy within 15 points of the threshold, or cohesion below 45 |
| T | “Civil measure for the opinion” | opinion below 35 |
| O | “Cyber operation “{0}” against contact {1}” | free cyber team (veteran: one at a time; expert: all): neutralisation of a radar near its strike zones, jamming of command, network cut of a unit in contact, reconnaissance of an enemy not seen for an hour, each time at the permitted escalation level |
| T | “Cyber posture: {0}” | change of posture after detected intrusions: “Reinforced” after an intrusion within 6 h, “Maximum” after two (expert), “Normal” after 12 h without intrusion |

### 7.8.15 Base logistics

| Lvl | Line | What triggers it |
|---|---|---|
| O | “Resupply of {0} from {1}: {2} rounds” | a base of the AI side has fallen below half its initial stock of a munition; a LOG-n transport mission leaves from the base that can spare the most (beyond half of its own initial stock). Checked every 10 min, one resupply at a time per base |

### 7.8.16 Strikes and suppressions: departures, returns and end

These lines follow each aircraft of the strikes and suppressions of air defences, the AI's as well as yours. {0} is the aircraft's number, {1} the mission's name.

| Lvl | Line | What triggers it |
|---|---|---|
| O | “Aircraft {0} ({1}): leaves for the strike zone, {2} km away.” | the aircraft starts its transit; {2} is the distance to the edge of the zone |
| O | “Aircraft {0} ({1}, coordination group): leaves for the strike zone, {2} km away, time on target in {3} min.” | same departure for a mission of a coordination group, with the common time |
| O | “Aircraft {0} ({1}): going home, rounds fired at its targets ({2} left, altitude {3} m).” | the aircraft has no rounds left against the targeted domains |
| O | “Aircraft {0} ({1}): going home, 5 min in the zone without a shot at its targets ({2} rounds left, altitude {3} m).” | nothing to fire at for 5 min in the zone: targets unknown, outside the zone or too imprecise |
| O | “Aircraft {0} ({1}): going home outside the zone, fuel or recall ({2} rounds left, altitude {3} m).” | fuel threshold, aircraft damaged or mission cancelled before reaching or after leaving the zone |
| O | “Aircraft {0} ({1}) — departing for the release line.” | stand-off strike: departure |
| O | “Aircraft {0} ({1}) — release line reached.” | the aircraft opens its firing window |
| O | “Aircraft {0} ({1}) — released, returning to base.” | it has fired at least one round against the targeted domains |
| O | “Aircraft {0} ({1}) — returning without release.” | no target within reach from the line, or aircraft already inside |
| O | “Mission {0} done: at least one shot at its targets.” | the mission ends accomplished |
| O | “Mission {0} failed: its aircraft came home without a shot at its targets.” | the mission ends without one shot against its domains |
| O | “Mission {0} failed: all its aircraft are lost.” | no aircraft came back |

:::conseil
A strike that goes home after “5 min in the zone without a shot” lacked known targets: send a reconnaissance, or check that the targets are indeed inside the zone drawn (a strike does not fire beyond its edge).
:::
