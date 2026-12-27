# Domaine spatial

## 7.0 Vue d'ensemble

Ce chapitre décrit ce que font les satellites dans STORM : comment ils tournent autour de la Terre et passent au-dessus du théâtre, comment vos satellites d'imagerie prennent les vues que vous demandez, comment les satellites d'écoute et de surveillance océanique recueillent d'eux-mêmes ce qu'ils entendent et voient, comment l'alerte avancée prévient d'un tir de missile balistique, comment les satellites de télécommunications et de navigation servent vos unités et peuvent être brouillés, et ce que permettent les armes spatiales. Le dernier sous-chapitre décrit ce que l'IA fait de tout cela.

Les satellites ne sont pas des unités que l'on déplace : on ne leur donne pas d'ordre de route. Leur position est entièrement fixée par leur orbite et par l'heure. Ce que vous commandez, ce sont leurs **capteurs** (une demande de prise de vue) et, si le scénario le permet, les **armes** qui les visent.

Les règles décrites ici s'appliquent **de la même façon aux deux camps** : un satellite rouge voit, entend et prévient selon les mêmes lois qu'un satellite bleu, et l'IA ne connaît que les passages que vous connaîtriez à sa place (voir 7.0.4 et 7.6).

### 7.0.1 Ce qui est simulé

| Domaine | Ce que STORM calcule | Sous-chapitre |
|---|---|---|
| Orbites | Position de chaque satellite à chaque instant, à partir d'éléments orbitaux publics ou d'une orbite de référence ; passages au-dessus du théâtre pour les 24 h à venir | 7.1 |
| Alertes de passage | Annonce de chaque passage d'un satellite de renseignement adverse 10 min à l'avance ; arrêt automatique sur demande | 7.1 |
| Imagerie | Demandes sur une zone, choix du satellite et du passage, quotas de vues, jour et nuit, nuages, couvert forestier, résolution, délai du produit | 7.2 |
| Écoute électronique | Radars, brouilleurs, radios et liaisons de données en émission entendus à chaque passage, selon un bilan de liaison | 7.2 |
| Surveillance océanique | Navires repérés au radar dans une bande le long de la trace du satellite | 7.2 |
| Alerte avancée | Détection des tirs de missiles balistiques, piste donnée à la défense antimissile, point de lancement localisé | 7.3 |
| Télécommunications | Couverture des terminaux satellites militaires, Starlink, brouillage des liaisons, retour des drones privés de liaison | 7.4 |
| Navigation | Qualité de la navigation par satellite selon le nombre de satellites vus, brouillage et leurrage, précision des armes guidées, dérive des drones et des navires | 7.4 |
| Contre-espace | Règle d'engagement « armes spatiales », missile antisatellite, laser d'éblouissement, brouillage des satellites d'observation, stations sol | 7.5 |
| IA | Discrétion pendant les passages adverses, demandes d'images, lecture des produits, brouilleurs, contre-batterie, tir antisatellite | 7.6 |

### 7.0.2 Activer l'espace

L'espace est un domaine que l'on peut couper entièrement.

- **Options › Options… › Réalisme › Espace (satellites)** : activé par défaut. Le réglage s'applique à la **prochaine** simulation, pas à celle qui tourne.
- Désactivé, STORM ne calcule rien de spatial : pas de satellite, pas de passage, pas de produit, pas d'alerte avancée, pas de brouillage GNSS ni de brouillage des liaisons satellites. Les terminaux satellites fonctionnent partout et les armes guidées par satellite gardent leur précision publiée.
- Un scénario peut imposer son choix (éditeur de scénario, onglet Général, section « Espace et brouillage GNSS » : espace selon les Options, activé ou désactivé).

Par défaut, chaque camp reçoit les satellites des nations qui le composent et de leur alliance ; l'auteur du scénario peut ajouter ou retirer des systèmes entiers. Un camp peut donc très bien n'avoir aucun satellite d'imagerie, ou aucun satellite d'alerte : les fonctions correspondantes lui manquent alors simplement.

### 7.0.3 Les grandeurs et leur origine

Comme dans les autres chapitres, les grandeurs physiques sont calculées en unités du système international et converties à l'affichage. Les valeurs citées ont trois origines (voir 2.0.2) :

- **donnée de la base** : une valeur publiée propre à un système (résolution au sol d'un satellite d'imagerie, largeur de sa fauchée, altitude maximale d'un missile antisatellite, rayon d'action d'un brouilleur) ;
- **hypothèse STORM** : une règle commune choisie pour la simulation, faute de donnée publiée (le nombre de vues par passage, le délai des produits, le temps de détection d'un tir balistique) ;
- **estimation** : une valeur calculée par un modèle à partir de données publiées (ce qu'un satellite d'écoute entend d'un radar, selon la puissance, l'antenne et la fréquence de celui-ci).

Le spatial est le domaine où les hypothèses STORM sont les plus nombreuses : les performances réelles des satellites militaires, de leurs récepteurs et de leurs chaînes de traitement ne sont pas publiées. Chaque fiche dit ce qui relève de quoi.

### 7.0.4 Ce que sait chaque camp

- Les satellites dont les éléments orbitaux sont **publics** (catalogue public) sont connus des deux camps : l'adversaire prévoit les passages de vos satellites publics, comme vous prévoyez les siens.
- Un satellite **sans élément public** vole sur une orbite de référence tirée de la base ; il n'est connu que de son propre camp. L'adversaire ne voit ni le satellite ni ses passages, et l'IA adverse ne peut donc ni s'en cacher ni le viser.
- En **mode Ares** (menu Affichage), on voit tout, des deux côtés.

:::conseil
Les satellites les plus dangereux pour vos mouvements sont ceux que vous ne voyez pas. Une colonne qui s'arrête pour un passage annoncé n'est pas à l'abri d'un satellite sans élément public : la discrétion ne protège que contre ce que l'on connaît.
:::

### 7.0.5 Comment lire les fiches

Les fiches de ce chapitre suivent le modèle décrit en 2.0.3 : déclenchement, ce que fait l'unité (ou le satellite), valeurs, réglage, IA, journal, limites. Les éléments entre accolades `{…}` dans les lignes de journal sont remplacés par les valeurs du moment.

Les lignes citées proviennent de trois endroits :

- le **Journal des engagements**, filtre **Espace** : passages annoncés, prises de vue, produits reçus, alertes avancées, navigation et liaisons satellites de vos drones et navires, tirs antisatellites ;
- la fenêtre **Décisions de l'IA** (lisible en mode Ares pendant la simulation, puis dans le débriefing) : discrétion, demandes d'images, brouilleurs, contre-batterie et tirs antisatellites de l'IA ;
- la **fiche d'unité** (états « GNSS » et « Liaison satellite ») et la fenêtre **Produit spatial**.

### 7.0.6 Où voir l'espace

- **Affichage › Espace (satellites)** : la couche des satellites, de leurs traces au sol et de leurs empreintes ; la carte passe alors en globe (7.1).
- **Fenêtres › Espace (satellites)** : la fenêtre Espace, avec un onglet **Satellites** (frise des passages, liste, contre-espace) et un onglet **Renseignement** (demandes et produits).
- **Affichage › Brouillage (GNSS et satellites)** : les zones de brouillage connues et l'état de navigation de vos drones et navires (7.4).
- **Aide › Espace et satellites…** : l'aide résumée intégrée.

### 7.0.7 Ce qui n'est pas simulé

:::fiche Limites générales du domaine spatial
**Déclenchement** : sans objet.
**Ce que fait l'unité** : sans objet.
**Valeurs** : sans objet.
**Réglage** : sans objet.
**IA** : les mêmes limites s'appliquent à l'IA.
**Journal** : aucun.
**Limites** :
- les satellites ne manœuvrent pas : pas de changement d'orbite, pas de maintien à poste, pas de satellite lancé en cours de simulation ;
- pas de panne, pas de fin de vie, pas de rentrée atmosphérique pendant une simulation ordinaire ;
- les grandes constellations commerciales ne sont pas simulées satellite par satellite : Starlink, par exemple, est réputé couvrir partout (7.4) ;
- un satellite détruit ne laisse pas de débris (7.5) ;
- pas de météorologie spatiale (éruptions solaires, perturbations de l'ionosphère) ;
- les « passages au-dessus du théâtre » sont calculés pour un seul **point de référence** du théâtre (7.1), et non pour chaque unité ; la fenêtre Espace peut seulement afficher, pour information, les passages sur la zone d'un de vos objectifs (7.1.4).
:::
