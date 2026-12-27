# 2. L'éditeur de scénario

L'éditeur de scénario est une fenêtre de STORM dédiée à la construction des scénarios. On n'y remplit pas une suite de cases : on prend le matériel dans un catalogue illustré, on le pose sur la carte, on organise ses forces dans un arbre, on dessine itinéraires et zones à la souris, puis on vérifie et on teste le scénario sans quitter la fenêtre. Ce chapitre décrit chaque onglet et chaque outil. Le chapitre 3 les enchaîne sur un exemple complet ; les chapitres 4 et suivants décrivent le fichier que l'éditeur produit.

Les captures de ce chapitre montrent l'interface en anglais ; les libellés cités dans le texte sont ceux de l'interface française.

STORM est aussi livré avec **STORM Editor**, une application à part organisée autour de la carte, qui écrit le même fichier ; le chapitre 13 la décrit, et 13.12 aide à choisir entre les deux.

## 2.1 Ouvrir l'éditeur

Quatre chemins mènent à l'éditeur :

| Depuis | Commande | L'éditeur s'ouvre sur… |
|---|---|---|
| Barre de menus | Éditeurs › Éditeur de scénario… | le scénario en cours d'édition, ou un scénario vierge |
| Barre de menus | Éditeurs › Missions du scénario…, Forces du scénario…, Objectifs du scénario…, Météo du scénario… | le même scénario, directement sur l'onglet Missions, Forces, Objectifs ou Général |
| Accueil | Créer un scénario | l'assistant de création d'un nouveau scénario (2.3) |
| Accueil, un scénario intégré choisi | Modifier une copie | une copie du scénario : l'original ne change jamais |
| Accueil, un de vos scénarios choisi | Modifier | votre fichier lui-même |

![Le menu Éditeurs de la barre de menus : l'éditeur de scénario et ses quatre raccourcis vers les onglets Missions, Forces, Objectifs et Météo](img/menu-editors.webp)

L'éditeur est une **fenêtre à part**. Placez-la à côté de la fenêtre principale, ou sur un second écran : tout ce qui se place se place sur la carte de la fenêtre principale, qui dessine en permanence le contenu du scénario édité (unités et leurs routes, bases, formations, itinéraires, zones d'objectifs et de missions, champs de mines, zones de brouillage, fronts et zones météo). Sur cette carte, un clic sur une unité, une formation ou une base de l'éditeur ouvre sa fiche ; la faire glisser la déplace.

**Un scénario à la fois.** Tant que le scénario ouvert a des changements non enregistrés, l'éditeur refuse d'en ouvrir un autre et le dit : « Modifications non enregistrées : enregistrez-les ou abandonnez-les (onglet Fichier › Nouveau scénario) avant d'ouvrir un autre scénario. » Un point (•) après le nom du scénario, dans l'en-tête, signale ces changements.

## 2.2 L'en-tête et les huit onglets

![L'en-tête de l'éditeur : nom du scénario, pastille des contrôles, bouton de test, annuler et rétablir ; en dessous, les huit onglets](img/ed-header.webp)

L'en-tête reste visible quel que soit l'onglet :

- le **nom du scénario**, suivi d'un point s'il reste des changements à enregistrer ;
- la **pastille des contrôles** : ✓ quand tout va bien, « ! n » quand il y a n avertissements, « ✕ n » quand il y a n erreurs (avec le nombre d'avertissements en petit) ; un clic déroule la liste (2.12) ;
- **Tester 10 min** : joue à part les dix premières minutes du scénario et en affiche le bilan (2.14) ; le bouton est grisé si le moteur refuse le scénario ;
- **↶** et **↷** : annuler et rétablir (`Ctrl+Z`, `Ctrl+Y`), grisés quand il n'y a rien à annuler ou à rétablir (2.15).

Sous l'en-tête, huit onglets. Un onglet qui contient un point à revoir porte un badge avec leur nombre (orange pour des avertissements, rouge dès qu'il y a une erreur).

| Onglet | Contenu | Section |
|---|---|---|
| Général | nom, description, date et heure, graine ; météo de départ, fronts et zones météo ; espace et brouillage ; fin du scénario | 2.4 |
| Forces | catalogue des matériels, modèles de groupes, ordre de bataille et fiches d'unités, formations, bases aériennes et leurs stocks | 2.5 |
| Carte | itinéraires, champs de mines, chenaux, zones de brouillage GNSS et des communications par satellite | 2.6 |
| Objectifs | objectifs de chaque camp, zones en cercle ou en polygone | 2.7 |
| Missions | missions données par le scénario, liens entre missions, planification, plan de vol, logistique aérienne, groupes de coordination, cibles planifiées, batteries | 2.8 |
| Chronologie | frise de tout ce qui est daté ; événements du scénario | 2.9 |
| Commandement | qui commande chaque camp ; doctrine, profil, niveau et renseignement de l'IA ; poste de commandement et réflexes ; délais d'ordres ; logistique aérienne des camps ; emploi des armes, tactiques aériennes, réflexe de plongée ; géopolitique | 2.10 |
| Fichier | nom du fichier, vérifier, enregistrer, essayer ; nouveau scénario, partir d'un scénario existant ; sections avancées | 2.11 |

En bas de la fenêtre, une ligne rappelle que « les positions et les zones se choisissent sur la carte ; enregistrer écrit un fichier TOML dans le dossier des scénarios », et le bouton **Aide : créer un scénario** ouvre l'aide intégrée. Cette ligne affiche aussi les messages de l'éditeur (unités copiées, modèle enregistré, fichier enregistré, erreur).

## 2.3 L'assistant de création

L'assistant construit un scénario jouable en quatre étapes. Il s'ouvre par Créer un scénario à l'accueil, ou par **Nouveau avec l'assistant…** dans l'onglet Fichier. Les pastilles en tête (1 Théâtre, 2 Camps, 3 Forces, 4 Objectifs et fin) marquent l'étape en cours et celles déjà vues ; un clic sur une pastille y revient. **Précédent** et **Suivant** passent d'une étape à l'autre, **Annuler** abandonne sans rien changer, **Créer le scénario** termine.

**Étape 1, Théâtre.** Nom du scénario, théâtre, date, heure (UTC) et description. La date proposée est celle du jour un an plus tard, l'heure 06:00. Le théâtre place la carte et donne une météo de saison, à retoucher ensuite dans l'onglet Général :

| Théâtre | Centre de la carte | Météo proposée |
|---|---|---|
| Baltique | 55,5° N, 19,5° E | vent du 250° à 12 kt, nébulosité 0,5, visibilité 20 km, 12 °C |
| Kaliningrad et trouée de Suwałki | 54,2° N, 22,8° E | vent du 270° à 8 kt, 0,4, 25 km, 14 °C |
| Golfe de Finlande | 59,8° N, 26,0° E | vent du 230° à 10 kt, 0,6, 18 km, 8 °C |
| Mer Noire et Crimée | 44,6° N, 33,5° E | vent du 200° à 10 kt, 0,3, 25 km, 20 °C |
| Mer du Nord | 56,5° N, 3,5° E | vent du 240° à 18 kt, 0,7, 15 km, 10 °C |
| Atlantique Nord (passage GIUK) | 63,5° N, 14,0° O | vent du 220° à 22 kt, 0,8, 12 km, 6 °C |
| Mer de Barents | 70,5° N, 33,0° E | vent du 300° à 15 kt, 0,7, 15 km, −2 °C |
| Méditerranée orientale | 35,0° N, 27,5° E | vent du 320° à 10 kt, 0,2, 30 km, 24 °C |

Sous ces champs, la rubrique **Ou partir d'un scénario existant** liste les scénarios intégrés puis les vôtres : un clic charge le scénario choisi et ferme l'assistant (un scénario intégré est copié, l'original ne change pas).

**Étape 2, Camps.** Qui commande chaque camp : joueur ou IA pour le bleu, scripté ou IA pour le rouge (rouge à l'IA par défaut), avec le profil (prudent par défaut) et le niveau (vétéran par défaut) de l'IA. L'IA prend la doctrine OTAN pour le bleu et russe pour le rouge ; on la change dans l'onglet Commandement.

**Étape 3, Forces.** Les modèles de groupes enregistrés (2.5.6), chacun avec deux boutons bleu et rouge : un modèle choisi est posé à 0,9° de longitude à l'ouest du centre du théâtre pour le bleu, à l'est pour le rouge. Tant que vous n'avez enregistré aucun modèle, l'étape l'indique : les forces se placeront avec le catalogue.

**Étape 4, Objectifs et fin.** Cinq objectifs proposés, sur une zone de 30 km au centre du théâtre :

| Case | Objectif créé |
|---|---|
| Bleu tient la zone centrale | bleu, « tenir », zone centrale (cochée par défaut) |
| Rouge prend la zone centrale | rouge, « prendre », zone centrale (cochée par défaut) |
| Bleu interdit l'espace aérien de la zone | bleu, « interdire », milieu air |
| Bleu détruit les forces ennemies de la zone | bleu, « détruire », toutes plateformes |
| Bleu tient jusqu'à la fin | bleu, « durer » jusqu'à la fin du scénario |

S'y ajoutent la **durée** du scénario en heures (12 par défaut, de 1 à 240) et la case **Finir quand les objectifs d'un camp sont tranchés** (cochée par défaut ; elle n'a d'effet que si un objectif est coché).

Créer le scénario construit l'en-tête (avec une graine tirée au hasard), la météo du théâtre, les camps IA, les forces des modèles choisis, les objectifs cochés et la fin, puis ouvre l'onglet Forces et centre la carte sur le théâtre. Tout ce que l'assistant a créé se retouche ensuite dans les onglets : il donne un squelette cohérent sur lequel on pose le matériel.

## 2.4 Onglet Général

![L'onglet Général : identité du scénario, météo de départ, fronts et zones météo, espace et brouillage GNSS, fin du scénario](img/ed-general.webp)

### 2.4.1 Identité

- **Nom** et **Description** : affichés à l'accueil, au briefing et dans le bandeau d'exercice. Deux ou trois phrases de situation suffisent à la description.
- **Date** et **Heure (UTC)** : début de l'horloge simulée. La position du soleil et de la lune, la nuit, la saison et la température de la mer en découlent.
- **Graine du hasard** : deux simulations lancées avec la même graine et les mêmes ordres se déroulent exactement de la même façon. Changez-la pour obtenir d'autres tirages (détections, coups au but) sans rien changer d'autre. Un champ vidé reprend la valeur 1.
- **Briefing des camps** : quatre zones de texte, **Bleu — français**, **Bleu — anglais**, **Rouge — français**, **Rouge — anglais** (clés `fr` et `en` de `[briefing.blue]` et `[briefing.red]`, 4.4.1). STORM montre au joueur le briefing de son camp dans la langue de l'interface, sinon dans l'autre, sinon la description. Le texte peut porter du **gras** (`**ainsi**`). Une zone vidée retire la clé ; deux zones vides retirent la table du camp.

### 2.4.2 Météo de départ

**Vent du (°)**, direction d'où souffle le vent ; **Vent (kt)** ; **Nébulosité (/8)**, en huitièmes de ciel couvert ; **Base des nuages (m)** ; **Sommet des nuages (m)** ; **Visibilité (km)** ; **Température (°C)** ; **Précipitations** (aucune, pluie, neige). C'est la météo de fond de tout le théâtre ; elle agit sur les capteurs optiques et infrarouges, l'atténuation radar, l'état de la mer et le vol. Un champ laissé vide prend la valeur par défaut du moteur (11.1.1). La nébulosité saisie en huitièmes est écrite dans le fichier en fraction : 3/8 devient `cloud_cover = 0.375`.

### 2.4.3 Fronts et zones météo

Deux listes, chacune avec son bouton **Ajouter**, ajoutent une météo qui varie dans l'espace et se déplace :

- **Fronts météo** : une ligne de points tracée sur la carte (**Ligne du front**, bouton Sur la carte). Le **Type de front** (froid, chaud, occlus, stationnaire) donne ses valeurs habituelles ; changer de type les remet. On retouche ensuite la **Bande derrière (km)** et la **Bande devant (km)** (vides : largeur selon le type), **Se déplace vers (°)** et **Vitesse (kt)**, le **Bord progressif (km)**, les **Averses (0 à 1)**, puis les conditions sous le front : précipitations et leur intensité en mm/h, visibilité, nébulosité, base et sommet des nuages, vent, température.
- **Zones météo** : un polygone tracé sur la carte (**Contour**). Un **Préréglage** (Averses, Neige, Brouillard, Ciel couvert) donne ses conditions, que l'on retouche de la même façon. **Taille des cellules (km)** s'affiche quand la zone a des averses.

| Préréglage de front | Déplacement | Bord | Averses | Conditions |
|---|---|---|---|---|
| froid | vers 75° à 20 kt | 40 km | 0,6 | pluie 5 mm/h, vent du 250° à 25 kt, ciel couvert, base 500 m, sommet 7 000 m, visibilité 4 km |
| chaud | vers 60° à 15 kt | 60 km | 0,2 | pluie 2 mm/h, vent du 200° à 18 kt, couvert, base 300 m, sommet 5 000 m, 5 km |
| occlus | vers 70° à 15 kt | 50 km | 0,4 | pluie 3 mm/h, vent du 230° à 22 kt, couvert, base 400 m, sommet 6 000 m, 4 km |
| stationnaire | aucun | 50 km | 0,3 | pluie 1,5 mm/h, vent du 220° à 12 kt, 7/8, base 600 m, sommet 4 500 m, 6 km |

| Préréglage de zone | Bord | Averses | Conditions |
|---|---|---|---|
| Averses | 30 km | 0,8 | pluie 4 mm/h, 6/8, base 800 m, sommet 8 000 m, visibilité 6 km, vent 18 kt |
| Neige | 40 km | 0,4 | neige 2 mm/h, couvert, base 400 m, sommet 5 000 m, 2 km, −2 °C |
| Brouillard | 20 km | 0 | aucune précipitation, couvert, base 100 m, sommet 400 m, 0,4 km, vent 3 kt |
| Ciel couvert | 40 km | 0 | aucune précipitation, couvert, base 600 m, sommet 3 000 m, 12 km |

Pendant le tracé, le bandeau de la fenêtre principale guide : cliquez les points du front ou les coins de la zone, double-clic ou `Entrée` pour finir, `Retour arrière` pour effacer le dernier point, `Échap` pour renoncer. Un front demande au moins deux points, une zone au moins trois.

**Les étapes.** Les conditions d'un front ou d'une zone forment sa première étape, celle du début. **Ajouter une étape** en ajoute une autre, une heure après la dernière, avec les mêmes conditions à retoucher ; **Début (min après le départ)** règle son heure, et la croix la supprime. Les conditions passent progressivement d'une étape à la suivante ; le type de précipitation change à l'étape suivante ; un champ vide reprend la valeur de l'étape précédente (11.1.4). Les heures des étapes apparaissent aussi dans la chronologie, où elles se déplacent à la souris.

### 2.4.4 Espace et brouillage GNSS

- **Espace** : selon les Options (le réglage du joueur s'applique), activé, ou désactivé pour ce scénario. « Activé » ne force pas l'espace chez un joueur qui l'a désactivé dans ses Options ; il sert aussi au test de dix minutes, qui ne calcule l'espace que si ce champ vaut « activé ».
- **Brouillage de fond de Kaliningrad** : non, ou oui (150 km contre les récepteurs au sol, 400 km contre les aéronefs, sans leurrage).
- **Starlink** : non modélisé (tout terminal fonctionne), ou camp bleu seulement (les terminaux Starlink du camp rouge ne fonctionnent pas ; ceux du bleu sont brouillables).

Le brouillage ne joue que si l'espace est actif. La note sous ces champs compte les zones de brouillage GNSS dessinées dans l'onglet Carte.

Viennent ensuite le **Point de référence des passages** (**latitude**, **Longitude**), point pour lequel les passages des satellites sont calculés (vide : le centre des unités), puis, pour chaque camp, les **Armes spatiales** (défaut, Interdites, Réversibles, Tout) et les **Systèmes de satellites ajoutés** ou **retirés**, clés de la base séparées par des virgules ; par défaut, chaque camp a les satellites de ses nations et de son alliance (11.2).

### 2.4.5 Fin du scénario

Facultative. **Fixer une heure de fin** propose une fin douze heures après le début, que l'on règle ensuite (**Date de fin**, **Heure (UTC)**) ; la **Durée** est rappelée, et « avant le début ! » signale une fin antérieure au début. **Effacer** retire l'heure de fin. S'y ajoutent des fins sur événement :

| Réglage | La simulation s'arrête quand… |
|---|---|
| Fin quand les objectifs sont tranchés | tous les objectifs du camp choisi (camp bleu, camp rouge, l'un des camps, les deux camps) sont atteints ou manqués pour de bon |
| Fin à un écart de score de (points) | un camp mène de tant de points |
| Fin quand un camp a perdu (%), Pertes comptées | un camp a perdu tel pourcentage de ses unités (de toutes, ou d'un milieu : air, surface, sous-marin, terre) |
| Fin après tant d'heures sans tir | aucun tir depuis tant d'heures, décompté à partir du premier tir |

La première fin atteinte arrête le temps et ouvre le débriefing ; « Continuer quand même » reste possible. Sans aucune fin, la simulation s'arrête après la durée maximale des Options (96 h par défaut) ; la note sous la section le rappelle. Le chapitre 10 détaille ces conditions.

Une fin écrite dans le fichier en durée (`hours`) s'affiche ici en date et heure ; dès qu'on la touche dans cet onglet, elle est réenregistrée en heure absolue (`at`). La chronologie fait l'inverse : un repère de fin déplacé à la souris est enregistré en durée.

## 2.5 Onglet Forces

L'onglet Forces se lit de haut en bas : catalogue, modèles de groupes, ordre de bataille avec les fiches des unités, formations, bases aériennes.

### 2.5.1 Le catalogue

Le catalogue présente tout le matériel de la base de STORM, avec sa photo :

- **recherche** (« Nom, classe, bâtiment ou numéro de coque… ») : par nom de plateforme, nom de classe, nom de bâtiment ou numéro de coque ;
- **pays** : « Tous pays », ou un code de nation suivi du nombre de plateformes de cette nation (« PL (29) ») ;
- **domaine** : Tous, aérien, surface, sous-marin, terrestre, installation (installations fixes et sites) ;
- **Camp** : bleu ou rouge, le camp des unités que l'on va poser ;
- **Poser en série** : chaque clic sur la carte pose une unité de plus.

La liste est limitée à 200 lignes : « Liste limitée à 200 : précisez la recherche. »

![Le catalogue : la recherche « Triomphant » trouve la classe des sous-marins nucléaires lanceurs d'engins et ses quatre bâtiments nommés, chacun avec son bouton Poser](img/ed-catalogue-ships.webp)

**Les bâtiments nommés.** Quand une classe de navires ou de sous-marins a des bâtiments connus, sa ligne porte la mention « ▸ n bâtiments » : un clic la déplie, et chaque bâtiment a son propre bouton Poser. La liste se déplie d'elle-même quand une recherche trouve au plus six bâtiments. Un bâtiment posé reçoit son nom ; dans sa fiche, le menu **Bâtiment** (2.5.4) permet d'en choisir un autre de la même classe. Tapez le nom de la classe, d'un bâtiment ou un numéro de coque pour voir les bâtiments ; une recherche sur un nom de bâtiment seul (« Terrible ») le trouve aussi.

### 2.5.2 Poser une unité

1. Choisissez le camp (bleu ou rouge).
2. Cliquez **Poser** sur la ligne du matériel. La consigne « Cliquez sur la carte pour poser : … (Échap pour arrêter). » s'affiche.
3. Cliquez sur la carte de la fenêtre principale : l'unité y est créée et sa fiche s'ouvre dans l'ordre de bataille.

Avec **Poser en série** coché, chaque clic sur la carte pose une unité de plus ; les noms se numérotent (« Rafale M », « Rafale M 2 », « Rafale M 3 »…). `Échap` sur la carte, ou le bouton **Arrêter de poser**, met fin à la pose.

![Le catalogue filtré sur la Pologne et le domaine surface, pendant la pose du patrouilleur Orkan : la consigne rappelle ce que l'on pose, Arrêter de poser y met fin](img/ed-catalogue-placing.webp)

L'éditeur et la carte sont deux fenêtres distinctes : un matériel ne se glisse pas du catalogue vers la carte. On clique Poser, puis on clique sur la carte.

### 2.5.3 L'ordre de bataille

![Les modèles de groupes, puis l'ordre de bataille avec deux unités cochées et la barre de sélection](img/ed-oob-selection.webp)

Les unités sont rangées par camp (bleu puis rouge), puis par domaine (aérien, surface, sous-marin, terrestre, installation, espace, et « sans plateforme » pour une unité dont la plateforme n'est pas encore choisie). Chaque niveau indique le nombre d'unités et d'engins : « 3 unités · 4 engins » signifie trois lignes d'unités dont l'une a `count = 2`. Chaque groupe se replie (▾ / ▸). Chaque ligne montre le nom de l'unité, son camp, sa clé de plateforme et, si elle en compte plusieurs, leur nombre (« ×2 ») ; un clic sur la ligne ouvre ou ferme sa fiche, la croix la supprime.

En tête de l'ordre de bataille : **Portées** (cercles de portée, 2.13), **Règle** (mesure sur la carte), **Tout sélectionner** (`Ctrl+A`) et **Ajouter** (une unité vide, du camp choisi dans le catalogue, dont on choisit la plateforme dans la fiche).

### 2.5.4 La fiche d'unité

![La fiche du patrouilleur Orkan : bâtiment choisi, photo, itinéraire suivi une fois, vitesse, départ, règles d'engagement, émissions et emports](img/ed-unit-orkan.webp)

La fiche ne montre que ce qui s'applique au type de plateforme :

| Champ | Sens | Pour | Clé du fichier |
|---|---|---|---|
| Nom, Camp | nom de l'unité (avec un nombre supérieur à 1 : « Sokol 1 », « Sokol 2 »…), camp | tous | `name`, `side` |
| Plateforme | clé de la plateforme ; le champ « chercher dans la base… » à côté en cherche une autre | tous | `platform` |
| Bâtiment | bâtiment nommé de la classe, avec son numéro de coque, son année d'entrée en service et son état (en service, en refonte, en réserve, en essais), ou « classe (sans nom de bâtiment) » | navires et sous-marins d'une classe à bâtiments connus | `name` |
| Photo | photo de la plateforme ; un clic l'agrandit | tous | — |
| Nombre | nombre d'unités identiques | tous | `count` |
| Base de départ | base aérienne de rattachement ; « aucune (position) » : l'aéronef commence en vol à sa position | aéronefs | `base` |
| Patrouille (en boucle) | itinéraire de l'onglet Carte parcouru en boucle | toute plateforme mobile, s'il existe un itinéraire | `patrol` |
| Itinéraire (une fois) | itinéraire suivi une fois, point après point ; l'unité s'arrête au dernier | toute plateforme mobile, s'il existe un itinéraire | `route` |
| Position | Sur la carte, puis un clic ; les coordonnées s'affichent dessous (« non placée » sinon) ; la croix efface la position | tous | `lat`, `lon` |
| Altitude (m) | altitude de vol | aéronefs | `alt_m` |
| Immersion (m) | immersion de départ et de patrouille | sous-marins | `depth_m` |
| Vitesse (kt) | vitesse ordonnée | plateformes mobiles | `speed_kt` |
| Destination | point où l'unité se rend dès le début (ou après son délai) | plateformes mobiles | `goto` |
| Départ après (min) | délai avant que l'unité reçoive ses ordres | tous | `delay_min` |
| ROE | règles d'engagement : par défaut, Libres, Restreintes, Tenues | tous | `roe` |
| Émissions | par défaut, silence, navigation, radars, actif | tous | `emcon` |
| Orientation (°) | direction vers laquelle l'unité est tournée au départ | navires, sous-marins, véhicules | `heading` |
| Porte-avions | navire de surface du camp, écrit avant l'unité dans le fichier, à bord duquel l'aéronef commence | aéronefs | `ship` |
| Navire porteur | navire de surface du camp, écrit avant l'unité, qui porte le drone sous-marin au départ | sous-marins | `ship` |
| En alerte au sol | l'aéronef attend armé à sa base un ordre du joueur ou de l'IA et décolle aussitôt ; cocher la case retire position, patrouille, itinéraire et destination | aéronefs qui ont une base de départ | `alert` |
| À bord de | porteur au départ : unité unique du même camp (véhicule, navire, aéronef) ; « — non embarquée — » retire la clé ; choisir un porteur place l'unité à sa position | unité terrestre unique | `embarked_in` |
| Dépose en | point où le porteur s'arrête et dépose ses unités (Sur la carte ; la croix l'efface) | porteur qui a des unités à bord (pas un avion à voilure fixe) | `disembark_at` |
| Largage en | point au-dessus duquel l'aéronef largue ses unités (Sur la carte ; la croix l'efface) | aéronef porteur | `airdrop_at` |
| Pays | pays de l'unité, parmi ceux qui emploient la plateforme ; « — selon le camp — » : choisi au chargement | plateformes de plusieurs pays | `nation` |
| Configuration publiée | configuration d'emport publiée de la plateforme (par exemple la configuration de supériorité aérienne d'un chasseur) | plateformes qui en ont | `loadout` |
| Emports | nombre de chaque arme compatible ; **Dotation de la base** revient aux nombres par défaut | tous | `stores` |
| Gabarit d'emport | applique un gabarit enregistré ; **Enregistrer comme gabarit** enregistre l'emport en cours (13.4.5) | aéronefs | `stores` |
| Soute à munitions | munitions embarquées pour les aéronefs du bord : **Ajouter une munition**, puis le nombre | navire de surface unique | `stock` |

Patrouille, itinéraire et destination s'excluent : en choisir un retire les autres.

**Transport.** La rubrique **Transport** apparaît sur la fiche d'un porteur dès qu'une unité est à bord : elle rappelle les unités embarquées (« À bord au départ : … ») et propose **Dépose en** et, pour un aéronef, **Largage en**. Les deux s'excluent : placer l'un retire l'autre. Le porteur doit passer par le point : sans destination ni itinéraire, la fiche le rappelle. Le chargeur contrôle la place à bord et le type de porteur ; ses refus s'affichent dans les contrôles en direct (2.12). Les règles sont au chapitre 5 (5.2.9).

**Emports.** Par défaut, une unité reçoit la dotation que la base de matériels donne à sa plateforme. Changer un nombre écrit la liste complète des emports de l'unité dans le fichier ; choisir une configuration publiée fixe tous les nombres d'un coup, et changer ensuite un seul nombre quitte la configuration. Les emports qui partagent un lanceur ou un magasin portent la mention « · groupe ≤ capacité » : l'éditeur ne laisse pas dépasser la capacité commune. Les emports et configurations réservés à certaines nations suivent le **Pays** de l'unité ; tant que le pays est « selon le camp », ils sont tous proposés, suivis entre parenthèses des pays qui les emploient. Changer de pays remet la dotation par défaut.

**Itinéraires et ordres.** Un itinéraire, en boucle ou suivi une fois, vaut pour n'importe quelle plateforme mobile : aéronef, navire, sous-marin, véhicule. En cours de simulation, tout ordre de route donné à l'unité (destination, arrêt, mission, retour à la base) y met fin.

### 2.5.5 La sélection multiple

Cochez des unités, cochez un groupe entier (toutes ses unités), ou faites `Maj`+clic sur les unités de la carte. Les formations et les bases ont aussi leur case. Dès qu'un élément est sélectionné, la **barre de sélection** apparaît :

| Commande | Effet |
|---|---|
| Déplacer… | un clic sur la carte y amène le centre du groupe, destinations comprises ; on peut aussi faire glisser sur la carte une des unités sélectionnées : les autres suivent |
| Dupliquer (`Ctrl+D`) | copies posées à côté, avec des noms numérotés |
| Copier (`Ctrl+C`) | copie le groupe ; `Ctrl+V` puis un clic sur la carte le colle, dans ce scénario ou dans un autre |
| Enregistrer comme modèle… | enregistre le groupe comme modèle, sous le nom donné |
| Supprimer (n) (`Suppr`) | supprime les éléments ; `Ctrl+Z` les rend |
| Camp, Départ après (min), ROE, Émissions | changent la valeur pour toutes les unités sélectionnées ; « (valeurs différentes) » signale des valeurs différentes |
| Désélectionner (`Échap`) | vide la sélection |

Déplacer et Supprimer s'appliquent aux unités, formations et bases sélectionnées ; Dupliquer, Copier, Enregistrer comme modèle et les champs communs ne concernent que les unités.

:::attention
Supprimer une unité retire son nom des missions et des objectifs qui la citaient. Pour une unité de nombre supérieur à 1, les missions la citent sous ses noms numérotés (« Sokol 1 », « Sokol 2 ») : ces mentions restent, et les contrôles signalent alors « Mission … : l'unité « Sokol 1 » n'existe plus. » Décochez-les dans la mission.
:::

### 2.5.6 Les modèles de groupes

Un modèle est un groupe d'unités réutilisable dans tous vos scénarios et dans l'assistant (2.3). La section **Modèles de groupes**, au-dessus de l'ordre de bataille, les liste avec leur nombre d'unités : **Poser** pose le modèle dans le camp choisi pour le catalogue, d'un clic sur la carte ; la croix le supprime.

Les modèles sont écrits dans le fichier `Documents\STORM\modeles-groupes.toml` (la variable d'environnement `STORM_TEMPLATES` désigne un autre fichier). Copiez-le pour sauvegarder vos modèles ou les emporter sur un autre ordinateur, Windows ou Mac. Le presse-papiers (`Ctrl+C`), lui, reste dans l'application.

### 2.5.7 Les formations

Section **Formations terrestres**, bouton Ajouter. Une formation est une organisation réelle de la base de matériels : compagnie, batterie, bataillon, escadron, groupe naval, ou gabarit d'installations (base aérienne, base terrestre). Ses véhicules sont créés d'un coup, sous-formations comprises.

- **Formation de la base** : la clé (`dbs:formation:…`), avec un champ de recherche par nom ou par code de nation ;
- **Composition** : la liste de ses membres, sous-formations dépliées ;
- **Position** : la tête de la formation ; **Orientation (°)** : la direction qu'elle regarde, ses véhicules se rangeant derrière la tête ;
- **Destination**, **Vitesse (kt)**, **Départ après (min)**, **ROE**, **Émissions** ;
- **Pays** : code ISO de la formation, nécessaire quand elle est donnée par son nom exact ;
- **Véhicules remplacés** : **Remplacer** un véhicule de la formation par un autre matériel (nom ou clé).

Pour un **escadron** (formation d'aéronefs), la fiche propose aussi une **Base de départ** ou un **Porte-avions** (un navire de surface du scénario) : l'escadron y attend au sol et décolle sur son premier ordre. Sans l'une ni l'autre, il commence en vol au-dessus de sa position, à l'**Altitude (m)** indiquée. Le chapitre 5 décrit le rangement des véhicules.

### 2.5.8 Les bases aériennes

Section **Bases aériennes**, bouton Ajouter. Une base a un **Nom**, une **Position** (Sur la carte), une **Altitude du terrain (m)**, un **Stock de carburant (kg)** (`fuel_kg` ; vide : chargements par défaut si la base a un stock de munitions, ravitaillement gratuit sinon, 5.5) et un **Stock de munitions** : dans **Ajouter une munition**, tapez le nom de l'arme, choisissez-la (elle arrive avec 10 coups), puis réglez le nombre. Les avions rattachés à la base y réarment sur ce stock ; les missions de ravitaillement le transportent de base en base.

Une base n'est qu'un point de rattachement : elle ne peut pas être frappée. Pour qu'elle puisse l'être, posez dessus le gabarit de base aérienne (une formation, ci-dessus) : piste, abris, hangars, cuves, dépôts et poste de commandement deviennent des cibles, et servent les avions à moins de 3 km.

## 2.6 Onglet Carte

![L'onglet Carte de Crépuscule sur la Baltique : huit itinéraires de patrouille, le premier ouvert (nom, tracé de deux points, suivi par une unité)](img/ed-map-tab.webp)

Cet onglet rassemble ce qui se dessine sur la carte en plus des unités. Chaque section a son bouton Ajouter ; on dessine par **Sur la carte**, puis des clics (ou un clic tiré pour un rayon) sur la carte.

| Section | Contenu | Tracé |
|---|---|---|
| Itinéraires (patrouilles et couloirs) | nom, tracé ; l'en-tête indique le nombre de points et d'unités qui l'utilisent | points cliqués un à un, double-clic pour finir |
| Champs de mines | camp, mine (recherche dans la base), nombre de mines, centre et rayon ; **Mise de feu au n-ième navire (1 à 10)**, **Mines à orin : immersion (2 à 50 m)**, **Dangereuses pour leur propre camp** | clic au centre, tirer pour le rayon |
| Chenaux dans les mines | camp, tracé, **Largeur (m, 50 à 5 000)**, **Connu aussi du camp adverse** | points cliqués un à un, double-clic pour finir |
| Zones de brouillage GNSS | nom, centre, rayon contre le sol, rayon contre les aéronefs, leurrage (décalage en km) | clic au centre, tirer pour le rayon |
| Zones de brouillage des communications par satellite | nom, centre, rayon | clic au centre, tirer pour le rayon |

Renommer un itinéraire met à jour les unités qui le suivent ; le supprimer le retire de leurs fiches. Les mines d'un champ sont posées avant le début, là où la profondeur convient à la mine choisie. Dans un chenal, les mines du camp épargnent les unités des camps qui le connaissent (7.6). Les zones de brouillage ne jouent que si l'espace est actif. Les zones des objectifs et des missions se tracent dans leurs onglets.

## 2.7 Onglet Objectifs

![Un objectif « interdire » dont la zone est un polygone de six points : le rayon ne s'applique pas, le milieu surface est coché](img/ed-objective-polygon.webp)

Chaque objectif a un **Nom**, un **Camp**, un **Type**, une **Valeur** (1 par défaut) et une **Phase** (1 par défaut). Selon le type s'ajoutent :

| Type | Atteint quand… | À renseigner |
|---|---|---|
| tenir | aucune unité terrestre ennemie dans la zone | zone |
| prendre | des unités terrestres du camp sont dans la zone et l'ennemi n'y en a plus | zone |
| interdire | aucune unité ennemie des milieux cochés dans la zone, ou pas plus que le nombre toléré | zone, Milieux, Unités ennemies tolérées |
| détruire | plus aucune unité ennemie dans la zone | zone, Matériels visés |
| neutraliser | aucune unité ennemie de la zone n'est en action : toutes sont détruites ou hors de combat | zone, Matériels visés |
| protéger | les unités cochées sont toujours en vie | Unités |
| durer | l'heure indiquée est atteinte | Jusqu'à (min) |

**La zone** se trace de deux façons, par les boutons **Cercle** et **Polygone** :

- **cercle** : appuyez au centre, glissez pour le rayon, relâchez ; le rayon se corrige ensuite à la main dans **Rayon (km)** ;
- **polygone** : cliquez les coins un à un ; le bandeau compte les coins ; double-clic ou `Entrée` ferme le polygone, `Retour arrière` retire le dernier coin, `Échap` renonce. La fiche indique « polygone de n points », et le champ Rayon est grisé.

![Tracé d'un polygone sur la carte : trois coins posés, le polygone se referme sur le pointeur, la consigne en haut à droite](img/ed-draw-polygon.webp)

L'arbitre juge l'objectif sur le polygone exact. La **valeur** pèse dans le score ; la **phase** enchaîne des objectifs (phase 1, puis 2…). Un objectif « détruire » ou « neutraliser » vise toutes les unités ennemies de la zone ; pour n'en viser que certaines plateformes, cochez-les dans **Matériels visés** (clé `platforms` du fichier, 10.2.1). **Unités ennemies tolérées** (« interdire » seulement) est le nombre d'unités ennemies admises dans la zone sans que l'objectif soit perdu (clé `allowed`, 0 par défaut). Le chapitre 10 détaille le jugement des objectifs, le score et le verdict.

## 2.8 Onglet Missions

Une mission est un ordre permanent donné dès le départ, ou après un délai, à des unités nommées, comme le joueur le fait en cours de simulation. Chaque mission a un **Nom**, un **Camp**, un **Type** et des **Unités** du camp à cocher ; selon le type s'ajoutent une zone (cercle ou polygone, comme les objectifs) et des champs propres.

| Type | Champs propres |
|---|---|
| patrouille aérienne, guet aérien, ravitaillement en vol | zone, Altitude (m), Avions voulus en station |
| balayage | zone, Altitude (m) |
| frappe | zone, Altitude (m), Milieux (air, surface, sous-marin, terre), Ligne de largage stricte |
| suppression des défenses | zone, Altitude (m) |
| escorte | Mission escortée (pas de zone) |
| patrouille de surface, anti-sous-marine, attaque, défense, reconnaissance | zone |
| freinage | zone, Zone de repli |
| soutien électronique | zone ou Axe de l'hippodrome (tracé sur la carte), Altitude (m), Vitesse (kt), Brouilleurs en marche à (min), Fin à (min) |
| minage | zone, Mines, Espacement (m) |
| déminage | zone ou Chenal (tracé sur la carte) et Largeur du chenal (m), Dragage (au lieu de la chasse) |
| convoyage | Point de rassemblement, destination, Itinéraire, Vitesse (nœuds), Seuil de pertes (%), Escorteurs (pas de zone) |
| couverture | Ligne tenue (deux points), Zone de repli, Profondeur (m), Rapport de repli (pas de zone) |
| soutien | Mission soutenue (pas de zone) |
| ravitaillement | Base de départ, Base d'arrivée, Chargement par rotation, Rotations jusqu'à annulation (pas de zone) |

Toutes les missions ont en outre un **Départ après (min)** : la mission n'est donnée à ses unités qu'au bout de ce délai (un avion à sa base l'attend au sol). Le délai se règle aussi en glissant son repère dans la chronologie.

**Ravitaillement.** Le chargement par rotation se choisit arme par arme, dans la limite du stock de la base de départ, rappelée à côté de chaque arme (« aim-120c (≤ 60) ») ; une base de départ sans stock le signale. Changer de base de départ vide le chargement.

**Escorte.** La case **Brouillage d'accompagnement** fait allumer leurs brouilleurs aux avions de l'escorte quand le dispositif escorté entre dans une défense aérienne connue (`escort_jam`, 6.3).

**Avions voulus en station.** Pour une patrouille aérienne, un guet aérien ou un ravitaillement en vol, nombre d'avions que le concepteur veut en station à la fois, de 1 à 12 (`on_station`, 6.8) ; vide, la clé est retirée. STORM l'affiche dans la fenêtre Missions ; il n'ordonne rien : c'est le nombre d'avions affectés qui décide.

**Axe d'un soutien électronique.** **Axe de l'hippodrome**, puis **Tracer sur la carte** : cliquez les points, double-clic ou Entrée pour finir ; le premier et le dernier point forment l'axe (`axis`, 6.3.4), affiché avec sa longueur, qui doit atteindre 10 km. L'axe remplace la zone : le tracer retire la zone, tracer une zone retire l'axe ; la croix l'efface.

**Ligne de largage stricte.** Pour une frappe, cocher **Ligne de largage stricte** (`standoff`, 6.3.2) fait apparaître **Distance de largage (km)** (`release_distance_km`, obligatoire), **Vol des munitions (min)** (`munition_transit_min`, 0 à 600, vide : 0) et **Règle de largage** (`release_policy`, stricte seulement). Décocher la case retire les quatre clés ; changer le type de la mission aussi.

**Plan de vol.** Pour les missions aériennes et la reconnaissance, **Points de passage**, puis **Sur la carte**, trace les points volés dans l'ordre, chacun avec son type (transit, point initial, hippodrome, dégagement), son altitude (m) et sa vitesse (nd) ; le départ, l'objectif (centre de la zone) et le retour restent ceux du moteur (6.4). Sans point, le moteur calcule le plan de vol.

**Renommer une mission** met à jour les missions qui la citent (escorte, enchaînement, annulation liée, soutien).

### 2.8.1 Liens avec les autres missions

Chaque mission a une rubrique **Liens avec les autres missions** :

- **Après la mission** : la mission attend qu'une autre mission de son camp remplisse une **Condition** (accomplie, échouée, terminée), puis un **Délai après déclenchement (min)** ; ses unités sont tenues au sol ou sur place en attendant. La case **Reprendre les unités de la mission précédente** lui donne les unités que l'autre mission avait à sa fin ;
- **Annulation liée** : la mission est annulée si la mission choisie échoue ou est annulée ;
- **Groupe de coordination** : un nom libre ; les frappes et suppressions des défenses d'un même groupe partagent une heure sur l'objectif ;
- **Objectif** : **aucun**, ou un objectif du même camp auquel la mission concourt (clé `objective`, 6.7.3) ; une fois choisi, **Une fois tranché** propose **Continuer** ou **S'arrêter** (clé `on_objective`).

Une mission citée qui n'existe plus dans le camp apparaît suivie d'un point d'interrogation. Le chapitre 6 décrit le fonctionnement de ces liens.

### 2.8.2 Planification

Pour les missions aériennes et la reconnaissance, la rubrique **Planification** propose :

- **Avions par patrouille** : les avions partent par patrouilles de cette taille ;
- **Avions prêts avant départ** : aucun avion ne décolle avant que ce nombre soit prêt ;
- **Heure sur l'objectif (min après le début)** : pour une frappe ou une suppression des défenses seulement ; les avions décollent à l'heure calculée à rebours depuis leur distance.

Zéro ou un champ vide retire le réglage.

### 2.8.3 Logistique aérienne de la mission

Pour les missions aériennes et la reconnaissance, la rubrique **Logistique aérienne** règle, pour cette mission seulement, trois comportements que le camp règle par ailleurs (onglet Commandement) : **Configuration automatique**, **Patrouille continue** (patrouille aérienne, guet aérien et ravitaillement en vol seulement) et **Ravitaillement en vol**. Chacun vaut « hérité » (le réglage du camp s'applique), actif ou inactif. **Configuration imposée** impose aux avions de la mission une configuration publiée de leur plateforme ; « libre (choix automatique) » laisse le choix automatique. Une configuration réservée à d'autres nations est grisée si aucun avion de la mission ne peut la prendre, signalée si une partie seulement est concernée. Le volume 2 (2.6) décrit ces comportements.

### 2.8.4 Groupes de coordination

Sous la liste des missions, la section **Groupes de coordination (heure choisie)** fixe l'heure sur l'objectif d'un groupe : **Camp**, **Groupe** (le nom cité par les missions) et **Heure sur l'objectif (min après le début)**. Cette heure prime sur l'heure propre des missions du groupe.

### 2.8.5 Cibles planifiées et batteries

Sous les groupes de coordination, deux sections complètent l'onglet :

- **Cibles planifiées** : pour un **Camp**, les **Unités ciblées (camp adverse)**, installations fixes ennemies localisées avant le début ; toutes les unités du camp les connaissent comme contacts identifiés jusqu'à leur destruction (5.9) ;
- **Batteries de défense aérienne** : **Nom**, **Poste de commandement** et **Membres**, cochés parmi les unités terrestres du camp ; les lanceurs tirent par les voies de conduite de tir de leurs membres tant qu'un radar aérien de la batterie émet (5.7).

## 2.9 Onglet Chronologie

![La chronologie de Crépuscule sur la Baltique : six départs différés de T+5 à T+30, une formation à T+180, fin à 19:00](img/ed-timeline.webp)

La frise montre tout ce qui est daté : unités et formations à départ différé, missions (toutes, même au départ), objectifs « durer », étapes de la météo (au-delà de l'heure de début) et fin du scénario. La ligne de tête compte les unités présentes dès le départ. **Faites glisser un repère** pour changer son heure, par pas de 5 minutes ; `Ctrl+Z` annule ; un clic sur un nom ouvre l'élément dans son onglet. Le repère carré de la fin se déplace de la même façon (pas avant 5 minutes). Les phases des objectifs, qui sont des numéros et non des heures, n'y figurent pas.

Sous la frise, la section **Événements du scénario** construit les événements du chapitre 9 (9.5) : **Ajouter** crée un événement, avec son **Nom** et son **Déclencheur** (heure, unités perdues, pertes d'un camp, entrée dans une zone, objectif) et ses valeurs ; **Ajouter une condition** ajoute un « Et si », qui doit être vrai lui aussi. Les **Actions (dans cet ordre)** sont : message en français et en anglais, missions annulées, missions déclenchées (en attente jusque-là), renforts (hors du monde jusque-là), règles d'engagement données à un camp, fin du scénario. Les zones des déclencheurs se tracent comme celles des objectifs. L'heure aléatoire d'un déclencheur (`jitter_min`) n'a pas de champ : elle se règle dans le fichier ou dans les Sections avancées (2.11).

## 2.10 Onglet Commandement

![L'onglet Commandement : bleu au joueur, rouge à l'IA avec la doctrine russe, le profil prudent et le niveau vétéran](img/ed-command.webp)

Pour chaque camp :

- **Commandement** : joueur (bleu) ou scripté (rouge), ou IA. Un camp scripté exécute les destinations, itinéraires, départs différés et missions du scénario ; sans ordres, ses unités restent sur place.
- Pour un camp IA : **Doctrine** (OTAN, Russie), **Profil** (prudent, agressif, méthodique, opportuniste) et **Niveau** (recrue, vétéran, expert). Un camp passé à l'IA reçoit d'abord la doctrine russe pour le rouge, OTAN pour le bleu, le profil prudent et le niveau vétéran.

La section **Ordres** règle les **Délais d'ordres** du scénario : aucun, simplifiés (temps de transmission jusqu'à l'unité) ou réalistes (plus le temps d'action de l'échelon). Le joueur peut les remplacer dans ses Options. Le volume 2 (8.1) décrit ces délais.

La section **Logistique aérienne** règle, pour chaque camp, la configuration automatique, la patrouille continue, le ravitaillement en vol et la relève par la base. Chaque champ vaut le défaut du moteur (« défaut (actif) » ou « défaut (inactif) »), actif ou inactif. Une mission peut remplacer ces réglages par les siens (2.8.3).

Pour chaque camp aussi : **Poste de commandement** (une unité du camp, ou aucun ; 5.8) et **Réflexes tactiques** (ce que les équipages font sans ordre ; actifs par défaut). Pour un camp IA, **Composantes commandées par l'IA** (air, mer, terre ; les composantes non cochées restent au joueur) et **Nations commandées par l'IA** (codes ISO ; vide : toutes), puis le **Renseignement initial de l'IA** : chaque groupe ennemi estimé a une position (Sur la carte), un milieu, un **Nombre d'unités estimé** et une **Incertitude (km)** (8.2).

Trois sections règlent les tables de comportement, par camp ou par unité (« (tout le camp) » ou une **Unité**) ; un champ « (défaut) » garde la valeur du camp, sinon celle du moteur (chapitre 7) :

- **Doctrine d'emploi des armes** : **Cibles** (aériennes, navires, terrestres, sous-marines), **Munitions par cible** (1 à 8), **Distance de tir (% de la portée)** (30 à 100) ;
- **Tactiques aériennes** : virage après le tir (crank), esquive en travers (notch), radars coupés sous la menace, profil d'attaque ;
- **Réflexe de plongée des sous-marins** : oui ou non.

La section **Géopolitique** (chapitre 11.4) active la géopolitique pour ce scénario (si elle l'est dans les Options) et règle le délai politique, la légitimité minimale, le cadre des territoires, puis pour chaque camp le niveau de départ, les jauges, les équipes cyber, les pays ajoutés ou retirés et les zones dessinées sur la carte ; viennent enfin les **Événements géopolitiques** (9.1).

## 2.11 Onglet Fichier

![L'onglet Fichier : nom du fichier et dossier des scénarios, Vérifier, Enregistrer, Essayer ; en dessous, les commandes d'ouverture](img/ed-file.webp)

- **Nom du fichier** : proposé d'après le nom du scénario ; le fichier va dans le dossier des scénarios indiqué dessous, extension `.toml`. Les caractères autres que lettres, chiffres, tiret, soulignement et point sont remplacés par des tirets.
- **Vérifier** construit le scénario avec la base de matériels et dit combien d'unités il compte (« Le scénario se construit : 67 unités. ») ou ce qui ne va pas. Il signale aussi les aéronefs sans base de rattachement, qui ne pourront pas rentrer faute de carburant, et les corrections faites au chargement (une formation d'un pays qui n'emploie pas l'un de ses matériels, par exemple).
- **Enregistrer** écrit le fichier, même s'il ne se construit pas encore : le travail n'est pas perdu. Le résultat de la vérification s'affiche.
- **Enregistrer comme modèle de scénario** écrit le scénario comme **modèle de scénario** dans le sous-dossier `modeles` du dossier des scénarios, sous le nom du fichier suivi de `-modele`, avec l'indication `template = true` dans `[scenario]`. Un modèle n'apparaît pas dans la liste des scénarios à jouer : c'est un point de départ (théâtre, météo, camps, forces, objectifs) pour de nouveaux scénarios. Un fichier de scénario ne contient jamais d'état de simulation (c'est le rôle des sauvegardes).
- **Essayer (nouvelle simulation)** lance une nouvelle simulation sur le fichier enregistré, en pause, avec son briefing. Le bouton est grisé tant que le scénario n'a pas été enregistré, qu'il reste des changements non enregistrés ou que la dernière vérification a échoué.

Sous la rubrique **Ouvrir** : **Nouveau avec l'assistant…** (2.3), **Nouveau (vide)**, et **Partir d'un scénario…**, qui ouvre la copie d'un scénario intégré ou l'un de vos fichiers. **Nouveau d'après un modèle…** ouvre la copie d'un de vos modèles comme nouveau scénario, sans nom de dossier (le modèle reste inchangé) : réglez l'heure de début, qui n'est qu'une suggestion du modèle, puis enregistrez.

:::attention
La vérification de l'éditeur construit le scénario avec l'espace et la géopolitique, quelles que soient vos options : une erreur dans `[space]` (règle des armes spatiales, zone de brouillage, satellites ajoutés) ou dans `[geopolitics]` s'affiche aussitôt. Seule exception : une section coupée par `enabled = false` n'est pas lue. Le test de dix minutes, lui, active la géopolitique, mais l'espace seulement si `[space] enabled = true`.
:::

**Sections avancées (texte TOML)**, en bas de l'onglet, règle ce que l'éditeur ne présente pas en champs, une section à la fois, dans le format du fichier (chapitres 4 à 11) : batteries, cibles planifiées, chenaux, emploi des armes, réserve de feu, économie des munitions, tactiques aériennes, réflexe de plongée, zones d'engagement, géopolitique, et en entier l'espace, la météo, le commandement, les camps IA et les événements. **Appliquer** remplace la section entière ; un texte vide la retire ; **Annuler les modifications** revient au texte de la section. Une section présente dans le scénario est marquée d'un point (•).

## 2.12 Les contrôles en direct

![Un scénario vierge : la pastille « ! 2 » déroule deux avertissements, et les onglets Forces et Objectifs portent un badge](img/ed-checks.webp)

L'éditeur relit le scénario à chaque modification et signale ce qui ne va pas, sans rien bloquer. Un clic sur un point de la liste ouvre l'onglet concerné et, s'il y a lieu, l'élément à corriger. Les erreurs (✕) empêchent le scénario de se construire ou de se jouer comme prévu ; les avertissements (!) signalent un doute.

| Gravité | Message |
|---|---|
| erreur | « {unité} : aucune plateforme. » |
| erreur | « {unité} : aucune position (ni base ni navire pour un aéronef). » |
| erreur | « {unité} : la base « {base} » n'existe pas. » |
| avertissement | « {unité} : aéronef sans base, il ne pourra pas se poser. » |
| erreur | « {unité} : l'itinéraire « {itinéraire} » n'existe pas. » |
| erreur | « {unité} : destination, patrouille et itinéraire s'excluent (un seul). » |
| avertissement | « {unité} : nom déjà pris par une autre unité. » |
| erreur | « {formation} : formation non choisie. » |
| avertissement | « Aucune unité. » |
| avertissement | « Mission {mission} : aucune unité. » (sauf mission enchaînée qui reprend les unités de la précédente) |
| erreur | « Mission {mission} : l'unité « {unité} » n'existe plus. » |
| erreur | « {mission ou objectif} : zone non tracée. » |
| erreur | « Mission {mission} : bases de départ et d'arrivée à choisir. » |
| erreur | « Mission {mission} : mission escortée à choisir. » |
| erreur | « Mission {mission} : la mission « {autre} » n'existe pas dans son camp. » |
| erreur | « Mission {mission} : l'enchaînement ou l'annulation liée forme une boucle. » |
| erreur | « Mission {mission} : heure sur l'objectif sur une mission qui n'est ni une frappe ni une suppression des défenses. » |
| erreur | « Mission {mission} : « {champ} » ne peut pas être négatif. » |
| avertissement | « Mission {mission} : seuil de départ ({n}) supérieur au nombre d'unités affectées ({m}) : elle n'aura jamais assez d'avions. » |
| erreur | « Groupe de coordination n° {n} sans nom. » |
| erreur | « Groupe {groupe} : défini deux fois pour le même camp. » |
| erreur | « Groupe {groupe} : heure sur l'objectif négative. » |
| avertissement | « Groupe {groupe} : aucune mission de son camp ne le nomme. » |
| avertissement | « Objectif {objectif} : aucune unité à protéger. » |
| avertissement | « Aucun objectif : la simulation n'aura pas de score aux objectifs ; le verdict se fera sur les pertes. » |
| erreur | « Itinéraire {itinéraire} : au moins deux points. » |
| erreur | « Champ de mines {n} : mine à choisir. » |
| erreur | « Champ de mines {n} : zone à tracer. » |
| erreur | « Zone de brouillage {zone} : à tracer. » |
| erreur | « Le moteur refuse le scénario : {message du chargeur} » |

En plus de ces contrôles, le moteur construit réellement le scénario une demi-seconde après chaque modification ; son refus apparaît en tête de liste avec le message du chargeur (chapitre 12) et désactive Tester 10 min. Quand tout va bien, la liste dit « Rien à signaler (67 unités). »

## 2.13 Portées et règle

La case **Portées** de l'ordre de bataille trace, autour des unités sélectionnées (ou de toutes si aucune ne l'est), des cercles sur la carte :

- **trait fin** : le capteur qui localise le plus loin (radar, sonar, vue, infrarouge ; ni détecteur d'émissions, qui ne donne qu'un relèvement, ni sonar de chasse aux mines) ;
- **tirets** : un cercle par milieu de cible (air, surface, terre, sous-marin), à la portée de l'arme qui porte le plus loin contre ce milieu, étiqueté au nord par les milieux concernés ; deux milieux de même portée partagent un cercle.

Ce sont des portées instrumentées, non des portées contre une cible donnée : elles servent à juger d'un coup d'œil qui couvre quoi. La case est mémorisée d'une séance à l'autre. **Règle** (ou la touche `R` sur la carte) mesure une distance et un cap.

## 2.14 Tester 10 minutes

**Tester 10 min**, dans l'en-tête, joue à part les dix premières minutes du scénario **tel qu'il est**, même non enregistré, sans toucher à la simulation en cours. Il le joue plusieurs fois, une graine par tirage : la graine du scénario, puis les suivantes.

Le cadre de résultat donne :

- le **nombre de tirages** (1, 3, 5 ou 8 ; 5 par défaut, mémorisé) et la case **L'IA joue mon camp**, avec la doctrine et le profil de cette IA ; **Relancer** rejoue le test avec ces réglages ;
- pour l'ensemble des tirages : les **pertes moyennes ± écart-type (min–max)** de chaque camp, les **tirs moyens**, les **pertes par graine** (bleu/rouge) et les **unités perdues**, avec le nombre de tirages où elles l'ont été ;
- pour le tirage de la graine du scénario : les unités en état et au départ, les tirs, les pertes avec leur camp et leur minute, les unités envoyées vers une destination qui n'ont pas bougé (une destination à terre pour un navire, par exemple), les aéronefs écrasés (sans carburant ou au sol), les tirs refusés par les règles d'engagement et une fin du scénario atteinte pendant le test.

La case **Trajets sur la carte** dessine les trajets du tirage de la graine du scénario (une croix marque une unité perdue) ; ✕ ferme le cadre.

![Les trajets du test sur la carte : le patrouilleur s'engage dans son couloir, un chasseur monte vers sa patrouille, la corvette rouge fait route vers le centre du golfe](img/ed-trial-map.webp)

Sans « L'IA joue mon camp », le camp du joueur ne reçoit aucun ordre pendant le test : seuls jouent l'IA, les ordres écrits dans le scénario et les réflexes. Avec la case, le camp bleu est commandé par l'IA au niveau vétéran, avec la doctrine et le profil choisis, sauf si le scénario le confie déjà à l'IA.

Pour garder un temps de calcul raisonnable, le nombre de tirages diminue avec la taille du scénario (environ 2 500 unités au total pour l'ensemble des tirages) ; le cadre l'indique (« Scénario de {n} unités : {k} tirage(s) au lieu de {m} »). Le test active la géopolitique, et l'espace seulement si le scénario l'a « activé » dans l'onglet Général.

## 2.15 Annuler, rétablir et raccourcis

L'historique garde les 200 dernières modifications depuis l'ouverture du scénario ; il repart de zéro à chaque ouverture. Un champ de texte compte comme une modification quand on le quitte. Les raccourcis de l'éditeur ne s'appliquent que quand sa fenêtre a la main, et pas pendant la saisie dans un champ.

| Touche | Effet dans l'éditeur |
|---|---|
| `Ctrl+Z` / `Ctrl+Y` (ou `Ctrl+Maj+Z`) | annuler / rétablir |
| `Ctrl+A` | sélectionner toutes les unités (onglet Forces) |
| `Ctrl+C` / `Ctrl+V` | copier la sélection / coller (puis un clic sur la carte) |
| `Ctrl+D` | dupliquer la sélection |
| `Suppr` | supprimer la sélection |
| `Échap` | vider la sélection ; sur la carte, arrêter une pose ou un tracé |
| `Entrée`, double-clic sur la carte | finir un tracé (itinéraire, polygone, front, zone météo) |
| `Retour arrière` sur la carte | retirer le dernier point d'un tracé |
| `Maj`+clic sur la carte | ajouter une unité, une formation ou une base à la sélection, ou l'en retirer |

## 2.16 Ce qui se règle dans le fichier

L'éditeur conserve tout ce qu'il ne règle pas lui-même. Le tableau du paragraphe 1.3 liste les réglages qui n'ont pas de champ ; les chapitres 4 à 11 les décrivent. Quelques cas méritent d'être retenus :

- la **réserve de feu** (`[[fire_reserve]]`, 7.8), l'**économie des munitions** (`[[ammo_economy]]`, 7.9), les règles de jeu aériennes (`radar_battery`, `plan_first`) et l'heure aléatoire d'un événement (`jitter_min`) n'ont pas de champ : elles se règlent dans les Sections avancées (2.11), chacune dans sa section (les règles aériennes avec les tactiques aériennes, l'heure aléatoire avec les événements) ;
- les **zones d'engagement** (`[[roe_zone]]`) se règlent dans les Sections avancées ;
- repasser un camp IA en « joueur » ou « scripté » dans l'onglet Commandement **supprime** sa table `[[ai]]`, renseignement initial compris ; tant que le scénario reste ouvert, le repasser à l'IA rend ses réglages.
