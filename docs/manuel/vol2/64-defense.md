## 6.4 Défense automatique et saturation

Un navire ou une unité terrestre qui voit arriver un missile, une bombe guidée ou une munition rôdeuse se défend de lui-même : il tire ses missiles sol-air et ses canons sur la munition, sans attendre votre ordre et quelles que soient ses règles d'engagement. Ce sous-chapitre décrit comment cette défense voit la menace, choisit son arme, tire et réussit ou échoue, puis ce qui la limite : c'est en dépassant ces limites qu'une attaque **sature** une défense.

Les règles sont les mêmes pour tous les camps. Les avions en vol prennent aussi à partie les munitions lentes et basses, missiles de croisière et drones d'attaque (2.8.4) ; contre les autres, un aéronef esquive et leurre (2.5). La protection active des véhicules blindés est décrite au chapitre 4.3.6.

### 6.4.1 Qui se défend, contre quoi

| | Défense automatique contre les munitions |
|---|---|
| Se défendent | navires de surface et unités terrestres (batteries, véhicules, sites) dotés d'un missile ou d'un canon qui porte contre les avions ; avions en vol armés d'un missile air-air ou d'un canon, contre les seules munitions lentes et basses (2.8.4) |
| Ne se défendent pas | hélicoptères, aéronefs face aux munitions rapides ou hautes (esquive et leurres, 2.5), sous-marins |
| Munitions engagées | missiles (balistiques compris), bombes, roquettes hors tir indirect, munitions rôdeuses, munitions guidées du tir indirect, d'un autre camp, qui volent vers une cible de surface, terrestre ou sous-marine |
| Munitions jamais engagées | missiles air-air et sol-air (ils visent des aéronefs), intercepteurs, obus de canon, obus et roquettes non guidés du tir indirect, torpilles |
| Règles d'engagement | sans effet : la défense tire même en armes tenues |
| Escalade (9.0) | sans effet : la défense contre une munition en vol est toujours permise et n'est jamais plafonnée |
| Ordre du joueur | aucun : vous ne pouvez ni désigner une munition, ni interdire la défense |

Une unité ne défend pas seulement elle-même : elle tire sur **toute** munition adverse que son camp voit et que ses armes atteignent, quelle qu'en soit la cible. Une frégate de défense aérienne protège donc le porte-avions qu'elle escorte, et une batterie la ville derrière elle.

### 6.4.2 Voir la menace

:::fiche Détection des munitions en vol
**Déclenchement** : chaque seconde, pour chaque radar allumé capable de voir les aéronefs, sur un navire, un véhicule, un site ou un aéronef.
**Ce que fait l'unité** : le radar cherche les munitions des autres camps en vol au-dessus de la mer ou du sol, dans sa portée et sous son horizon. Chaque munition présente au radar sa surface équivalente radar ; la chance de la voir suit la loi de détection du radar (5.1), brouillage compris. Une munition vue devient une **menace connue de tout le camp**, que toutes ses unités peuvent engager, pendant 3 s après la dernière détection ; au-delà, elle est oubliée jusqu'à la détection suivante.
**Valeurs** :

| Grandeur | Valeur |
|---|---|
| Surface équivalente radar d'une munition | section de son corps (donnée de la base), 0,1 m² à défaut (hypothèse STORM) |
| Hauteur de l'antenne d'un navire | 15 m au-dessus de la mer (hypothèse STORM) |
| Hauteur de l'antenne d'une unité terrestre | 3 m (hypothèse STORM) |
| Hauteur de l'antenne d'un aéronef | son altitude |
| Horizon radar | 4,12 km × (√h₁ + √h₂), h en mètres |
| Mémoire d'une menace | 3 s (hypothèse STORM) |

**Réglage** : automatique ; seuls comptent les radars allumés (posture d'émission, 5.5).
**IA** : identique.
**Journal** : aucun propre.
**Limites** : seuls les radars voient les munitions : ni les détecteurs passifs, ni l'optique, ni l'infrarouge ne donnent une menace à engager (exception : l'alerte avancée contre les missiles balistiques, 7.3). Le relief n'est pas pris en compte, seulement l'horizon. Une menace vue est connue de tout le camp aussitôt, sans délai de réseau.
:::

L'horizon est la première limite de la défense contre les missiles qui volent au ras de l'eau. Avec les altitudes de croisière de la base :

| Munition (altitude de croisière, donnée de la base) | Vue par un navire (antenne à 15 m) à | Temps avant l'impact |
|---|---|---|
| Exocet MM40 Block 3 (15 m, 316 m/s) | 31,9 km | environ 100 s |
| P-800 Oniks (10 m, 750 m/s) | 29,0 km | environ 39 s |
| 3M-54 Kalibr antinavire (5 m, 240 m/s) | 25,2 km | environ 105 s |

Une unité terrestre, dont l'antenne est à 3 m, ne voit un missile à 15 m qu'à 23,1 km, et un missile de croisière à 50 m qu'à 36,3 km. Au-delà, la munition peut être dans la portée des intercepteurs sans être vue : elle n'est pas engagée.

:::conseil
Un avion de guet aérien ou un hélicoptère radar voit les missiles rasants bien au-delà de l'horizon de vos navires. Ce qu'il voit, tout votre camp peut le tirer : placez-le dans l'axe de la menace et vous gagnez plusieurs dizaines de secondes de tir.
:::

### 6.4.3 L'engagement automatique

:::fiche Défense contre les munitions
**Déclenchement** : chaque seconde, pour chaque navire ou unité terrestre vivant, dès que son camp connaît une munition engageable (6.4.1 et 6.4.2).
**Ce que fait l'unité** : elle classe les munitions connues de la plus proche à la plus lointaine (distance en trois dimensions, altitude de la munition comprise) et, pour chacune dans cet ordre, cherche parmi ses armes un intercepteur qui la couvre (6.4.4). Si elle en trouve un, elle tire **un** intercepteur sur cette munition, puis passe à la suivante. Elle saute une munition qui a déjà deux intercepteurs en vol ou en attente de tir de son camp (un seul si la doctrine du camp ou de l'unité fixe un coup par cible aérienne, voir le réglage). Pendant le vol, l'intercepteur est guidé sur la position de la munition tant que le camp la voit ; s'il la perd, il vole vers la dernière position connue.
**Valeurs** :

| Grandeur | Valeur |
|---|---|
| Rythme de décision | une fois par seconde |
| Intercepteurs par munition | 2 au plus à la fois, pour tout le camp ; 1 si « Coups par cible » aérien vaut 1 (règle du jeu) |
| Intercepteurs tirés par arme et par décision | 1 |
| Part de la portée employée | 90 % (40 % contre un missile balistique), hypothèses STORM |

**Réglage** : automatique. La liste « Coups par cible » du domaine aérien (6.1.5), quand vous la réglez pour le camp, ou la clé `rounds` de `[[weapon_doctrine]]` pour le camp ou l'unité, fixe aussi la limite d'intercepteurs par munition : « 1 coup(s) » la ramène à un, toute valeur supérieure la laisse à deux. Sur « défaut », elle reste à deux.
**IA** : identique.
**Journal** : Journal des engagements : « {0} tire {1} sur {2} », où {2} vaut « une munition en approche » ; puis « {0} de {1} abat {2} (passage {3} m) » ou « {0} de {1} manque {2} (passage {3} m) », où {0} est l'intercepteur, {1} l'unité qui l'a tiré et {2} la munition visée. Fenêtre Raisonnement de l'unité : « Dernier tir : {0}, il y a {1} s. »
**Limites** : la limite de deux intercepteurs vaut pour tout le camp : deux navires voisins ne tirent pas chacun deux missiles sur la même munition. Elle vaut à chaque instant : quand un intercepteur a manqué, un autre peut partir, s'il en reste le temps.
:::

Seule exception à la limite commune du camp : une batterie sol-air dont le poste de commandement est détruit choisit seule ses cibles (6.4.7) ; elle compte alors ses deux intercepteurs à part, et plusieurs batteries peuvent tirer sur la même munition.

### 6.4.4 Le choix de l'intercepteur : la défense en couches

:::fiche Choix de l'intercepteur
**Déclenchement** : une munition à engager (6.4.3).
**Ce que fait l'unité** : elle ne retient que ses missiles et ses canons, à l'exclusion des leurres, des roquettes, des torpilles et des mitrailleuses de chars. Une arme convient si :
- elle porte contre les avions (portée publiée contre avions non nulle) ;
- la munition est au-delà de sa portée minimale contre avions ;
- la munition est dans le secteur de tir de son affût ;
- son lanceur est prêt (au moins une munition prête et aucun tir déjà en attente) ;
- la distance ne dépasse pas sa limite de tir : pour un missile, 90 % de la plus courte de sa portée publiée et de sa portée cinématique (6.2.2), calculée pour l'altitude de la munition et sa vitesse de rapprochement ; pour un canon, 90 % de sa portée publiée ;
- pour un missile qui demande une conduite de tir (semi-actif ou guidé par commande), un canal de conduite de tir est libre (6.4.7, 6.4.8) ;
- pour un missile à autodirecteur infrarouge, la munition n'est pas trop petite : sa surface au catalogue atteint 0,05 m² (un missile antichar ou une roquette restent en dessous) ; un intercepteur infrarouge d'une unité terrestre, d'au plus 20 km de portée aérienne, accepte dès 0,02 m² une munition lente sans retour (drone d'attaque à hélice) ;
- l'économie des munitions, si elle est active, ne l'écarte pas (fiche suivante).

Parmi les armes qui conviennent, elle prend celle dont la portée publiée contre avions est **la plus longue**.
**Valeurs** : portées, portées minimales, secteurs de tir : données de la base ; 90 % et 40 % : hypothèses STORM ; 0,05 m² et 0,02 m² : règles du jeu.
**Réglage** : automatique.
**IA** : identique.
**Journal** : aucun propre (voir 6.4.3).
**Limites** : l'unité ne garde pas ses missiles à longue portée pour les menaces lointaines : contre une munition proche, elle tire encore son arme la plus longue si elle est prête et au-delà de sa portée minimale. Seule l'économie des munitions, contre les cibles bon marché, retient les missiles coûteux.
:::

:::fiche Économie des munitions
**Déclenchement** : choix de l'intercepteur (ou de l'arme d'un tir automatique) d'une unité pour laquelle la règle est active, face à une **cible bon marché** : une munition lente sans retour (drone d'attaque : moins de 100 m/s en vol et au catalogue), ou un aéronef de la catégorie « drone leurre » de la base (le Gerbera, par exemple).
**Ce que fait l'unité** : elle écarte ses **missiles coûteux** (missiles guidés de plus de 100 kg au lancement, ou de plus de 20 km de portée contre les aéronefs), sauf si la cible est une **menace proche** : à moins de 5 km, en distance oblique, du tireur ou d'une unité vivante qu'un objectif « protéger » de son camp couvre. Ses autres armes restent disponibles : canon, missile léger. Une unité qui n'a que des missiles coûteux attend que la cible devienne une menace proche.
**Valeurs** : 100 kg ; 20 km ; 5 km ; 100 m/s (règle du jeu, hypothèses STORM, sans prix des matériels).
**Réglage** : désactivée par défaut. Fenêtre Doctrine et ROE, partie « Économie des munitions » (camp, puis réglage par unité, qui l'emporte) ; table `[[ammo_economy]]` du scénario (volume 4, 7.9).
**IA** : l'IA ne l'active pas d'elle-même ; un scénario peut l'activer pour son camp.
**Journal** : aucun propre.
**Limites** : vos ordres d'attaque avec une arme choisie ne sont pas concernés ; un ordre « Attaquer » sans arme choisie l'est (volume 1, 8.3.1).
:::

Cette règle produit une défense en couches. Contre une munition lointaine, seul le missile à longue portée convient. Quand son lanceur est occupé (tir en attente), ou quand la munition est passée sous sa portée minimale, le missile à courte portée prend le relais, puis le canon dans les derniers kilomètres.

Exemple : une frégate Horizon emporte, selon la base, 32 Aster 30 (portée 120 km, minimale 3 km), 16 Aster 15 (30 km, minimale 1,7 km), un canon de 76 mm (8 km) et un tourelleau de 20 mm (1,5 km). Un Exocet vu à 31 km reçoit un Aster 30. Le deuxième Exocet de la salve, examiné dans la même seconde, trouve le lanceur d'Aster 30 déjà pris (tir en attente) et reçoit un Aster 15 s'il est à moins de 27 km (90 % de 30 km) et dans sa portée cinématique. Sous 3 km, l'Aster 30 ne peut plus tirer ; sous 1,7 km, l'Aster 15 non plus ; il ne reste que les canons.

### 6.4.5 L'issue d'une interception

:::fiche Interception par missile
**Déclenchement** : un intercepteur missile arrive au plus court passage de la munition qu'il vise.
**Ce que fait l'unité** : la distance de passage combine l'écart géométrique et une erreur de guidage tirée au sort. Cette erreur dépend de l'autodirecteur de l'intercepteur et de la manœuvre de la munition, qui louvoie à 3 g, comparée à la manœuvre dont l'intercepteur dispose encore à son altitude et à sa vitesse. La munition est détruite avec une probabilité exp(−(passage / R)²), R étant le rayon létal de la charge de l'intercepteur.
**Valeurs** :

| Grandeur | Valeur |
|---|---|
| Manœuvre de la munition | 3 g (hypothèse STORM) |
| Erreur propre à l'autodirecteur (écart type par axe) | radar actif 4 m, semi-actif 6 m, infrarouge ou optique 2 m, guidage par commande 8 m (ou déduit de la probabilité de destruction publiée), impact direct 0,7 m (hypothèses STORM) |
| Rayon létal | 4 m × racine cubique de la masse d'explosif en kg (donnée de la base) ; 3 m pour un intercepteur à impact direct |

Tant que l'intercepteur garde au moins 9 g de manœuvre, l'erreur due à la manœuvre de la munition ajoute environ 3,3 m (le quart pour un intercepteur à impact direct). En dessous, elle croît comme le carré de 9 g divisé par la manœuvre restante.
**Réglage** : automatique.
**IA** : identique.
**Journal** : « {0} de {1} abat {2} (passage {3} m) » ou « {0} de {1} manque {2} (passage {3} m) » ; pour le camp dont la munition est détruite : « {0} de {1} abattu en vol ». Un intercepteur qui arrive sur une munition déjà détruite par un autre : « {0} de {1} : cible disparue ».
**Limites** : la munition ne fait pas d'esquive propre : sa manœuvre est résumée par les 3 g. L'intercepteur ne se laisse pas leurrer.
:::

Calcul selon ces règles, pour un passage géométrique nul et un intercepteur qui garde toute sa manœuvre (la probabilité moyenne vaut alors 1 / (1 + 2σ² / R²), σ étant l'erreur totale) :

| Intercepteur (donnée de la base) | Explosif | Rayon létal | Erreur totale | Probabilité de destruction par tir |
|---|---|---|---|---|
| Aster 30 Block 1, radar actif | 23,2 kg | 11,4 m | 7,3 m | environ 0,55 |
| Aster 15, radar actif | 6,2 kg | 7,3 m | 7,3 m | environ 0,33 |
| 9M96 (Redut), semi-actif | 9,9 kg | 8,6 m | 9,3 m | environ 0,30 |
| Intercepteur à impact direct | — | 3 m | 1,5 m | environ 0,66 |

Deux Aster 30 en vol sur le même Exocet le détruisent donc environ huit fois sur dix (1 − 0,45²).

:::fiche Interception par canon
**Déclenchement** : un coup de canon tiré sur une munition arrive à son plus court passage.
**Ce que fait l'unité** : le tir suit le modèle des rafales (erreur de pointage commune, dispersion de chaque coup, manœuvre imprévue de la munition pendant le temps de vol) contre une cible de la taille d'un missile. Le nombre de coups au but est tiré au sort ; chaque coup au but détruit la munition une fois sur trois.
**Valeurs** : surface présentée par la munition 0,5 m² ; manœuvre 3 g ; un coup au but détruit une fois sur trois (hypothèses STORM). Chaque tir sur une munition est un seul coup, au rythme d'un tir par seconde au plus (6.4.3), quelle que soit la cadence publiée du canon.
**Réglage** : automatique.
**IA** : identique.
**Journal** : comme pour un missile.
**Limites** : à 1 km, la dispersion et la manœuvre de la munition dépassent de loin la taille de la cible : un coup isolé n'a qu'une chance très faible de toucher. Dans STORM, les canons de défense rapprochée ajoutent peu à la défense contre les missiles rapides : comptez sur vos missiles. Contre les drones lents, voir la fiche suivante.
:::

:::fiche Canon antiaérien terrestre contre une cible lente et basse
**Déclenchement** : la rafale d'un canon d'une unité terrestre (canon antiaérien automoteur, site de défense, système canon-missile) arrive sur une cible aérienne, drone, leurre, munition rôdeuse ou avion, qui vole à moins de 100 m/s et à moins de 1 000 m.
**Ce que fait l'unité** : la rafale abat la cible avec une chance forfaitaire, au lieu du modèle des rafales : 10 % jusqu'à 1,5 km de distance oblique, puis cette chance multipliée par le carré de 1,5 km divisé par la distance. Il n'y a pas de pénalité de nuit : ces canons pointent au radar ou à la caméra thermique.
**Valeurs** : 10 % jusqu'à 1,5 km ; 2,5 % à 3 km ; seuils de 100 m/s et 1 000 m (règle du jeu, hypothèse STORM : le modèle des rafales ne donne qu'environ 1,4 % par rafale contre ces drones).
**Réglage** : automatique.
**IA** : identique.
**Journal** : comme pour un canon ; les rafales d'un même tireur sur la même cible sont regroupées en une ligne (volume 1, 8.2).
**Limites** : simplification de jeu, qui ne modélise aucun canon réel. Les mitrailleuses des chars gardent leur propre règle ; les cibles rapides ou hautes restent au modèle des rafales.
:::

Le canon antiaérien terrestre revérifie la distance oblique avant chaque rafale. Sa portée efficace en jeu est la plus courte de la portée de la base et de 3 km. Il attend au moins cinq secondes entre deux rafales. Cette limite s’applique aussi aux tirs de ces canons sur des cibles aériennes plus rapides ou plus hautes.

### 6.4.6 Les leurres des navires

:::fiche Paillettes de séduction
**Déclenchement** : un missile à autodirecteur radar a accroché le navire et arrivera dans 30 s ou moins (distance divisée par sa vitesse).
**Ce que fait l'unité** : le navire tire une cartouche de paillettes par cycle de son lance-leurres, tant qu'il en reste et que la menace dure. Le nuage reste là où il a été tiré et s'épanouit en 10 s. Tant qu'il est dans le champ de l'autodirecteur, il peut le séduire : le missile suit alors le nuage tant qu'il le garde dans son champ.
**Valeurs** :

| Grandeur | Valeur |
|---|---|
| Fenêtre de tir | 30 s avant l'impact (hypothèse STORM) |
| Épanouissement | 10 s |
| Durée | 240 s, affaiblissement sur la seconde moitié |
| Puissance | 3 000 m² de surface équivalente radar (valeur absolue, hypothèse STORM) |
| Cycle du lance-leurres | cadence de la base, à défaut 2 s |
| Cartouches | donnée de la base (24 sur une Horizon, une Type 45 ou une Admiral Gorshkov) |

Probabilité qu'une cartouche séduise un missile : S_leurre / (S_leurre + D × S_navire), avec un pouvoir de discrimination D de 3 pour un autodirecteur radar actif, 2 pour un semi-actif (comme pour les avions, 2.5.2). Le tirage est fait une fois pour chaque couple missile-cartouche.
**Réglage** : automatique (il faut que le navire emporte des paillettes).
**IA** : identique.
**Journal** : « {0} largue des paillettes » ; « {0} de {1} détourné par un leurre » ; perte du missile « leurré ».
**Limites** : les paillettes étant une surface absolue, elles protègent mal un grand navire. Une frégate Horizon présente 53 300 m² (donnée de la base) : contre un radar actif, chaque cartouche ne séduit qu'environ 2 fois sur 100 (3 000 / (3 000 + 3 × 53 300)). Contre un autodirecteur infrarouge (NSM, par exemple), les paillettes sont sans effet.
:::

### 6.4.7 Batteries et sites terrestres

Les unités terrestres suivent les mêmes règles que les navires, avec trois différences.

:::fiche Défense d'une batterie sol-air
**Déclenchement** : une munition à engager, à portée d'un lanceur membre d'une batterie.
**Ce que fait l'unité** : les lanceurs, radars et poste de commandement de la batterie combattent ensemble. Les missiles qui demandent une conduite de tir partagent les canaux de la batterie : la somme des canaux de ses membres vivants, tant que l'un d'eux garde un radar air allumé, sinon aucun. Tant que le poste de commandement vit (ou si la batterie n'en a pas), le camp répartit les munitions entre toutes ses unités (deux intercepteurs au plus par munition) ; une fois le poste détruit, chaque batterie choisit seule et compte ses intercepteurs à part.
**Valeurs** : canaux : données de la base ; deux intercepteurs par munition (hypothèse STORM). Contre un missile balistique, tir à 40 % de la portée publiée et de la portée cinématique (hypothèse STORM, voir 7.3.2).
**Réglage** : composition des batteries dans le scénario (volume 4).
**IA** : identique.
**Journal** : comme en 6.4.3.
**Limites** : l'antenne d'une unité terrestre est à 3 m : sans radar plus haut dans le camp (avion de guet, alerte avancée), elle voit tard les missiles de croisière à basse altitude.
:::

Un site (base aérienne, dépôt, usine) n'a pas de défense propre s'il ne porte pas d'arme : il est défendu par les batteries et les véhicules qui l'entourent, qui tirent sur toute munition adverse connue dans leur portée.

### 6.4.8 La saturation

Une défense est saturée quand des munitions arrivent sans qu'aucun intercepteur ne puisse partir contre elles, ou trop tard. Huit règles de simulation en décident :

| Limite | Effet | Origine |
|---|---|---|
| Horizon et détection | une munition non vue n'est pas engagée ; le temps de tir commence à la détection | 6.4.2 |
| Un intercepteur par arme et par seconde | chaque arme de l'unité ne prend qu'une munition par décision ; une unité qui n'a que deux armes antiaériennes engage au plus deux munitions nouvelles par seconde | hypothèse STORM |
| Cadence du lanceur | un lanceur de missiles tire au rythme de la base, à défaut un missile toutes les 2 s (pour tous les missiles d'un même type, quel que soit le nombre de cellules) | donnée de la base, 2 s : hypothèse STORM |
| Deux intercepteurs par munition | le camp ne double jamais au-delà (un seul avec « 1 coup(s) » par cible aérienne) ; une munition manquée près de l'impact ne reçoit pas de troisième chance à temps | hypothèse STORM, règle du jeu |
| Canaux de conduite de tir | un missile semi-actif ou guidé par commande ne part que si un canal est libre, et l'occupe jusqu'à la fin de son vol ; à défaut de donnée, 2 canaux par unité | donnée de la base, 2 : hypothèse STORM |
| Plus proche d'abord | les munitions lointaines attendent que les plus proches soient servies | hypothèse STORM |
| Portée minimale | sous la portée minimale des missiles, seuls les canons tirent | donnée de la base |
| Stock | un intercepteur tiré est consommé ; un lanceur vide ne tire plus | donnée de la base, scénario |

Contre un navire bien défendu, une munition isolée a donc peu de chances de passer. Par défaut, une unité qui tire d'elle-même n'envoie qu'un coup par cible : pour saturer, réglez « Coups par cible » contre la surface à 4 ou plus (6.1.5, fenêtre Doctrine et ROE, rubrique « Emploi des armes »).

Exemple, calculé selon ces règles. Une frégate Admiral Gorshkov ne publie pas de canaux de conduite de tir : elle en a 2 (hypothèse STORM). Ses 9M96 sont semi-actifs : jamais plus de deux à la fois en vol, quel que soit le nombre de missiles qui arrivent. Contre quatre missiles arrivant ensemble, deux attendent leur premier intercepteur qu'un canal se libère, chaque tir ne détruisant sa cible qu'environ trois fois sur dix. Une frégate Horizon, dont les Aster sont à radar actif, n'a pas cette limite : elle peut avoir huit intercepteurs en vol contre la même salve, mais ses deux lanceurs ne tirent chacun qu'un missile toutes les 2 s. Contre une salve de P-800 Oniks, vue à 29 km et à 39 s de l'impact, chaque lanceur ne peut tirer qu'une vingtaine de fois pour toute la salve, les derniers départs trop tard pour intercepter, et jamais plus de deux intercepteurs à la fois sur un même missile.

:::attention
La fenêtre Raisonnement de l'unité signale « Ses {1} canaux de conduite de tir guident déjà des munitions ({0} en vol) : le tir suivant attend qu'un canal se libère. » ou « Ses missiles demandent une conduite de tir (illumination) et aucun canal n'est disponible (radar de conduite éteint ou détruit). » seulement quand des contacts sont à portée de ses armes, et non pour les munitions. Une défense saturée par ses canaux ne le dit donc pas toujours : surveillez le Journal des engagements.
:::

:::conseil
Pour défendre une force navale, multipliez les unités plutôt que les missiles d'une seule : chaque navire apporte ses propres armes, ses propres lanceurs et ses propres canaux, et la limite de deux intercepteurs par munition les répartit entre eux. Placez vos escorteurs entre la menace et l'unité de haute valeur : les munitions sont servies de la plus proche à la plus lointaine.
:::

:::conseil
Pour saturer une défense adverse, faites arriver vos munitions ensemble (heure sur l'objectif, 2.3) plutôt que l'une après l'autre, préférez les missiles rasants (vus tard) et rapides (moins de temps de tir), et visez d'abord les radars de conduite de tir : sans canal, les missiles semi-actifs ne partent plus (3.2, central opérations).
:::

### 6.4.9 Limites

:::fiche Limites de la défense automatique
**Déclenchement** : sans objet.
**Ce que fait l'unité** : sans objet.
**Valeurs** : sans objet.
**Réglage** : sans objet.
**IA** : les mêmes limites s'appliquent à l'IA.
**Journal** : aucun.
**Limites** :
- pas de défense contre les obus, roquettes et mortiers non guidés, ni contre les torpilles ;
- pas d'évaluation du tir : l'unité ne regarde pas si son premier intercepteur a touché avant d'en tirer un second (dans la limite de deux à la fois) ;
- pas de priorité selon la cible de la munition : une munition qui vise un pétrolier est servie comme celle qui vise le porte-avions, dans l'ordre des distances ;
- peu de réglages : vous ne pouvez pas désactiver la défense d'une unité, et la réserve de feu (volume 1, 6.2.4) ne la retient pas ; la doctrine « Coups par cible » aérienne ramène la limite à un intercepteur par munition, et l'économie des munitions (6.4.4) retient les missiles coûteux face aux drones lents.
:::
