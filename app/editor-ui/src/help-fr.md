# STORM Editor

STORM Editor construit les scénarios de STORM sur une carte. On prend le matériel dans un catalogue illustré, on le dépose sur la carte, on dessine missions, routes et zones à la souris, et on vérifie le scénario au fil de l'eau. L'éditeur écrit le même fichier de scénario (TOML) que l'éditeur intégré à STORM : un scénario fait ici s'ouvre là-bas, et inversement.

L'interface est en anglais ; cette aide en cite les libellés tels qu'ils apparaissent. Le travail suit quatre étapes, présentées en haut de la fenêtre comme les phases d'une opération : **01 Frame** (cadre), **02 Forces**, **03 Missions**, **04 Events** (événements), la phase en cours en ambre, celles déjà parcourues en vert olive. On peut revenir à tout moment à n'importe quelle phase.

## Démarrage rapide

1. **New** (ou **Open…** pour un scénario existant). À l'étape Frame, **New scenario with the assistant…** prépare en quatre questions un théâtre, les camps, des groupes de forces tout faits et des objectifs.
2. **Frame** : théâtre, date et heure de départ, météo, camps (joueur, IA ou scripté), briefing, objectifs, fin.
3. **Forces** : glissez les plateformes du catalogue sur la carte. Les avions vont à la base aérienne la plus proche.
4. **Missions** : posez une CAP, une frappe ou une patrouille avec les boutons d'outils, puis déposez avions ou navires sur sa zone. Tracez des routes pour les unités qui doivent suivre un chemin.
5. **Events** : renforts, messages, changements de règles d'engagement, fin du scénario, déclenchés par l'heure, une zone, des pertes ou un objectif.
6. **Save** (Ctrl+S), puis **▶ Play in STORM** : STORM s'ouvre sur le briefing du scénario ; l'éditeur revient quand STORM se ferme.

## La fenêtre

| Zone | Contenu |
|---|---|
| Barre du haut | nom du fichier (« unsaved » s'il reste des changements), les quatre étapes, New, Open…, Save, Save as…, Undo, Redo, la pastille des contrôles, le bouton ☀ / ☾ (interface et carte claires ou sombres), Help, Play in STORM |
| Bandeau du cadre | théâtre, départ (UTC), Night, résumé de la météo et Season preset, les camps |
| Panneau de gauche | ce dont l'étape a besoin : le cadre, le catalogue et l'ordre de bataille, les outils de mission, les événements |
| Carte | le scénario tel qu'il est ; recherche en haut à droite (Ctrl+F) ; bouton Legend en bas à droite |
| Panneau de droite | l'élément choisi (unité, base, mission, route, événement) ; sans sélection, le résumé du scénario et ses contrôles |
| Frise | tout ce qui a une heure : unités à délai, missions, événements, la fin |

La **pastille des contrôles** est verte (« Checks pass »), orange (points à revoir) ou rouge (erreurs, ou « Engine refuses »). Un clic mène au premier point ; la liste est dans le panneau de droite quand rien n'est sélectionné. Le moteur contrôle le scénario un instant après chaque changement.

## Étape 1 · Frame

- **Theatre** : centre la carte et donne les normales de saison de la météo (**Season preset**). Le théâtre est gardé dans le fichier propre de l'éditeur, pas dans le scénario.
- **Start (UTC)** : date et heure. La hauteur du soleil sur le théâtre est affichée ; case **Night** cochée, la partie dans la nuit est ombrée sur la carte.
- **Weather** : vent, température, visibilité, nuages, précipitations. **Fronts** : froid, chaud, occlus ou stationnaire, posés sur la carte et déplacés par leurs poignées.
- **Sides** : le bleu est le joueur ou une IA ; le rouge est scripté ou une IA (profil et difficulté). **Geopolitics** ajoute territoires et escalade. Les pays se glissent entre les colonnes Blue, Neutral et Red.
- **Description** : le résumé affiché dans la liste de STORM. **Briefing** : un texte par camp (*Blue*, *Red*) et par langue (*English*, *Français*) ; STORM montre celui du camp du joueur dans la langue de son interface.
- **Objectives and victory** : Hold (tenir), Take (prendre), Deny (interdire), Destroy (détruire), Neutralise (neutraliser), Protect (protéger), Endure (durer), pour un camp, avec une valeur en points et une phase. Pour Deny, choisissez les domaines et la **Tolerance (enemy units allowed)** (unités ennemies admises dans la zone, 0 par défaut). Les zones se dessinent sur la carte et se déplacent par leurs poignées.
- **Fin** : durée, objectifs qui terminent le scénario, marge de score, graine du hasard.
- **Design notes** : vos notes, gardées à côté du scénario ; STORM ne les lit pas.

## Étape 2 · Forces

**Catalogue.** Cherchez par nom, classe, nom de navire ou numéro de coque ; filtrez par pays (avec les raccourcis des pays déjà présents) et par domaine (air, surface, sous-marin, terre, installations). **Side** « Auto » donne le camp d'après le pays. Deux façons de poser :

- glisser une plateforme sur la carte ;
- **Place**, puis un clic sur la carte. Case **Place several** cochée, tracez une ligne sur la carte pour poser une rangée d'unités.

**Air base** (en tête du catalogue) : déposée sur la carte, elle prend le nom de la ville ou de l'aérodrome le plus proche. Son panneau donne l'altitude (**Elevation**), le stock de carburant (**Fuel stock (kg)**), le stock de munitions (**Add a munition**) et les avions qui y sont basés. Sans stock de munitions, les avions se réarment librement ; sans stock de carburant, ils se ravitaillent librement (ou reçoivent dix pleins dès que la base a un stock de munitions).

**Order of battle.** Les unités en arbre : camps, bases aériennes et leurs avions, navires et les aéronefs qu'ils portent. Glissez une ligne sur un camp (changement de camp), une base (base de rattachement), un navire (embarquement), une autre unité (ordre), la carte, une zone de mission ou la frise.

**Choisir plusieurs unités.** Ctrl+clic (carte ou arbre), Maj+clic (plage dans l'arbre), Maj+glisser sur la carte (lasso ; Ctrl+Maj ajoute), Ctrl+A (toutes les unités). Le panneau de droite règle alors en une fois ce qu'elles ont en commun. Glisser l'une d'elles les déplace toutes ; **Ctrl+glisser les copie**.

**Le panneau d'une unité.** Photo, nom (navire nommé pris dans la liste de la base), camp, pays, nombre, base de rattachement, altitude ou immersion, vitesse, délai d'entrée, émissions, règles d'engagement, missions. Les cercles sur la carte sont ses portées de capteurs (trait plein) et d'armes (pointillés).

**Emports d'un avion.** Dans le cadre Loadout :

- **Default** est l'emport par défaut de la base ; les autres boutons sont les configurations publiées de l'avion et vos gabarits (★) ;
- **Edit the stations** : glissez une arme sur un groupe de points d'emport (ou double-cliquez dessus) pour en ajouter une ; cliquez dessus dans le groupe pour en retirer une. La masse est comparée à la charge utile. Les armes qui ne se rangent sur aucun groupe de points d'emport sont listées sous « Active stores » ;
- **Save as template** écrit l'emport dans `Documents\STORM\gabarits-emports.toml` (Windows) ou `Documents/STORM/gabarits-emports.toml` (Mac). Le gabarit est proposé pour tous les avions du même modèle, ici et dans l'éditeur intégré à STORM (liste « Gabarit d'emport »).

**Troupes à bord au départ.** Une unité terrestre unique peut commencer à bord d'un véhicule, d'un navire ou d'un aéronef unique de son camp : glissez sa ligne de l'ordre de bataille sur celle du porteur, ou clic droit › **Embark in (start)** (**Not embarked** l'en fait descendre). Sa ligne porte « ▣ » et le nom du porteur. Le porteur reçoit alors dans son clic droit **Set units down at…** (**Drop units at…** pour un aéronef) : un point de sa route ou sa destination ; **Nowhere (by order in play)** laisse la dépose aux ordres pendant la partie. La place à bord est vérifiée au chargement du scénario, pas dans l'éditeur.

## Étape 3 · Missions

**Outils de mission.** Choisissez le camp, puis **+ CAP**, **+ Strike**, **+ Recon**, **+ Naval patrol**, **+ Tanker track**, **+ AEW** ou **+ Resupply** : la mission est posée au centre de la carte avec sa forme habituelle (hippodrome, rectangle ou cercle). Ses **poignées** :

| Poignée | Effet |
|---|---|
| centre | déplace la mission |
| extrémités d'un hippodrome | le tournent et l'étirent |
| coins d'une zone | la déforment |
| poignée orange au-dessus d'une zone | la fait tourner |
| bord d'un cercle | change son rayon |

**Unités en mission.** Déposez un avion, un navire, un ravitailleur ou des escorteurs sur la zone (depuis la liste « Units without a mission » ou depuis la carte) : un menu demande le rôle (affecter, escorter, ravitailler). Le panneau de la mission affiche **What it takes** : avions nécessaires pour le nombre en station (avec relève ; en rouge, et signalé par les contrôles, quand les avions affectés ne peuvent pas le tenir), carburant par sortie, ravitailleurs. Il règle aussi le type (CAP, Sweep, Strike, SEAD, Recon, AEW, Tanker, Naval patrol, ASW), l'altitude, les cibles d'une frappe (Ships, Land), le nombre d'avions **On station** (− / +, de 1 à 12, écrit dans le scénario et affiché par STORM dans sa fenêtre Missions) et la relève (**Relief**) d'une mission permanente, le ravitaillement en vol (**Refuelling from tankers**), le départ (**Starts (min)**) et l'heure sur l'objectif d'une frappe ou d'une suppression.

**Ravitaillement d'une base.** **+ Resupply** relie par une ligne en tirets une base qui a un stock de munitions à la base la plus proche. Choisissez à droite les bases et le chargement par rotation (pris dans le stock de la base de départ), puis déposez un avion de transport (A400M, C-130…) sur la ligne : il charge au départ et livre l'autre base, en rotations jusqu'à la fin.

**Routes.** **+ Draw route** (ou clic droit sur la carte › Draw route from here) :

- un clic par point ; **double-clic** ou **Entrée** termine la route ; **Retour arrière** (ou un clic droit) reprend le dernier point ; **Échap** annule ;
- choisissez une route (clic sur sa ligne) pour afficher ses poignées : glissez un point pour le déplacer, glissez le petit **anneau** au milieu d'un segment pour insérer un point, clic droit sur un point pour le supprimer, glissez la poignée centrale pour déplacer toute la route ;
- déposez une unité sur la ligne : elle **suit la route une fois** (et s'arrête au dernier point) ou la **patrouille** en boucle ;
- le panneau de la route donne sa longueur, ses points, les unités qui la suivent et leur temps de parcours ; clic droit sur la ligne pour la renommer, l'inverser, la dupliquer, la centrer ou la supprimer.

## Étape 4 · Events

**New event, triggered by** Time (heure), Zone entered (zone atteinte), Units lost (unités perdues), Side losses (pertes d'un camp) ou Objective (objectif). Le constructeur règle ensuite les conditions (toutes doivent être vraies) et ce qui se passe : renforts, missions lancées ou annulées, message (anglais et français), changement des règles d'engagement, fin du scénario. Les zones de déclenchement se dessinent sur la carte avec des poignées ; les événements à heure sont des repères sur la frise.

**Renforts** : déposez une unité sur un événement (elle arrive quand il se déclenche) ou sur la frise (elle arrive à cette heure).

« Show the TOML of the section » donne le texte des événements, pour ce que le constructeur n'affiche pas.

## Ce qui se règle ailleurs

L'éditeur garde dans le fichier tout ce qu'il ne montre pas. Ces réglages se font dans l'éditeur intégré à STORM (manuel, volume 4, chapitre 2) :

- **En alerte au sol** (fiche d'unité, avion basé) : l'avion attend armé à sa base et décolle sur ordre ; si vous le placez sur la carte ou lui donnez une route, une patrouille ou une destination dans STORM Editor, il n'est plus en alerte ;
- **Ligne de largage stricte** (mission de frappe) : les avions tirent depuis une ligne autour de la zone, avec **Distance de largage (km)**, **Vol des munitions (min)** et **Règle de largage** ;
- **Axe de l'hippodrome** d'une mission de soutien électronique (deux points à 10 km au moins, **Tracer sur la carte**) ;
- onglet **Fichier** › **Sections avancées (texte TOML)** : batteries, cibles planifiées, **Réserve de feu**, **Économie des munitions**, tactiques aériennes, zones d'engagement, etc. **Appliquer** remplace la section entière ; un texte vide la retire. Les guillemets typographiques (“ ”, « ») saisis par le système redeviennent des guillemets droits en quittant le champ et avant l'application.

Le paragraphe 13.12 du manuel (« Quel éditeur choisir ? ») et le paragraphe 2.16 (« Ce qui se règle dans le fichier ») font le point.

## Frise

Glissez un repère (pas de 5 min) pour changer son heure ; Ctrl+Z annule. Déposez une plateforme ou une unité sur la frise pour en faire un renfort à cette heure. Un clic sur un nom ouvre l'élément.

## Carte

- **Clic droit** sur une unité, une formation, une base, une zone de mission, une route ou un point vide : les actions possibles à cet endroit (modifier, renommer, camp, règles d'engagement, émissions, emport, base de rattachement, embarquement, troupes à bord et point de dépose, missions, routes, délai, copier, dupliquer, supprimer ; sur la carte : ajouter une plateforme ou une base, nouvelle mission, tracer une route, coller, centrer).
- **Recherche** (Ctrl+F) : lieux des paquets de carte installés, unités, formations et bases du scénario, coordonnées (« 55.2 18.4 », « 55°12'N 18°24'E »).
- **Legend** : ce que veut dire chaque trait, cercle et point.

## Fichiers

| Fichier | Contenu |
|---|---|
| `<scénario>.toml` | le scénario, lu par STORM |
| `<scénario>.editor.json` | les données propres de l'éditeur à côté : théâtre, étape, vue, notes de conception |
| `Documents\STORM\gabarits-emports.toml` (Mac : `Documents/STORM/gabarits-emports.toml`) | gabarits d'emport, partagés avec STORM |

Si l'éditeur s'arrête avant l'enregistrement, il propose au démarrage suivant de **restaurer** (Restore) le travail non enregistré.

## Touches

| Touche | Action |
|---|---|
| Ctrl+S | enregistrer |
| Ctrl+Z, Ctrl+Y (ou Ctrl+Maj+Z) | annuler, rétablir |
| Ctrl+F | chercher sur la carte |
| Ctrl+A | choisir toutes les unités (étape Forces) |
| Suppr | supprimer les unités, la formation, la base ou la route choisies |
| Échap | arrêter de poser, vider la sélection, abandonner une route en cours de tracé |
| Entrée, Retour arrière | terminer une route, reprendre son dernier point |
| F1 | cette aide |
