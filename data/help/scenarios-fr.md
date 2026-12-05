# Créer un scénario

Un scénario STORM est un fichier texte (TOML) qui décrit le théâtre au moment où la simulation commence : la date, la météo, les forces des deux camps, ce que chacun doit obtenir et qui commande le camp adverse. On le prépare dans l'**éditeur de scénario** (menu Éditeurs), ou à la main dans un éditeur de texte.

## En cinq minutes

1. **Éditeurs → Éditeur de scénario.** La fenêtre s'ouvre sur un scénario vierge. Pour partir d'un exemple, onglet *Fichier* → « Partir d'un scénario… » → une copie d'un scénario intégré.
2. **Général** : donnez un nom, une courte description (elle apparaît dans l'accueil et le briefing), la date et l'heure UTC de départ, puis la météo.
3. **Forces** : dans le **catalogue**, choisissez le camp, cherchez un matériel (par exemple *F-16*, *Visby*, *Terrible*), cliquez « Poser », puis cliquez sa position sur la carte. Recommencez pour le camp rouge.
4. **Commandement** : mettez le camp rouge sous les ordres de l'IA (doctrine, profil, niveau), sinon il se contente d'exécuter ce que le scénario lui fait faire.
5. **Fichier** : « Vérifier » (le scénario se construit-il ? combien d'unités ?), « Enregistrer », puis « Essayer » : une nouvelle simulation démarre sur votre scénario, en pause, avec son briefing.

Le scénario enregistré apparaît ensuite dans l'accueil, rubrique *Vos scénarios*.

## Les onglets de l'éditeur

### Assistant et modèles (v0.0.162)

**Nouveau avec l'assistant…** (onglet Fichier, ou « Nouveau scénario » depuis l'accueil) crée un scénario en quatre étapes : **théâtre** (Baltique, Suwałki, golfe de Finlande, mer Noire, mer du Nord, Atlantique Nord, Barents, Méditerranée orientale : la carte s'y place, avec une météo de saison), date et heure ; **camps** (joueur ou IA, profil et difficulté de l'IA) ; **forces** (modèles de groupes posés à l'ouest du centre pour le bleu, à l'est pour le rouge) ; **objectifs et fin** (zone centrale de 30 km à tenir, prendre, interdire…, durée, fin quand les objectifs d'un camp sont tranchés). Tout se retouche ensuite dans les onglets. La première étape propose aussi de **partir d'un scénario existant** : un scénario intégré est copié, l'original ne change pas.

### Chronologie (v0.0.162)

L'onglet **Chronologie** montre sur une frise ce qui est daté : unités et formations à délai, missions, objectifs « durer », étapes de la météo, fin du scénario. Faites **glisser** un repère (pas de 5 min) pour changer son heure ; Ctrl+Z annule ; un clic sur un nom ouvre l'élément.

### Général

- **Nom**, **description** : affichés dans l'accueil, le briefing et le bandeau d'exercice.
- **Date**, **heure (UTC)** : début de l'horloge simulée. La position du soleil et de la lune, la nuit, la température de la mer en découlent.
- **Graine du hasard** : deux simulations avec la même graine et les mêmes ordres se déroulent exactement de la même façon ; changez-la pour obtenir d'autres tirages.
- **Météo** : vent (direction d'où il vient, force en nœuds), nébulosité en huitièmes, base des nuages, visibilité, température, précipitations. Elle agit sur les capteurs (radar, infrarouge, vue), le vol et la mer.
- **Fin du scénario** (facultative, v0.0.86) : une heure de fin (« Fixer une heure de fin » propose 12 h après le début), et des fins sur événement :
  - **objectifs tranchés** : tous les objectifs du camp choisi (bleu, rouge, l'un des camps, les deux) sont atteints ou manqués pour de bon ;
  - **écart de score** : un camp mène de tant de points ;
  - **pertes** : un camp a perdu tel pourcentage de ses unités (de toutes, ou d'un milieu) ;
  - **sans tir** : aucun tir depuis tant d'heures, décompté à partir du premier tir.

  La première fin atteinte arrête le temps, affiche un bandeau et ouvre le débriefing avec le verdict (victoire décisive, victoire, match nul). « Continuer quand même » laisse la simulation repartir ; le verdict reste celui de la fin. « Tenir », « interdire » et « protéger » ne se tranchent qu'à la fin : jusque-là ils restent « en cours ». Sans aucune fin, la simulation s'arrête après la durée maximale des Options (96 h par défaut).

### Forces

**Catalogue** (v0.0.159) : tout le matériel de la base, avec sa photo, filtré par domaine (air, surface, sous-marins, terre, installations) et par pays, et cherché par nom, classe, nom de bâtiment ou numéro de coque. Une classe de navires ou de sous-marins déplie ses bâtiments nommés (Le Triomphant, Le Téméraire, Le Vigilant, Le Terrible…). Choisissez le **camp**, cliquez « **Poser** », puis cliquez sur la carte : l'unité est créée à cet endroit et sa fiche s'ouvre. **Poser en série** place plusieurs unités de suite (« Rafale M », « Rafale M 2 »…) ; Échap sur la carte ou « Arrêter de poser » y met fin. Sur la carte, **glissez** une unité, une formation ou une base pour la déplacer, et **cliquez-la** pour ouvrir sa fiche ; la route vers sa destination est tracée en pointillé.

**Ordre de bataille** (v0.0.160) : les unités sont rangées par camp, puis par domaine (aérien, surface, sous-marin, terrestre, installations), avec le nombre d'unités et d'engins ; chaque groupe se replie (▾/▸). Cochez des unités, un groupe entier, ou faites **Maj + clic** (ou Ctrl + clic) sur la carte pour en sélectionner plusieurs. La barre de sélection permet alors de :

- **Déplacer…** : un clic sur la carte y amène le centre du groupe ; on peut aussi faire glisser une des unités sélectionnées sur la carte, les autres suivent (destinations comprises) ;
- **Dupliquer** (Ctrl+D) : copies à côté, avec des noms numérotés ;
- **Copier** (Ctrl+C) puis **Coller** (Ctrl+V et un clic sur la carte), dans ce scénario ou un autre ;
- changer d'un coup le **camp**, le **délai**, les **règles d'engagement** et les **émissions** ;
- **Enregistrer comme modèle** : le groupe (un groupe aéronaval, une batterie…) rejoint les **modèles de groupes**, disponibles dans tous les scénarios ; « Poser » le place dans le camp choisi pour le catalogue, d'un clic sur la carte. Depuis la v0.0.161, les modèles sont écrits dans le fichier `Documents\STORM\modeles-groupes.toml` : copiez-le pour les sauvegarder ou les emporter sur un autre ordinateur (Windows ou Mac) ;
- **Supprimer** (touche Suppr) : les unités disparaissent aussi des missions et des objectifs qui les citaient.

**Annuler et rétablir** : ↶ et ↷ en haut de l'éditeur, ou Ctrl+Z et Ctrl+Y, pour toute modification depuis l'ouverture du scénario. Ctrl+A sélectionne toutes les unités, Échap vide la sélection.

**Portées et règle** (v0.0.161) : la case « Portées » de l'ordre de bataille trace sur la carte, autour des unités sélectionnées (ou de toutes si aucune ne l'est), le cercle de détection (trait fin : le capteur qui porte le plus loin, radar, sonar, vue ou infrarouge) et celui des armes (tirets : l'arme qui porte le plus loin). « Règle » mesure une distance et un cap sur la carte.

**Contrôles en direct** (v0.0.161) : la pastille en haut de l'éditeur est verte (✓), orange (avertissements) ou rouge (erreurs) ; chaque onglet porte le nombre de points à voir. Un clic sur la pastille ouvre la liste ; un clic sur un point ouvre l'onglet et l'élément concernés. L'éditeur relève une plateforme absente, une unité sans position, un aéronef sans base, une base ou un itinéraire inexistant, un nom en double, une mission sans unité ou sans zone, un objectif sans zone… et le moteur vérifie en plus, une demi-seconde après chaque modification, que le scénario se construit.

**Tester 10 min** (v0.0.161) : joue à part les dix premières minutes du scénario tel qu'il est (la partie en cours n'est pas touchée), puis affiche les unités en état et au départ, les tirs, les pertes avec leur minute, les unités envoyées vers une destination qui n'ont pas bougé et les aéronefs écrasés ; les trajets s'affichent sur la carte (croix grisée pour une unité perdue). C'est un seul tirage, avec la graine du scénario.

**Unités** (avions, hélicoptères, navires, sous-marins, véhicules isolés, sites) ; la fiche ne montre que ce qui s'applique au type (altitude et base de départ pour un aéronef, immersion pour un sous-marin, ni vitesse ni destination pour une installation), avec la photo du matériel :

- **Plateforme** : cherchée dans la base de matériels par son nom ou sa classe. La clé (`dbs:surface:visby`) s'inscrit d'elle-même.
- **Camp** : bleu (le joueur) ou rouge.
- **Nombre** : 4 chasseurs identiques s'appellent alors « Sokol 1 » à « Sokol 4 ».
- **Base de départ** (avions) : l'appareil part de cette base aérienne, définie plus bas. Sinon, **position** prise sur la carte : un avion y est déjà en vol.
- **Altitude** (avions), **immersion** (sous-marins), **vitesse** en nœuds.
- **Destination** : point vers lequel l'unité se dirige au départ (« Sur la carte »).
- **Départ après** : délai en minutes avant que l'unité ne se mette en route (une seconde vague, par exemple).
- **ROE** : libres, restreintes (par défaut), tenues. **Émissions** : silence, navigation, radars, actif. **Emports** : le nombre de chaque arme compatible (par défaut, la dotation de la base) ; pour un aéronef qui en a, une **configuration publiée** (v0.0.51) fixe d'un coup les emports d'une configuration tirée d'une source (par exemple « Supériorité aérienne » du Gripen E : 7 Meteor et 2 IRIS-T). Dans le fichier : `loadout = "air-supremacy"` (la clé, ou une partie du nom).

**Formations terrestres** : une compagnie, une batterie ou un bataillon de la base (`dbs:formation:…`, effectifs tirés d'organisations publiées), avec tous ses véhicules. Cherchez-la par son nom ou le code de sa nation (*PL*, *RU*…), placez sa tête sur la carte, donnez son orientation (ses véhicules se rangent derrière), une destination, une vitesse et un départ différé si besoin.

**Bases aériennes** : nom, position, altitude du terrain. Les avions qui en partent les citent comme base de départ.


### Carte

Ce qui se dessine sur la carte en plus des unités (v0.0.161) ; « Sur la carte », puis un clic (ou un tracé, ou un clic tiré pour le rayon) :

- **Itinéraires** (patrouilles et couloirs) : une ligne de points, double-clic pour finir. Dans la fiche de n'importe quelle unité (aéronef, navire, sous-marin, véhicule ; onglet Forces), « Patrouille (en boucle) » lui fait parcourir l'itinéraire sans fin, « Itinéraire (une fois) » le lui fait suivre point après point jusqu'au dernier, où elle s'arrête (v0.0.162). Un ordre donné à l'unité en cours de partie (destination, arrêt, mission) met fin à l'itinéraire.
- **Champs de mines** : camp, mine (recherche dans la base), nombre, centre et rayon ; les mines sont posées avant le début, là où la profondeur convient.
- **Zones de brouillage GNSS** : centre, rayon contre le sol, rayon contre les aéronefs, leurrage éventuel (décalage en km).
- **Zones de brouillage des communications par satellite** : centre et rayon.

Le brouillage ne joue que si l'espace est activé.

**Zones en polygone** (v0.0.162) : la zone d'un objectif ou d'une mission se trace en **cercle** (clic, puis tirer pour le rayon) ou en **polygone** (points, double-clic pour fermer). L'arbitre juge l'objectif sur le polygone ; une patrouille navale passe d'un coin à l'autre, à 60 % du chemin depuis le milieu ; l'IA planifie avec le cercle qui contient le polygone.

### Objectifs

Ce que chaque camp doit obtenir, jugé par l'arbitre à chaque instant et compté au débriefing :

| Type | Atteint quand… | À renseigner |
|---|---|---|
| tenir | aucune unité terrestre ennemie dans la zone | zone |
| prendre | vos unités terrestres sont dans la zone et l'ennemi n'y est plus | zone |
| interdire | aucune unité ennemie des milieux choisis dans la zone | zone, milieux |
| détruire | les unités ennemies visées de la zone sont détruites | zone |
| protéger | les unités cochées sont toujours en vie | unités |
| durer | le temps est écoulé | échéance en minutes |

La **zone** se trace sur la carte : appuyez au centre, glissez pour le rayon, relâchez. La **valeur** pèse dans le score du débriefing ; la **phase** permet d'enchaîner des objectifs (phase 1, puis 2…).

### Missions

Des ordres permanents donnés dès le départ à des unités nommées, comme le joueur le fait en simulation avec la fenêtre Missions : patrouille aérienne, balayage, frappe (cibles de surface ou terrestres), escorte (d'une autre mission), suppression des défenses, patrouille de surface ou anti-sous-marine, attaque ou défense d'une zone terrestre, freinage (avec une zone de repli), reconnaissance. Tracez la zone, cochez les unités du camp ; l'altitude se règle pour les missions aériennes.

**Ravitaillement** (v0.0.39) : choisissez la base de départ et la base d'arrivée, puis le nombre de munitions de chaque type à emporter par rotation (pris dans le stock de la base de départ), et cochez *Rotations jusqu'à annulation* pour des allers-retours continus. Cochez un ou plusieurs avions de transport (A400M, C-130J, C-130H, C-17A, Il-76MD, Il-76MD-90A) : chacun charge ce qu'il peut porter (sa charge utile publiée), vole jusqu'à la base d'arrivée, y livre sa cargaison, puis revient. Un avion abattu perd sa cargaison.

L'IA crée elle-même ses missions si elle commande un camp : les missions du scénario servent surtout au camp rouge scripté et à préparer le camp bleu.

**Mission différée** (v0.0.48) : `delay_min = 30` sur une mission ne la donne à ses unités qu'au bout de 30 minutes ; un avion parti de sa base l'attend au sol. Dans l'éditeur, on règle ce délai en glissant le repère de la mission dans l'onglet Chronologie (v0.0.162), ou dans le champ *Départ après (min)* de la mission.

**Liens entre missions** (point 7.4) : sous *Liens avec les autres missions*, une mission peut attendre une autre mission du même camp (*Après la mission*, avec sa condition et un délai), reprendre ses unités, être annulée avec elle (*Annulation liée*) ou partager une heure sur l'objectif avec d'autres frappes (*Groupe de coordination*). Détail et exemple au chapitre « Liens entre missions » plus bas.

**Planification des frappes** (série 1) : sous *Planification*, les avions par patrouille, les avions prêts avant départ et l'heure sur l'objectif (frappes et suppressions des défenses, en minutes après le début) ; en bas de l'onglet, *Groupes de coordination (heure choisie)* donne une heure commune aux missions qui nomment le groupe. Les vérifications signalent une heure sur une mission qui n'est ni une frappe ni une suppression, une valeur négative, un seuil supérieur aux unités affectées, un groupe sans nom, en double ou que personne ne nomme. Navires et lanceurs terrestres se cochent dans les unités d'une frappe comme les avions. Détail au chapitre « Planification des frappes » plus bas.

### Commandement

- **Bleu** : le joueur, ou l'IA (pour regarder deux IA s'affronter).
- **Rouge** : *scripté* (il suit les destinations, départs et missions du scénario) ou **IA** :
  - doctrine *OTAN* ou *Russie* ;
  - profil *prudent*, *agressif*, *méthodique* ou *opportuniste* ;
  - niveau *recrue*, *vétéran* ou *expert*.
- **Délais d'ordres** du scénario : aucun, simplifiés (temps de transmission), réalistes (plus le temps de réaction de l'échelon). Le joueur peut les remplacer dans Options → Réalisme.

### Fichier

- **Nom du fichier** : enregistré dans le dossier des scénarios (indiqué sous le nom), extension `.toml`.
- **Vérifier** : construit le scénario avec la base de matériels et dit combien d'unités il compte, ou ce qui ne va pas (plateforme introuvable, zone manquante…).
- **Enregistrer** écrit le fichier même s'il ne se construit pas encore : le travail n'est pas perdu.
- **Essayer** : nouvelle simulation sur ce fichier (enregistrez d'abord).

## Conseils

- Commencez petit : quelques unités de chaque côté, un objectif, puis enrichissez en essayant souvent.
- Un camp rouge sans IA ni ordres reste immobile : donnez-lui des destinations, des missions, ou confiez-le à l'IA.
- Les avions tiennent mieux leur rôle avec une mission (patrouille, frappe) qu'avec une simple destination.
- Les sites fixes (radars, batteries, postes de commandement) sont des unités comme les autres : cherchez-les par leur nom (*SNAR-10*, *S-400*…).
- Pour voir ce que fait l'IA pendant l'essai : Ctrl+Maj+A (mode Ares, avec son code d'accès), puis la fenêtre Décisions de l'IA ; au débriefing, l'onglet *Intentions de l'IA* montre toutes ses décisions.

## Ce que l'éditeur ne fait pas encore

Quelques éléments du format ne se règlent qu'à la main dans le fichier (ils sont conservés quand on ouvre et réenregistre un scénario) :

- le **renseignement initial** de l'IA (`[[ai.intel]]` : ce qu'elle croit savoir de l'ennemi au départ) ;
- les **batteries** de défense aérienne (`[[battery]]`) et les **postes de commandement** (`post` dans `[[command]]`) ;
- le remplacement de véhicules dans une formation (`replace`) ;
- les **cibles planifiées** (`[[planned_target]]`, v0.0.49, voir plus bas) ;
- la **doctrine d'emploi des armes** d'une unité (`[[weapon_doctrine]]` avec `unit`, v0.0.186, voir plus bas ; celle du camp se règle aussi en simulation, fenêtre Doctrine) ;
- les étapes de la météo au-delà de la première, la règle des armes spatiales (`[space] roe`) et la géopolitique (`[geopolitics]`).

Depuis les v0.0.161 et v0.0.162, les itinéraires, les zones météo et les fronts, les champs de mines, les zones de brouillage, les zones en polygone et le délai d'une mission (onglet Chronologie) se règlent dans l'éditeur.

Les commentaires écrits à la main dans un fichier (lignes commençant par `#`) ne sont pas repris quand l'éditeur le réenregistre.

## Le fichier, pour aller plus loin

L'éditeur produit un fichier comme celui-ci, que l'on peut aussi écrire ou retoucher à la main :

```toml
[scenario]
name = "Patrouille au large de Gotland"
description = "Une corvette suédoise face à deux chasseurs russes"
start = "2027-06-15T06:00:00Z"
seed = 1

[end]
hours = 6            # ou at = "2027-06-15T12:00:00Z"
score_margin = 10    # facultatif ; aussi objectives, attrition_pct, attrition_domains, quiet_hours

[weather]
wind_from = 270.0
wind_kt = 10.0
cloud_cover = 0.3
visibility_km = 20.0
temperature_c = 15.0

[[base]]
name = "Chkalovsk"
lat = 54.766
lon = 20.397
elevation_m = 40.0

[[unit]]
name = "Visby"
platform = "dbs:surface:visby"
side = "blue"
lat = 55.6
lon = 17.4
speed_kt = 16.0

[[unit]]
name = "Sokol"
platform = "dbs:aircraft:su-35s"
side = "red"
count = 2
base = "Chkalovsk"
alt_m = 8000.0

[[ai]]
side = "red"
doctrine = "russie"
profile = "prudent"
difficulty = "veteran"

[[objective]]
side = "blue"
name = "Survivre"
kind = "proteger"
units = ["Visby"]
value = 10.0
```

Les scénarios intégrés (`data/scenarios/` dans le dépôt) sont commentés et montrent toutes les possibilités, y compris celles que l'éditeur ne règle pas encore.


## Bases aériennes : abris, stocks de munitions, poste de commandement (v0.0.35)

Les stocks se règlent dans l'éditeur (onglet Forces, fiche de la base) depuis la v0.0.39 ; les installations et le poste de commandement s'écrivent encore dans le fichier.

**Installations d'une base.** Pour qu'une base soit attaquable, on y place des installations, une par une (`platform = "dbs:facility:…"`) ou toutes ensemble avec le site générique `dbs:formation:xx-air-base` (1 piste, 12 abris, 2 hangars, 2 cuves, 2 dépôts, 1 PC). Une installation sert les avions de son camp basés à moins de 3 km :

| Installation | Effet quand elle est hors service ou détruite |
|---|---|
| Piste | plus de décollage ; un avion qui rentre se déroute vers une autre piste en service, sinon il attend |
| Cuve | plus de ravitaillement en carburant |
| Abri, hangar | chaque avion posé occupe un abri, puis une place de hangar (4 par hangar) ; abri détruit : avion détruit ; hors service : avion endommagé et cloué au sol jusqu'à la réparation. Les avions en surnombre restent sur le parking, exposés aux explosions proches |
| Dépôt | plus de réarmement tant qu'aucun dépôt n'est en service ; un dépôt détruit emporte sa part du stock |
| PC enterré | peut être le poste de commandement du camp (voir plus bas) |

**Stock de munitions.** Un avion qui revient à sa base réarme à partir du stock de la base, une fois par rotation au sol. Sans stock, il ne réarme pas.

```toml
[[base]]
name = "Chkalovsk"
lat = 54.766
lon = 20.397
elevation_m = 40.0
stock = [{ weapon = "dbs:munition:kh-31p", count = 24 }, { weapon = "dbs:munition:r-77-1", count = 60 }]
```

**PC enterré, poste de commandement du camp.** Désigné poste de commandement, il reçoit tous les moyens de communication de son camp et devient la racine de son réseau. Hors service ou détruit, il sort du réseau jusqu'à sa réparation.

```toml
[[unit]]
name = "PC Chkalovsk"
platform = "dbs:facility:command-bunker"
side = "red"
lat = 54.770
lon = 20.400

[[command]]
side = "red"
post = "PC Chkalovsk"
```

## Ravitaillement des bases par avion cargo (v0.0.39)

Une mission de ravitaillement transporte des munitions d'une base à une autre. **Rien ne se crée** : la cargaison sort du stock de la base de départ et entre dans celui de la base d'arrivée.

```toml
[[unit]]
name = "Atlas 1"
platform = "dbs:aircraft:a400m"
side = "blue"
base = "Arrière"

[[mission]]
side = "blue"
name = "LOG-1"
kind = "ravitaillement"
from = "Arrière"
to = "Avant"
load = [{ weapon = "dbs:munition:gbu-38", count = 60 }, { weapon = "dbs:munition:aim-120c", count = 20 }]
repeat = true
units = ["Atlas 1"]
```

| Règle | Détail |
|---|---|
| Chargement | Au sol à la base de départ, arme par arme dans l'ordre du chargement, dans la limite du stock et de la charge utile publiée de l'avion (masse au lancement de chaque munition ; 100 kg si elle n'est pas publiée) |
| Vol | Comme un avion qui rentre à sa base : piste fermée, déroutement, attente |
| Livraison | Au sol à la base d'arrivée ; une base sans stock en reçoit un |
| Rotations | `repeat = true` : l'avion repart chercher la suite jusqu'à l'annulation de la mission |
| Perte | Un avion abattu perd sa cargaison (journal : « abattu : n munitions perdues ») |
| IA | Toutes les 10 min, une base d'un camp de l'IA dont le stock d'une arme est tombé sous la moitié de sa dotation initiale est ravitaillée, jusqu'à cette dotation, par la base qui peut en céder le plus (au-delà de la moitié de sa propre dotation), avec un avion de transport libre |

En simulation, le joueur crée la même mission dans la fenêtre Missions (*Ravitaillement* : bases, munitions, rotations ; jusqu'à 4 armes par rotation), puis lui affecte ses avions de transport.

## Cibles planifiées (v0.0.49)

Une installation fixe que le renseignement d'un camp a localisée avant le début de la simulation : un poste de commandement, un dépôt, une piste. Le camp la connaît dès le départ comme un contact identifié, et toutes ses unités peuvent tirer dessus, même sans liaison, comme si l'objectif leur avait été donné au briefing.

```toml
[[unit]]
name = "PC de la flotte"
platform = "dbs:facility:command-bunker"
side = "red"
lat = 44.616
lon = 33.525

[[planned_target]]
side = "blue"
units = ["PC de la flotte"]
```

| Règle | Détail |
|---|---|
| Unités | Des unités du scénario, nommées, de l'autre camp (sinon le fichier est refusé) |
| Contact | Identifié dès T+0, position à 50 m près ; il ne vieillit pas et ne disparaît qu'avec l'installation détruite |
| Tir | Toute unité du camp le connaît, sans passer par le réseau ; une mission de frappe sur la zone tire dessus dès que l'arme est à portée (un Storm Shadow part juste après le décollage de Koulbakino) |
| Usage | Les installations fixes ; une unité qui bouge garde sa position de départ dans l'image du camp |

Exemple complet : le scénario *Raid sur Sébastopol*, où deux Su-24M partis 30 minutes après le début tirent leurs Storm Shadow sur le poste de commandement de la flotte.

## Doctrine d'emploi des armes (v0.0.186)

Le nombre de coups tirés sur une cible et la distance de tir se règlent par domaine de la cible, pour un camp ou pour une unité :

```toml
[[weapon_doctrine]]
side = "blue"
domain = "surface"     # air, surface, land ou subsurface
rounds = 2             # coups par cible, de 1 à 8
range_pct = 70         # distance de tir, de 30 à 100 % de la portée de l'arme

[[weapon_doctrine]]
side = "red"
unit = "Soobrazitelny"
domain = "air"
rounds = 3
```

| Règle | Détail |
|---|---|
| Défaut | 2 coups contre un aéronef à 85 % de la portée ; une salve de 4 contre un navire, 1 coup contre une cible terrestre ou sous-marine, à 90 % |
| Priorité | Le réglage de l'unité passe avant celui du camp ; une valeur absente garde le défaut |
| Portée | Tir automatique et ordres d'attaque ; l'autodéfense contre les munitions reste à deux intercepteurs |
| Simulation | Fenêtre Doctrine, section « Emploi des armes » (camp du joueur) |

## Liens entre missions (point 7.4)

Trois liens, facultatifs et cumulables, sur une mission B d'un camp :

```toml
[[mission]]
side = "blue"
name = "SEAD-1"
kind = "suppression"
units = ["Viper 1", "Viper 2"]
# … zone, altitude

[[mission]]
side = "blue"
name = "STRIKE-2"
kind = "frappe"
units = ["Rafale 1", "Rafale 2"]
after = "SEAD-1"        # attend la mission SEAD-1 du même camp
after_on = "ended"      # done (défaut), failed ou ended ; reussie, echouee, terminee acceptés
after_delay_min = 10    # puis 10 minutes après le déclenchement
take_units = false      # true : les unités restantes de SEAD-1 rejoignent STRIKE-2
cancel_with = "SEAD-1"  # annulée si SEAD-1 échoue ou est annulée
coord = "alpha"         # groupe de coordination (un nom, propre au camp)
```

| Clé | Effet |
|---|---|
| `after` | La mission reste **en attente** tant que la mission nommée n'a pas rempli la condition ; ses propres unités lui sont affectées mais retenues (avions au sol à leur base, navires et unités terrestres sur place) |
| `after_on` | `done` : accomplie ; `failed` : échouée (toutes ses unités perdues) ; `ended` : l'une ou l'autre. Une mission annulée ne déclenche rien |
| `after_delay_min` | Délai compté depuis le déclenchement ; `delay_min` reste compté depuis le début du scénario |
| `take_units` | Les unités que la mission précédente avait à sa fin, encore en vie, rejoignent celle-ci (avec les délais d'ordre) ; elle peut alors n'avoir aucune unité au départ |
| `cancel_with` | La mission est annulée quand la mission nommée échoue ou est annulée, qu'elle soit en attente ou en cours |
| `coord` | Les avions de frappe et de suppression des missions actives d'un même groupe qui partent ensemble reçoivent une même heure sur l'objectif |

`after_on`, `after_delay_min` et `take_units` demandent `after`. Le fichier est refusé si une mission nommée n'existe pas, appartient à l'autre camp, ou si l'enchaînement ou l'annulation liée boucle sur la mission elle-même ; le bouton *Vérifier* de l'éditeur affiche alors l'erreur.

Pendant la simulation, la fenêtre Missions montre l'état *En attente* avec ce qu'attend la mission, les liens (« → STRIKE-2 » pour la mission enchaînée, « ⇄ alpha » pour le groupe, « ✕ si SEAD-1 » pour l'annulation liée), et permet de les modifier sur une mission du joueur. Le journal note chaque déclenchement (« Mission STRIKE-2 lancée (SEAD-1 accomplie) ») et chaque annulation liée ; l'arrêt automatique « mission lancée par son enchaînement » (Temps › Arrêts automatiques) arrête le temps au déclenchement. Sur la carte, une mission en attente est tracée en tirets pâles, et un trait fin en tirets relie la zone de A à celle de B.

L'IA respecte ces liens (elle ne traite pas une mission en attente comme sans moyens) et en crée elle-même : frappe enchaînée après une suppression des défenses, groupe de coordination pour plusieurs frappes sur un même secteur.

## Planification des frappes (série 1)

Trois réglages facultatifs d'une mission, cumulables avec les liens :

```toml
[[mission]]
side = "blue"
name = "STRIKE-1"
kind = "frappe"
units = ["Rafale 1", "Rafale 2", "Rafale 3", "Rafale 4", "FREMM Aquitaine"]
flight_size = 2         # patrouilles de 2 avions
min_launch = 4          # aucun départ avant que 4 avions soient prêts
tot_min = 90            # heure sur l'objectif : 90 min après le début du scénario
coord = "alpha"

[[coord_group]]         # heure sur l'objectif d'un groupe de coordination
side = "blue"
name = "alpha"
tot_min = 95
```

| Clé | Effet |
|---|---|
| `flight_size` | Avions par patrouille (0 : pas de patrouilles, chaque avion part dès qu'il est prêt, comme avant). Une patrouille part quand tous ses avions sont prêts ; ses avions attendent au sol |
| `min_launch` | Nombre d'avions affectés et disponibles (au sol prêts ou en vol) avant tout départ ; en dessous, tous attendent au sol et le journal note « en attente de N avions ». Le seuil ne compte qu'au premier départ |
| `tot_min` | Heure sur l'objectif choisie (minutes depuis le début), frappes et suppressions seulement. Chaque avion décolle à l'heure calculée à rebours depuis sa distance (1 min de décollage, puis la distance à 90 % de la vitesse de transit) et règle sa vitesse chaque seconde en route (60 à 100 % du transit) pour atteindre le bord de la zone à l'heure. Si un avion ne peut pas y être même à pleine vitesse, la mission part au plus tôt et est signalée **en retard** (journal et fenêtre Missions) |
| `[[coord_group]]` | `side`, `name`, `tot_min` : heure sur l'objectif commune aux missions qui nomment ce groupe dans `coord`. Elle prime sur le `tot_min` propre d'une mission du groupe. Sans heure choisie, le groupe garde l'heure calculée par l'avion le plus éloigné au départ (point 7.4) |

**Navires, sous-marins et lanceurs terrestres** (frappe multimilieu) : une unité non aérienne dotée d'une arme à longue portée (50 km ou plus contre les milieux de la frappe : Tomahawk, Kalibr, Iskander-M, ATACMS, GMLRS…) peut être affectée à une mission de frappe ou de suppression. Elle ne se déplace pas : elle tire sur les cibles de la zone (pistes confirmées du camp, mêmes règles d'engagement qu'un tir ordonné : rien en armes tenues, cibles identifiées ou planifiées en armes restreintes) à l'heure qui fait arriver ses munitions à l'heure sur l'objectif de la mission ou de son groupe. Le temps de vol vient du modèle de la munition (modèle énergétique le long du profil de vol, trajectoire balistique pour les tirs indirects) et il est recalculé chaque seconde si le lanceur ou la cible se déplace. Sans heure sur l'objectif, elle tire dès qu'une cible est connue et à portée, sauf si des avions de la mission ou du groupe doivent encore partir : elle attend alors l'heure que fixe leur départ. Les munitions et les avions arrivent ensemble à quelques dizaines de secondes près (cadence de la salve, régulation de vitesse des avions).

Pendant la simulation, la fenêtre **Missions** règle ces trois valeurs sur une mission du joueur (l'heure se choisit dans le fuseau de l'horloge et s'affiche en groupe date-heure ; raccourcis + 30 min, + 1 h, + 2 h), l'heure du groupe de coordination, et liste les lanceurs avec leur heure de tir et d'arrivée ; un badge ambre signale le retard. Les ordres passent par le journal des ordres, sans délai (planification à l'état-major). Le journal des engagements note l'attente d'avions, le départ des patrouilles, le retard et chaque tir de lanceur avec son heure d'arrivée. La fenêtre **Plan des missions** (menus Fenêtres et Commandement) montre le tout sur un axe de temps.

L'IA applique les patrouilles et le seuil de sa doctrine (`data/doctrines/*.toml` : `strike_flight_size`, `strike_min_launch`), engage ses lanceurs à longue portée libres dans ses frappes (`launcher_strikes`), dans le même groupe de coordination que les avions, et fixe alors une heure sur l'objectif : le transit de l'avion le plus éloigné plus une marge de planification (`package_tot_margin_min`). Son journal de décisions donne chaque fois la raison.

## Plans de vol des missions aériennes (point 7.12)

Chaque mission aérienne (patrouille, balayage, frappe, suppression, escorte, reconnaissance, guet aérien, ravitailleur) a un plan de vol : départ, points de transit, point initial, objectif ou hippodrome, points de dégagement, retour. Chaque point porte l'altitude et la vitesse de la branche qui en part (le départ porte celles de la première branche).

Sans rien préciser, le moteur génère le plan qu'il vole : une frappe ou une suppression va droit de sa base au centre de la zone à la vitesse de transit et à l'altitude de la mission (le point initial, 40 km avant le bord de la zone, est sur ce trajet), attaque puis rentre ; une patrouille, un balayage, un guet aérien ou un ravitailleur rejoint son hippodrome (deux points en travers de la zone) et le parcourt à la vitesse de patrouille ; une reconnaissance va au centre de sa zone ; une escorte suit sa mission menée. L'IA vole ces plans générés.

Un scénario peut donner les points d'une mission :

```toml
[[missions]]
side = "bleu"
name = "Frappe Nord"
kind = "frappe"
zone = { lat = 56.0, lon = 18.0, radius_km = 5 }
alt = 7000
units = ["Rafale 1", "Rafale 2"]
waypoints = [
  { lat = 55.5, lon = 19.0, alt_m = 300, speed_kt = 480 },   # transit à basse altitude
  { lat = 55.8, lon = 18.6, kind = "ip" },                   # point initial
  { lat = 56.1, lon = 17.2, kind = "egress" },               # dégagement avant le retour
]
```

| Clé | Rôle |
|---|---|
| `lat`, `lon` | Position du point (degrés) |
| `kind` | `transit` (défaut), `ip` (point initial), `station` (point d'hippodrome : patrouille, balayage, guet aérien, ravitailleur ; les points donnés remplacent l'hippodrome généré), `egress` (dégagement après l'objectif ou la station) ; en français `pi`, `hippodrome`, `degagement` |
| `alt_m`, `speed_kt` | Altitude (m) et vitesse (nœuds) de la branche qui part du point ; par défaut l'altitude de la mission, la vitesse de transit (vitesse de patrouille sur un point d'hippodrome) |

Les points de transit viennent avant l'objectif ou l'hippodrome, les points de dégagement après ; le départ, l'objectif (centre de la zone) et le retour sont ceux du moteur (chaque avion part d'où il est et rentre à sa base). Avec un plan modifié, les avions parcourent les points de transit dans l'ordre (depuis le premier s'ils sont près de leur base, sinon depuis celui qui donne le chemin le plus court vers l'objectif), bouclent sur les points d'hippodrome, passent par les points de dégagement puis rentrent. Au carburant de retour, un avion rentre directement. Avec un plan modifié, les vitesses du plan priment sur la régulation de l'heure sur l'objectif.

Pendant la simulation, la fenêtre **Missions** montre le plan de chaque mission aérienne (tableau : altitude, vitesse en nœuds, régime — attente, croisière, plein gaz sec, postcombustion — longueur et durée de chaque branche) ; **Modifier sur la carte** permet de faire glisser un point, d'en insérer un en cliquant sur une branche et d'en supprimer un par clic droit ; **Revenir au plan généré** annule les modifications. Les ordres passent par le journal des ordres, sans délai, et le plan est enregistré dans la sauvegarde.

## Mines : compteur de navires, mines à orin, dragage (v0.0.187)

Un champ de mines posé avant le début (`[[minefield]]`) accepte trois options :

```toml
[[minefield]]
side = "red"
weapon = "dbs:munition:mdm-1"
lat = 54.9
lon = 19.9
radius_km = 3
count = 30
ship_count = 3          # chaque mine laisse passer deux navires et part sous le troisième (1 à 10)

[[minefield]]
side = "red"
weapon = "dbs:munition:mdm-1"
lat = 54.8
lon = 19.7
radius_km = 2
count = 20
moored_depth_m = 4      # mines à orin : leur coque est à 4 m sous la surface (2 à 50 m)
own_risk = true         # mines dangereuses aussi pour leur propre camp (désactivé par défaut)
```

| Règle | Détail |
|---|---|
| Compteur | Chaque navire n'est compté qu'une fois par mine ; un passage de drague compte comme un navire |
| Propre camp | Par défaut, les navires et sous-marins du camp poseur ne déclenchent jamais ses mines (chenaux supposés connus). Avec `own_risk = true`, ils les déclenchent comme ceux de l'adversaire, sauf dans un chenal déclaré (`[[mine_channel]]`, ci-dessous) |
| Mine à orin | Elle part au contact d'une coque qui descend jusqu'à elle (tirant d'eau d'un navire, étendue d'un sous-marin en plongée) ; elle demande au moins 5 m d'eau sous sa coque |
| Chasse | Un chasseur de mines qui navigue à 6 nœuds au plus (3,1 m/s) détecte les mines et les neutralise une à une (inchangé) |
| Dragage | Entre 6 et 10 nœuds, le chasseur file ses dragues : à moins de 100 m de sa route, il coupe les mines à orin (une chance sur deux par seconde) et fait partir les mines de fond dans moins de 60 m d'eau (trois chances sur dix par seconde), sans dommage pour lui |
| Pose refusée | Un ordre de pose dans une zone dont le fond, au centre, ne convient pas à la mine est refusé |
| Valeurs | Largeur, vitesses et chances du dragage sont des valeurs de jeu, à sourcer |

**Chenaux** (point 25.3, lot M22). Un camp déclare des chenaux à travers ses champs : une ligne brisée et une largeur.

```toml
[[mine_channel]]
side = "red"
points = [[54.70, 19.10], [54.75, 19.20]]   # au moins deux points [lat, lon] en degrés
width_m = 600                                # largeur totale, 50 à 5 000 m
known_by = ["blue"]                          # facultatif : autres camps qui connaissent le chenal
```

| Règle | Détail |
|---|---|
| Pose | Aucune mine du camp n'est posée dans un de ses chenaux (champs du scénario et ordres de pose) |
| Protection | Une mine épargne un navire ou un sous-marin qui se trouve dans un chenal de son camp poseur, si le camp de l'unité connaît ce chenal (le camp poseur le connaît toujours) ; une unité qui ne le connaît pas reste exposée aux mines des bords |
| IA | En posant un champ défensif, l'IA laisse un chenal de 600 m le long de la route de ses propres navires |
| Sauvegarde | Les chenaux ne sont pas encore enregistrés dans les sauvegardes (prochain format) |

