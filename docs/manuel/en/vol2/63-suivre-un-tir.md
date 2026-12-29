## 6.3 Follow a shot

You give an **Attack** order and see the firing unit change course. A little later, a line appears in the **Engagement log** and a dot moves away on the map. These cues refer to different moments. The order tells the unit what you want it to do, the log dates the launch, and the map shows the munition in flight. To follow the shot through to the end, start with the shooter's name and the contact, then keep the launch time as your reference.

### 6.3.1 From the order to the wait

Use **Attack** on a contact to give the selected units a standing order. **Attack with…** lets you choose the weapon and salvo for a single unit. With the standing order, the message “Attack on C… ordered to … unit(s)” tells you how many units received the request. The notice also tells you if only part of the selection can take the order. When none has a suitable weapon, you see “No unit of the selection has a weapon that reaches C…”. This first notice helps you decide which firing unit to watch.

In **Attack with…**, a choice may be greyed out and marked “inside the minimum range” or “out of range”. The notice “Salvo of … · …” acknowledges that the command was sent. The simulation then checks whether the shot can be fired. The **Engagement log** may say “fire at … refused by the rules of engagement” or show a refusal for a shot outside the weapon's envelope. Section 6.1 explains permissions and section 6.2 explains range. If the clock is stopped, let it advance so the simulation can process the order and show the result.

When the unit has taken the order and the log shows no launch, select the unit and open **Unit reasoning**. This window describes the current situation of your selected units. It can show an order waiting for a network link, an attack already in progress and its distance to the contact, or an indication that the unit is carrying out another action. The unit card can also show that a launcher is busy with a **salvo**. These indications describe the present state. If they change, the clock and the log entries are the best references for working out what happened earlier. See section 6.2.4 for why a unit may close the distance before it fires or why an automatic shot is still waiting.

### 6.3.2 Find the launch

Open the **Engagement log** and select **shots**. For a munition launch, read the line in the order “shooter fires weapon at aim”. For example, “Frigate fires Exercise missile at contact C12” gives you three details to look for later. Note the time shown on the left of the line. The aim can be a contact, a point or, with the appropriate order, an area. Keep the wording for the aim as it appears in the log. The contact number belongs to your side's tactical picture.

If similar events appear as a single line marked “×…”, clear **Fold repeats** to read them separately. A salvo can produce several launches and several results at different times. When multiple units use the same weapon model, the shooter's name and the time help you distinguish one salvo from another. Clicking a line can select and centre one of your units, or centre the map on the contact it mentions if the contact is still shown. See volume 1, section 8.2, for general navigation in the log.

### 6.3.3 Follow the munition on the map

A munition in flight that your side can see appears as a small dot with a short trail in the side's colour. Zoom towards the launch area and place the pointer over the dot. For a munition from your side, the tooltip shows its name and type, the shooter and the aim when available. It also shows altitude and speed when those details are available. For a detected enemy shot, some of the fields are hidden. The tooltip can show just an apparent type or the label “type not identified”. See chapter 5 of volume 1 for the symbols on the map.

The “in flight for …” line counts simulated time from the first frame in which that munition was shown. If it first appeared some time after launch, the counter can be shorter than the interval since the launch entry. Use the log for the launch time. The tooltip follows the munition while the hover is active and closes when the dot disappears.

The **Munition–shooter line** option is on by default. When you select the shooter or hover over the munition, it shows a thin dotted line between them if both positions are available. Use it to associate a dot with its firing unit when several trails cross. Look to the tooltip and the log for information about the aim and guidance.

### 6.3.4 Read the guidance indications

A line saying “... locks on …” means the simulation logged a lock for that munition. Look for it after the launch and then keep following the munition on the map. It may still have some distance to travel, and the subsequent entries will tell you how it ends. The simulation follows different rules during flight depending on the weapon and the kind of shot. See section 2.8.2 for air-to-air missiles covered by the fixed rule.

Two indications are worth distinguishing. For a guided direct-fire shot whose guidance has failed, “guidance lost” can appear in the result line. For a munition tracked on the map, the loss of a lock does not itself produce a visible line in the engagement log. After a lock, an ending such as “missed”, “decoyed” or “out of energy” tells you the result that was actually shown. If you did not see a lock entry, keep reading through to the end of the flight.

### 6.3.5 Watch a search area

With a unit equipped for this mode, choose **Loiter over zone** in the map menu and select one of the offered radii. You can also use **Loiter** on the unit card to draw a circle on the map. Press at the centre, drag to the desired radius, then release. **Esc** leaves drawing mode before you send the order. The simulation may report “Zone beyond the link's reach”. When the command is sent, the notice says “… sent to loiter over a zone of … km radius”.

The munition makes for the area and searches it for as long as its model allows. The map can mark the search area as “loitering”. Read that circle and the munition dot separately. The circle describes the requested search area and the dot gives the position currently shown. While a target has yet to be selected, you can follow the search on the map. Use the log for the launch and for the end of the flight, including when a munition runs out of energy without reaching a target.

A circular strike mission can also send a loitering munition to search its area. While the launch link is available, the search step considers eligible vehicles inside the circle. A close overhead pass helps the camera identify them in the game. The log shows the lock when the munition chooses a target, then tracks the dive against that target until impact, exhaustion or loss of the target. An arrival still has a separate damage result.

### 6.3.6 Cancel the order and find the result

**Cancel the attack** removes the standing **Attack** order for the units concerned. They keep their route. Munitions that have already launched continue under the applicable guidance rules. If a unit subsequently opens fire on its own, section 6.1 explains the relevant rules. See volume 1, section 6.6, for cancellation from the card, the unit menu or the current selection.

To finish following the shot, return to its launch time in the **Engagement log** and look through newer entries for the same shooter or weapon. The **shots** filter includes launches, refusals, visible guidance entries and endings classified as missed or lost. If the outcome is absent there, switch to **all** or **hits**. Hits and some successful interceptions are recorded as results outside the **shots** filter. For an enemy munition, “lost from sight” means that your side stopped tracking it. Section 6.4 explains interception. Section 6.5 explains how to interpret an arrival or an effect on the target.

:::conseil
When a salvo is mixed with other fire, keep the shooter's name, the weapon and the time of its first launch together. Switch between **shots** and **all** and turn off folding if several times are close. If the dot disappears from the map, look for a result line before deciding how the shot ended.
:::
