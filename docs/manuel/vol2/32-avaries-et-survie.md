## 3.2 Avaries et survie des bâtiments

Un navire de STORM ne se résume pas à une jauge de points de vie. Il est découpé en compartiments ; un coup au but endommage une partie de la coque et les systèmes qui s'y trouvent, peut allumer un incendie ou ouvrir une voie d'eau, et l'équipage lutte ensuite contre le feu et l'eau. Le bâtiment peut rester à flot mais hors de combat, ou couler des minutes après le coup.

Ce modèle s'applique aux navires de surface et aux sous-marins. Les véhicules terrestres et les installations ont leurs propres règles (autres chapitres).

### 3.2.1 Points de dommage et compartiments

**Points de dommage.** Chaque bâtiment a une capacité d'encaisser, ses points de dommage, fondée sur la loi de Beall (estimation à partir du déplacement, donnée de la base). Sans valeur dans la base : 500 points pour un navire de surface, 400 pour un sous-marin (hypothèses STORM). Une arme apporte ses propres points de dommage, réduits si elle explose à distance (mines, éclats).

**Tranches et zones.** La coque est coupée en quatre tranches dans sa longueur, chacune au-dessus et au-dessous de la flottaison, soit huit zones :

| Tranche | Part du volume et des points de dommage | Ce qui s'y trouve |
|---|---|---|
| Avant | 20 % | sonar de coque ou d'étrave (bas), radars secondaires et lanceurs tournés vers l'avant (haut) |
| Centre | 30 % | premier radar, central opérations, lanceurs à secteur de tir circulaire ou symétrique (haut) |
| Machines | 30 % | propulsion et production d'énergie (bas) |
| Arrière | 20 % | antennes remorquées ou à immersion variable (bas), radars et lanceurs tournés vers l'arrière (haut) |

Les radars sont répartis dans l'ordre : le premier au centre, le deuxième à l'avant, le troisième à l'arrière, puis de nouveau au centre. Un lanceur est placé dans la tranche avant, centrale ou arrière selon le côté qu'il couvre le plus (d'après ses secteurs de tir publiés).

**L'énergie** (production électrique) est un système particulier : ses câbles courent le long des tranches centrale et machines, en haut comme en bas. Un coup dans l'une de ces quatre zones peut donc priver le navire d'énergie, comme le HMS Sheffield qui perdit énergie et collecteur d'incendie sur un seul coup au milieu.

### 3.2.2 Où le coup porte

La tranche touchée dépend du relèvement de l'arme vu du navire :
- arme arrivant à moins de 35° de l'étrave : tranche avant ;
- à moins de 35° de la poupe : tranche arrière ;
- par le travers : tirage au hasard, 15 % avant, 35 % centre, 35 % machines, 15 % arrière.

Le niveau (au-dessus ou au-dessous de la flottaison) : torpilles et mines frappent sous la flottaison ; un sous-marin est toujours touché « en bas » ; un missile frappe bas une fois sur trois environ (30 %), sinon haut.

### 3.2.3 Effets d'un coup au but

:::fiche Coup au but sur un bâtiment
**Déclenchement** : impact d'une arme (missile, obus, bombe, torpille, mine) sur un navire ou un sous-marin.
**Ce que fait le moteur** :
1. Les points de dommage sont retirés au bâtiment et à la tranche touchée, au plus la part de cette tranche : au-delà, le souffle se perd hors de la coque.
2. La **gravité** du coup est le rapport entre ces points et la part de la tranche. Chaque système de la zone, et dans une moindre mesure des zones voisines, peut être mis hors service ou détruit selon cette gravité.
3. Au-dessus de la flottaison, le coup peut allumer un **incendie** ; au-dessous, il ouvre une **voie d'eau**.
4. Un coup grave peut percer les **cloisons étanches** de la tranche, vers l'avant et vers l'arrière.
5. Une torpille ou une mine qui explose sous la quille avec assez de charge **brise la poutre** du navire.
6. Une tranche qui a perdu toute sa part est **détruite** : tous ses systèmes sont détruits et sa partie basse s'envahit (vite si le coup a porté sous la flottaison, lentement au-dessus).

**Valeurs** (hypothèses STORM, calées sur six cas historiques : USS Stark, USS Samuel B. Roberts, INS Eilat, HMS Sheffield, Moskva, General Belgrano ; chacun finit comme dans les faits dans 70 % des tirages au moins) :

| Effet | Règle |
|---|---|
| Points retirés | ceux de l'arme, au plus la part de la tranche touchée |
| Poids du coup sur un système | 1 dans sa zone ; 0,4 dans la zone voisine (même tranche autre niveau, ou même niveau tranche voisine) ; 0,2 en diagonale |
| Système mis hors service | probabilité 2,5 × gravité × poids (au plus 1) |
| Système détruit | probabilité gravité × poids (au plus 1) |
| Incendie (coup en haut) | probabilité 0,2 + 1,2 × gravité (au plus 95 %), intensité initiale 0,2 + gravité |
| Voie d'eau (coup en bas) | débit + 0,6 × gravité par minute (torpille, mine) ; + 0,15 × gravité (missile frappant bas) |
| Cloisons percées | si gravité > 0,3, chaque cloison de la tranche avec une probabilité égale à la gravité |
| Poutre brisée | torpille ou mine sous la quille dont les dommages atteignent 25 % des points du bâtiment |
| Effet de la poutre brisée | voie d'eau de 1,5 par minute dans la partie basse de la tranche touchée, cloisons de la tranche percées (l'eau gagne les tranches voisines par les cloisons), réserve de flottabilité réduite |

**Réglage** : automatique.
**IA** : mêmes règles pour les deux camps.
**Journal** : « {0} : {1} hors service » ou « {0} : {1} détruit » pour chaque système touché de vos unités.
**Limites** : le chavirement n'est pas modélisé ; la gîte et l'assiette non plus. Pas de distinction entre types de charge (perforante ou de souffle) au-delà de leurs points de dommage.
:::

**Effets d'un système perdu.**

| Système | Hors service | Détruit |
|---|---|---|
| Capteur | éteint jusqu'à réparation | éteint définitivement |
| Lanceur | ne tire plus jusqu'à réparation | vidé (munitions prêtes et réserve perdues) |
| Propulsion | vitesse maximale divisée par deux | vitesse maximale nulle |
| Central opérations | — | plus aucun canal de conduite de tir |
| Énergie | radars et sonars actifs éteints, lutte contre les avaries à moitié efficace | idem, définitivement |

Un système hors service revient au bout de **10 minutes**, à condition que le bâtiment ait conservé plus de 30 % de ses points de dommage et que sa zone ne soit plus en feu. Les capteurs passifs restent en service sans énergie ; les radars et sonars actifs ne se rallument qu'avec elle.

### 3.2.4 Incendies

:::fiche Lutte contre l'incendie
**Déclenchement** : une zone haute en feu.
**Ce que fait l'équipage** : il attaque tous les feux, son effort partagé entre eux, selon sa capacité et la qualité de la lutte contre les avaries de sa marine (3.2.5 bis). Chaque seconde, un feu grandit de 0,2 % de son intensité (plus un petit terme constant) et recule de l'effort de l'équipage. Un feu de plus de la moitié de son intensité peut se propager à une zone haute voisine. Un feu ronge les points de dommage du bâtiment et peut mettre hors service les systèmes de sa zone.
**Valeurs** (hypothèses STORM) :

| Grandeur | Valeur |
|---|---|
| Croissance | 0,2 % de l'intensité par seconde + 0,0005 |
| Effort d'extinction | 0,6 % par seconde × capacité de l'équipage, partagé entre les feux |
| Capacité de l'équipage | part des points de dommage restants × qualité de la lutte contre les avaries ; divisée par deux sans énergie |
| Propagation (feu > 0,5) | 0,05 % × intensité par seconde vers une zone haute voisine (nouveau feu à 0,2) |
| Dommages | 0,008 % des points du bâtiment par seconde pour une zone entièrement en feu |
| Panne d'un système dans le feu | 0,1 % × intensité par seconde |

**Réglage** : automatique.
**IA** : identique.
**Journal** : les pannes causées par le feu apparaissent comme les autres (« {0} : {1} hors service »).
**Limites** : pas de soute à munitions qui explose ; pas d'évacuation de zone ; pas de renfort d'équipage venu d'un autre bâtiment.
:::

:::conseil
**Ce qu'il faut retenir.** Un bâtiment intact éteint un feu modéré en une à deux minutes. Un bâtiment qui a perdu la moitié de ses points **et** son énergie n'a plus qu'un quart de sa capacité : un feu d'intensité moyenne s'y entretient, puis se propage. Une zone entièrement en feu coûte environ 0,5 % des points du navire par minute, et un feu qui n'est pas maîtrisé gagne une zone voisine en une demi-heure environ : un incendie généralisé détruit un bâtiment en quelques heures. Un bâtiment dont une zone brûle à plus de la moitié de son intensité est hors de combat. Protéger l'énergie, c'est protéger la lutte contre les avaries.
:::

### 3.2.5 Voies d'eau et flottabilité

:::fiche Voies d'eau, envahissement et naufrage
**Déclenchement** : une zone avec une voie d'eau ouverte.
**Ce que fait le moteur et l'équipage** : l'eau remplit la zone au débit de la voie d'eau (part de la zone par minute) ; l'équipage étanche progressivement la brèche. L'eau passe dans la partie basse de la tranche voisine par une cloison percée, et dans la partie haute d'une tranche dont le bas est plein quand l'envahissement est déjà sérieux. Une zone pleine (95 %) noie ses systèmes.
**Valeurs** (hypothèses STORM) :

| Grandeur | Valeur |
|---|---|
| Remplissage | débit de la voie d'eau ÷ 60 par seconde |
| Étanchement | débit réduit de 0,0005 × capacité de l'équipage par seconde (0,03 par minute à pleine capacité) |
| Passage par une cloison percée | 0,05 % de la différence de niveau par seconde, dès qu'un côté dépasse 30 %, multiplié par 1 − 2 × capacité de l'équipage (étaiement des cloisons : nul à partir d'une demi-capacité) |
| Montée dans la partie haute | 3 % par minute si le bas est plein et que la poutre est brisée ou l'envahissement total dépasse 25 % |
| Tranche détruite | voie d'eau d'au moins 1 par minute dans sa partie basse si le coup a porté sous la flottaison, 0,02 par minute au-dessus |
| Envahissement total | somme sur les tranches : part du volume × (80 % niveau bas + 20 % niveau haut) |
| Naufrage | envahissement ≥ 50 % (40 % avec la poutre brisée), ou 1,5 fois les points de dommage perdus |

**Réglage** : automatique.
**IA** : identique.
**Journal** : « {0} coule » au naufrage. La fiche affiche « envahissement {0} % ».
**Limites** : l'envahissement ne fait pas gîter ni chavirer ; pas de contre-envahissement ni de remorquage ; un sous-marin envahi ne remonte pas en urgence et n'a pas d'immersion d'écrasement (3.4).
:::

**Vitesse d'un bâtiment envahi.** La vitesse maximale est multipliée par la part de réserve de flottabilité qui reste. Un navire qui a consommé 60 % de sa réserve ne file plus qu'à 40 % de sa vitesse maximale (après l'effet éventuel d'une propulsion endommagée).

:::conseil
**Exemple : une mine sous une frégate.** Une mine de fond de 1 120 kg (MDM-1, donnée de la base) qui se déclenche sous une frégate de 130 m à la limite de sa portée d'action délivre un peu plus de la moitié de ses dommages (3.5). Si ces dommages atteignent un quart des points de la frégate, la poutre se brise : la tranche touchée s'envahit à 1,5 par minute ou plus, ses cloisons cèdent, l'eau gagne les tranches voisines tant que l'équipage ne les étaie pas, et la réserve de flottabilité tombe à 40 % du volume. Sans brèche majeure, le même coup laisse la frégate à flot mais ralentie, et l'équipage a le temps d'étancher.
:::

### 3.2.5 bis Qualité de la lutte contre les avaries

L'efficacité de l'équipage contre le feu et l'eau (extinction, étanchement, étaiement des cloisons) est multipliée par la **qualité de la lutte contre les avaries** du bâtiment, donnée de la base : celle de sa classe quand une source la décrit, sinon celle de sa marine (pays de l'unité), 1 par défaut. Les valeurs sont des estimations (classe E) tirées de cas documentés :

| Marine | Qualité | Cas de référence |
|---|---|---|
| États-Unis | 1,5 | USS Stark (1987) et USS Samuel B. Roberts (1988), sauvés par leur équipage |
| Russie | 0,7 | croiseur Moskva (2022), perdu après deux missiles |
| autres | 1 | — |

### 3.2.6 Hors de combat

Un bâtiment est **hors de combat** dès que l'une de ces conditions est remplie :
- sa propulsion est détruite ;
- il n'a plus d'énergie ;
- il a perdu la moitié de ses points de dommage ;
- il a consommé 80 % de sa réserve de flottabilité ;
- une de ses zones brûle à la moitié de son intensité ou plus.

Il reste une cible et peut encore tirer avec ce qui lui reste, mais il ne peut plus remplir sa mission. Un pont d'envol est fermé dès que le bâtiment a perdu la moitié de ses points (3.6).

Un **drone de surface** est considéré comme perdu (« coule ») dès que son système de contrôle ou sa propulsion est détruit : à la dérive ou sans liaison, il ne peut plus atteindre sa cible.

### 3.2.7 Ce que vous voyez sur la fiche

Le bloc **« État »** de la fiche d'unité montre :
- une barre d'intégrité (« intégrité {0} % ») dont la couleur passe du vert au rouge ;
- les incendies (« incendie ({0} zone) », « incendie ({0} zones) ») et l'envahissement (« envahissement {0} % ») ;
- le schéma **« Compartiments »**, qui dessine la silhouette du bâtiment (avec son îlot, ses mâts, son pont d'envol ou son kiosque) et colore les huit zones : touché, incendie, envahi (avec le niveau de l'eau), détruit (hachures). Les cloisons percées sont en pointillé (« cloison percée »), la poutre brisée par un trait en zigzag (« poutre brisée »). Les noms des tranches sont écrits dessous : avant, centre, machines, arrière. La légende ne montre que les états présents. En tête du schéma : « hors de combat » le cas échéant. Pour un sous-marin en plongée, la surface est dessinée au-dessus du kiosque avec « en plongée · {immersion} » ;
- la liste des systèmes par groupe (Propulsion, Capteurs, Armes, Commandement), chacun « en état », « hors service » ou « détruit ».

La fenêtre « À traiter » liste vos unités avariées (« avarie · {0} de dégâts »), et un arrêt automatique peut être réglé sur « dommages graves (plus de la moitié) ».

### 3.2.8 Dégâts constatés sur un ennemi

Vous ne voyez jamais l'état réel d'un bâtiment ennemi. La fiche d'un contact identifié affiche un bloc **« Dégâts constatés »** construit seulement à partir de ce que vos propres armes et vos propres mines ont produit :

| Niveau | Texte | Quand |
|---|---|---|
| aucun | « aucun dégât constaté » | ni vos munitions ni vos mines ne l'ont touché |
| touché | « touché, effet inconnu » | une de vos munitions l'a atteint, ou une de vos mines a explosé sous lui |
| endommagé | « endommagé » | vos coups ont produit un dommage visible ou mis un système hors service |
| détruit | « détruit » | coulé ou détruit après vos coups |

Les systèmes que vos coups ont touchés sont listés (« touché » ou « détruit »). Une note rappelle : « Ce que votre camp a pu constater des coups de ses propres armes ; l'état réel de l'unité n'est pas connu. » Le « Bilan des pertes » suit la même règle ; seul le débriefing montre la vérité de l'arbitre.

:::attention
Une mine de votre camp qui explose sous un navire ennemi compte comme un coup de vos armes : le navire passe à « touché, effet inconnu », puis à « endommagé » ou « détruit » selon les effets constatés, comme pour une munition. L'explosion est journalisée si vous suiviez ce navire (« Une mine explose sous {0} ({1} m) »).
:::

### 3.2.9 Limites

- Pas de chavirement, de gîte, d'assiette ni de stabilité dynamique.
- Pas de soutes qui explosent, pas d'effet propre des carburants.
- Les coefficients d'incendie, de voie d'eau, de cloisons et de poutre sont des hypothèses STORM calées sur six cas historiques ; ils n'ont pas de source directe. La qualité de la lutte contre les avaries vaut pour toute une marine, quelle que soit l'époque, sauf valeur propre à une classe.
- La répartition des systèmes dans les tranches suit une règle générale par type, pas les plans réels de chaque classe.
- Un sous-marin avarié ne remonte pas en urgence et ne se pose pas sur le fond ; il coule par perte de flottabilité comme un navire de surface.
