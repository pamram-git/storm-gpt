# 3. Tutoriel : un scénario de bout en bout

On construit pas à pas « Tutoriel — Golfe de Gdańsk ». Situation : en septembre 2027, le patrouilleur lance-missiles polonais ORP Orkan quitte Gdynia et remonte un couloir le long de la presqu'île de Hel, couvert par deux F-16 de Malbork en patrouille au-dessus du golfe. Face à lui, la corvette russe Soobrazitelny entre dans le golfe, et deux Su-35S de Chkalovsk (Kaliningrad) décollent une demi-heure plus tard ; un champ de mines russe barre l'est du golfe. Un C-130H ravitaille Malbork en missiles depuis Powidz.

On y emploie la plupart des outils du chapitre 2 : l'assistant, les bases et leurs stocks, un gabarit d'installations, le catalogue et un bâtiment nommé, des aéronefs rattachés à leur base, un modèle de groupe, un itinéraire suivi une fois, un champ de mines, des zones en polygone, une patrouille aérienne et un ravitaillement, la chronologie, les contrôles, les portées et le test de dix minutes. Comptez trois quarts d'heure. Le fichier obtenu est donné à la fin du chapitre (3.15).

![Le but : le patrouilleur et son couloir, la zone de patrouille, la zone interdite aux navires, la corvette rouge et sa route, le champ de mines rouge et la base de Chkalovsk](img/ed-map-tuto.webp)

**Les matériels.** Le patrouilleur ORP Orkan (projet 660, missiles RBS 15 Mk3) tient le rôle d'escorte polonaise. Le C-130H est rattaché, dans la base de matériels, à d'autres nations que la Pologne : la nation d'une plateforme ne change rien à son camp dans le scénario.

## 3.1 Préparer l'écran

1. Ouvrez l'éditeur : Éditeurs › Éditeur de scénario…, ou Créer un scénario depuis l'accueil.
2. Placez la fenêtre de l'éditeur à droite de la fenêtre principale, ou sur un second écran, et agrandissez-la en hauteur : vous cliquerez sans cesse de l'une à l'autre.
3. Sur la carte, centrez le golfe de Gdańsk de façon à voir ensemble Gdynia, la presqu'île de Hel, Malbork et Kaliningrad. Zoomez assez pour poser les unités avec précision ; Powidz, plus au sud, se posera en dézoomant un moment.

## 3.2 L'assistant : théâtre, camps, durée

1. Si l'assistant ne s'est pas ouvert, onglet Fichier, **Nouveau avec l'assistant…**.
2. Étape **Théâtre** : nom « Tutoriel — Golfe de Gdańsk » ; théâtre Baltique ; date 14/09/2027 ; heure 06:00 ; description : « Septembre 2027 : un patrouilleur polonais et deux F-16 de Malbork couvrent le golfe de Gdańsk face à une corvette et deux Su-35S de Kaliningrad ; un C-130H ravitaille Malbork depuis Powidz. » Suivant.
3. Étape **Camps** : bleu joueur ; rouge IA, profil prudent, niveau vétéran. Suivant.
4. Étape **Forces** : rien à choisir pour un premier scénario. Suivant.
5. Étape **Objectifs et fin** : décochez tous les objectifs proposés (on dessinera les nôtres en 3.10), durée 12 h, décochez « Finir quand les objectifs d'un camp sont tranchés ». **Créer le scénario**.

Le scénario existe : il a un nom, une date, une météo de saison, un camp rouge confié à l'IA (doctrine russe) et une fin douze heures après le début. La pastille de l'en-tête signale qu'il n'a encore ni unité ni objectif.

## 3.3 Onglet Général : météo, graine, brouillage

1. **Météo** : vent du 240° à 12 kt, nébulosité 3/8, visibilité 25 km, 14 °C, précipitations aucune. Ces valeurs remplacent la météo de saison de l'assistant.
2. **Graine du hasard** : 1.
3. **Brouillage de fond de Kaliningrad** : « oui (150 km au sol, 400 km en vol, sans leurrage) ». Laissez **Espace** sur « selon les Options ».
4. **Fin du scénario** : vérifiez la fin au 14/09/2027 à 18:00 ; la durée rappelée est de 12 h. N'y touchez pas.

## 3.4 Les bases aériennes et leurs stocks

On commence par les bases, car les avions et le ravitaillement les citent. Onglet Forces, en bas, section **Bases aériennes**.

1. **Ajouter**. Nom : « Malbork ». Position : Sur la carte, puis un clic sur Malbork (54,036° N, 19,110° E). Altitude du terrain : 50 m.
2. Stock de Malbork : dans **Ajouter une munition**, tapez « AIM-120 », choisissez l'AIM-120C, puis mettez 8. Malbork démarre presque à sec : le ravitaillement aura un sens.
3. **Ajouter** : « Powidz » (52,351° N, 17,839° E, 110 m), stock d'AIM-120C : 60. C'est la base arrière du transport.
4. **Ajouter** : « Chkalovsk » (54,769° N, 20,356° E, 40 m), stock de R-77-1 : 24. C'est la base russe des Su-35S.

## 3.5 Les installations des bases

Une base sans installation fonctionne, mais ne peut pas être frappée. On y pose le gabarit de base aérienne : piste, abris, hangars, cuves, dépôts et poste de commandement enterré.

1. Section **Formations terrestres**, **Ajouter**. Nom : « Base Malbork », camp bleu.
2. Dans le champ de recherche de **Formation de la base**, tapez « base » et choisissez le gabarit de base aérienne. La clé `dbs:formation:xx-air-base` s'inscrit ; la composition s'affiche (20 installations).
3. Position : Sur la carte, puis un clic exactement sur la base : les installations ne servent les avions qu'à moins de 3 km.
4. Recommencez pour « Base Powidz » (bleu) et « Base Chkalovsk » (rouge).

Ces 60 installations compteront dans le total des unités du scénario.

## 3.6 L'itinéraire de l'Orkan

1. Onglet **Carte**, section **Itinéraires (patrouilles et couloirs)**, **Ajouter**.
2. Nom : « Couloir de Hel ».
3. Tracé : Sur la carte, puis cliquez quatre points du sud-ouest au nord-est, le long de la presqu'île de Hel : au large de Gdynia (54,55° N, 18,62° E), puis 54,63° N 18,86° E, 54,71° N 19,06° E, enfin 54,76° N 19,30° E. Double-clic sur le dernier point pour finir.

L'en-tête de l'itinéraire indique « 4 points · 0 unités » ; il passera à « 1 unités » quand l'Orkan le suivra.

## 3.7 Les navires : catalogue et bâtiment nommé

### 3.7.1 Le patrouilleur polonais

1. Onglet Forces, catalogue : pays PL, domaine surface, camp bleu.
2. **Poser** sur la ligne « Orkan (Project 660) », puis un clic sur la carte devant Gdynia (54,53° N, 18,58° E).
3. La fiche s'ouvre. Menu **Bâtiment** : choisissez « Orkan · 421 · 1992 » ; le nom devient « Orkan ».
4. **Itinéraire (une fois)** : « Couloir de Hel ». **Vitesse** : 14 kt. Laissez les emports par défaut.

### 3.7.2 La corvette russe

1. Catalogue : remettez « Tous pays », tapez « Steregu », camp rouge.
2. **Poser** sur la classe Steregushchiy (projet 20380), puis un clic au nord-ouest de la Sambie (54,797° N, 19,467° E).
3. Fiche : choisissez « Soobrazitelny » dans le menu Bâtiment s'il est proposé, sinon tapez ce nom dans **Nom** ; **Vitesse** 14 kt ; **Destination** : Sur la carte, un clic vers le centre du golfe (54,65° N, 19,17° E). La route s'affiche en pointillé rouge sur la carte.

## 3.8 Les aéronefs : une base, pas de position

Un aéronef posé depuis le catalogue reçoit la position du clic : il commencerait alors **en vol** à cet endroit, même avec une base de départ. Pour qu'un aéronef parte de sa base, créez-le sans position, par le bouton **Ajouter** de l'ordre de bataille.

1. Dans le catalogue, choisissez le camp bleu, puis cliquez **Ajouter** en tête de l'ordre de bataille. Une unité « Nouvelle unité » sans plateforme apparaît, sa fiche ouverte.
2. Dans **Plateforme**, champ « chercher dans la base… », tapez « F-16 » et choisissez le F-16C Block 52 (clé `dbs:aircraft:f-16c-block-52`).
3. **Nom** : « Jastrząb ». **Nombre** : 2 (les avions s'appelleront « Jastrząb 1 » et « Jastrząb 2 »). **Base de départ** : Malbork. **Altitude** : 6 000 m. Les emports par défaut conviennent.
4. **Ajouter** une autre unité : C-130H (clé `dbs:aircraft:c-130h`), nom « Herkules », base de départ Powidz.
5. Camp rouge, **Ajouter** : Su-35S (clé `dbs:aircraft:su-35s`), nom « Sokol », nombre 2, base de départ Chkalovsk, **Destination** au-dessus du centre du golfe (54,65° N, 19,30° E), **Départ après** : 30 min.

Les Su-35S attendront au sol à Chkalovsk pendant trente minutes, puis décolleront vers leur destination. Ils ne sont pas dans une mission du scénario : l'IA rouge reste libre de les employer à ses propres missions (volume 3, 8.6.1).

:::conseil
Un aéronef qui a une position commence en vol, même s'il a une base. Si vous l'avez posé depuis le catalogue par erreur, effacez sa position par la croix à côté de **Position**, dans sa fiche : il attend alors au sol, à sa base.
:::

### 3.8.1 Un modèle de groupe, pour plus tard

Dans l'ordre de bataille, cochez « Jastrząb », puis **Enregistrer comme modèle…** et nommez le modèle « Paire de F-16 ». Il est désormais proposé dans tous vos scénarios et dans l'assistant. Videz la sélection (`Échap`).

## 3.9 Le champ de mines

1. Onglet **Carte**, section **Champs de mines**, **Ajouter**.
2. Camp : rouge. Mine : tapez « MDM » et choisissez la MDM-1. Nombre de mines : 20.
3. Zone : Sur la carte, appuyez à l'est du golfe (54,68° N, 19,78° E) et tirez jusqu'à un rayon de 3 km.

## 3.10 Les objectifs : protéger et interdire

1. Onglet **Objectifs**, **Ajouter**. Nom « Protéger l'Orkan », camp bleu, type protéger, cochez Orkan, valeur 10.
2. **Ajouter**. Nom « Interdire le golfe aux navires », camp bleu, type interdire, milieux : surface seulement, valeur 5.
3. Zone : **Polygone**, puis cliquez six coins qui épousent le golfe : 54,45° N 18,95° E ; 54,62° N 18,80° E ; 54,78° N 19,05° E ; 54,75° N 19,55° E ; 54,50° N 19,60° E ; 54,38° N 19,30° E. `Entrée` ferme le polygone.

Un cercle aurait débordé sur la terre et sur la presqu'île : le polygone ne compte que l'eau du golfe, et l'arbitre jugera l'objectif sur ce polygone exact.

Le camp rouge n'a pas d'objectif. Son IA ne créera donc aucune mission : ses unités suivront leurs ordres (destination de la corvette, départ des Su-35S) et se défendront par leurs réflexes. Pour une IA active, donnez-lui des objectifs (3.17).

## 3.11 Les missions : patrouille et ravitaillement

### 3.11.1 La patrouille aérienne

1. Onglet **Missions**, **Ajouter**. Nom « CAP Golfe », camp bleu, type patrouille aérienne.
2. Zone : **Polygone**, quatre coins : 54,50° N 18,85° E ; 54,85° N 18,90° E ; 54,85° N 19,50° E ; 54,50° N 19,45° E ; `Entrée`.
3. **Altitude** 6 000 m ; **Unités** : cochez Jastrząb 1 et Jastrząb 2.

Laissez les rubriques Liens, Planification et Logistique aérienne telles quelles : la mission part dès le début, chaque avion décolle dès qu'il est prêt, et la logistique aérienne suit celle du camp.

### 3.11.2 Le ravitaillement de Malbork

1. **Ajouter**. Nom « LOG Malbork », type ravitaillement.
2. **Base de départ** : Powidz. Le chargement propose les munitions du stock de Powidz avec leur maximum (« aim-120c (≤ 60) »).
3. **Base d'arrivée** : Malbork. AIM-120C : 24. Cochez **Rotations jusqu'à annulation**.
4. **Unités** : cochez Herkules.

## 3.12 Chronologie et commandement

1. Onglet **Chronologie** : la frise montre les Su-35S à T+30, les deux missions à T+0 et la fin à 18:00. Pour essayer, glissez le repère de « Sokol » vers T+45, puis `Ctrl+Z` pour revenir à T+30.
2. Onglet **Commandement** : vérifiez bleu joueur ; rouge IA, doctrine Russie, profil prudent, niveau vétéran. Laissez les délais d'ordres sur « aucun » pour un premier essai, et la logistique aérienne des camps par défaut.

## 3.13 Contrôler, mesurer, tester

1. La pastille de l'en-tête est verte (✓) ; un clic dit « Rien à signaler (67 unités). ». Si elle est orange ou rouge, cliquez chaque point de la liste : l'éditeur ouvre l'élément à corriger.
2. Dans l'ordre de bataille, cochez **Portées**, puis cochez l'Orkan seul : son cercle de détection couvre-t-il la route de la corvette ? Son cercle d'armes contre la surface atteint-il le centre du golfe ? Décochez.
3. **Tester 10 min** : le cadre de résultat compte 44 unités bleues et 23 rouges au départ. Vérifiez qu'aucune unité envoyée vers une destination n'est signalée immobile et qu'aucun aéronef ne s'est écrasé ; si des pertes ou des tirs apparaissent dès les premières minutes, lisez-en le détail et la dispersion d'une graine à l'autre. Cochez **Trajets sur la carte** : l'Orkan s'engage dans son couloir, un F-16 monte de Malbork vers sa patrouille, la corvette fait route vers le centre du golfe.

Le compte : au bleu, l'Orkan, deux F-16, le C-130H et les 40 installations de Malbork et Powidz (44) ; au rouge, la corvette, deux Su-35S et les 20 installations de Chkalovsk (23) ; soit 67 unités.

## 3.14 Enregistrer et lancer

1. Onglet **Fichier**. Nom du fichier : « tutoriel-golfe-de-gdansk.toml » (proposé d'après le nom du scénario).
2. **Vérifier** : « Le scénario se construit : 67 unités. »
3. **Enregistrer**, puis **Essayer (nouvelle simulation)** : la simulation démarre en pause sur le briefing.

Le scénario figure désormais à l'accueil, sous les scénarios intégrés, et parmi les scénarios dont l'assistant peut partir.

## 3.15 Le fichier obtenu

Voici, à la présentation près, le fichier enregistré. L'éditeur écrit les nombres décimaux avec leur partie décimale (`12.0`), la nébulosité en fraction (3/8 donne `0.375`) et, pour chaque zone en polygone, le cercle qui la contient (`lat`, `lon`, `radius_km`), qu'il calcule lui-même.

```toml
[scenario]
name = "Tutoriel — Golfe de Gdańsk"
start = "2027-09-14T06:00:00Z"
seed = 1
description = "Septembre 2027 : un patrouilleur polonais et deux F-16 de Malbork couvrent le golfe de Gdańsk face à une corvette et deux Su-35S de Kaliningrad ; un C-130H ravitaille Malbork depuis Powidz."

[weather]
wind_from = 240.0
wind_kt = 12.0
cloud_cover = 0.375
visibility_km = 25.0
temperature_c = 14.0

[[base]]
name = "Malbork"
lat = 54.036
lon = 19.11
elevation_m = 50.0

[[base.stock]]
weapon = "dbs:munition:aim-120c"
count = 8

[[base]]
name = "Powidz"
lat = 52.351
lon = 17.839
elevation_m = 110.0

[[base.stock]]
weapon = "dbs:munition:aim-120c"
count = 60

[[base]]
name = "Chkalovsk"
lat = 54.769
lon = 20.356
elevation_m = 40.0

[[base.stock]]
weapon = "dbs:munition:r-77-1"
count = 24

[[route]]
name = "Couloir de Hel"
points = [[54.55, 18.62], [54.63, 18.86], [54.71, 19.06], [54.76, 19.3]]

[[unit]]
name = "Orkan"
platform = "dbs:surface:orkan"
side = "blue"
count = 1
route = "Couloir de Hel"
speed_kt = 14.0
lat = 54.53
lon = 18.58
delay_min = 0.0

[[unit]]
name = "Soobrazitelny"
platform = "dbs:surface:steregushchiy"
side = "red"
count = 1
speed_kt = 14.0
lat = 54.797
lon = 19.467
goto = [54.65, 19.17]
delay_min = 0.0

[[unit]]
name = "Jastrząb"
platform = "dbs:aircraft:f-16c-block-52"
side = "blue"
count = 2
base = "Malbork"
alt_m = 6000.0
delay_min = 0.0

[[unit]]
name = "Herkules"
platform = "dbs:aircraft:c-130h"
side = "blue"
count = 1
base = "Powidz"
delay_min = 0.0

[[unit]]
name = "Sokol"
platform = "dbs:aircraft:su-35s"
side = "red"
count = 2
base = "Chkalovsk"
goto = [54.65, 19.3]
delay_min = 30.0

[[formation]]
name = "Base Malbork"
formation = "dbs:formation:xx-air-base"
side = "blue"
lat = 54.036
lon = 19.11
heading = 0.0
delay_min = 0.0

[[formation]]
name = "Base Powidz"
formation = "dbs:formation:xx-air-base"
side = "blue"
lat = 52.351
lon = 17.839
heading = 0.0
delay_min = 0.0

[[formation]]
name = "Base Chkalovsk"
formation = "dbs:formation:xx-air-base"
side = "red"
lat = 54.769
lon = 20.356
heading = 0.0
delay_min = 0.0

[[ai]]
side = "red"
doctrine = "russie"
profile = "prudent"
difficulty = "veteran"

[[objective]]
side = "blue"
name = "Protéger l'Orkan"
kind = "proteger"
units = ["Orkan"]
value = 10.0
phase = 1

[[objective]]
side = "blue"
name = "Interdire le golfe aux navires"
kind = "interdire"
domains = ["surface"]
value = 5.0
phase = 1

[objective.zone]
lat = 54.58
lon = 19.2083
radius_km = 29.0
polygon = [[54.45, 18.95], [54.62, 18.8], [54.78, 19.05], [54.75, 19.55], [54.5, 19.6], [54.38, 19.3]]

[[mission]]
side = "blue"
name = "CAP Golfe"
kind = "patrouille-aerienne"
units = ["Jastrząb 1", "Jastrząb 2"]
alt = 6000.0

[mission.zone]
lat = 54.675
lon = 19.175
radius_km = 28.6
polygon = [[54.5, 18.85], [54.85, 18.9], [54.85, 19.5], [54.5, 19.45]]

[[mission]]
side = "blue"
name = "LOG Malbork"
kind = "ravitaillement"
units = ["Herkules"]
from = "Powidz"
to = "Malbork"
repeat = true

[[mission.load]]
weapon = "dbs:munition:aim-120c"
count = 24

[end]
hours = 12.0

[[minefield]]
side = "red"
weapon = "dbs:munition:mdm-1"
lat = 54.68
lon = 19.78
radius_km = 3.0
count = 20

[space]
gnss_kaliningrad = true
```

Quelques remarques de lecture :

- Les valeurs choisies dans les listes de l'éditeur s'écrivent en français dans le fichier : `kind = "proteger"`, `"interdire"`, `"patrouille-aerienne"`, `"ravitaillement"`, `doctrine = "russie"`. Les deux langues de l'interface lisent le même fichier.
- Les aéronefs rattachés à une base n'ont pas de position : `base = "Malbork"` suffit. Le délai des Su-35S s'écrit `delay_min = 30.0`.
- Les noms des unités multiples sont numérotés à la construction : la mission cite « Jastrząb 1 » et « Jastrząb 2 », l'unité s'appelle « Jastrząb » avec `count = 2`.
- La zone en polygone garde un centre et un rayon : c'est le cercle qui la contient, dont l'IA se sert pour planifier. C'est la liste `polygon` qui fait foi pour l'arbitre.
- La fin écrite par l'assistant est une durée (`hours = 12.0`) ; si vous la retouchez dans l'onglet Général, elle devient une heure absolue (`at = "2027-09-14T18:00:00Z"`).

## 3.16 Jouer le scénario

Lancez le temps. Dans la première heure :

- les deux F-16 décollent de Malbork et rejoignent la zone polygonale « CAP Golfe », dessinée telle quelle sur la carte (couche des missions) ;
- l'Orkan suit le couloir de Hel à 14 kt, point après point, puis s'arrête au dernier ; sa fiche signale le brouillage GNSS si l'espace est actif : le fond de brouillage de Kaliningrad couvre le golfe ;
- le C-130H charge 24 AIM-120C à Powidz, vole jusqu'à Malbork et les livre ; il se ravitaille puis repart pour une nouvelle rotation ;
- à 06:30, les Su-35S décollent de Chkalovsk vers le centre du golfe.

À 18:00, la simulation s'arrête et le débriefing juge les deux objectifs : l'Orkan est-il toujours à flot ? Un navire rouge est-il dans le polygone du golfe ? Le score bleu vaut la valeur des objectifs atteints moins celle des objectifs manqués (chapitre 10).

## 3.17 Aller plus loin

- **Donnez des objectifs au rouge** : « interdire » le golfe aux navires bleus (surface), valeur 5, et « détruire » dans le même polygone : son IA patrouillera, posera peut-être des mines et frappera l'Orkan. Placez-les en tête de sa liste (volume 3, 8.3.2).
- **Donnez à l'IA un renseignement initial** dans le fichier : une estimation du groupe de surface bleu devant Gdynia, avec 20 km d'erreur (8.2).
- Ajoutez un objectif « durer » de 360 min pour récompenser la tenue jusqu'au milieu de journée ; il apparaît dans la chronologie.
- Remplacez l'itinéraire « une fois » de l'Orkan par une **Patrouille (en boucle)** : il fera des allers-retours dans le couloir.
- Passez la patrouille aérienne en **patrouille continue** (Logistique aérienne de la mission) avec quatre F-16 : deux tiendront la station pendant que les deux autres attendent au sol.
- Ajoutez un **front froid** qui traverse le golfe dans l'après-midi (onglet Général) et regardez la visibilité tomber sous la bande de pluie.
- Posez votre modèle « Paire de F-16 » au camp bleu sur Powidz, ou partez de ce scénario dans l'assistant pour en faire une variante.
- Passez les délais d'ordres en « réalistes » et le profil de l'IA en « agressif ».
- Désignez dans le fichier un poste de commandement rouge et une cible planifiée bleue (chapitre 5).
- Changez la graine pour rejouer le même scénario avec d'autres tirages.
