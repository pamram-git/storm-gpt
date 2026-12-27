## 7.2 Imagerie et écoute

Le renseignement spatial prend deux formes dans STORM :

- l'**imagerie** (satellites optiques et radar) ne travaille que sur **demande** : vous désignez une zone, STORM choisit le satellite et le passage, la vue est prise, puis le produit vous parvient après un délai ;
- l'**écoute électronique** et la **surveillance océanique** travaillent **d'elles-mêmes** à chaque passage, sans demande.

Dans les deux cas, le résultat est un **produit** : une photographie de la situation à un instant donné, qui vieillit. Ses objets n'entrent pas dans votre image tactique ; ils restent sur la carte et dans la fenêtre Produit spatial.

### 7.2.1 Demander une prise de vue

La demande se fait dans l'onglet **Renseignement** de la fenêtre Espace (**Fenêtres › Espace (satellites)**).

:::fiche Demande de prise de vue
**Déclenchement** : vous, depuis l'onglet Renseignement.
**Ce que fait l'unité** :
1. Choisissez la **priorité** : *Urgent*, *Prioritaire* (choix par défaut) ou *Routine*. Elle fixe le délai du produit et l'ordre de service entre vos demandes.
2. Cliquez **Désigner une zone sur la carte…**, puis cliquez au centre de la zone et tirez pour son rayon ; un clic seul donne 5 km. Échap annule.
3. La demande part aussitôt : STORM la planifie (7.2.2) et affiche le satellite et l'heure prévus.
Une demande en attente peut être **annulée** (bouton Annuler de sa ligne) ; les autres demandes du camp sont alors replanifiées.
**Valeurs** :
- rayon de 0,5 à 50 km (comme le moteur), 5 km pour un clic seul ; l'IA demande 10 km ;
- délai du produit après la prise de vue : 15 min (urgent), 1 h (prioritaire), 4 h (routine) (hypothèses STORM) ;
- première prise de vue possible 2 min après la demande, le temps que le plan monte au satellite ;
- durée de vie d'une demande : 24 h (hypothèses STORM).
**Réglage** : onglet Renseignement de la fenêtre Espace. **Options › Réalisme › Délai des produits spatiaux** : « selon la priorité » (par défaut) ou « aucun » (le produit arrive dès la prise de vue, quelle que soit la priorité ; réglage pris à la prochaine simulation).
**IA** : l'IA fait ses propres demandes, en priorité « Prioritaire » et sur 10 km de rayon (7.6.3).
**Journal** :
- « Demande de prise de vue n° {0} envoyée » ;
- « Demande refusée : le camp n'a pas de satellite d'imagerie » ;
- dans la liste des demandes : « Prévue : {0} à {1} UTC », suivi de « (nuit, infrarouge) » pour une vue de nuit ; « En attente d'un satellite libre » ; « Refusée : aucun satellite ne voit la zone sous 24 h » ; « Abandonnée : pas servie en 24 h » ; « Annulée » ; « Produit n° {0} reçu : cliquez pour l'ouvrir ».
**Limites** : la zone est un cercle ; on ne peut pas demander une bande ou un itinéraire. On ne choisit pas le satellite : STORM prend le premier qui convient.
:::

### 7.2.2 Planification et quotas

:::fiche Planification des prises de vue
**Déclenchement** : chaque fois qu'une demande du camp est créée ou annulée, et chaque fois qu'une prise de vue est perdue (nuages, laser, brouillage).
**Ce que fait l'unité** : STORM reprend **toutes** les demandes en attente du camp, les classe par priorité puis par ancienneté, et donne à chacune, dans cet ordre, le **premier passage** d'un satellite d'imagerie du camp qui :
- monte assez haut au-dessus du centre de la zone : **45°** pour un satellite optique, **35°** pour un satellite radar ;
- a encore une **vue libre** sur ce passage ;
- de nuit, pour un satellite optique, possède une **voie infrarouge**.
La vue est prise au **point culminant** du passage. Une demande urgente faite après une demande de routine peut donc lui prendre la dernière vue d'un passage : la demande de routine glisse au passage suivant.
Si aucun satellite du camp ne peut voir la zone avant la fin de la vie de la demande, celle-ci est **refusée** aussitôt. Si des passages existent mais que toutes leurs vues sont prises, elle reste **en attente d'un satellite libre**, puis est abandonnée au bout de 24 h.
**Valeurs** : **3 vues par passage** pour un satellite optique (un satellite agile pointe trois scènes), **2 vues** pour un satellite radar ; élévations minimales de 45° (optique, soit environ 40° de dépointage à 500-800 km d'altitude) et 35° (radar) (hypothèses STORM). La nuit commence quand le soleil passe sous l'horizon au centre de la zone.
**Réglage** : priorité de la demande.
**IA** : les demandes de l'IA sont planifiées selon les mêmes règles, avec ses propres satellites.
**Journal** : « Demande de prise de vue {0} refusée : aucun satellite du camp ne voit la zone sous 24 h » ; « Demande de prise de vue {0} abandonnée : pas servie en 24 h ».
**Limites** : le quota est compté par révolution du satellite ; il ne dépend ni de la distance entre les scènes ni du temps de bascule du satellite. Un satellite radar n'est pas gêné par la nuit, un satellite optique sans voie infrarouge ne sert que de jour.
:::

:::conseil
Avec un seul satellite optique et beaucoup de demandes, les quotas se remplissent vite. Groupez vos objectifs : une seule zone de 15 km couvrant trois positions voisines consomme une vue, trois zones de 5 km en consomment trois. Mais la scène ne dépasse jamais la fauchée du satellite (7.2.3).
:::

### 7.2.3 La prise de vue

:::fiche Prise de vue
**Déclenchement** : l'heure prévue d'une demande est atteinte (contrôle toutes les 10 s).
**Ce que fait l'unité** : le satellite regarde la scène, dans cet ordre :
1. **Nuages** : si la couverture nuageuse au centre de la zone dépasse la moitié du ciel, une vue optique est gâchée, voie infrarouge comprise. La demande repart au passage suivant (7.2.2). Le radar n'est jamais gêné.
2. **Contre-espace** : un laser d'éblouissement ou un brouilleur adverse peut faire perdre la vue (7.5). La demande repart au passage suivant.
3. **Stations sol** : si le camp n'a plus aucune station sol en état, la vue est prise mais perdue ; la demande est close.
4. Sinon, la vue est prise : la **scène** est le cercle demandé, réduit au besoin à la demi-fauchée du satellite ; la **résolution** est celle du satellite de jour, ou celle de sa voie infrarouge de nuit.
**Valeurs** : seuil de nuages : plus de 50 % (hypothèse STORM) ; résolution de jour et de nuit, fauchée : données de la base. Par exemple, d'après la base, un satellite CSO voit à 0,35 m de jour et à 2,2 m de nuit par sa voie infrarouge.
**Réglage** : automatique.
**IA** : mêmes règles.
**Journal** :
- « Prise de vue de {0} faite (demande {1}) : produit n° {2} attendu à {3} UTC » ;
- « Prise de vue de {0} gâchée par les nuages (demande {1}) : nouvelle tentative au prochain passage » ; la ligne de la demande compte « {0} prise(s) de vue gâchée(s) par les nuages » ;
- « Prise de vue de {0} perdue : plus aucune station sol pour la recevoir (demande {1}) ».
**Limites** : les nuages sont lus au seul centre de la zone et à l'instant de la prise de vue. Pas de brume, de fumée ni d'angle solaire : de jour, l'éclairage est toujours bon.
:::

:::attention
Une zone demandée plus grande que la demi-fauchée du satellite n'est vue qu'en son centre. La fenêtre Produit spatial l'indique : « rayon couvert {0} km (demandé {1} km) ».
:::

### 7.2.4 Ce que montre l'image

L'image ne montre que les unités **des autres camps** présentes dans la scène à l'instant de la prise de vue : unités terrestres, navires en surface et **aéronefs au sol**. Un avion en vol ou un sous-marin en plongée n'y figure jamais.

Chaque objet est lu selon le nombre de pixels qui couvrent sa **dimension critique** : 3,5 m pour un véhicule, 10 m pour un navire ou un aéronef au sol. Le nombre de pixels est cette dimension divisée par la résolution ; une image radar se lit comme une image optique **1,5 fois plus grossière**.

| Pixels sur la dimension critique | Niveau | Ce qui s'affiche |
|---|---|---|
| moins de 1 | non vu | rien |
| 1 à moins de 3 | **repéré** | un objet (véhicule, navire, aéronef au sol) |
| 3 à moins de 7 | **reconnu** | son genre (char, camion, navire…) |
| 7 et plus | **identifié** | son type exact |

Ces seuils sont calés sur l'échelle civile d'interprétabilité des images (NIIRS) : un véhicule est repéré à partir d'environ 3,5 m de résolution, un char se distingue d'un camion vers 1,2 m, son type est identifié vers 0,5 m (hypothèses STORM).

| Résolution nécessaire | Véhicule (optique) | Véhicule (radar) | Navire, aéronef au sol (optique) | Navire, aéronef au sol (radar) |
|---|---|---|---|---|
| repérer | 3,5 m | 2,3 m | 10 m | 6,7 m |
| reconnaître | 1,17 m | 0,78 m | 3,3 m | 2,2 m |
| identifier | 0,5 m | 0,33 m | 1,43 m | 0,95 m |

:::fiche Lecture de l'image
**Déclenchement** : une prise de vue réussie.
**Ce que fait l'unité** : pour chaque unité adverse dans la scène :
1. calcul du niveau selon les pixels (tableau ci-dessus) ;
2. sur une image **radar**, un objet **en mouvement** (plus de 1 m/s) n'est que repéré, quelle que soit la résolution : son écho est étalé ;
3. un véhicule **sous les arbres** échappe à l'image avec une chance de 80 % en optique de jour, de 50 % en infrarouge de nuit et au radar ;
4. la position est donnée avec une erreur égale à 5 m plus 20 fois la résolution (rayon à environ deux écarts-types).
**Valeurs** : dimensions critiques 3,5 m et 10 m ; seuils 1, 3 et 7 pixels ; facteur radar 1,5 ; seuil de mouvement 1 m/s ; chances de masquage 80 % et 50 % ; erreur de 5 m + 20 × résolution, soit environ 12 m pour une résolution de 0,35 m et 65 m pour 3 m (hypothèses STORM). Le couvert forestier vient de l'occupation du sol installée avec les données du théâtre.
**Réglage** : automatique.
**IA** : l'IA lit ses produits comme vous (7.6.4).
**Journal** : la fenêtre Produit spatial résume « {0} repéré(s), {1} reconnu(s), {2} identifié(s) » et liste chaque objet (niveau, position, erreur, « en mouvement »).
**Limites** : pas de leurre, pas de camouflage ni de filet, pas de distinction entre un véhicule et sa remorque ; une unité est un seul objet, quelle que soit sa taille réelle. Les bâtiments et installations ne sont pas analysés comme tels.
:::

### 7.2.5 Le produit

Le produit arrive après son délai (7.2.1), allongé de 2 h si une partie des stations sol du camp est hors service (7.5) ou si une opération cyber adverse vise ses produits spatiaux.

- Le journal l'annonce : « Produit spatial n° {0} reçu ({1}) : {2} objet(s) repéré(s) ».
- Sur la carte, la scène est un **cercle couleur sable** et les objets des **points** : cyan pour un objet repéré, ambre reconnu, rouge identifié. Les demandes en attente sont des cercles en tirets, couleur sable.
- Un clic sur un objet, ou sur la ligne du produit dans l'onglet Renseignement, ouvre la fenêtre **Produit spatial** : capteur, heure de prise de vue, scène (rayon couvert et demandé), résolution, élévation du satellite, couverture nuageuse, résultat, liste des objets et une **image composée** de la scène.

L'image composée est fabriquée par STORM à partir des données de la carte, floutée à la résolution de la prise de vue : grise et granuleuse pour un radar, objets « chauds » en blanc pour l'infrarouge de nuit. Elle suit la saison et la neige du moment (champs labourés en automne, nus en hiver, sol blanc par temps de neige). C'est une illustration : seule la liste des objets fait foi.

:::attention
Un produit routine de 4 h montre où l'ennemi **était** il y a 4 h. Regardez toujours l'heure de prise de vue, pas l'heure de réception, et comptez avec la vitesse de ce que vous cherchez.
:::

### 7.2.6 L'écoute électronique

Les satellites d'écoute électronique (CERES ou Lotos-S1 dans la base, par exemple) n'ont besoin d'aucune demande.

:::fiche Écoute électronique par satellite
**Déclenchement** : le **milieu** de chaque passage au-dessus du théâtre d'un satellite d'écoute (ou de surveillance océanique, 7.2.7) de votre camp.
**Ce que fait l'unité** : à cet instant, le satellite écoute toutes les unités des autres camps qui le voient à plus de **5°** au-dessus de leur horizon et qui **émettent** :
- radars allumés et brouilleurs de radars allumés ;
- radios et liaisons de données tactiques en émission, hors silence radio (les liaisons filaires ne rayonnent pas ; les radios discrètes, à faible probabilité d'interception, sont fortement atténuées) ;
- brouilleurs de communications, brouilleurs GNSS et brouilleurs de liaisons satellite allumés (pour ces derniers, faute de donnée publiée, STORM prend 1 kW rayonnés en bande X, hypothèse STORM).
Pour chaque unité, STORM fait le bilan de liaison de son émetteur le plus fort : puissance, gain d'antenne, fréquence, distance au satellite. Un radar concentre son lobe principal jusqu'à 30° au-dessus de l'horizon : un satellite plus haut dans son ciel n'entend que ses **lobes secondaires**, 25 dB plus faibles ; un satellite hors du secteur balayé par le radar perd encore 30 dB.
L'émetteur est entendu avec une chance qui croît de 0 à 1 quand le signal passe de 3 dB sous le seuil du récepteur à 3 dB au-dessus. Il est alors localisé à **10 km** près au seuil, plus finement quand le signal est fort, **1 km** au mieux.
Un émetteur de type radar est **reconnu** : le genre de plateforme qui le porte s'affiche (« radar (…) »). Une radio est seulement **repérée** (« émetteur radio »).
**Valeurs** : récepteur de 20 dBi au-dessus de 500 MHz, 6 dBi en dessous ; sensibilité de −100 dBm ; élévation minimale de 5° ; lobes secondaires à −25 dB au-dessus de 30° ; −30 dB hors secteur ; localisation de 10 km à 1 km, divisée par la racine du rapport signal sur seuil (estimations : les récepteurs de ces satellites ne sont pas publiés). Produit livré au délai « prioritaire » (1 h), ou aussitôt avec l'option « aucun ».
**Réglage** : automatique.
**IA** : l'IA a ses propres satellites d'écoute ; elle se tait pendant vos passages connus (7.6.2).
**Journal** : « Écoute électronique de {0} : {1} émetteur(s) localisé(s) ». La fenêtre Produit spatial donne la « portée d'écoute {0} km » (le rayon au sol où le satellite est à plus de 5°) et « position des émetteurs à {0} km près au plus ».
**Limites** : l'écoute est **instantanée**, au milieu du passage : un radar éteint à cet instant échappe au satellite, même allumé juste avant ou juste après. Pas d'analyse de trafic ni de contenu des communications. Les passages comptés sont ceux au-dessus du point de référence du théâtre. Un produit est créé à chaque passage, même vide.
:::

:::conseil
Couper ses radars et passer en silence radio pendant un passage d'écoute adverse connu, c'est lui échapper. Gardez allumés seulement les radars de défense aérienne dont vous ne pouvez pas vous passer : un radar puissant reste audible par ses lobes secondaires.
:::

### 7.2.7 La surveillance océanique

Le satellite de surveillance océanique (Pion-NKS dans la base, par exemple) écoute comme un satellite d'écoute électronique et cherche en plus les navires au radar.

:::fiche Surveillance océanique par satellite
**Déclenchement** : le milieu de chaque passage au-dessus du théâtre d'un satellite de surveillance océanique de votre camp.
**Ce que fait l'unité** :
1. une écoute électronique, exactement comme en 7.2.6, avec son propre produit ;
2. une recherche radar des **navires en surface** des autres camps situés à moins de **250 km** de la trace au sol du satellite pendant le passage (bande de 500 km de large), de jour comme de nuit et par tout temps. Chaque navire est trouvé avec une chance qui croît avec sa **surface équivalente radar** moyenne : nulle jusqu'à 1 m², une chance sur deux à 10 m², certaine à partir de 100 m². Il est localisé à **1 km** près et seulement repéré.
**Valeurs** : bande de 500 km ; chances selon la surface équivalente radar (10 m² si la base n'en donne pas) ; erreur de 1 km (hypothèses STORM). Délai « prioritaire » (1 h).
**Réglage** : automatique.
**IA** : mêmes règles pour les satellites de l'IA.
**Journal** : « Surveillance océanique de {0} : {1} navire(s) repéré(s) au radar » ; la fenêtre Produit spatial donne « bande de {0} km le long de la trace du satellite » et « navires localisés à {0} m près ».
**Limites** : le produit radar n'est créé que si au moins un navire a été trouvé. Le navire n'est jamais reconnu ni identifié par ce radar. Les sous-marins en plongée ne sont pas vus.
:::

:::conseil
Contre la surveillance océanique, la taille compte : un grand bâtiment est presque toujours repéré, une vedette souvent manquée. Un groupe naval qui veut rester discret doit aussi se taire (radars, liaisons de données), car l'écoute du même satellite l'entendrait.
:::

### 7.2.8 Limites

:::fiche Limites de l'imagerie et de l'écoute
**Déclenchement** : sans objet.
**Ce que fait l'unité** : sans objet.
**Valeurs** : sans objet.
**Réglage** : sans objet.
**IA** : mêmes limites.
**Journal** : aucun.
**Limites** :
- les produits n'entrent pas dans l'image tactique : on ne peut pas y accrocher une piste ni la suivre ;
- pas d'analyse d'images au fil du temps (détection de changements entre deux produits) ;
- pas de satellite commercial à la demande en dehors des systèmes donnés aux camps ;
- l'écoute ne localise que des unités qui émettent ; elle ne voit rien d'une unité silencieuse ;
- pas de vidéo spatiale ni de suivi continu d'une cible.
:::
