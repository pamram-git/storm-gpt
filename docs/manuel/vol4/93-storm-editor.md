# 13. STORM Editor, l'éditeur dédié

STORM Editor est une application à part, installée avec STORM, qui ne sert qu'à construire des scénarios. Là où l'éditeur intégré (chapitre 2) est une fenêtre de STORM organisée en onglets, STORM Editor est organisé autour de la carte et suit quatre étapes : le cadre, les forces, les missions, les événements. On y travaille surtout à la souris : on glisse le matériel du catalogue sur la carte, on pose une mission avec sa forme, on l'étire par ses poignées, on y dépose les avions, on trace les routes point par point.

Les deux éditeurs écrivent **le même fichier de scénario** : un scénario commencé dans l'un se termine dans l'autre, et les gabarits d'emport sont partagés. Tout ce que décrivent les chapitres 4 à 12 vaut donc pour les deux. STORM Editor garde en plus, à côté du scénario, un petit fichier qui lui est propre (13.10).

L'interface de STORM Editor est en anglais. Ce chapitre cite ses libellés tels qu'ils apparaissent, avec leur sens en français à la première mention.

![STORM Editor à l'étape Missions : en haut les quatre étapes et les commandes, à gauche le panneau de l'étape, au centre la carte et sa légende, à droite la fiche de l'élément choisi, en bas la frise](img/xe-window.webp)

## 13.1 Lancer STORM Editor

| Depuis | Comment |
|---|---|
| Menu Démarrer de Windows | raccourci « STORM Editor », créé par l'installeur de STORM |
| Ligne de commande | `storm-editor.exe <scénario>.toml` ouvre directement ce scénario |
| Explorateur | l'exécutable `storm-editor.exe`, dans le dossier d'installation de STORM |
| Mac | l'application « STORM Editor », livrée avec STORM dans la même image disque : glissez les deux applications dans le dossier Applications. *Play in STORM* cherche STORM à côté de STORM Editor, puis dans les dossiers Applications |

Au démarrage, l'éditeur charge la base de matériels (le titre de la fenêtre l'indique tant qu'elle n'est pas prête), puis ouvre le scénario donné, ou un scénario vierge. S'il s'était arrêté avant un enregistrement, un bandeau propose de **restaurer** le travail non enregistré (*Restore*) ou de l'abandonner (*Discard*).

## 13.2 La fenêtre

| Zone | Contenu |
|---|---|
| Barre du haut | nom du fichier, suivi de « unsaved » tant qu'il reste des changements ; les quatre étapes ; *New*, *Open…*, *Save*, *Save as…* ; *Undo* et *Redo* (annuler, rétablir) ; la pastille des contrôles ; le bouton ☀ / ☾, qui passe l'interface et la carte en clair ou en sombre (le choix est gardé d'une session à l'autre) ; *Help* ; *Play in STORM* |
| Bandeau du cadre | théâtre, heure de départ (UTC), case *Night* (nuit), résumé de la météo et bouton *Season preset* (météo de saison), les camps |
| Panneau de gauche | ce que demande l'étape en cours |
| Carte | le scénario tel qu'il est, avec la recherche (13.8) et la légende |
| Panneau de droite | la fiche de l'élément choisi ; sans sélection, le résumé du scénario et la liste des contrôles |
| Frise | tout ce qui a une heure (13.7) |

**Les étapes** sont présentées comme les phases d'une opération, numérotées de 01 à 04 sur une bande de segments biseautés, comme une bande de cartouches : la phase en cours est en ambre, celles déjà parcourues en vert olive, celles à venir en gris. Un clic sur une phase y mène, dans n'importe quel ordre.

**La pastille des contrôles** reprend les contrôles en direct de l'éditeur intégré (2.12) : verte quand tout va bien (*Checks pass*), orange quand il reste des points à revoir, rouge en cas d'erreur ou quand le moteur refuse le scénario (*Engine refuses*). Le moteur construit le scénario un instant après chaque changement. Un clic sur la pastille mène au premier point ; la liste complète est dans le panneau de droite quand rien n'est sélectionné, et un clic sur un point ouvre l'élément en cause.

**Annuler et rétablir.** Chaque geste (une unité posée, une poignée tirée, un champ modifié) est une étape qu'on annule avec `Ctrl+Z` et qu'on rétablit avec `Ctrl+Y` ou `Ctrl+Maj+Z`.

**La légende**, ouverte au premier lancement en bas à droite de la carte (bouton *Hide legend* pour la refermer, *Legend* pour la rouvrir), explique chaque trait, cercle et point : couleurs des camps, zones de mission en tirets, hippodromes, objectifs en pointillés, zones de déclenchement en violet, routes en jaune, fronts météo, portées, poignées.

## 13.3 Étape 1 · Frame : le cadre

![L'étape Frame : théâtre, heure de départ avec la hauteur du soleil, météo et fronts, camps et pays, briefing, objectifs](img/xe-frame.webp)

**L'assistant.** *New scenario with the assistant…* ouvre l'assistant de création décrit en 2.3, le même que dans l'éditeur intégré : théâtre et date, camps, groupes de forces tout faits, objectifs et fin. Tout se retouche ensuite dans les étapes.

**Théâtre** (*Theatre*). Le choix d'un théâtre centre la carte et permet la **météo de saison** : *Season preset* dans le bandeau, ou les boutons *Winter*, *Spring*, *Summer*, *Autumn* du panneau, qui reprennent les normales du théâtre. Le théâtre n'est pas écrit dans le scénario : il est gardé dans le fichier propre de l'éditeur.

**Départ** (*Start (UTC)*). Une date et une heure, réglée au quart d'heure par le curseur. L'éditeur affiche la phase du jour sur le théâtre (jour, crépuscules, nuit) et la hauteur du soleil ; la case *Night* ombre sur la carte la partie dans la nuit, avec les trois crépuscules en dégradé.

**Météo** (*Weather*). Direction et force du vent, température, visibilité, nébulosité en huitièmes, base des nuages, précipitations et leur intensité. Un champ vide garde la valeur par défaut. Les **fronts** (froid, chaud, occlus, stationnaire) se posent au centre de la carte, puis se déplacent et se déforment par leurs poignées ; le chapitre 11 décrit leurs effets.

**Camps** (*Sides*). Le bleu est le joueur (*Player*) ou une IA ; le rouge est scripté (*Scripted* : il ne fait que ce que le scénario lui fait faire) ou une IA, avec son profil et sa difficulté (chapitre 8). La case *Geopolitics* active les territoires et l'escalade (11.4). Les **pays** sont répartis en trois colonnes, *Blue · allied*, *Neutral* et *Red · hostile* : par défaut, un camp a les pays de ses unités ; on glisse un pays d'une colonne à l'autre pour changer son alignement, et *Add a country…* en ajoute un qui n'a pas encore d'unité.

**Description et briefing.** La description résume le scénario dans la liste de STORM. Le briefing donne ses ordres à chaque camp : les puces *Blue* / *Red* choisissent le camp, *English* / *Français* la langue, et une coche marque ce qui est déjà écrit. STORM affiche le briefing de votre camp dans la langue de son interface, sinon dans l'autre (4.4.1).

**Objectifs** (*Objectives and victory*). Les boutons *Hold*, *Take*, *Deny*, *Destroy*, *Neutralise*, *Protect* et *Endure* (tenir, prendre, interdire, détruire, neutraliser, protéger, durer) posent un objectif pour le camp choisi, avec une zone de 25 km au centre de la carte (aucune pour durer). Sa fiche règle le camp, la valeur en points, la phase, le rayon ou l'heure limite, et, pour interdire, les domaines et le champ *Tolerance (enemy units allowed)* : la tolérance, nombre d'unités ennemies admises dans la zone (clé `allowed`, 0 par défaut ; 10.2.1). Passer l'objectif à un autre type efface la tolérance. Sa zone se déplace par la poignée du centre et se redimensionne par celle du bord. Le chapitre 10 décrit chaque type.

**Fin.** Durée en heures, objectifs qui terminent le scénario (ceux d'un camp, de l'un ou l'autre, des deux), marge de score, graine du hasard (4.4).

**Notes de conception** (*Design notes*). Un texte libre pour vous, gardé à côté du scénario ; STORM ne le lit pas.

## 13.4 Étape 2 · Forces

Le panneau de gauche a deux onglets : *Catalogue* et *Order of battle* (ordre de bataille).

### 13.4.1 Le catalogue

Le catalogue est celui de l'éditeur intégré (2.5.1) : champ de recherche (nom, classe, nom de navire, numéro de coque), liste des pays, raccourcis des pays déjà présents dans le scénario, filtres par domaine (*air*, *surface*, *subsurface*, *land*, *facility*), photo et caractéristiques de chaque plateforme. *Side* donne le camp des unités posées : *Auto* le déduit du pays.

Deux façons de poser une unité :

- **glisser** la plateforme sur la carte : elle se pose là où on la lâche ;
- **Place**, puis un clic sur la carte. Case *Place several* cochée, l'outil reste armé ; un trait tiré sur la carte pose une **rangée** d'unités régulièrement espacées (leur nombre se règle dans la barre d'aide au-dessus de la carte). Une rangée d'avions devient une seule ligne d'unités de ce nombre d'appareils.

Les valeurs par défaut viennent de la base : camp d'après le pays, base aérienne la plus proche pour un avion, altitude et vitesse de croisière du modèle. Un clic droit sur la carte, *Add platform here…*, pose la prochaine plateforme choisie à l'endroit du clic.

**La base aérienne** (*Air base*, en tête du catalogue) se glisse ou se pose de la même façon ; elle prend le nom de la ville ou de l'aérodrome le plus proche, tiré des paquets de carte installés. Sa fiche règle le nom, l'altitude, le stock de carburant et le stock de munitions (recherche d'une munition, puis nombre), et liste les avions qui y sont basés. Déplacer une base déplace ses avions avec elle.

### 13.4.2 L'ordre de bataille

![L'ordre de bataille en arbre : camps, bases aériennes et leurs avions, navires et les aéronefs embarqués](img/xe-oob.webp)

Les unités en arbre, par camp : les bases aériennes avec leurs avions, les navires avec les aéronefs qu'ils portent, puis les autres unités ; viennent ensuite les formations et les bases. Chaque ligne se **glisse** :

| Sur… | Effet |
|---|---|
| le titre d'un camp | l'unité change de camp |
| une base aérienne | elle devient sa base de rattachement |
| un navire | l'aéronef embarque à son bord |
| un porteur de son camp | l'unité terrestre commence à son bord (13.4.6) |
| une autre unité | l'unité passe avant elle dans le fichier |
| la carte | l'unité se déplace là |
| une zone de mission | l'unité reçoit un rôle dans la mission (13.5) |
| un événement ou la frise | l'unité devient un renfort (13.6, 13.7) |

### 13.4.3 Choisir et déplacer plusieurs unités

| Geste | Effet |
|---|---|
| `Ctrl+clic` (carte ou arbre) | ajoute ou retire une unité de la sélection |
| `Maj+clic` (arbre) | sélectionne une plage de lignes |
| `Maj+glisser` sur la carte | lasso : sélectionne les unités entourées (`Ctrl+Maj` ajoute à la sélection) |
| `Ctrl+A` (étape Forces) | sélectionne toutes les unités |
| glisser une unité choisie | déplace toute la sélection |
| `Ctrl+glisser` | copie l'unité, ou la sélection, là où on la lâche |
| `Suppr` | supprime la sélection |

Quand plusieurs unités sont choisies, le panneau de droite règle en une fois ce qu'elles ont en commun (camp, règles d'engagement, émissions, délai, emport…) : un champ dont les valeurs diffèrent reste vide et n'est écrit que si on le remplit.

### 13.4.4 La fiche d'unité

Photo, nom (pour un navire, la liste des navires nommés de la classe), clé de la plateforme, camp, pays (*Automatic* : celui du catalogue), nombre, base de rattachement (*None (airborne)* : en vol au départ), altitude pour un aéronef, immersion pour un sous-marin, vitesse, délai d'entrée (*Starts (min)*), émissions, règles d'engagement, missions de l'unité. Sur la carte, des cercles montrent ses **portées** : capteurs en trait plein, armes en pointillés (2.13).

### 13.4.5 Emports et gabarits d'emport

![Le cadre Loadout d'un Rafale Marine, points d'emport ouverts : armes de l'avion, emport en cours sous « Active stores », masse comparée à la charge utile, enregistrement comme gabarit](img/xe-loadout.webp)

La fiche d'un avion contient le cadre **Loadout** (emport) :

1. **Default** est l'emport par défaut de la base. Les boutons suivants sont les **configurations publiées** de l'avion, quand la base en connaît, puis vos **gabarits**, marqués d'une étoile (★). Un clic applique l'emport.
2. **Edit the stations** ouvre les groupes de points d'emport de l'avion. On **glisse** une arme de la liste sur un groupe pour en ajouter une (ou on double-clique dessus) ; un clic sur une arme posée dans un groupe en retire une. Chaque groupe affiche son nombre d'armes sur sa capacité, et l'éditeur refuse d'en ajouter au-delà. Les armes qui ne se rangent sur aucun groupe de points d'emport sont réunies sous **Active stores**.
3. La masse totale de l'emport est comparée à la **charge utile** maximale de l'avion ; « over the payload » signale un dépassement.
4. **Save as template** enregistre l'emport comme gabarit, sous le nom de votre choix, dans `Documents\STORM\gabarits-emports.toml`. Le gabarit est aussitôt proposé pour tous les avions du même modèle, ici comme dans l'éditeur intégré de STORM (liste « Gabarit d'emport » de la fiche d'unité).

:::conseil
Préparez une fois pour toutes les emports types d'une flotte (supériorité aérienne, frappe, reconnaissance) et enregistrez-les comme gabarits : ils servent ensuite dans tous vos scénarios et dans les deux éditeurs.
:::

### 13.4.6 Troupes à bord au départ

Une unité terrestre peut commencer à bord d'un véhicule, d'un navire ou d'un aéronef de son camp (clé `embarked_in`, 5.2.9). Deux gestes :

- **glisser** sa ligne de l'ordre de bataille sur celle du porteur. Une équipe ou une section d'infanterie embarque sur un véhicule terrestre, un navire ou un aéronef ; un véhicule, sur un navire ou un aéronef seulement. Sur une autre unité, la ligne passe seulement avant elle dans le fichier ;
- clic droit sur l'unité, *Embark in (start)*, puis le porteur dans la liste des unités de son camp ; *Not embarked* l'en fait descendre.

L'unité prend la position du porteur, et sa ligne de l'ordre de bataille porte « ▣ » suivi du nom du porteur. Le menu et le glisser-déposer ne demandent qu'une unité unique des deux côtés ; ils ne vérifient pas la place à bord : c'est le chargement du scénario qui refuse un porteur trop plein (5.2.8).

Un porteur qui a des unités à bord reçoit dans son clic droit *Set units down at…* (*Drop units at…* pour un aéronef) : la liste propose les points de sa route ou de sa patrouille, ou sa destination ; le point choisi devient sa clé `disembark_at` (ou `airdrop_at`). *Nowhere (by order in play)* retire la clé : la dépose se commandera alors pendant la partie.

## 13.5 Étape 3 · Missions

![Une CAP posée par l'outil, son hippodrome et ses poignées ; des avions déposés sur la zone proposent leurs rôles ; à droite, ce que demande la mission (« What it takes »)](img/xe-missions.webp)

### 13.5.1 Poser une mission

Choisissez le camp (*Blue* ou *Red*), puis un outil. La mission est posée au centre de la carte avec sa forme habituelle et ses valeurs par défaut :

| Outil | Type écrit dans le fichier | Forme | Défauts |
|---|---|---|---|
| *+ CAP* | `patrouille-aerienne` | hippodrome de 60 km | 9 000 m, 2 avions en station, relève |
| *+ Strike* | `frappe` | rectangle de 40 × 30 km | 7 000 m, cibles navires et terre |
| *+ Recon* | `reconnaissance` | cercle de 25 km | 6 000 m |
| *+ Naval patrol* | `patrouille-navale` | rectangle de 80 × 60 km | |
| *+ Tanker track* | `ravitailleur` | hippodrome de 80 km | 8 000 m, 1 avion en station |
| *+ AEW* | `guet-aerien` | hippodrome de 60 km | 9 000 m, 1 avion en station |
| *+ Resupply* | `ravitaillement` | ligne de base à base | rotations jusqu'à la fin (13.5.5) |

Un clic droit sur la carte, *New blue mission here* (ou *red*, selon le camp choisi), pose aussi une mission d'un de ces onze types, avec un cercle de 20 km : *Combat air patrol*, *Fighter sweep*, *Strike*, *SEAD*, *Airborne early warning*, *Air refuelling*, *Reconnaissance*, *Sea patrol*, *ASW patrol*, *Ground attack*, *Ground defence*. Le chapitre 6 décrit chaque type.

### 13.5.2 Les poignées

La mission choisie montre ses poignées :

| Poignée | Effet |
|---|---|
| centre | déplace toute la mission |
| extrémités d'un hippodrome | le tournent et l'étirent (10 km au moins) |
| coins d'un rectangle ou d'une zone | la déforment |
| poignée orange au-dessus d'une zone | la fait tourner autour de son centre |
| bord d'un cercle | change son rayon |

Les deux extrémités d'un hippodrome sont écrites comme deux points de station de la mission (6.4) ; la zone de la mission est le cercle qui les entoure.

### 13.5.3 Les unités de la mission

On **dépose** une unité sur la zone d'une mission : depuis la liste *Units without a mission* (unités sans mission) du panneau de gauche, depuis l'ordre de bataille, ou en la glissant sur la carte à l'étape Missions. Une plateforme glissée du catalogue sur une zone est posée, puis reçoit un rôle. Un menu propose les rôles possibles :

- **Assign** : l'unité rejoint la mission, si son domaine convient au type de mission ;
- **Escort** : pour un avion, une mission d'escorte de cette mission est créée (ou complétée) ;
- **Tanker** : pour un ravitailleur, un hippodrome de ravitaillement est créé là où l'IA le placerait, et la mission est marquée comme ravitaillée.

### 13.5.4 La fiche de mission

Nom (le renommage suit dans les escortes, les enchaînements et les événements), camp, type (*CAP*, *Sweep*, *Strike*, *SEAD*, *Recon*, *AEW*, *Tanker*, *Naval patrol*, *ASW*), altitude au curseur, cibles d'une frappe (navires, terre), nombre d'avions **en station** et **relève** pour une mission permanente, ravitaillement en vol, départ (*Starts (min)*), heure sur l'objectif d'une frappe ou d'une suppression. La fenêtre de la mission se règle aussi en glissant son repère sur la frise.

Le cadre **What it takes** calcule, avec les règles du moteur et de l'IA, ce que demande la mission : nombre d'avions nécessaires pour tenir le nombre voulu en station (la moitié en station avec relève), nombre d'avions affectés et ce qui manque, carburant d'une sortie comparé aux réservoirs, et, si le carburant manque, le nombre de ravitailleurs en station et au total. Le cadre liste enfin les unités affectées, les escortes et les missions de ravitaillement proches (dans les 400 km).

Le nombre d'appareils en station s'écrit dans le scénario (clé `on_station`, 6.8) ; STORM l'affiche dans sa fenêtre Missions. Si les avions affectés ne peuvent pas tenir ce nombre en station (la moitié d'entre eux avec la relève, tous sans), le cadre le dit en rouge et les contrôles le signalent par un point à revoir, avec le nombre d'avions qu'il faut.

### 13.5.5 Le ravitaillement d'une base par avion

**+ Resupply** (deux bases au moins) pose une mission de ravitaillement (6.5) : une ligne en tirets relie la base de départ, choisie parmi celles qui ont un stock de munitions, à la base la plus proche. Sa fiche règle les bases (*From*, *To*), le départ, les rotations jusqu'à la fin (sinon un seul voyage) et le **chargement par rotation**, choisi dans le stock de la base de départ et limité à ce stock. Déposez un avion de transport (A400M, C-130…) sur la ligne en tirets, depuis le catalogue ou la carte, ou choisissez-le dans *Add an aircraft…* : il est basé à la base de départ, y charge, vole jusqu'à l'autre base et décharge dans son stock, où réarment les avions qui y sont basés. Les contrôles signalent une mission sans rien à transporter.

### 13.5.6 Les routes

![Une route à plusieurs segments choisie : ses points, les anneaux d'insertion au milieu des segments, et sa fiche avec les unités qui la suivent](img/xe-route.webp)

Une route est un itinéraire au sens du chapitre 5 (`[[route]]`, 5.6) : une ligne nommée de points que des unités suivent une fois (`route`) ou patrouillent en boucle (`patrol`). L'interface de STORM Editor dit *route*, ce chapitre aussi.

**Tracer.** *+ Draw route* dans le panneau des missions, ou clic droit sur la carte › *Draw route from here* (la route part du point du clic) :

| Geste | Effet |
|---|---|
| clic | ajoute un point |
| double-clic ou `Entrée` | termine la route (deux points au moins) |
| `Retour arrière` ou clic droit | reprend le dernier point |
| `Échap` | abandonne la route |

Pendant le tracé, le segment suit le pointeur en tirets. La route terminée reçoit un nom (« Route 1 », « Route 2 »…) et est choisie.

**Modifier.** Un clic sur la ligne d'une route la choisit et montre ses poignées : un point se **glisse** ; l'**anneau** au milieu de chaque segment, glissé, insère un point ; un clic droit sur un point propose de le **supprimer** (une route garde deux points) ou de faire **partir la route de ce point** ; la poignée centrale déplace toute la route. Un clic droit sur la ligne propose : renommer, inverser le sens, dupliquer, centrer la carte, supprimer.

**Affecter.** Une unité déposée sur la ligne d'une route (depuis une liste, ou glissée sur la carte à l'étape Missions) propose : la **suivre une fois**, elle s'arrête alors au dernier point ; la **patrouiller** en boucle ; ou seulement se **déplacer** là. Une unité n'a qu'une façon de se déplacer à la fois : suivre une route efface sa destination (`goto`) ou sa patrouille.

**La fiche de route** donne le nom (le renommage suit dans les unités), le nombre de points, la longueur en kilomètres et en milles nautiques, la liste des points avec leurs coordonnées, et les unités qui suivent la route ou la patrouillent, avec pour chacune son **temps de parcours** : à sa vitesse si elle en a une, sinon à la vitesse maximale du modèle. *Add a unit* en ajoute une ; *Reverse direction* inverse le sens ; *Remove route* la supprime, et les unités qui la suivaient restent où elles sont.

## 13.6 Étape 4 · Events : les événements

![Le constructeur d'événements : déclencheur, conditions et actions ; la zone de déclenchement dessinée sur la carte](img/xe-events.webp)

*New event, triggered by* crée un événement déclenché par l'heure (*Time*), l'entrée dans une zone (*Zone entered*), la perte d'unités désignées (*Units lost*), les pertes d'un camp (*Side losses*) ou un objectif (*Objective*). Le **constructeur** de l'événement choisi règle :

- le déclencheur et ses valeurs, puis des **conditions** supplémentaires (*+ Condition* : toutes doivent être vraies) ;
- ce qui se passe : renforts (unités tenues hors du monde jusqu'à l'événement), missions lancées (tenues en attente jusque-là), missions annulées, message en anglais et en français, nouvelles règles d'engagement d'un camp, fin du scénario.

Les zones des déclencheurs et des conditions sont dessinées sur la carte en violet ; celle du déclencheur de l'événement choisi se déplace et se redimensionne par ses poignées. Les événements à heure sont des repères sur la frise.

**Renforts.** Une unité déposée sur un événement arrive quand il se déclenche ; déposée sur la frise, elle arrive à l'heure du point de dépôt.

La case *Show the TOML of the section* affiche le texte des événements (chapitre 9) : on peut y régler ce que le constructeur ne montre pas, puis *Apply*. C'est le cas de l'heure aléatoire d'un déclencheur à heure (`jitter_min`, 9.5.1).

## 13.7 La frise

La frise, en bas de la fenêtre, montre tout ce qui a une heure : unités et formations à délai, missions, événements à heure, objectifs « durer », étapes de la météo, fin du scénario. On **glisse** un repère pour changer son heure, par pas de 5 minutes ; on dépose une plateforme du catalogue ou une unité sur la frise pour en faire un renfort à cette heure. Un clic sur un nom ouvre l'élément.

## 13.8 La carte

**Clic droit.** Sur une unité, une formation, une base, une zone de mission, une route ou un point de route, ou sur un point vide, un menu donne les actions possibles à cet endroit :

| Sur… | Actions |
|---|---|
| une unité | modifier, renommer, camp, règles d'engagement, émissions, emport (avion), base de rattachement, embarquer ou débarquer, embarquer dans un porteur au départ, déposer ou larguer les unités à bord (13.4.6), affecter à une mission ou l'en retirer, route ou patrouille, délai d'entrée, placer sur la frise, copier, dupliquer, supprimer |
| une formation | modifier, renommer, camp, règles d'engagement, émissions, délai d'entrée, dupliquer, centrer, supprimer |
| une base aérienne | modifier (nom, stocks), renommer, avions basés, centrer, supprimer |
| une zone de mission | modifier, renommer, type, camp, unités affectées, centrer, supprimer |
| une route, un point de route | 13.5.6 |
| ravitailler une base par avion | 13.5.5 |
| un point vide | ajouter une plateforme ou une base aérienne ici, nouvelle mission du camp choisi ici, tracer une route d'ici, coller l'unité copiée, centrer la carte |

Chaque action se fait en une étape d'annulation.

![Le menu du clic droit sur un navire](img/xe-menu.webp)

**Recherche** (`Ctrl+F`, case en haut à droite). Elle trouve les lieux des paquets de carte installés (villes, villages, aérodromes, ports), les unités, formations et bases du scénario, et des coordonnées (« 55.2 18.4 », « 55°12'N 18°24'E »). La carte s'y centre et un repère jaune marque le point. La première recherche construit l'index des lieux, ce qui peut prendre quelques secondes.

## 13.9 Jouer le scénario

**Play in STORM** enregistre le scénario, puis lance STORM sur lui : STORM s'ouvre sur le briefing, et STORM Editor attend, le bouton grisé. Quand STORM se ferme, l'éditeur revient avec un message. Si les contrôles trouvent des erreurs, l'éditeur demande d'abord s'il faut jouer quand même : le moteur peut refuser le scénario.

L'essai de 10 minutes (2.14) se fait dans l'éditeur intégré : ouvrez-y le scénario.

## 13.10 Les fichiers

| Fichier | Contenu |
|---|---|
| `<scénario>.toml` | le scénario, lu par STORM (chapitres 4 à 12) |
| `<scénario>.editor.json` | les données propres de STORM Editor, à côté du scénario : théâtre, étape et vue de la carte, notes de conception, pays ajoutés à la main. STORM ne le lit pas |
| `Documents\STORM\gabarits-emports.toml` | les gabarits d'emport, partagés avec l'éditeur intégré |

*Save as…* enregistre le scénario et son fichier propre sous un nouveau nom. Pour partir d'un scénario intégré à STORM sans le modifier, ouvrez-le puis enregistrez-le d'abord sous un autre nom avec *Save as…*. Un instant après chaque changement, le travail non enregistré est gardé dans une copie de secours, proposée au démarrage suivant si l'éditeur s'est arrêté avant l'enregistrement.

## 13.11 Aide et raccourcis

Le bouton *Help* (`F1`) ouvre une aide résumée de l'éditeur, en anglais ou en français, avec un sommaire.

| Touche | Action |
|---|---|
| `Ctrl+S` | enregistrer |
| `Ctrl+Z` ; `Ctrl+Y` ou `Ctrl+Maj+Z` | annuler ; rétablir |
| `Ctrl+F` | chercher sur la carte |
| `Ctrl+A` | choisir toutes les unités (étape Forces) |
| `Suppr` | supprimer les unités, la formation, la base ou la route choisies |
| `Échap` | arrêter de poser, vider la sélection, abandonner une route en cours, fermer l'aide |
| `Entrée`, `Retour arrière` | terminer une route, reprendre son dernier point |
| `F1` | ouvrir ou fermer l'aide |

Sur Mac, `⌘` remplace `Ctrl` (`⌘S`, `⌘Z`, `⌘` + clic pour ajouter une unité à la sélection, `⌘` + glisser pour copier) : l'aide et les infobulles l'écrivent ainsi.

![L'aide de STORM Editor](img/xe-help.webp)

## 13.12 Quel éditeur choisir ?

Les deux éditeurs lisent et écrivent le même fichier ; on peut passer de l'un à l'autre à tout moment.

| Pour… | Choisir |
|---|---|
| poser rapidement des forces, des missions et des routes à la souris | STORM Editor |
| régler les besoins d'une mission aérienne (avions en station, carburant, ravitailleurs) | STORM Editor |
| tester dix minutes sans lancer de partie | éditeur intégré (2.14) |
| champs de mines, zones de brouillage, espace, cyber, tables de comportement | éditeur intégré, ou le fichier (chapitres 7 et 11) |
| un réglage qu'aucun éditeur ne montre | le fichier, dans un éditeur de texte (chapitre 4) |
