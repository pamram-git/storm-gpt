# 8. The log and the rules of fire

This chapter brings together the interface commands that concern firing: the weapons states of your units, the window that records engagements and the game rules that decide how your weapons are used. The attack gestures (“Attack the contact under the cursor”, “Attack with… (weapon and salvo)”, “Cancel the attack”) are described in chapter 6, section 6.6. How engagements work is described in volume 2, chapter 6.

## 8.1 Weapons states

Each armed unit has **rules of engagement**, displayed as three values: **Free**, **Tight** and **Hold**. Elsewhere on the screen, they read as “weapons free”, “weapons tight”, “weapons hold”.

They are set at three levels. The unit takes the setting of its mission or its formation, which takes that of the side, as long as you do not give it one of its own:

| Where | Commands |
|---|---|
| **Unit card** (F2), **Rules** row | three buttons **Free**, **Tight**, **Hold**, the lit button being the setting in force; the origin of the setting written next to the title; an **inherit** button when the unit has its own setting; a list per contact domain (air, surface, subsurface, land) |
| **Card of a formation** or of a group | the same three buttons, applied to all living units; a button stays lit when all units have that setting |
| **Formation view** (F7) | the toolbar above the table, for the whole selection; the **ROE** column gives each unit's setting |
| **Doctrine and ROE** (Ctrl+F9) | the side and mission levels (chapter 9, section 9.4) |
| **Command palette** (Ctrl+K) | the entries “Rules: Free”, “Rules: Tight”, “Rules: Hold” for the selection |

The **inherit** button drops the unit's own setting and takes that of its formation, its mission or the side. An identified enemy unit shows its weapons state on its card, without buttons.

**With the keyboard**, two keys toggle weapons hold:

- **A** puts the selection on weapons hold; if it already is, it returns it to the inherited rules. A message confirms: “Weapons hold for N unit(s)” or “Inherited rules for N unit(s)”.
- **Ctrl+A** does the same for all the units of your side.

These two commands also appear in the Command menu (“Weapons hold / inherit (selection)”) and in appendix A.

:::conseil
A setting at side level, in the doctrine, applies at once to all units that do not have their own: it is quicker than going through each card.
:::

## 8.2 The engagement log

![The engagement log during Raid over the Baltic: the filters at the top, and a folded line “×2” that groups two identical endings](img/journal.webp)

The **Engagement log** window opens with **F4**, with **Ctrl+Shift+M** or through the Windows menu. Its title is **Engagements**, followed by two numbers: the rows displayed and the rows received.

**The filters.** A row of buttons chooses what is displayed:

| Button | Rows displayed |
|---|---|
| **all** | the whole log |
| **losses** | units lost |
| **hits** | hits, damage and losses |
| **shots** | shots, guidance, decoys, missed, refused or lost shots |
| **Space** | satellite passes and space intelligence (chapter 14) |
| **Geopolitics** | political and cyber events (chapter 15) |
| **automatic** | the automatic decisions of your units (air tactics and air logistics, submarine depth, base resupply) and the links of your drones with their operator (volume 3, 7) |

Two boxes complete the filters:

- **my units only** displays only the rows that concern your side;
- **Fold repeats**, ticked by default, merges into one row identical messages close together in time. The row then carries the start and end times (“10:11:15 → 10:11:50”) and the number of repeats (“×4”). **Gun bursts** are folded apart: all the bursts of one shooter, with one weapon, at one target, shots and misses included, fit on a single row, even when other rows come in between, as long as two bursts follow each other less than two minutes apart. The row stands at the time of the latest burst and counts the bursts (“×12”); a hit keeps its own row. Unticked, the box shows every row.

**The rows.** Each row begins with the simulation time, followed by the text of the event: who fires what at whom, with what result. The most recent rows are at the top. A small coloured square on the left distinguishes shots, hits, damage and losses, decoys and refused shots; a loss also has a tinted background, and missed or lost shots are written in grey. The last three losses of your units stay pinned at the top of the window, whatever the filter. If nothing has happened, the window shows “No engagement”.

A click on a row goes to what it names. If the row concerns one of your units, that unit is selected and the map is centred on it. Otherwise, if the row mentions a contact (“C12”), the map is centred on its track, without selecting anything. The pointer resting on a row says so: “Click to go to the unit or contact named”. In Ares mode, the click also selects the enemy units.

**Enemy munitions.** An adverse munition that threatened your side (fired or locked at one of your units, or engaged by one of your interceptors) always has an ending row:

| End | Row |
|---|---|
| shot down by one of your interceptors | the interception row already says so: “Aster 30 from Forbin shoots down Kalibr (miss distance 4 m)” |
| shot down by another side's interceptor | “Kalibr intercepted by Patriot PAC-3 from …”, with the sound of an interception |
| any other end (it misses, crashes, is decoyed, its target is gone…) | “Kalibr lost from sight”: your side does not know what became of it |

Your own lost munitions carry their cause, for instance “Kalibr from …: target gone” when another munition has already destroyed the target.

The log is updated every second. It shows the events your side knows of; in Ares mode, it shows those of both sides, and its title carries the mention of the mode (chapter 10). The debriefing picks up the rows that produced an effect in its timeline (chapter 16).

## 8.3 Rules of fire to know

A few game rules decide how your weapons are used without your having to step in. They are STORM simplifications, chosen so that fights stay readable and your settings have a clear effect; they apply to both sides. Their detail is in volume 2, chapters 2 and 6.

| Rule | What it changes for you |
|---|---|
| **One missile per target** | The **Rounds per target** setting of the air domain (Doctrine and ROE window, Weapon employment part, section 9.4.2) also sets the number of interceptors your side fires at one incoming munition (cruise missile, attack drone): 1 with “1”, 2 at most beyond. As long as you leave it on “default”, the side fires two at most. Ships, land units and aircraft apply the same limit. |
| **Aircraft against munitions** | An aircraft in flight engages the slow, low munitions your side sees, cruise missiles and attack drones (under 340 m/s, below 3,000 m), with its air-to-air missiles and its gun; never a ballistic or fast missile, a bomb or a rocket. |
| **Aircraft missile against a munition** | An air-to-air missile fired by an aircraft that reaches its munition while your side still tracks it destroys it one time in two (50 %), whatever the missile and the munition. |
| **Gun first against slow targets** | A fighter that still has gun bursts fires no air-to-air missile at a slow air contact (under 100 m/s: drone, decoy, slow aircraft): it closes in for the gun. Once its rounds are spent, it goes back to its missiles. Fast aircraft remain a matter for missiles. |
| **Ground anti-aircraft guns against drones** | The burst of a ground anti-aircraft gun (Gepard, Pantsir, defence site…) at a slow, low air target (under 100 m/s, below 1,000 m) shoots it down one time in ten up to 1.5 km, less beyond (a quarter at 3 km), by day as by night. Tank machine guns keep their own rule. |
| **Fire reserve** | The rounds kept in reserve (section 6.2.3) are fired only on your attack order. |
| **Infrared missiles against small munitions** | A missile with an infrared seeker does not engage a small munition: anti-tank missile, rocket. The threshold is a game area of 0.05 m² (the munition's area seen from ahead, from the catalogue). Exception: an infrared interceptor of a land unit, with an air reach of 20 km at most, locks on a slow one-way munition (propeller attack drone: under 100 m/s in flight and in the catalogue) from 0.02 m². |
| **Ammunition economy** | Optional rule, off by default. When on, it keeps your expensive missiles for the threats that deserve them (section 8.3.1). |

:::conseil
Against waves of drones and cruise missiles, set “1” round per air target: your interceptors will last twice as long. Keep your fighters on patrol near the threatened sites: their gun deals with slow drones without wasting missiles.
:::

### 8.3.1 Ammunition economy

Ammunition economy stops a unit spending an expensive missile on a cheap target. It is a simple game rule, with no price of the equipment: it is **off by default**.

| Term | What it covers |
|---|---|
| **Expensive missile** | guided missile of more than 100 kg at launch, or with more than 20 km of reach against aircraft |
| **Cheap target** | slow one-way munition (attack drone: under 100 m/s in flight and in the catalogue); aircraft of the “decoy drone” category of the database (the Gerbera, for instance) |
| **Close threat** | target less than 5 km away, in slant distance, from the launcher or from one of your living units covered by a “protect” objective of your side |

**What the rule does.** For a unit concerned, automatic fire leaves its expensive missiles aside against a cheap target, unless it is a close threat. The unit's other weapons remain available: gun, light missile. A unit with only expensive missiles waits until the target becomes a close threat.

**Your orders.** **Attack with…** and the **Fire** button of the card (section 6.6), where you choose the weapon, are not concerned. **Attack** (F1) lets the unit choose its weapon: against a distant decoy drone, it then applies the rule. This is intended: to use an expensive munition, go through **Attack with…** and choose the weapon.

**The setting.** **Doctrine and ROE** window, **Ammunition economy** part (section 9.4.2):

- the **side** box turns the rule on for all your units;
- the **Unit setting** list offers your armed units; once the unit is chosen, a second list sets **inherit** (the side's setting), **on** or **off**. The unit's setting wins over the side's.

![The Ammunition economy part of the Doctrine and ROE window: the note, the side box and the setting of a unit chosen in the list](img/doctrine-economy.webp)

The setting is kept in the save and found again in the replay. A scenario can turn it on from the start, for either side (volume 4, section 7.9).

:::conseil
Turn the economy on against waves of drones and decoys: your long-range missiles stay for aircraft and cruise missiles. Put the units you want covered at all costs under a “protect” objective: a threat within 5 km of them gets any missile.
:::
