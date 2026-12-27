## 7.4 Satellites de communication et de navigation

Deux familles de satellites ne voient rien et n'entendent rien de l'ennemi, mais vos forces en dépendent : les satellites de **télécommunications**, qui relient les grands navires, les postes de commandement et les drones à longue endurance à leur réseau, et les satellites de **navigation** (GNSS), qui donnent leur position aux drones, aux navires et aux armes guidées. Les deux peuvent être brouillés, et ce brouillage gêne tous ceux qui sont à portée, y compris le camp qui brouille.

STORM traite ces deux brouillages comme une **approximation simplifiée**, pas comme une simulation radioélectrique : une intensité de 0 à 1 qui décroît avec la distance, et des seuils.

### 7.4.1 La courbe de brouillage

Tous les brouilleurs de ce sous-chapitre, et toutes les zones de brouillage d'un scénario, suivent la même courbe :

| Distance au brouilleur | Intensité |
|---|---|
| jusqu'au tiers du rayon maximal | 1 (plein effet) |
| du tiers au rayon maximal | décroît en ligne droite de 1 à 0 |
| au-delà du rayon maximal | 0 |

Un récepteur est **perdu** (terminal coupé, drone ou navire sans position) dès que l'intensité atteint **0,5**, c'est-à-dire jusqu'aux **deux tiers** du rayon maximal. Les armes guidées, elles, sont dégradées progressivement (7.4.5). Quand plusieurs sources se recouvrent, c'est la plus forte qui compte. Les sources actives sont relevées toutes les 10 s.

### 7.4.2 Les satellites de télécommunications

Les satellites de télécommunications militaires de la base sont, par exemple, WGS, Skynet 5, Sicral 2 et Syracuse 4 pour le camp bleu, Blagovest et Meridian pour le camp rouge. Les alliés mettent leurs satellites en commun : un terminal bleu passe par n'importe quel satellite du camp bleu.

:::fiche Couverture d'un terminal satellite militaire
**Déclenchement** : automatique, pour toute unité qui porte un terminal satellite militaire (grands navires, postes de commandement, drones à longue endurance de la base…).
**Ce que fait l'unité** : le terminal relie son unité au réseau du camp tant que :
- un satellite de télécommunications militaire de son camp est à plus de **10°** au-dessus de l'horizon ;
- ce satellite n'est pas neutralisé par un brouilleur adverse (7.4.3) ;
- le terminal lui-même n'est pas dans le rayon utile d'un brouilleur (7.4.1).
Hors couverture, l'unité perd ce moyen et garde les autres (radio).
**Valeurs** : élévation minimale 10° ; couverture recalculée chaque minute sur une grille de cases de 2° autour du point de référence du théâtre (hypothèses STORM).
**Réglage** : automatique. Un camp **sans aucun** satellite de télécommunications militaire dans le scénario garde une couverture permanente (ses moyens n'ont simplement pas été saisis) ; un brouilleur proche coupe pourtant ses terminaux.
**IA** : mêmes règles.
**Journal** : la fiche d'unité indique la **Liaison satellite** : « établie », « coupée (hors couverture ou brouillée) » ou « coupée, retour » (drone qui rentre, 7.4.4).
**Limites** : la couverture est évaluée au centre d'une case de 2° de côté, pas à la position exacte du terminal ; la grille s'étend sur 8° en latitude et 12° en longitude de part et d'autre du point de référence, au-delà la case du bord sert. Pas de débit ni de saturation des satellites. Les satellites géostationnaires manquent près des pôles ; au-dessus de la Baltique, la couverture est permanente.
:::

:::fiche Option Starlink
**Déclenchement** : option du scénario (éditeur, onglet Général), désactivée par défaut.
**Ce que fait l'unité** :
- **option désactivée** : tous les terminaux Starlink fonctionnent, partout et toujours ; ils ne peuvent pas être brouillés ;
- **option activée** : seuls les terminaux Starlink du **camp bleu** fonctionnent. Ceux des autres camps sont retirés au chargement : un drone rouge qui en dépendait repasse sur la liaison radio de son opérateur. Les terminaux bleus restants peuvent être coupés par un brouilleur de liaisons satellites (7.4.3).
**Valeurs** : couverture réputée totale : la constellation n'est pas simulée satellite par satellite.
**Réglage** : éditeur de scénario, onglet Général ; clé `starlink` du bloc `[space]`.
**IA** : mêmes règles.
**Journal** : aucun en propre ; voir les drones pilotés par satellite (7.4.4).
**Limites** : pas de coupure géographique, pas de saturation ni de restriction d'usage par l'opérateur.
:::

### 7.4.3 Brouiller les liaisons satellites

:::fiche Brouilleur de liaisons satellites
**Déclenchement** : vous allumez le brouilleur d'une unité qui en porte un (Tirada-2S russe dans la base, par exemple, d'une portée de 25 km), ou le scénario place une **zone** de brouillage satellitaire.
**Ce que fait l'unité** :
1. tous les terminaux satellites militaires, et avec l'option Starlink les terminaux Starlink, situés dans le rayon utile du brouilleur ou de la zone perdent leur liaison, **quel que soit leur camp** ;
2. si la règle « armes spatiales » de son camp autorise au moins les armes réversibles, chaque brouilleur d'**unité** (pas une zone) neutralise en plus **un satellite** : le satellite de télécommunications militaire d'un autre camp le plus haut dans son ciel, s'il est à plus de 10°. Plus aucun terminal ne passe par ce satellite : ceux qui n'ont pas d'autre satellite de leur camp en vue perdent la liaison, **même loin du brouilleur** ;
3. allumé dans la scène d'une prise de vue adverse, le même brouilleur peut aussi faire perdre cette vue (7.5.4) ;
4. allumé, il **émet** : les satellites d'écoute électronique adverses peuvent le localiser (7.2.6).
**Valeurs** : rayon : donnée de la base ; courbe et seuil de 7.4.1 ; un satellite neutralisé par brouilleur d'unité (hypothèses STORM).
**Réglage** : ligne **Brouillage** de la fiche d'unité (onglet Tactique) ; une unité qui porte plusieurs familles de brouilleurs (liaisons satellites, GNSS, laser d'éblouissement…) a un bouton général et un bouton par famille (8.2.1). Zones : bloc `[[space.satcom_zone]]` du fichier de scénario (`name`, `center = [lat, lon]`, `radius_km`).
**IA** : l'IA allume ses brouilleurs face à une menace et les éteint pour ses propres drones (7.6.5).
**Journal** : aucun pour le brouilleur ; les coupures des drones sont journalisées (7.4.4).
**Limites** : on ne choisit pas le satellite neutralisé. Le brouilleur n'a aucun effet sur les satellites d'alerte avancée ni de navigation.
:::

:::attention
Un brouilleur de liaisons satellites allumé près de vos propres navires ou de votre poste de commandement leur coupe aussi la liaison. Vérifiez la couche **Affichage › Brouillage (GNSS et satellites)** avant d'appuyer sur le bouton.
:::

### 7.4.4 Les drones pilotés par satellite

:::fiche Drone privé de liaison satellite
**Déclenchement** : un drone piloté par satellite (MQ-9 par liaison militaire, Magura par Starlink, par exemple) perd sa liaison : hors couverture, satellite neutralisé ou terminal brouillé.
**Ce que fait l'unité** :
1. liaison coupée depuis moins de **2 minutes** puis rétablie : le drone continue comme si de rien n'était ;
2. liaison coupée depuis **2 minutes** : il quitte sa mission et rentre à sa base, ou, s'il n'en a pas, à son point de départ à vitesse maximale ;
3. liaison rétablie **depuis 2 minutes** pendant le retour : il reprend sa mission, ou sa tâche précédente ;
4. coupé une **deuxième fois** : à la nouvelle reprise de liaison, il abandonne et continue de rentrer.
**Valeurs** : 2 minutes de coupure avant le retour, 2 minutes de liaison avant la reprise ; abandon à la deuxième coupure (hypothèses STORM). Contrôle toutes les 10 s.
**Réglage** : automatique.
**IA** : l'IA n'envoie pas en mission un drone privé de liaison ou qui rentre faute de liaison (7.6.6).
**Journal** (filtre Espace) :
- « {0} : liaison satellite coupée » ;
- « {0} : liaison satellite coupée depuis 2 min, retour » ;
- « {0} : liaison satellite rétablie » ;
- « {0} : liaison rétablie, mais coupée deux fois : abandon de la mission, retour ».
**Limites** : pas de vol autonome préprogrammé : un drone privé de liaison ne poursuit jamais sa mission seul. La carte entoure d'un anneau violet vos drones sans liaison satellite.
:::

### 7.4.5 La navigation par satellite (GNSS)

Chaque camp utilise ses propres constellations : dans les scénarios baltes, GPS et Galileo pour le camp bleu, GLONASS pour le camp rouge.

:::fiche Qualité de fond de la navigation
**Déclenchement** : automatique, chaque minute de temps simulé.
**Ce que fait l'unité** : STORM compte, pour chaque camp et dans chaque case de 2° autour du point de référence, les satellites de navigation de ce camp à plus de 10° au-dessus de l'horizon. La qualité est :
- **bonne** avec 6 satellites ou plus ;
- **moyenne** avec 4 ou 5 (précision réduite) ;
- **mauvaise** avec moins de 4 : pas de position, navigation inertielle seulement.
**Valeurs** : seuils de 6 et 4 satellites ; cases de 2° ; élévation 10° ; recalcul chaque minute (hypothèses STORM).
**Réglage** : automatique.
**IA** : mêmes règles.
**Journal** : la fiche d'unité indique l'état **GNSS** des drones, des navires et des unités sous brouillage ; la couche de brouillage colore en orange les cases de qualité moyenne de votre camp, en rouge celles de qualité mauvaise.
**Limites** : pas de masque du relief ni des bâtiments, pas de multitrajet, pas d'effet de l'ionosphère. Une qualité moyenne ne gêne pas la navigation d'un drone ou d'un navire ; elle dégrade un peu les armes guidées (voir la fiche des armes guidées ci-dessous).
:::

:::fiche Brouilleur GNSS
**Déclenchement** : vous allumez le brouilleur GNSS d'une unité qui en porte un (R-330Zh ou Pole-21 dans la base, par exemple), ou le scénario contient une zone de brouillage GNSS.
**Ce que fait l'unité** : le brouilleur gêne **tous les récepteurs de sa zone, de tous les camps**, le sien compris. Il a deux rayons maximaux : un, plus grand, contre les récepteurs **en vol** (aéronefs, drones, munitions), un autre contre les récepteurs **au sol ou en mer**. Un brouilleur allumé **émet** : les capteurs d'écoute adverses, au sol comme depuis l'espace (7.2.6), peuvent le repérer.
**Valeurs** : rayons et puissance : données de la base ; courbe de 7.4.1. Les brouilleurs sont éteints au début de la simulation.
**Réglage** : ligne **Brouillage** de la fiche d'unité (onglet Tactique ; un bouton par famille quand l'unité en porte plusieurs). Zones : brouillage de fond de Kaliningrad (option du scénario, sans leurrage, éditeur onglet Général) et zones dessinées par l'auteur (bloc `[[space.gnss_zone]]` du fichier de scénario).
**IA** : l'IA allume ses brouilleurs GNSS quand un contact ennemi approche et les éteint pour ses propres drones et frappes (7.6.5).
**Journal** : aucun pour le brouilleur lui-même.
**Limites** : pas de bande de fréquence par constellation : un brouilleur gêne GPS, Galileo et GLONASS de la même façon. Pas d'antenne antibrouillage sur les drones et navires.
:::

:::fiche Arme guidée par satellite sous brouillage
**Déclenchement** : une arme guidée par satellite (JDAM, GMLRS, Excalibur…) vole vers une cible au sol ou en mer alors que sa navigation est dégradée.
**Ce que fait l'unité** : la **dégradation**, de 0 à 1, est la plus forte de deux valeurs : l'intensité du brouillage au point visé (rayon « en vol ») et l'effet de la qualité de fond (1 sans position, 0,25 en qualité moyenne, 0 en bonne qualité). Elle est réduite d'un quart par point de **résistance** de l'arme (0 à 3 ; les armes qui ont un recalage sur le terrain en ont). La précision de l'arme glisse alors de sa précision publiée vers celle de sa centrale inertielle, qui se détériore avec la durée du vol : 30 m d'écart circulaire probable pour 100 s de vol, en proportion, jamais mieux que la précision publiée.
Sous **leurrage** (7.4.6), l'arme vise en plus un faux point, décalé d'une part tirée au hasard du décalage du leurreur, réduit lui aussi d'un quart par point de résistance.
**Valeurs** : 30 m pour 100 s de vol (fiche publique de la JDAM : 5 m avec GPS, 30 m en inertiel seul pour des vols de moins de 100 s) ; 5 m par défaut pour une arme qui ne publie pas sa précision ; un quart par point de résistance (hypothèses STORM). Exemple : une JDAM entièrement brouillée après 60 s de vol passe de 5 m à 18 m ; à moitié brouillée, 11,5 m.
**Réglage** : automatique.
**IA** : l'IA renforce d'un avion une frappe en zone de plein brouillage si ses avions portent de telles armes (7.6.6).
**Journal** : aucun en propre ; les coups au but et les manqués paraissent dans le Journal des engagements.
**Limites** : la résistance est une note globale de l'arme ; on ne modélise ni antenne à diagramme adaptatif ni recalage par l'image en détail.
:::

:::fiche Dérive des drones et des navires sans position
**Déclenchement** : la dégradation (brouillage et qualité de fond) au point où se trouve un drone (rayon « en vol ») ou un navire en surface (rayon « au sol ») atteint **0,5**.
**Ce que fait l'unité** : l'unité passe en **navigation inertielle** et dérive : toutes les 10 s, elle est déplacée de **1 %** de la distance parcourue, toujours dans la même direction (propre à chaque unité), proportionnellement à la dégradation. De retour sous les satellites, elle reprend sa route d'elle-même.
**Valeurs** : seuil de 0,5 ; dérive de 1 % de la distance parcourue, la même pour tous les drones et navires (hypothèses STORM).
**Réglage** : automatique.
**IA** : mêmes règles ; l'IA n'envoie pas de drone en mission au-dessus d'une zone brouillée connue (7.6.6).
**Journal** (filtre Espace) : « {0} : plus de position satellite, navigation inertielle » ; « {0} : position satellite retrouvée ». La carte entoure d'un anneau orange vos drones et navires sans position satellite.
**Limites** : les avions pilotés, les unités terrestres et les sous-marins ne dérivent pas. Pas de centrale inertielle propre à chaque modèle.
:::

### 7.4.6 Le leurrage

:::fiche Leurrage GNSS
**Déclenchement** : un drone ou un navire entre dans le rayon utile (intensité 0,5 ou plus) d'une source qui **leurre** (Pole-21 dans la base, par exemple).
**Ce que fait l'unité** : l'unité croit sa position bonne et se laisse entraîner hors de sa route, à 10 % de sa vitesse, dans une direction tirée une fois pour chaque source, jusqu'au décalage maximal de la source. Chaque minute, son opérateur ou son équipage peut s'en apercevoir : l'unité annonce alors une **position douteuse** et passe en navigation inertielle (7.4.5).
**Valeurs** : 10 % de la vitesse ; décalage maximal : donnée de la base ; chance de s'en apercevoir de 20 % par minute pour un drone, 50 % pour un navire, qui dispose d'une seconde source de position (son radar de navigation) (hypothèses STORM).
**Réglage** : automatique. Le brouillage de fond de Kaliningrad ne leurre pas.
**IA** : mêmes règles.
**Journal** (filtre Espace) : « {0} : position douteuse (leurrage GNSS repéré), navigation inertielle ». La carte entoure d'un anneau rouge vos unités en position douteuse.
**Limites** : tant que le leurrage n'est pas repéré, rien ne vous signale que l'unité dérive. Une arme leurrée ne s'en aperçoit jamais.
:::

### 7.4.7 Sur la carte

La couche **Affichage › Brouillage (GNSS et satellites)** montre :

- les zones de brouillage GNSS connues : plein effet (foncé), rayon au sol (clair), rayon en vol (tirets) ; en bleu vos brouilleurs, en rouge les brouilleurs ennemis repérés, en violet les zones du scénario ;
- les zones de brouillage satellitaire (contour violet) ;
- les cases de qualité de navigation dégradée de votre camp (orange : moyenne, rouge : mauvaise) ;
- un anneau orange autour de vos drones et navires sans position satellite, rouge en cas de position douteuse, violet autour de vos drones sans liaison satellite.
