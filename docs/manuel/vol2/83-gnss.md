## 8.3 La navigation par satellite (GNSS)

Les armes guidées par satellite, les drones et les navires dépendent du GPS, de GLONASS ou de Galileo. STORM en simule la qualité de fond et le brouillage par des **règles de simulation volontairement simples** : ce n'est pas une simulation radioélectrique des signaux, mais une approximation qui reproduit les effets observés (armes moins précises, drones qui dérivent, positions leurrées).

Tout ce sous-chapitre suppose le **domaine spatial activé** (Options › Réalisme › « Espace (satellites) », ou onglet Général de l'éditeur). Domaine spatial désactivé, la navigation par satellite est parfaite partout et les brouilleurs GNSS n'ont aucun effet.

### 8.3.1 La qualité de fond

Chaque camp utilise les constellations de navigation que lui donne le scénario (par exemple GPS et Galileo pour le camp bleu, GLONASS pour le camp rouge dans les scénarios de la Baltique). Leurs orbites sont calculées comme celles des autres satellites.

| Règle | Valeur |
|---|---|
| Recalcul | chaque minute de temps simulé |
| Grille | cellules de 2° autour du point de référence du théâtre, sur ±8° en latitude et ±12° en longitude ; au-delà, la cellule du bord |
| Satellites comptés | ceux du camp à plus de 10° au-dessus de l'horizon, au centre de la cellule |
| **bon** | 6 satellites ou plus |
| **moyen** | 4 ou 5 satellites |
| **mauvais** | moins de 4 : pas de position satellite |

Avec une constellation complète, la qualité est bonne presque partout et presque tout le temps. Une constellation réduite (par exemple après des tirs antisatellites) fait apparaître des trous de couverture qui se déplacent avec les orbites.

### 8.3.2 Les brouilleurs et les zones

Un **brouilleur GNSS** (donnée de la base) a deux rayons maximaux : l'un contre les récepteurs au sol et en mer, l'autre, plus grand, contre les récepteurs en vol (un avion voit le brouilleur de plus loin). Certains brouilleurs **leurrent** : ils décalent la position calculée par les récepteurs d'une distance publiée.

Le scénario peut aussi tracer des **zones de brouillage** (centre, rayon au sol, rayon en vol, décalage de leurrage éventuel), et activer le **brouillage de fond de Kaliningrad** : 150 km au sol, 400 km en vol, sans leurrage (ordres de grandeur des perturbations publiquement rapportées autour de l'enclave).

**Intensité.** L'intensité d'une source, de 0 à 1, est **pleine jusqu'au tiers de son rayon**, puis décroît linéairement jusqu'à zéro au rayon maximal. En un point, c'est la source la plus forte qui compte.

| Distance au brouilleur (rayon de 30 km) | Intensité |
|---|---|
| 0 à 10 km | 1 |
| 15 km | 0,75 |
| 20 km | 0,5 |
| 25 km | 0,25 |
| 30 km et au-delà | 0 |

**Pas de camp.** Un brouilleur GNSS gêne tous les récepteurs de sa zone, **les vôtres compris**, comme les brouilleurs réels gênent aussi leurs propres utilisateurs.

Les sources actives sont relevées toutes les 10 s.

### 8.3.3 La dégradation

Pour chaque récepteur, STORM calcule une **dégradation** de 0 à 1 :

dégradation = max(intensité du brouillage, terme de qualité) × (1 − 0,25 × résistance)

| Élément | Valeur |
|---|---|
| Terme de qualité | 0 si bonne, 0,25 si moyenne, 1 si mauvaise |
| Résistance au brouillage d'une arme | 0 à 3 (donnée de la base : antennes adaptatives, couplage inertiel) ; 0 pour les drones et les navires |
| Récepteur en vol | intensité calculée avec le rayon « en vol » |
| Récepteur au sol ou en mer | intensité calculée avec le rayon « au sol » |

### 8.3.4 Les effets

:::fiche Arme guidée par satellite sous brouillage
**Déclenchement** : à l'arrivée d'une arme guidée par satellite (bombe, obus, roquette, missile) sur une cible de surface ou au sol, quand la dégradation au point d'impact n'est pas nulle.
**Ce que fait l'unité** : la précision de l'arme glisse de son écart circulaire probable publié vers celui de sa seule centrale inertielle, en proportion de la dégradation. La centrale inertielle donne 30 m d'écart circulaire probable par 100 s de vol (jamais mieux que la précision publiée). Pour un missile, le bruit de guidage est multiplié dans le même rapport. **Sous leurrage**, un missile vole en outre vers un faux point, décalé du décalage de leurrage réduit d'un quart par point de résistance, multiplié par une part tirée au sort pour chaque munition.
**Valeurs** : 30 m pour 100 s de vol (fiche publique de la JDAM : 5 m avec GPS, 30 m en inertiel seul pour moins de 100 s) ; 5 m de précision par défaut d'une arme guidée par satellite qui n'en publie pas.
**Réglage** : par vos choix de cibles et d'armes ; préférez les armes à guidage terminal (laser, imagerie) dans les zones brouillées.
**IA** : identique ; l'IA ajoute un avion à une frappe qui vise une zone de plein brouillage avec des armes guidées par satellite (8.3.5).
**Journal** : aucune ligne propre ; les impacts plus dispersés se lisent dans le Journal des engagements.
**Limites** : pas d'effet sur les armes air-air ; le brouillage est évalué au point d'impact seulement ; le leurrage ne touche que les missiles.
:::

| Exemple : bombe de 5 m de précision publiée, 60 s de vol | Précision à l'impact |
|---|---|
| Pas de brouillage, qualité bonne | 5 m |
| Qualité moyenne (dégradation 0,25) | 8,25 m |
| Mi-brouillage (0,5) | 11,5 m |
| Plein brouillage (1) | 18 m |
| Plein brouillage, résistance 2 (0,5) | 11,5 m |

:::fiche Navigation inertielle d'un drone ou d'un navire
**Déclenchement** : toutes les 10 s, pour chaque drone en vol et chaque navire de surface dont la dégradation atteint **0,5**.
**Ce que fait l'unité** : elle navigue à l'inertie : elle est déplacée de 1 % de la distance parcourue pendant l'intervalle, multipliée par la dégradation, toujours dans la même direction (tirée une fois pour chaque unité). Elle s'écarte donc peu à peu de sa route sans le savoir. De retour sous les satellites, elle rejoint d'elle-même sa route.
**Valeurs** : seuil 0,5 ; dérive 1 % de la distance parcourue (hypothèses STORM, génériques pour tous les drones et navires).
**Réglage** : aucun ; évitez les zones brouillées connues (calque « Brouillage (GNSS et satellites) »).
**IA** : identique ; l'IA écarte ses drones des missions qui visent une zone qu'elle sait brouillée.
**Journal** : « {unité} : plus de position satellite, navigation inertielle » ; « {unité} : position satellite retrouvée ». Fiche d'unité, ligne « GNSS » : « bon », « moyen (précision réduite) », « brouillé », « perdu : navigation inertielle ».
**Limites** : les avions pilotés, les véhicules terrestres et les sous-marins ne dérivent pas ; la dérive ne dépend pas de la qualité de la centrale ; pas de recalage par le relief ou par un amer.
:::

:::fiche Leurrage d'un drone ou d'un navire
**Déclenchement** : toutes les 10 s, pour un drone en vol ou un navire de surface situé là où une source qui leurre atteint une intensité d'au moins 0,5.
**Ce que fait l'unité** : tant que son équipage (ou son opérateur) ne s'en est pas aperçu, elle est **entraînée** dans une direction propre à la source, à 10 % de sa vitesse, jusqu'à concurrence du décalage de leurrage. À chaque contrôle, une chance de s'en apercevoir : 20 % par minute pour un drone, **50 % par minute pour un navire** (il dispose d'une seconde source de position, son radar de navigation). Une fois le leurrage repéré, l'unité navigue à l'inertie comme une unité brouillée.
**Valeurs** : 10 % de la vitesse ; 20 % et 50 % par minute (hypothèses STORM).
**Réglage** : aucun.
**IA** : identique.
**Journal** : « {unité} : position douteuse (leurrage GNSS repéré), navigation inertielle ». Fiche d'unité : « brouillé » tant que le leurrage n'est pas repéré (« leurré (non repéré) » seulement sur la fiche d'une unité adverse, en mode Ares), puis « position douteuse (leurrage repéré) ».
**Limites** : le leurrage ne conduit pas l'unité vers un point choisi par l'adversaire, seulement dans une direction ; il ne touche pas les avions pilotés.
:::

:::attention
Tant que le leurrage n'est pas repéré, **votre** fiche d'unité ne le montre pas : elle affiche « brouillé » (la source qui leurre brouille aussi), comme le verrait l'équipage. L'état « leurré (non repéré) » n'apparaît que sur la fiche d'une unité **adverse** en mode Ares (menu Affichage), vue d'arbitre réservée à la vérification et au débriefing.
:::

**Satellites de communications.** Les terminaux satellite militaires dépendent de la couverture des satellites de communications du camp, calculée sur la même grille (8.0.4).

### 8.3.5 L'IA et le GNSS

:::fiche Brouilleur GNSS (IA)
**Déclenchement** : chaque cycle du commandant de l'IA, pour chaque unité joignable portant un brouilleur GNSS.
**Ce que fait l'unité** : l'IA l'allume tant qu'un contact ennemi est connu à moins de 1,5 fois son rayon « en vol » (avions, drones, munitions, ou forces qui pourraient appeler un tir guidé), et l'éteint quand il n'y en a plus. Comme le brouilleur gêne aussi son camp, elle le laisse éteint tant que ses propres drones volent dans ce rayon ou que ses propres frappes y opèrent, sauf si la menace est en l'air (un contact aérien dans le rayon de 1,5 fois).
**Valeurs** : 1,5 fois le rayon en vol (hypothèse STORM).
**Réglage** : sans objet.
**IA** : c'est un comportement de l'IA. Rappel : le bouton de brouillage étant commun, l'IA allume du même coup les autres brouilleurs de l'unité.
**Journal** : fenêtre Décisions de l'IA : « Brouilleur GNSS allumé : contact ennemi à moins de {km} km. » ; « Brouilleur GNSS éteint : plus de contact ennemi à moins de {km} km (il gênerait aussi nos forces). » ; « Brouilleur GNSS éteint : nos drones ou nos frappes opèrent à moins de {km} km, sans menace aérienne. »
**Limites** : l'IA ne raisonne que sur les contacts de son image.
:::

**Planification des missions.** L'IA ne connaît que le brouillage que vous pourriez connaître : les zones du scénario, ses propres brouilleurs allumés et les brouilleurs ennemis allumés qu'elle tient comme contacts (un brouilleur rayonne et se fait relever). Avec cette connaissance :

- elle **écarte ses drones** d'une mission qui vise une zone où le brouillage connu atteint 0,5 en vol : « Mission {nom} : zone brouillée, drones écartés. » ;
- elle **ajoute un avion** à une frappe ou une suppression des défenses qui vise une zone de plein brouillage, si ses avions emportent des armes guidées par satellite : « Mission {nom} : zone de plein brouillage, un avion de plus (armes guidées par satellite moins précises). »

### 8.3.6 Ce que vous voyez

| Où | Ce qui est affiché |
|---|---|
| Fiche d'unité, ligne « GNSS » | « bon » (seulement pour les drones et les navires, qui naviguent par satellite), « moyen (précision réduite) », « brouillé » (l'unité est dans une zone de brouillage), « perdu : navigation inertielle » (aussi quand la qualité de fond est mauvaise), « position douteuse (leurrage repéré) » ; « leurré (non repéré) » sur la fiche d'une unité adverse, en mode Ares |
| Calque « Brouillage (GNSS et satellites) » (bouton « GNSS ») | zones de brouillage connues : plein effet (foncé), rayon au sol (clair), rayon en vol (tirets) ; cellules de qualité moyenne (orange) et mauvaise (rouge) pour votre camp ; contour et anneau violets pour le brouillage des liaisons satellite |
| Journal | pertes et retours de la position satellite, leurrages repérés, liaisons satellite coupées et rétablies |

### 8.3.7 Limites

- Une approximation simplifiée, non une simulation des signaux : pas de rapport brouillage sur signal, pas de puissance reçue, pas de masque du relief entre le brouilleur et le récepteur.
- La qualité « moyenne » ne touche que les armes guidées ; elle ne change pas la position des unités.
- Seuls les drones et les navires de surface dérivent ; les avions pilotés et les véhicules terrestres naviguent parfaitement.
- Une seule direction de dérive par unité et une seule direction de leurrage par source.
- Les grilles de qualité et de couverture sont grossières (cellules de 2°).
