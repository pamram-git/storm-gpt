# 7. Contacts

You never see the enemy as it really is. The map and the windows show what your side knows about it: **contacts**, that is, objects your sensors have detected, with a more or less precise position and a more or less established identity. This chapter describes how these contacts appear on screen, how to read the **Contacts** window and the card of an identified contact, and what each classification stage changes on screen.

It does not explain how a contact is obtained, maintained or identified: sensor range, the fusion of detections and the progression from one stage to the next are explained in volume 2, chapter 5, and in particular in section 5.4 “The tactical picture”.

Each contact carries a **number** preceded by the letter C: C1, C2, C19… This number follows it everywhere: on the map, in the Contacts window, in the engagement log, in automatic stops (“new contact C12”) and in the attack menus. It is by this number that you designate a contact.

## 7.1 Contacts on the map

### 7.1.1 The symbol

A contact's symbol follows the symbology chosen in **View › Symbols**, NTDS or APP-6 (chapter 5, section 5.3), and it changes as your side learns more about it:

| What your side knows | Symbol displayed |
|---|---|
| A presence, nothing more (**detected**) | the unknown symbol, in the “unknown” colour: neither the domain nor the affiliation is established |
| The domain (**classified**) | the hostile symbol of the domain: air, surface, subsurface or land |
| The exact equipment (**identified**) | the hostile symbol specific to that equipment, the one the same unit would have on your side, in the enemy's colours |

The size of the symbol follows the zoom: small on a distant map, full size as you zoom in. The exact colours depend on the map theme; the legend (section 5.8) always shows the friendly, hostile and unknown colours.

### 7.1.2 The label

From a medium zoom level, a label appears under the symbol. It begins with the contact number, then adds:

- the name of the equipment, as soon as the contact is identified: “C12 Su-35S (Flanker-E)”;
- the mention “(bearing only)” for a contact known only by its direction (section 7.1.4);
- the age of the last detection, in brackets, when it exceeds thirty seconds: “C5 (3 min)”.

The **\*** key hides or restores contact labels at the same time as the names of your units (chapter 5, section 5.3.3).

### 7.1.3 The area of uncertainty

A contact's position is an estimate. When the estimated error exceeds 200 metres, the map draws an **uncertainty circle** around the symbol: a dotted outline, faintly tinted inside. Its radius is the position error that the Contacts window shows in the **Error** column. The larger the circle, the less certain the position; a closely tracked contact has none.

### 7.1.4 The contact known only by its bearing

Some sensors give a direction without a range. Such a contact has no position: the map then draws a dashed **bearing line**, starting from the unit of yours that picked it up and extending in the measured direction. The contact's symbol is drawn paler, and its label carries the mention “(bearing only)”. The contact lies somewhere along this line, without the map being able to say where. The tooltip points this out: “bearing 047° only: position unknown, the observer must manoeuvre”.

### 7.1.5 The ageing contact

A contact that none of your sensors detects any longer is not erased immediately. It stays at its last estimated position and gradually **fades**: its symbol and bearing line grow paler as the minutes pass, until only a faint opacity remains after about ten minutes. Its label shows the age of the last detection. When your side drops the track, the contact disappears from the map and from the Contacts window.

:::attention
A faded contact shows where the object was at its last detection, not where it is now. A fast aircraft may have covered dozens of kilometres since.
:::

### 7.1.6 Air contacts in tilted view

When the map is tilted and **View › Aircraft at altitude (tilted view)** is ticked, air contacts are drawn at their altitude, linked to the ground by a thin line, like your own aircraft (chapter 5, section 5.5).

### 7.1.7 The tooltip

Hovering over a contact displays a three-line tooltip:

1. the title “Contact C12”, followed by the classification stage and, depending on what is known, the name of the equipment or the domain: “Contact C12 — identified: Su-35S (Flanker-E)”, “Contact C7 — classified: surface”. For a contact not yet identified that does not answer the identification interrogation, the line adds “hostile (no IFF reply)”;
2. the position error, the speed in knots and the heading: “error ± 240 m · 477 kt · heading 340°”; for a contact known only by its bearing, the bearing sentence (section 7.1.4);
3. the sensors tracking it at that moment (radar, ESM, visual, IR, passive sonar, active sonar), or “no sensor at the moment”, then the age: “seen 45 s ago”.

The tooltip disappears as soon as the pointer leaves the contact.

### 7.1.8 Clicking on a contact

A click on a contact is never a move order, even if one of your units is selected.

- On an **identified** contact, the click opens the **Unit card** window and displays the contact's card in it (section 7.3). The selection of your units is cleared.
- On a contact that is not yet identified, a message reads “Unidentified contact: no sheet”.

Right-clicking and long-pressing open a contact's menus, described in chapter 6 (section 6.3.1).

The marks that appear under a contact your weapons have hit (battle damage assessment) are described in chapter 8.

## 7.2 The Contacts window

### 7.2.1 Opening the window

The **Contacts** window opens with **F3** or through **Windows › Contacts**. The **O** key opens the order of battle and the contacts together. Like the other windows of STORM, it can be moved, resized and closed freely (chapter 3, section 3.5).

Its title is followed by the number of contacts your side holds at that moment. The list is updated every second. With no contact at all, it shows “No contact”.

![The Contacts window: six identified air contacts, sorted by number; the columns are No., Type, Class, Speed · heading, Error, Sensors and Age](img/contacts.webp)

### 7.2.2 The columns

| Column | What it shows |
|---|---|
| **No.** | the contact number (C1, C2…), in a colour that follows its stage: grey for a detected contact, the “unknown” colour for a classified contact, the hostile colour for an identified contact |
| **Type** | the name of the equipment for an identified contact; the domain (air, surface, subsurface, land) for a classified contact; “unknown” otherwise |
| **Class** | the classification stage: “detected”, “classified” or “identified” (section 7.4) |
| **Speed · heading** | the estimated speed and heading, for example “477 kt · 340°”; a dash for a stationary contact or one known only by its bearing |
| **Error** | the estimated position error, in metres or kilometres; “bearing only” for a contact without a position |
| **Sensors** | the sensors of your side tracking it at that moment; a dash if none |
| **Age** | “live” when the contact has just been updated, otherwise the time elapsed since the last detection, in seconds then in minutes |

Speeds follow the units of measurement chosen in the Options (chapter 17): knots, kilometres per hour or miles per hour. In mixed units, the speed of a land contact is shown in kilometres per hour, that of the others in knots.

A row whose last detection dates back more than a minute is shown paler: the contact is ageing (section 7.1.5).

### 7.2.3 Sorting the list

On opening, the list is sorted by ascending number. A click on the heading of a sortable column sorts the list on that column; a second click reverses the order. A small arrow after the heading shows the column and the direction of the sort.

Four columns are sortable:

- **No.**: by contact number;
- **Class**: identified contacts first, then classified, then detected (or the reverse on the second click);
- **Error**: from the most certain positions to the most uncertain;
- **Age**: from the freshest contacts to the oldest.

For equal values, contacts remain ordered by number.

:::conseil
Sort by **Age** to spot at a glance the tracks your sensors no longer hold, or by **Class** to bring up the contacts you can designate by name.
:::

### 7.2.4 Acting from the list

A click on a row **centres the map** on the contact, zooming in if the map was too far out. The click selects nothing and opens no card: for the card, then click on the contact on the map; to attack it, use its menus on the map (section 7.5).

The command palette (**Ctrl+K**, chapter 3, section 3.6) also lists the contacts: typing their number or the name of their equipment centres the map on them.

## 7.3 A contact's card

### 7.3.1 What has a card

Only an **identified** contact has a card, because only its equipment is known. A click on it on the map opens the **Unit card** window (**F2**) and displays its card there in place of your units' card (section 7.1.8). The card refreshes itself as long as the contact remains tracked.

If the contact is lost, or if it is no longer identified, the card is replaced by the message “Contact lost or no longer identified.” Selecting one of your units returns the window to its usual card (chapter 6, section 6.2).

### 7.3.2 The header

The header carries a thumbnail of the equipment, its name and the mention “identified contact”. When the database has a photo of the equipment, it is displayed under the header, with its author and licence, as on your units' card (chapter 6, section 6.2).

### 7.3.3 The table

The table gives, from top to bottom:

| Row | Content |
|---|---|
| **Type** | the name of the equipment, followed by the countries that operate it |
| **Class** | the class of the ship or vehicle, when the database gives one |
| **Contact** | the contact number, the age of the last update (“seen 12 s ago”) and the position error (“± 240 m”) |
| **Position** | the estimated position, in latitude and longitude |
| **Altitude** | for an aircraft: the estimated altitude and the flight level (FL) |
| **Depth** | for a submerged submarine: the estimated depth |
| **Speed** and **Heading** | the estimated speed and heading |
| **Sensors** | the sensors the database assigns to this equipment, with their type |
| **Weapons** | the weapons the database assigns to this equipment, with their type |
| **Communications** | the equipment's means of communication |

For a land vehicle, the card adds the published characteristics of the vehicle: armour, protection systems, fire control, direct-fire weapons.

The names of equipment, sensors and weapons are **links**: a click opens the corresponding sheet in the **Search the database** window (**Ctrl+I**).

:::attention
The sensors, weapons and communications on the card are those that the equipment database assigns to this type of unit. They do not say what this particular unit carries, what it has left, or what it is doing. A contact's card never shows the enemy's ammunition on board, task, mission or rules of engagement.
:::

### 7.3.4 Damage seen

Below the table, the **Damage seen** block states what your side has been able to observe of its own weapons' hits on this contact, munitions and mines:

| Mention | Bar |
|---|---|
| no damage seen | none |
| hit, effect unknown | bar at three quarters |
| damaged | bar at half |
| destroyed | full bar |

When specific systems have been seen hit or destroyed, they are listed by group (**Propulsion**, **Sensors**, **Weapons**, **Command**), each followed by “hit” or “destroyed”.

A note at the bottom of the block points this out: “What your side saw of its own weapons' hits; the unit's true state is not known.” An enemy unit may be more or less damaged than its card says.

## 7.4 The classification displayed

The interface knows three stages, whose labels appear in the **Class** column, in the tooltip and in the palette:

| Stage | Map | Contacts window | Card |
|---|---|---|---|
| **detected** | unknown symbol, “unknown” colour; label reduced to the number | number in grey, Type “unknown” | none: “Unidentified contact: no sheet” |
| **classified** | hostile symbol of the domain | number in the “unknown” colour, Type = domain | none |
| **identified** | hostile symbol of the equipment; label with its name | number in the hostile colour, Type = name of the equipment | full card (section 7.3) |

A contact can also lose its identification: the symbol and the row in the list then revert to the lower stage, and the card shows “Contact lost or no longer identified.” What moves a contact from one stage to another is covered in volume 2, section 5.4.

The mention “hostile (no IFF reply)”, in the tooltip of a detected or classified contact, flags a contact that has not answered the identification friend or foe interrogation. It does not replace identification: the contact keeps its stage.

## 7.4 bis Neutrals

A scenario may place **neutral** units (merchant ships, a neutral country's forces). They form a passive third side:

- your sensors see them as any other contact (fog of war included); once **identified**, the contact takes the neutral frame (green square, NTDS or APP-6) and the mention "(neutral)" in the Contacts window; the map legend has a "Neutral" entry;
- no unit, yours or the AI's, engages them on its own, whatever the rules of engagement (hypothesis: neutrals announce themselves by transponder and AIS); the AI ignores them;
- only an explicit order (Attack, Fire) fires at a neutral; with geopolitics on, that fire counts as a strike on a neutral country (an overstep at every level, chapter 15);
- neutrals have no AI commander, follow the scenario's orders and never fire; their losses count for no side.

A missile or a mine stays blind: a seeker locked on the wrong ship or a mine laid on a shipping lane can hit a neutral.

## 7.5 Acting on a contact

Contacts are the targets of your attack orders. The interface gestures are described in chapter 6, section 6.6:

- **F1** with the pointer on a contact, or **Attack (N)** in its context or radial menu, makes the selected units attack the contact;
- **Shift+F1**, or **Attack with…**, chooses the weapon and the salvo;
- **Centre**, in the same menus, centres the map on the contact;
- when geopolitics is active, **Cyber operation** targets the unit behind the contact (chapter 15).

The **Fire** button on the card of one of your units also lists the contacts, from nearest to farthest, with their range (chapter 6, section 6.6).

The rules that authorise your units to fire on a contact of their own accord, and the log in which the shots are recorded, are described in chapter 8. What the weapons produce is covered in volume 2, chapter 6.
