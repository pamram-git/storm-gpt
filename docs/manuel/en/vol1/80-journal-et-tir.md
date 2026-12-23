# 8. The log and the rules of fire

This chapter brings together the interface commands that concern firing: the weapons states of your units and the window that records engagements. The attack gestures (“Attack the contact under the cursor”, “Attack with… (weapon and salvo)”, “Cancel the attack”) are described in chapter 6, section 6.6. How engagements work is described in volume 2, chapter 6.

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
- **Fold repeats**, ticked by default, merges into one row identical messages close together in time. The row then carries the start and end times (“10:11:15 → 10:11:50”) and the number of repeats (“×4”).

**The rows.** Each row begins with the simulation time, followed by the text of the event: who fires what at whom, with what result. The most recent rows are at the top. A small coloured square on the left distinguishes shots, hits, damage and losses, decoys and refused shots; a loss also has a tinted background, and missed or lost shots are written in grey. The last three losses of your units stay pinned at the top of the window, whatever the filter. If nothing has happened, the window shows “No engagement”.

A click on a row goes to what it names. If the row concerns one of your units, that unit is selected and the map is centred on it. Otherwise, if the row mentions a contact (“C12”), the map is centred on its track, without selecting anything. The pointer resting on a row says so: “Click to go to the unit or contact named”. In Ares mode, the click also selects the enemy units.

The log is updated every second. It shows the events your side knows of; in Ares mode, it shows those of both sides, and its title carries the mention of the mode (chapter 10). The debriefing picks up the rows that produced an effect in its timeline (chapter 16).
