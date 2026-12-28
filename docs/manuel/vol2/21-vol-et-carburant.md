## 2.1 Vol et carburant

### 2.1.1 Le modèle de vol des avions

Chaque type d'avion reçoit, au chargement du scénario, un modèle de vol construit à partir de ses données de la base : masse à vide, carburant interne, facteur de charge maximal, poussée du réacteur et tables de performance. Ces tables donnent, par tranche d'altitude, quatre régimes : **attente** (vitesse de moindre traînée), **croisière**, **plein gaz sec** et, pour les avions qui en disposent, **postcombustion** (ou puissance de secours), chacun avec sa vitesse et son débit de carburant.

Le moteur en tire, pour chaque tranche d'altitude, une loi de traînée en deux termes :

- une **traînée de frottement**, qui croît comme le carré de la vitesse et la densité de l'air ;
- une **traînée induite**, due à la portance, qui croît avec le carré du facteur de charge et le carré de la masse, et décroît quand la vitesse augmente.

Le calage est fait pour qu'un vol stabilisé reproduise exactement les tables : à la vitesse de croisière et en palier, l'avion brûle exactement le débit de croisière de la base. Toute manœuvre (accélérer, monter, virer serré) demande une poussée supplémentaire, que le modèle paie en carburant.

:::fiche Poussée disponible et altitude
**Déclenchement** : permanent, à chaque pas de calcul (dix fois par seconde).
**Ce que fait l'unité** : la poussée maximale des réacteurs décroît avec la densité de l'air ; le moteur la recalcule selon l'altitude réelle de l'avion, entre les tranches de la base.
**Valeurs** : poussée disponible rapportée au niveau de la mer (atmosphère type) :

| Altitude | Densité de l'air | Poussée disponible |
|---|---|---|
| 0 m | 1,225 kg/m³ | 100 % |
| 3 000 m | 0,909 kg/m³ | 81 % |
| 6 000 m | 0,660 kg/m³ | 65 % |
| 9 000 m | 0,466 kg/m³ | 51 % |
| 11 000 m | 0,364 kg/m³ | 43 % |
| 13 000 m | 0,265 kg/m³ | 34 % |

Sans donnée de poussée (turbopropulseurs, moteurs à pistons), le moteur suppose un rapport poussée/poids de 0,3 à pleine charge (hypothèse STORM).
**Réglage** : automatique.
**IA** : identique pour l'IA.
**Journal** : aucun.
**Limites** : les tables de performance sont, pour la plupart des avions, des estimations reconstituées à partir de la poussée et de la consommation spécifique publiées.
:::

Exemple : un Rafale à 9 000 m ne dispose plus que d'environ la moitié de la poussée de ses M88 au niveau de la mer. Sa vitesse maximale y est pourtant plus élevée, car l'air est moins dense et freine moins ; en revanche, sa capacité à virer en soutenu et à remonter de l'énergie est bien plus faible qu'à basse altitude.

:::fiche Vitesse commandée, régime et postcombustion
**Déclenchement** : à chaque changement de vitesse commandée (ordre, mission, plan de vol, esquive).
**Ce que fait l'unité** : l'avion accélère ou ralentit vers la vitesse commandée, bornée entre sa vitesse minimale et sa vitesse maximale à l'altitude du moment. Si la vitesse demandée dépasse de plus de 1 % la vitesse maximale à plein gaz sec, il allume la postcombustion. L'accélération est limitée à 0,5 g et par l'excédent de puissance.
**Valeurs** :

| Grandeur | Valeur |
|---|---|
| Vitesse minimale | 60 % de la vitesse d'attente de l'altitude |
| Vitesse de décrochage (limite de portance en virage) | 50 % de la vitesse d'attente |
| Accélération ou décélération maximale | 0,5 g |
| Postcombustion | dès que la vitesse commandée dépasse de 1 % la vitesse plein gaz sec |

**Réglage** : vitesse dans la fiche d'unité (Conduite), vitesse et régime de chaque branche du plan de vol (2.4). Un ordre « Arrêter » donné à un avion le met à sa vitesse d'attente : un avion ne fait pas de surplace.
**IA** : identique.
**Journal** : aucun.
**Limites** : l'avion ne descend jamais sous sa vitesse minimale : s'il n'a plus l'énergie pour la tenir, il échange de l'altitude contre de la vitesse.
:::

:::attention
La postcombustion coûte très cher. Avec les tables de la base, son débit vaut couramment trois à quatre fois celui du plein gaz sec. Elle multiplie aussi par environ 2,85 la distance à laquelle un capteur infrarouge vous détecte par l'arrière (voir 2.5.7).
:::

:::fiche Montée et descente
**Déclenchement** : écart entre l'altitude commandée et l'altitude réelle.
**Ce que fait l'unité** : la vitesse verticale demandée est proportionnelle à l'écart (5 % de l'écart par seconde), bornée entre une descente de 25 % de la vitesse et une montée de 60 % de la vitesse. La montée n'obtient que l'excédent de puissance qui reste une fois l'accélération demandée payée : la vitesse passe d'abord. Une descente rend son énergie à la vitesse. Quand on demande de ralentir et de monter à la fois, l'énergie libérée par le ralentissement va à la montée. Un avion qui doit monter de plus de 300 m alors que sa vitesse commandée prend 90 % de sa poussée ou plus monte à sa vitesse de croisière, puis accélère une fois à l'altitude voulue.
**Valeurs** : 1 000 m sous l'altitude commandée, l'avion demande 50 m/s de montée ; à 250 m/s (486 kt), il ne descend pas à plus de 62 m/s. Au plafond, la montée s'arrête.
**Réglage** : altitude dans la fiche d'unité, altitude de la mission, altitude de chaque branche du plan de vol.
**IA** : identique.
**Journal** : aucun.
**Limites** : sans carburant, la poussée tombe à zéro et l'avion plane en descendant d'au moins 5 % de sa vitesse par seconde.
:::

:::fiche Plafond
**Déclenchement** : altitude commandée au-dessus du plafond du modèle.
**Ce que fait l'unité** : l'avion monte jusqu'au plafond et s'y tient.
**Valeurs** : le plafond du modèle est la plus haute altitude couverte par les tables de performance, au minimum 6 000 m pour un avion et 3 000 m pour un hélicoptère. Il peut différer du plafond publié.
**Réglage** : automatique.
**IA** : identique.
**Journal** : aucun.
**Limites** : la poussée qui décroît avec l'altitude réduit de toute façon la montée bien avant le plafond.
:::

:::fiche Hauteur minimale de sécurité
**Déclenchement** : avion ou hélicoptère en vol au-dessus de la terre.
**Ce que fait l'unité** : il ne descend pas sous 150 m au-dessus du plus haut relief lu sous lui, à 2 km et à 5 km devant lui, même si l'altitude commandée est plus basse. C'est un plancher sur l'altitude commandée, pas une collision : le relief n'abat pas l'avion.
**Valeurs** : 150 m (hypothèse STORM, environ 500 ft, la hauteur minimale usuelle en rase campagne).
**Réglage** : automatique.
**IA** : identique.
**Journal** : aucun.
**Limites** : au-dessus de l'eau, pas de plancher : un hélicoptère au sonar trempé ou un patrouilleur maritime vole aussi bas qu'on le lui demande. Le vol à basse altitude du profil d'attaque (2.5.8) garde son propre suivi de terrain, à 100 m.
:::

:::fiche Virage
**Déclenchement** : écart entre le cap commandé et le cap réel.
**Ce que fait l'unité** : le taux de virage demandé est proportionnel à l'écart de cap ; il est limité par trois plafonds : le facteur de charge que le pilote accepte, le facteur de charge structural de l'avion (donnée de la base) et la portance (le facteur de charge ne peut dépasser le carré du rapport entre la vitesse et la vitesse de décrochage). En navigation, le virage est en outre limité à ce que la poussée en usage soutient, pour que l'avion ne perde pas sa vitesse : la poussée plein gaz sec, ou la postcombustion quand l'avion vole plus vite que ce que la poussée sèche tient, et jamais moins de 1,15 g. Un avion envoyé par un ordre « Aller à » vers un point situé à l'intérieur de son cercle de virage ne peut l'atteindre en virant : il poursuit tout droit jusqu'à ce que le point en sorte, puis revient vers lui. Virer augmente la traînée induite, donc la consommation.
**Valeurs** :

| Situation | Facteur de charge accepté |
|---|---|
| Navigation (routes, patrouilles, retour) | 2,5 g (inclinaison d'environ 66°), dans la limite de ce que la poussée en usage soutient (1,15 g au moins) |
| Tactiques aériennes (crank, notch) | 4 g |
| Esquive d'un missile | facteur de charge structural de l'avion (9 g pour un Rafale ou un F-16, donnée de la base) |

Taux de virage correspondants à 250 m/s : 5,1°/s à 2,5 g, 8,7°/s à 4 g, 20,1°/s à 9 g. À 150 m/s et 2,5 g : 8,6°/s.
**Réglage** : automatique.
**IA** : identique.
**Journal** : aucun.
**Limites** : en esquive, le virage n'est pas limité à la poussée : l'avion perd de la vitesse comme un vrai chasseur en virage serré. Le facteur de charge structural, faute de donnée publiée, vaut 8 pour un chasseur, 7 pour un avion d'attaque ou d'entraînement, 3 pour un bombardier ou un hélicoptère, 2,5 pour les autres (hypothèses STORM).
:::

:::fiche Vent
**Déclenchement** : permanent.
**Ce que fait l'unité** : le vent de l'altitude de l'avion, tiré du champ météorologique du scénario, est ajouté à sa vitesse propre pour donner sa route et sa vitesse sol. Pour rejoindre un point, l'avion corrige son cap de la dérive due au vent traversier.
**Valeurs** : la correction de dérive est plafonnée (vent traversier au plus 90 % de la vitesse propre).
**Réglage** : météo du scénario.
**IA** : identique.
**Journal** : aucun.
**Limites** : le niveau de retour (bingo) ne lit pas le vent réel ; il ajoute une marge forfaitaire de 15 % (voir plus bas). Un fort vent de face au retour peut donc entamer la réserve.
:::

### 2.1.2 Carburant

Le débit instantané est interpolé dans les tables de la base selon la poussée réellement demandée : en vol stabilisé, il vaut le débit de la table ; en accélération, en montée ou en virage, il croît avec la poussée supplémentaire ; moteur au ralenti en descente, il tombe à 30 % du débit d'attente. La masse diminue à mesure que le carburant est brûlé, ce qui réduit la traînée induite.

:::fiche Niveau de retour (bingo)
**Déclenchement** : recalculé à chaque seconde pour tout avion qui a une base de rattachement.
**Ce que fait l'unité** : dès que son carburant ne couvre plus que le trajet de retour, l'avion rentre à sa base, quoi qu'il fasse : patrouille, transit, attente au-dessus d'un objectif, ordre du joueur. Une esquive en cours est menée à son terme d'abord. Un avion qui rejoint un ravitailleur ou se ravitaille ne rentre pas à son bingo : c'est la logistique aérienne qui le renvoie si le ravitaillement échoue (2.6).
**Valeurs** : bingo = carburant pour parcourir la distance orthodromique jusqu'à la base à la vitesse de croisière de l'altitude du moment, majoré de 15 % (vent, descente, approche), plus une réserve de 10 % des réservoirs. Un avion en mission est renvoyé un peu plus tôt, à 1,05 fois son bingo. Quand le plan de vol de sa mission a des points de sortie, le retour est compté par ces points, et l'avion les vole pour rentrer.
**Réglage** : automatique. La fiche d'unité affiche le seuil : « Retour à la base : automatique au bingo ({0} kg) », ou « impossible : aucune base de rattachement ». L'arrêt automatique « carburant au seuil » (menu Temps › Arrêts automatiques) met la simulation en pause : « {0} au seuil carburant ».
**IA** : identique.
**Journal** : fenêtre Raisonnement de l'unité : « Rentre à sa base : carburant au seuil de retour (bingo). »
**Limites** : le calcul se fait à l'altitude du moment ; un avion qui rentre de très basse altitude monte ensuite à son altitude de croisière (voir ci-dessous) et consomme alors moins que l'estimation, ce qui joue en sa faveur.
:::

Exemple chiffré (valeurs d'illustration) : un chasseur emportant 4 700 kg de carburant interne patrouille à 400 km de sa base. À son altitude, sa croisière est de 230 m/s pour 0,8 kg/s. Le trajet dure 400 000 / 230 ≈ 1 740 s, soit 1 390 kg ; avec la marge de 15 % : 1 600 kg ; avec la réserve de 10 % (470 kg) : bingo ≈ 2 070 kg. En mission, il quitte la station vers 2 170 kg.

:::fiche Retour à la base
**Déclenchement** : bingo, ordre « Retour à la base », fin de mission, munitions épuisées, avion endommagé.
**Ce que fait l'unité** : il vole vers sa base à sa vitesse de croisière. Un avion à réaction à plus de 100 km de sa base monte à son altitude de croisière, où il consomme deux à trois fois moins qu'au ras de l'eau. Dans les 60 derniers kilomètres, il descend progressivement vers sa base. Arrivé à 2 km, il est posé et sa remise en œuvre commence (2.2).
**Valeurs** :

| Grandeur | Valeur |
|---|---|
| Altitude de retour (avion à réaction à plus de 100 km) | 80 % du plafond du modèle, au plus 9 000 m |
| Altitude maximale en approche | altitude de la base + 300 m + 5 % de la distance restante (3 300 m à 60 km, 1 300 m à 20 km) |
| Distance de posé | 2 km |

**Réglage** : ordre « Retour à la base » ; automatique dans les autres cas.
**IA** : identique.
**Journal** : tâche affichée « retour à la base » ; Journal des engagements « endommagé, mission avortée » quand le retour suit un coup reçu.
**Limites** : pas de circuit d'approche ni de file d'attente sur une piste terrestre ; plusieurs avions peuvent se poser ensemble.
:::

:::fiche Avion sans ordre en vol
**Déclenchement** : un avion en vol n'a plus de tâche (fin de transit sans mission, ordre « Arrêter »).
**Ce que fait l'unité** : il tourne sur place à sa vitesse d'attente, en virage de navigation permanent (une orbite de quelques kilomètres), jusqu'à son bingo. Un avion envoyé sur un point reprend, après une esquive, son transit vers ce point.
**Valeurs** : vitesse d'attente de l'altitude.
**Réglage** : automatique.
**IA** : l'IA renvoie à leur base les avions qu'elle n'emploie pas.
**Journal** : tâche « en attente ».
**Limites** : aucune.
:::

:::fiche Distance franchissable des drones à réaction et des avions de reconnaissance
**Déclenchement** : à la préparation de la base de matériels, pour chaque avion à réaction dont les tables de performance sont reconstituées.
**Ce que fait l'unité** : les débits de carburant de l'avion sont corrigés d'un même facteur, pour que sa distance franchissable sur carburant interne, à son altitude de meilleure distance, égale la distance publiée. Faute de distance publiée sur carburant interne, l'avion prend le facteur moyen de son groupe : avions de combat d'un côté, grands porteurs dérivés d'avions de ligne ou d'affaires de l'autre (guet aérien, guerre électronique, transport, ravitaillement, patrouille maritime). Les drones à réaction et les avions de reconnaissance dérivés d'avions de ligne ou d'affaires n'emportent pas de réservoirs externes. Leur distance de convoyage publiée est donc leur distance sur carburant interne : leurs débits sont corrigés sur elle. Ils n'entrent pas dans les moyennes des groupes.
**Valeurs** :

| Appareil | Distance publiée | Distance dans STORM |
|---|---|---|
| RQ-4B Global Hawk (drone) | 22 780 km | environ 23 500 km |
| MQ-4C Triton (drone) | 13 705 km | environ 14 000 km |

Un avion de reconnaissance est rangé avec les grands porteurs si la base ne lui donne aucun facteur de charge maximal ou un facteur de 5 g au plus (Gulfstream, RC-135 : 2,5 à 3 g) ; au-delà (chasseurs de reconnaissance, 7 g ou plus), il est rangé avec les avions de combat et peut emporter des réservoirs externes.
**Réglage** : automatique.
**IA** : identique.
**Journal** : aucun.
**Limites** : la distance obtenue en vol diffère un peu de la distance publiée : vent, montée, virages et altitude réelle du vol. Pour un avion sans distance publiée sur carburant interne, le facteur moyen du groupe ne peut donner plus que sa distance de convoyage publiée.
:::

:::fiche Réservoirs largables
**Déclenchement** : un avion dont l'emport comprend des réservoirs largables (configurations publiées des avions de combat qui en portent en service, ou emport fixé par le scénario).
**Ce que fait l'unité** : il décolle réservoirs pleins : leur carburant s'ajoute à celui des réservoirs internes, au début de la simulation et à chaque décollage. Il brûle d'abord le carburant des réservoirs largables. Tant qu'il en reste, il porte leur masse à vide et leur traînée ; une fois vides, ils sont largués et l'avion retrouve sa finesse. Un avion qui esquive un missile largue aussitôt ses réservoirs, même pleins : le carburant qu'ils contenaient est perdu. Un ravitaillement en vol remplit aussi les réservoirs encore portés.
**Valeurs** : carburant et masse à vide : données de la base (une paire de réservoirs de 1 000 l porte environ 1 600 kg de carburant) ; traînée parasite : +10 % de celle de l'avion lisse par réservoir porté (hypothèse STORM).
**Réglage** : emport de l'avion (configuration choisie, ou clé `stores` du scénario).
**IA** : identique.
**Journal** : la jauge de carburant de la fiche compte les réservoirs largables ; ils figurent dans l'armement sous le nom « réservoir largable ».
**Limites** : les réservoirs ne sont largués qu'une fois vides ou en esquive ; pas de largage sur ordre.
:::

:::fiche Alerte au sol
**Déclenchement** : avion placé en alerte à sa base par le scénario.
**Ce que fait l'unité** : armé et plein, il attend au sol un ordre, sans limite de durée. Dès qu'il en reçoit un (aller à un point, attaque, escorte, mission), il décolle sans délai de remise en œuvre. Rentré à sa base, il est remis en œuvre comme tout avion (2.2).
**Valeurs** : sans objet.
**Réglage** : clé `alert = true` d'une unité aérienne basée (volume 4, 5.2.3).
**IA** : identique.
**Journal** : tâche « au sol · en alerte, attend un ordre » ; Raisonnement de l'unité « Au sol, en alerte : décolle dès qu'il reçoit un ordre (Aller à, décollage, mission). »
**Limites** : aucune.
:::

:::fiche Ordre d'escorte
**Déclenchement** : ordre **Escorter** donné à un avion, un navire ou un sous-marin, sur une unité de son camp ou sur un contact (volume 1, 6.9).
**Ce que fait l'unité** : chaque seconde, elle se dirige vers sa station, en visant là où sera sa cible une minute plus tard, à la vitesse de la cible augmentée de ce qui comble l'écart en une minute (dans une marge de rattrapage, sans dépasser sa vitesse maximale) ; un avion prend l'altitude de sa cible. Un avion en alerte au sol décolle pour la rejoindre. Si le contact escorté disparaît de l'image du camp, l'escorte se dirige pendant 3 min au plus vers sa dernière position et reprend le contact le plus proche du même milieu qui apparaît là, sous un autre numéro, dans un rayon de 30 km qui s'élargit de 300 m par seconde de perte.
**Valeurs** : station d'un avion à 1 km d'un avion intercepté, sur son arrière droit (1,5 km d'un avion ami) ; navire 3 km derrière sa cible, sous-marin 5 km ; rattrapage au plus +60 m/s pour un avion, +6 m/s pour un navire (hypothèses STORM).
**Réglage** : menu d'un contact ou d'une de vos unités, entrée « Escorter ».
**IA** : l'IA ne donne pas cet ordre.
**Journal** : tâche « Escorte de {0} » ; zone de messages « {0} unité(s) escortent {1} ».
**Limites** : l'ordre prend fin quand la cible est perdue pour de bon, détruite ou rentrée, quand l'escorte rentre ou est détruite, et à tout autre ordre (route, vitesse, cap, attaque, mission). L'escorte ne change pas les règles d'engagement.
:::

### 2.1.3 Hélicoptères

Les voilures tournantes ont un modèle plus simple, fondé sur les vitesses et les débits de la base.

:::fiche Vol des hélicoptères
**Déclenchement** : permanent.
**Ce que fait l'unité** : l'hélicoptère accélère ou ralentit vers la vitesse commandée et peut tenir le vol stationnaire (vitesse nulle). Il vire vite à basse vitesse (rotation sur place) et au taux standard au-delà. Sa vitesse verticale est proportionnelle à l'écart d'altitude. Son débit est interpolé selon la vitesse ; en stationnaire, il brûle 110 % du débit d'attente.
**Valeurs** :

| Grandeur | Valeur |
|---|---|
| Accélération maximale | 2,5 m/s² |
| Taux de virage sous 30 m/s | 15°/s |
| Taux de virage au-delà de 30 m/s | 3°/s (taux standard) |
| Vitesse verticale maximale | 8 m/s |
| Débit en stationnaire | 110 % du débit d'attente |
| Panne sèche | descente à 10 m/s |

**Réglage** : comme pour un avion ; « Arrêter » met l'hélicoptère en stationnaire.
**IA** : identique ; l'IA garde en vol les hélicoptères à sonar trempé employés autour de ses navires.
**Journal** : aucun.
**Limites** : pas d'autorotation, pas d'effet de sol, pas de limite de masse en stationnaire selon l'altitude et la température. Les hélicoptères ne montent pas à une altitude de croisière pour rentrer.
:::

### 2.1.4 Drones

Les drones volent avec le même modèle que les avions et hélicoptères de leur catégorie. Trois particularités les distinguent.

:::fiche Drones à batterie
**Déclenchement** : drone dont la base ne donne qu'une propulsion électrique.
**Ce que fait l'unité** : sa réserve est l'énergie de sa batterie et non une masse de carburant ; sa masse reste celle du décollage tout le vol. Son niveau de retour se calcule comme un bingo carburant, en énergie.
**Valeurs** : réserve de 10 % de la batterie, marge de 15 %, comme pour le carburant.
**Réglage** : automatique. L'arrêt automatique « batterie au seuil » signale : « {0} au seuil batterie ».
**IA** : identique.
**Journal** : Raisonnement de l'unité : « Rentre à sa base : batterie au seuil de retour (bingo). »
**Limites** : pas d'effet du froid sur la batterie, pas de dégradation avec l'âge.
:::

:::fiche Liaison de l'opérateur
**Déclenchement** : permanent, pour un drone qui ne porte pas de moyen de communication propre dans la base.
**Ce que fait l'unité** : le drone est relié à son camp par la liaison de son opérateur. Tant qu'elle tient, il reçoit les ordres et transmet ce qu'il voit à l'image tactique du camp. Hors de portée, ses ordres restent en attente et sa détection ne parvient plus au camp. Un drone piloté par radio, radio FPV ou fibre suit alors une procédure de perte de liaison : il se maintient sur position 5 min (orbite d'attente, vol stationnaire ou arrêt), sa mission ne lui donne aucun ordre ; puis, toujours sans liaison, il rentre à sa base ou à son point de mise en œuvre, et y attend. Si la liaison revient pendant le maintien ou le retour, il reprend son dernier ordre (tâche, mission, vitesse). Un drone à fibre ne s'éloigne pas de son point de mise en œuvre au-delà de la longueur de sa fibre : un ordre plus lointain est raccourci au cercle de la fibre, et il s'arrête avant de le franchir.
**Valeurs** :

| Liaison | Portée | Conditions |
|---|---|---|
| Liaison radio de l'opérateur | 300 km | vue directe d'une unité amie dotée d'un moyen de réseau ; brouillable |
| Radio de pilotage d'un drone FPV | 10 km | vue directe ; brouillable ; émetteur faible (1 W) |
| Fibre optique | longueur de la bobine (10 km faute de donnée) | pas de vue directe nécessaire ; ni brouillable ni interceptable |
| Liaison par satellite (commerciale ou militaire) | sans limite de distance | passe par la station de contrôle ; la liaison militaire exige la couverture d'un satellite de communication du camp |

**Attaque d'un drone FPV** : l'ordre Attaquer envoie le drone vers le contact au sol. À l'arrivée, un seul tirage décide : 30 % de chances d'atteindre la cible de jour, 15 % de nuit. Un char atteint est détruit une fois sur trois, un transport ou un véhicule de combat d'infanterie 45 fois sur 100 ; sinon il peut être immobilisé, perdre son arme, ses optiques ou un membre d'équipage, et les coups s'additionnent. Comptez en moyenne une dizaine de drones de jour pour un char et sept pour un véhicule de combat d'infanterie. Sur les autres cibles, l'effet est celui d'un coup de RPG-7. Le drone est perdu dans les deux cas. Il n'esquive pas pendant l'attaque et peut être abattu en chemin. Liaison perdue ou bout de fibre atteint : l'attaque s'arrête. Cible disparue : l'attaque s'arrête et le drone reste disponible. Ni le tir automatique ni l'IA ne lancent cette attaque. Ces valeurs sont des hypothèses STORM.
**Réglage** : automatique ; les brouilleurs adverses et les vôtres agissent sur ces liaisons.
**IA** : l'IA n'engage pas un drone dont la liaison satellite est coupée, écarte ses drones d'une zone où le brouillage du positionnement par satellite est connu, et éteint ses propres brouilleurs quand ses drones opèrent à proximité sans menace aérienne.
**Journal** : fiche d'unité, rubrique Réseau ; Raisonnement de l'unité pour les ordres en attente et la perte de liaison ; Journal : « {0} : liaison avec l'opérateur perdue, maintien sur position ({1} min avant le retour) », « … retour à sa base ou à son point de mise en œuvre », « {0} : liaison avec l'opérateur rétablie, reprise du dernier ordre », « {0} : au bout de sa fibre ({1} km de son point de mise en œuvre), arrêt ».
**Limites** : les drones sous-marins et les drones leurres, qui opèrent seuls, ne suivent pas la procédure de perte de liaison, pas plus qu'un drone relié seulement par satellite. Maintien de 5 min : hypothèse STORM.
:::

:::fiche Drone en reconnaissance
**Déclenchement** : drone affecté à une mission « reconnaissance ».
**Ce que fait l'unité** : il reste au-dessus de la zone sans limite de durée, jusqu'à son niveau de retour (bingo), puis rentre à sa base. Un avion piloté quitte la zone au bout de 2 h au plus, plus tôt si son carburant atteint son niveau de retour.
**Valeurs** : est un drone tout aéronef auquel la base de matériels ne donne aucun équipage. Avion piloté : 2 h sur zone au plus (hypothèse STORM).
**Réglage** : automatique.
**IA** : identique.
**Journal** : aucun propre ; la tâche affichée passe à « retour à la base ».
**Limites** : un drone sans base de rattachement n'a pas de niveau de retour : il quitte la zone au bout de 2 h, comme un avion piloté.
:::
