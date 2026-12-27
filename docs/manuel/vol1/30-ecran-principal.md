# 3. L'écran principal

Ce chapitre décrit ce que vous voyez une fois un scénario lancé : la fenêtre de la carte, sa barre de menus, son bandeau du temps, et les fenêtres annexes qui s'ouvrent autour d'elle. Il fait le tour de chaque menu pour que vous sachiez où chercher une commande ; les chapitres suivants détaillent chaque domaine.

| Section | Question |
|---|---|
| 3.1 Vue d'ensemble | Comment l'écran est-il organisé ? |
| 3.2 La barre de menus | Que contient chaque menu ? |
| 3.3 Le bandeau du temps | Comment lire l'heure et la compression ? |
| 3.4 Le bandeau de sélection et les messages | Qu'est-ce qui est sélectionné, et que dit STORM ? |
| 3.5 Les fenêtres | Comment ouvrir, placer et fermer les fenêtres ? |
| 3.6 La palette de commandes | Comment trouver une commande sans parcourir les menus ? |
| 3.7 Sauvegarder et charger | Comment interrompre une simulation et la reprendre ? |

## 3.1 Vue d'ensemble

STORM s'ouvre dans une seule grande fenêtre, la **fenêtre de la carte**, intitulée « STORM : » suivi du nom du scénario en cours. De haut en bas, elle comprend :

1. le **bandeau d'exercice**, une fine bande qui rappelle le nom du scénario (« EXERCICE — … — NON CLASSIFIÉ »). Vous pouvez le masquer par **Affichage › Bandeau d'exercice** ;
2. la **barre de menus**, avec le menu STORM à gauche, puis Temps, Affichage, Fenêtres, Commandement, Éditeurs, Options et Aide ; à son extrémité droite, un rappel « Palette de commandes Ctrl+K » ;
3. le **bandeau du temps**, qui regroupe de gauche à droite le groupe date-heure, les commandes du temps, la jauge de compression, la sélection en cours, les arrêts automatiques et une zone de messages ;
4. la **carte**, qui occupe tout le reste de l'écran. La légende s'y affiche par défaut dans un coin ; elle ne liste que ce que la carte montre au moment présent.

Tout le reste (fiche d'unité, contacts, journal, missions, options…) s'ouvre dans des **fenêtres séparées** que vous placez où vous voulez, y compris sur un second écran (section 3.5).

:::conseil
STORM se commande aussi bien au clavier qu'à la souris. Les raccourcis sont affichés en face de chaque commande dans les menus ; l'annexe A les rassemble tous.
:::

## 3.2 La barre de menus

Un clic sur le titre d'un menu l'ouvre ; une fois un menu ouvert, il suffit de survoler les autres titres pour passer de l'un à l'autre. Un clic en dehors, ou la touche **Échap**, le referme. Les commandes précédées d'une case sont des interrupteurs : la case est cochée quand l'élément est actif. Une flèche **›** signale un sous-menu.

Les raccourcis indiqués ci-dessous sont ceux du jeu de touches proposé par défaut. Vous pouvez en changer ou modifier une touche dans **Options › Raccourcis clavier…** (chapitre 17) ; les menus affichent alors vos propres touches.

### 3.2.1 Le menu STORM

![Le menu STORM : accueil, simulations, briefing, sauvegarde, débriefing, rejeu et sortie](img/menu-storm.webp)

Le premier menu porte le nom du logiciel. Il regroupe ce qui concerne la simulation dans son ensemble.

| Commande | Raccourci | Effet |
|---|---|---|
| Accueil | | revient à l'écran d'accueil et à la liste des scénarios |
| Nouvelle simulation… | | ouvre la liste des scénarios de l'écran d'accueil |
| Créer un scénario… | | ouvre l'éditeur de scénario sur un scénario vierge |
| Ouvrir un scénario… | | ouvre la liste des scénarios de l'écran d'accueil |
| Briefing | | rouvre la fenêtre du briefing du scénario en cours |
| Sauvegarder | Ctrl+S | enregistre la simulation en cours (section 3.7) |
| Charger… | Ctrl+O | ouvre la liste des sauvegardes (section 3.7) |
| Débriefing | | ouvre la fenêtre du débriefing (chapitre 16) |
| Rejeu | | ouvre la barre de rejeu (chapitre 16, section 16.7) |
| Quitter | Alt+F4 | ferme STORM |

L'écran d'accueil et le lancement d'un scénario sont décrits au chapitre 1 ; la création de scénarios fait l'objet du volume 4.

### 3.2.2 Le menu Temps

![Le menu Temps (Time) : pause et lecture, accélération, ralentissement, avance jusqu'à une heure, arrêts automatiques](img/menu-time.webp)

| Commande | Raccourci | Effet |
|---|---|---|
| Pause / lecture | Espace | suspend ou relance l'écoulement du temps |
| Plus vite | + | passe au palier de compression supérieur |
| Plus lent | − | passe au palier de compression inférieur |
| Avancer jusqu'à… | | fait avancer le temps au plus vite jusqu'à l'heure choisie, puis s'arrête |
| Arrêts automatiques… | | choisit les événements qui suspendent le temps d'eux-mêmes |

La touche **Ctrl+Entrée** joue aussi le rôle de Pause / lecture. Le chapitre 4 explique la compression, les arrêts automatiques et l'avance jusqu'à une heure.

### 3.2.3 Le menu Affichage

![Le menu Affichage (View) : thèmes, relief, couches de la carte, aides et outils de la carte](img/menu-view.webp)

C'est le menu le plus long : il règle l'apparence de la carte et les couches d'information qu'elle superpose.

| Commande | Raccourci | Effet |
|---|---|---|
| Thème de l'interface › | Ctrl+↑ / Ctrl+↓ | Graphite nuit ou Graphite jour, pour la carte et toutes les fenêtres ; les deux dernières lignes passent au thème suivant ou précédent |
| Thème de la carte › | Ctrl+→ / Ctrl+← | Standard, Militaire moderne, Militaire futuriste, Jour (clair), Graphite nuit, Graphite jour ; thème suivant ou précédent |
| Symboles › | | NTDS ou APP-6 |
| Relief en 3D | | incline la carte et montre le relief en volume |
| Exagération du relief › | | ×1, ×1,5, ×2 (par défaut), ×3 ou ×5 (section 5.5) |
| Vol vers une vue mémorisée › | | Rapide (0,6 s) ou Cinématique (6, 10 ou 15 s) : durée du mouvement vers une vue retenue (section 5.1.2) |
| Avions en altitude (vue inclinée) | | en vue inclinée, place les aéronefs à leur altitude au-dessus du sol |
| Nuit et crépuscules | | ombre la partie du théâtre où il fait nuit |
| Météo | | affiche les zones de météo du scénario |
| Couches météo › | | Précipitations, Nuages et brouillard, Vent (barbules), Fronts |
| Occupation du sol | | colore la carte selon la couverture du sol (forêts, cultures, zones bâties…) |
| Réseaux de communication | | montre les liaisons de votre camp (chapitre 13) |
| Brouillage (GNSS et satellites) | | montre les zones de brouillage connues (chapitre 14) |
| Espace (satellites) | | montre les traces au sol des satellites (chapitre 14) |
| Territoires | | colore les territoires des pays (chapitre 15) |
| Zones d'engagement | | dessine les zones d'engagement de votre camp (section 9.4) |
| Missions | | dessine en mode Ares les zones des missions adverses (chapitre 9) |
| Portées de l'unité sélectionnée | | trace les cercles de portée de ses capteurs et de ses armes |
| Légende | | affiche ou masque la légende de la carte |
| Mode Ares (la vérité, toutes les unités) | Ctrl+Shift+A | montre toutes les unités telles qu'elles sont (chapitre 10) |
| Bandeau d'exercice | | affiche ou masque le bandeau en haut de l'écran |
| Rechercher sur la carte (lieu, unité, coordonnées) | Ctrl+F | place le curseur dans le champ de recherche de la carte (section 5.1.5) |
| Règle, compas et distance | R | mesure une distance et un cap sur la carte |
| Ligne de vue et zone vue | V | dit si un point en voit un autre et trace la zone vue d'un point (section 5.7.1) |
| Suivre l'unité sélectionnée | T | garde l'unité sélectionnée au centre de la carte |
| Afficher / masquer les noms | * | affiche ou masque les noms des unités sur la carte |
| Zoom avant | Page préc. | rapproche la carte |
| Zoom arrière | Page suiv. | éloigne la carte |

Tout ce menu est repris en détail au chapitre 5, consacré à la carte. Ce que montrent exactement les cercles de portée est expliqué dans le volume 2, chapitre 6.

### 3.2.4 Le menu Fenêtres

![Le menu Fenêtres (Windows) et leurs raccourcis](img/menu-windows.webp)

Ce menu ouvre les fenêtres d'information et de commande. Choisir une fenêtre déjà ouverte la ramène au premier plan.

| Commande | Raccourci | Fenêtre ouverte | Chapitre |
|---|---|---|---|
| Ordre de bataille | F6 | l'arbre de vos unités, par formation | 5 |
| Fiche d'unité | F2 | la fiche de l'unité sélectionnée | 6 |
| Contacts | F3 | la liste des contacts de votre camp | 7 |
| Journal des engagements | F4 | les tirs, impacts et pertes, dans l'ordre | 8 |
| Décisions de l'IA | Shift+F5 | ce que décide le camp adverse (demande le mode Ares) | 10 |
| Vue formation | F7 | le tableau des unités d'une formation | 6 |
| À traiter | Shift+F8 | ce qui demande votre attention | 9 |
| Bilan des pertes | F12 | les pertes des deux camps | 16 |
| Espace (satellites) | | les satellites du théâtre | 14 |
| Géopolitique et cyber | Shift+F12 | l'escalade, les jauges et les opérations cyber | 15 |
| Recherche dans la base (fiche) | Ctrl+I | la fiche d'un matériel de la base, avec une recherche | 6 |
| Missions et objectifs | F11 | les missions et les objectifs de votre camp | 9 |
| Plan des missions (chronologie) | | les missions sur une ligne de temps | 9 |
| Objectifs et phases | | la même fenêtre que Missions et objectifs, qui réunit missions et objectifs | 9 |
| Doctrine et ROE | Ctrl+F9 | la doctrine et les règles d'engagement | 9 |
| Raisonnement de l'unité | Shift+F10 | pourquoi l'unité sélectionnée agit comme elle le fait | 9 |

Le journal des engagements s'ouvre aussi par **Ctrl+Shift+M**, la doctrine par **Ctrl+Shift+F9**. Quatre touches, sans entrée de menu, ouvrent directement une partie de la fiche d'unité : **F5** et **F8** les armes, **F9** les capteurs, **F10** les avaries et l'état. La touche **O** ouvre ensemble l'ordre de bataille et la fenêtre des contacts.

### 3.2.5 Le menu Commandement

![Le menu Commandement (Command) : missions, objectifs, doctrine, délégation, puis les ordres à la sélection](img/menu-command.webp)

Ce menu regroupe les ordres. Les sept premières commandes ouvrent des fenêtres de planification ou de commandement ; les suivantes s'appliquent à la sélection en cours.

| Commande | Raccourci | Effet |
|---|---|---|
| Nouvelle mission… | Ctrl+F11 | ouvre la fenêtre des missions pour en créer une |
| Plan des missions… | | ouvre le plan chronologique des missions |
| Objectifs et phases… | | ouvre la fenêtre des missions et des objectifs |
| Doctrine et ROE du camp… | | ouvre la fenêtre de la doctrine |
| Déléguer à l'IA… | | ouvre la boîte « Délégation à l'IA » : confier des composantes ou des nations alliées de votre camp à un commandant IA (section 10.4) |
| Postes de commandement et délais… | | dit par un message quel est votre poste de commandement et le réglage des délais d'ordres, et centre la carte sur le poste (chapitre 13) |
| Émissions du camp… | | ouvre la fenêtre Doctrine et ROE, où se règlent les émissions du camp (section 9.4) |
| Aller à (cliquer la destination) | Inser | le prochain clic sur la carte fixe la destination de la sélection ; Échap y renonce |
| Attaquer le contact sous le curseur | F1 | la sélection attaque le contact que survole la souris |
| Attaquer avec… (arme et salve) | Shift+F1 | même chose, en choisissant l'arme et la salve dans un menu |
| Annuler l'attaque (sélection) | E | annule les attaques en cours de la sélection |
| Arrêter (sélection) | L | arrête la sélection sur place |
| Armes tenues / héritées (sélection) | A | met la sélection en armes tenues, ou la rend aux règles de sa mission et de son camp si elle l'est déjà |
| Quitter sa mission | U | retire la sélection de sa mission |
| Unité suivante | Début | sélectionne l'unité suivante de votre camp |
| Unité précédente | Fin | sélectionne l'unité précédente |

Plusieurs de ces ordres existent aussi pour toutes vos unités à la fois, sans entrée de menu : **Ctrl+E** annule toutes les attaques, **Ctrl+L** arrête toutes les unités, **Ctrl+A** bascule toutes les unités entre armes tenues et règles héritées. Le chapitre 6 décrit la sélection et les ordres ; le chapitre 8, les états d'armes ; le chapitre 9, les missions et la doctrine.

:::attention
Les ordres « (sélection) » ne concernent que les unités de votre camp sélectionnées. Sans sélection, STORM l'indique par un message et ne fait rien.
:::

### 3.2.6 Le menu Éditeurs

![Le menu Éditeurs (Editors) : éditeur de scénario, missions, forces, objectifs et météo du scénario](img/menu-editors.webp)

Chaque commande ouvre la fenêtre de l'**éditeur de scénario** sur l'onglet correspondant :

| Commande | Onglet ouvert |
|---|---|
| Éditeur de scénario… | l'onglet général |
| Missions du scénario… | les missions |
| Forces du scénario… | les forces |
| Objectifs du scénario… | les objectifs |
| Météo du scénario… | l'onglet général, où se règle la météo |

L'éditeur est entièrement décrit dans le volume 4.

### 3.2.7 Le menu Options

![Le menu Options : la fenêtre des options, ses sections, la langue et deux réglages directs](img/menu-options.webp)

| Commande | Effet |
|---|---|
| Options… | ouvre la fenêtre des options |
| Données géographiques… | ouvre la fenêtre des packs de données géographiques (chapitre 1) |
| Réalisme (délais, réseaux, réflexes)… | ouvre la fenêtre des options |
| Carte et affichage… | ouvre la fenêtre des options |
| Unités de mesure… | ouvre la fenêtre des options |
| Heure Zulu ou locale… | ouvre la fenêtre des options |
| Langue › | Français ou English ; le changement est immédiat, menus et fenêtres compris |
| Fenêtres condensées | resserre les lignes et allège les caractères dans toutes les fenêtres |
| Éclairs d'impact sur la carte | affiche ou masque l'éclair qui marque un impact sur la carte |
| Raccourcis clavier… | ouvre la fenêtre des options |

La fenêtre des options et chacun de ses réglages sont présentés au chapitre 17.

### 3.2.8 Le menu Aide

![Le menu Aide (Help) : aides, palette de commandes, recherche dans la base, mises à jour et journal de diagnostic](img/menu-help.webp)

| Commande | Raccourci | Effet |
|---|---|---|
| Les fenêtres de STORM… | | ouvre la fenêtre d'aide sur la présentation des fenêtres |
| Espace et satellites… | | ouvre l'aide sur l'espace |
| Géopolitique et cyber… | | ouvre l'aide sur la géopolitique |
| Créer un scénario… | | ouvre l'aide sur la création de scénarios |
| Raccourcis | | ouvre la fenêtre des options, où figurent les raccourcis |
| Palette de commandes | Ctrl+K | ouvre la palette (section 3.6) |
| Recherche dans la base (fiche) | Ctrl+I | ouvre la fiche de la base en mode recherche |
| Rechercher une mise à jour… | | vérifie si une nouvelle version de STORM est disponible et propose de l'installer |
| Journal de diagnostic… | | indique le fichier de journal de la session et son dossier |
| À propos de STORM | | affiche l'écran « À propos », avec les crédits |

Le journal de diagnostic enregistre le démarrage, les scénarios, les ordres, le contrôle du temps, les sauvegardes et les erreurs. Il sert à comprendre après coup ce qui s'est passé et n'a aucune influence sur la simulation.

:::conseil
La recherche de mise à jour ne fonctionne que si STORM a été installé par son installeur. Sinon, STORM vous invite à installer la nouvelle version par-dessus l'ancienne.
:::

## 3.3 Le bandeau du temps

![Le bandeau du temps : groupe date-heure, boutons de compression, palier choisi, jauge et compression tenue (ici en pause)](img/timebar.webp)

La partie gauche du bandeau est consacrée au temps.

**Le groupe date-heure.** En grands caractères, l'heure de la simulation est écrite à la manière militaire : jour, point médian, heure et minutes, lettre du fuseau, mois et année, par exemple `15·1043Z FEB 27`, suivis des secondes en petit. La lettre **Z** désigne l'heure Zulu (temps universel) ; si vous avez choisi l'heure locale dans les options, la lettre change (A pour UTC+1, B pour UTC+2…). Sous l'heure, une petite ligne donne le temps écoulé depuis le début du scénario : `T+05:42:10`, puis `T+1 j 02:03:04` au-delà d'un jour. Un scénario sans date de départ affiche le temps écoulé sous la forme `J+0 00:00:00`.

**Les trois boutons.** Au centre, **▶** lance le temps et devient **❚❚** quand il s'écoule ; un clic le suspend. Les boutons **−** et **+** encadrent ce bouton et font descendre ou monter la compression d'un palier, comme les touches − et +.

**Le palier et la jauge.** À droite des boutons, le palier choisi s'affiche en grand : ×1, ×2, ×5, ×15, ×30, ×60, puis **max**. La jauge en dessous comporte un segment par palier, allumé jusqu'au palier choisi.

**La compression tenue.** À côté du palier, une petite mention indique « pause » quand le temps est arrêté, sinon « tenu ×… », c'est-à-dire la compression réellement obtenue, qui peut être inférieure au palier demandé si la simulation est très chargée. Si STORM doit réduire lui-même la compression, un message « compression réduite : machine en limite » apparaît quelques secondes dans la zone de messages. Sous la jauge, une ligne discrète donne le temps de calcul d'un pas du moteur et celui du dessin de la carte.

Le chapitre 4 explique comment choisir un palier et laisser STORM gérer le temps.

## 3.4 Le bandeau de sélection et les messages

### 3.4.1 La sélection

Au milieu du bandeau, STORM rappelle ce qui est sélectionné :

- pour **une de vos unités**, son nom et, si la base en contient une, une petite photo de son matériel ; en dessous, un rappel : « cliquer sur la carte pour l'y envoyer, Échap pour désélectionner » ;
- pour **un groupe** d'unités, « groupe de N unités » ;
- pour **une formation**, son nom ;
- pour **une unité qui n'est pas sous vos ordres**, son nom, un cadre à la couleur de son camp et la mention « unité hors de votre commandement ».

Sans sélection, la zone reste vide. Le chapitre 6 explique comment sélectionner.

### 3.4.2 Les arrêts automatiques et la fin

Quand un arrêt automatique suspend le temps, un encart apparaît à droite de la sélection : « Arrêt automatique · » suivi de la raison (nouveau contact, perte d'une unité, arme ennemie en approche…). Le bouton **Aller à** centre la carte sur l'événement, le bouton **✕** ferme l'encart, qui disparaît de lui-même au bout de vingt secondes.

Quand la simulation atteint sa fin, le même encart affiche « Fin de la simulation », la raison et le verdict, avec deux boutons : **Débriefing** et **Continuer quand même**. Les arrêts automatiques sont décrits au chapitre 4, la fin et le débriefing aux chapitres 4 et 16.

### 3.4.3 La zone de messages

Tout à droite du bandeau, une zone affiche des informations courtes :

- les **messages** de STORM, qui restent quelques secondes : confirmation d'une sauvegarde, d'un ordre, d'un changement de thème, ou explication d'un ordre refusé (« aucune sélection », par exemple) ;
- le **délai d'affichage** d'un ordre, « ordre → écran N ms », c'est-à-dire le temps entre votre clic et sa prise en compte à l'écran ;
- le témoin **ARES**, quand le mode Ares est actif ;
- un compteur « N erreur(s) » si une fenêtre ou le moteur a rencontré une erreur ; son infobulle donne le dernier message. Le journal de diagnostic (menu Aide) en garde le détail.

## 3.5 Les fenêtres

### 3.5.1 Ouvrir et fermer

Les fenêtres de STORM s'ouvrent par le menu Fenêtres, par leur touche, par la palette de commandes ou depuis une autre fenêtre ou la carte (le menu contextuel d'une unité ouvre sa fiche, par exemple). Chacune porte le titre « STORM · » suivi de son nom. Une fenêtre ne s'ouvre qu'une fois : la redemander la ramène au premier plan, même si elle était réduite.

Vous fermez une fenêtre par le bouton de fermeture de sa barre de titre, comme toute fenêtre de votre système. La simulation continue : fermer une fenêtre ne change rien à ce qui se passe.

### 3.5.2 Placer et redimensionner

Les fenêtres sont de véritables fenêtres du système. Vous les déplacez par leur barre de titre et les redimensionnez par leurs bords, librement, y compris sur un second écran. Chaque fenêtre s'ouvre à une taille adaptée à son contenu et ne peut pas être réduite en deçà d'une taille minimale.

Elles restent rattachées à la fenêtre de la carte : sous Windows, elles demeurent au-dessus d'elle ; réduire la carte les masque, et revenir à la carte depuis un autre logiciel les ramène toutes.

### 3.5.3 Retrouver ses fenêtres

STORM retient les fenêtres ouvertes. Au lancement suivant, une fois le chargement terminé, il rouvre celles qui l'étaient à la fin de la session précédente.

### 3.5.4 Thème et fenêtres condensées

Toutes les fenêtres suivent le thème de l'interface choisi dans **Affichage › Thème de l'interface** (Graphite nuit ou Graphite jour) ; le changement est immédiat partout.

L'interrupteur **Options › Fenêtres condensées** resserre les lignes et allège les caractères de toutes les fenêtres à la fois. Il est utile sur un petit écran ou quand vous gardez beaucoup de fenêtres ouvertes autour de la carte.

:::conseil
Une disposition courante consiste à garder la fiche d'unité (F2) et la fenêtre des contacts (F3) d'un côté de la carte, le journal des engagements (F4) en bas, et à ouvrir les autres fenêtres à la demande. Sur deux écrans, la carte occupe l'un et les fenêtres l'autre.
:::

## 3.6 La palette de commandes

![La palette de commandes : la saisie de « range » propose la commande « Portées de l'unité sélectionnée » (Ranges of the selected unit) du menu Affichage](img/palette.webp)

La palette de commandes est le chemin le plus court vers n'importe quelle commande. Ouvrez-la par **Ctrl+K** (ou **Aide › Palette de commandes**) : une zone de saisie apparaît au centre de l'écran.

Tapez quelques lettres : la liste se réduit aux éléments qui contiennent tous les mots tapés, sans tenir compte des accents ni des majuscules. Elle cherche dans :

- les **menus** : toutes les commandes de la barre de menus, avec leur chemin et leur raccourci ;
- les **ordres à la sélection**, quand des unités de votre camp sont sélectionnées : règles d'engagement (libres, restreintes, tenues), arrêt, annulation de l'attaque, vitesse ordonnée à moitié ou au maximum, centrage de la carte sur la sélection ;
- vos **unités** et vos **formations** : les choisir les sélectionne et centre la carte sur elles ;
- les **contacts** de votre camp : les choisir centre la carte sur eux ;
- les **missions** actives ou en attente : les choisir centre la carte sur leur zone.

Les flèches **↑** et **↓** déplacent le choix, **Entrée** l'exécute, **Échap** ferme la palette ; un clic sur une ligne l'exécute aussi. Palette vide, STORM propose d'abord les dernières commandes utilisées, sous le titre « Récentes », puis les commandes des menus.

## 3.7 Sauvegarder et charger

### 3.7.1 Sauvegarder

**STORM › Sauvegarder** (Ctrl+S) enregistre la simulation en cours, sans l'interrompre. Le nom du fichier est formé à partir du temps écoulé, par exemple `storm-J0-014500` pour 1 h 45 min après le début ; si ce nom existe déjà, un numéro est ajouté. Un message confirme la sauvegarde, avec son nom et sa taille.

Les sauvegardes sont rangées dans le dossier `Documents\STORM\sauvegardes`.

**Les sauvegardes automatiques.** STORM sauvegarde aussi de lui-même, toutes les 15 minutes de temps simulé par défaut (réglage **Sauvegarde automatique**, section 17.4.2). Il garde les trois dernières, `storm-auto-1` à `storm-auto-3`, la plus ancienne étant remplacée. La première de la session est annoncée dans la zone de messages ; les suivantes, seulement dans le journal de diagnostic.

**La sauvegarde de secours.** Si le moteur s'arrête sur une erreur, STORM écrit une sauvegarde `storm-secours-…` de l'état au moment de l'erreur et le dit par un message. Chargez-la avec prudence, ou reprenez une sauvegarde plus ancienne.

### 3.7.2 Charger

**STORM › Charger…** (Ctrl+O) ouvre la boîte « Charger une sauvegarde ». Elle liste les sauvegardes de la plus récente à la plus ancienne, avec leur nom, leur date et leur taille. Un clic sur une ligne la reprend ; **la simulation en cours est alors remplacée**, sans autre confirmation. La boîte se ferme par son bouton ✕, par Échap ou par un clic en dehors.

L'écran d'accueil propose aussi de charger une sauvegarde (chapitre 1).

Une sauvegarde garde l'empreinte de la base de matériels avec laquelle elle a été faite. Faite avec une autre base, elle est chargée avec un avertissement (des matériels ont pu changer depuis), ou refusée si la base actuelle ne permet pas de la relire. Une sauvegarde d'un ancien format, sans empreinte, est chargée avec un avertissement.

:::attention
Charger une sauvegarde remplace immédiatement la simulation en cours. Sauvegardez d'abord celle-ci si vous voulez pouvoir y revenir.
:::

Une sauvegarde reprise se poursuit exactement comme la simulation d'origine : avec les mêmes ordres aux mêmes instants, le déroulement est le même que si vous ne vous étiez jamais arrêté.
