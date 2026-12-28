## 4.7 Transport de troupes et infanterie à pied

Une unité terrestre peut être **portée** par une autre : une équipe ou une section d'infanterie dans son véhicule de transport, un véhicule dans la soute d'un avion ou sur le pont d'un navire amphibie, une équipe dans un hélicoptère. Le principe est simple et sans micro-gestion : on embarque, le porteur se déplace, on dépose. L'unité portée garde son identité (dégâts, munitions, réglages) et reparaît sur la carte quand elle est déposée.

L'infanterie elle-même n'est jamais simulée fantassin par fantassin : l'unité de la carte est l'**équipe** ou la **section**. Une fois à terre, elle marche, à une vitesse et selon un terrain qui lui sont propres (4.7.6).

### 4.7.1 Ce que peut porter une unité

:::fiche Capacité d'un porteur et place d'une unité
**Déclenchement** : à chaque ordre d'embarquement, et au chargement d'un scénario qui place des unités à bord.
**Ce que fait l'unité** : le porteur accepte l'unité si elle tient à côté de celles qu'il porte déjà. Trois limites, chacune vérifiée pour elle-même : le nombre de **personnes**, la **masse utile** et le nombre de **véhicules**. Une équipe ou une section compte ses personnes, à 100 kg chacune ; elle demande des places de personnes, et la masse utile si le porteur en a une. Un véhicule compte **une place de véhicule** et sa masse au combat, son équipage compris ; il demande une place de véhicule si le porteur en publie, sinon une masse utile suffisante. Seules les unités terrestres peuvent être portées ; tout porteur dont la base publie une capacité (véhicule, hélicoptère, avion, navire) peut porter.
**Valeurs** :

| Grandeur | Origine |
|---|---|
| Personnes transportées, masse utile, nombre de véhicules du porteur | donnée de la base |
| Effectif d'une équipe ou d'une section | donnée de la base ; à défaut 4 personnes (équipe) ou 8 (section), hypothèse STORM |
| Masse d'une personne avec son équipement | 100 kg, hypothèse STORM |
| Masse d'un véhicule | donnée de la base (comptée nulle si elle manque) |

**Réglage** : automatique ; la fiche d'unité du porteur affiche la place occupée sur la capacité.
**IA** : identique.
**Journal** : aucun.
**Limites** : un véhicule de transport de troupes ne porte que des personnes : il n'emporte pas de véhicule. Pas de volume de soute, de répartition des charges ni de centrage. La capacité est vérifiée pour les passagers directs : un véhicule chargé qui embarque sur un navire compte pour une place de véhicule et sa propre masse, sans ses passagers.
:::

### 4.7.2 Embarquer

:::fiche Embarquement
**Déclenchement** : ordre « Embarquer la sélection » (volume 1, 12.8.1), ou unité placée à bord au départ par le scénario.
**Ce que fait l'unité** : l'ordre est vérifié aussitôt, puis exécuté au bout du délai du porteur, les conditions étant vérifiées à nouveau. Il faut que l'unité et le porteur soient du **même camp**, à **500 m** au plus l'un de l'autre, qu'aucun des deux ne soit déjà porté, que le porteur soit **à l'arrêt** (moins de 0,5 m/s) ou **posé**, et qu'il reste de la place à bord. L'unité ne se rend pas d'elle-même auprès du porteur : elle doit déjà être à portée. Le délai écoulé, elle prend la position du porteur et disparaît de la carte. Un nouvel ordre d'embarquement de la même unité remplace le précédent.
**Valeurs** : délai d'embarquement de **60 s** pour un véhicule, **120 s** pour un aéronef, **600 s** pour un navire (hypothèses STORM) ; distance de 500 m.
**Réglage** : menu radial du porteur, sous-menu **Transport** ; clé `embarked_in` du scénario pour un départ à bord (volume 4, 5.2.9).
**IA** : l'IA ne fait embarquer que les unités que ses véhicules ont elles-mêmes déposées (4.7.7).
**Journal** : Journal des engagements, « {0} embarque à bord de {1} ».
**Limites** : si une condition n'est plus remplie à la fin du délai (le porteur est reparti, l'unité s'est éloignée, la place a été prise), l'embarquement n'a pas lieu, sans autre message. Pas d'embarquement en marche ni d'hélicoptère en vol stationnaire distinct d'un hélicoptère posé : seule la vitesse compte.
:::

### 4.7.3 À bord

:::fiche Unité portée
**Déclenchement** : l'unité est à bord d'un porteur.
**Ce que fait l'unité** : elle suit son porteur dix fois par seconde (position, altitude, cap) et n'a pas de vitesse propre. Elle ne se déplace pas, ne consomme pas de carburant, n'a pas de capteurs actifs, n'est ni détectée ni prise pour cible, ne tire pas et ne reçoit pas de tir direct. Les ordres de mouvement et de tir qu'on lui donne (destination, arrêt, vitesse, attaque, fumigènes, démolition…) sont refusés ; les réglages (règles d'engagement, émissions, mission) restent acceptés et valent pour la suite. Un porteur peut lui-même embarquer : un camion chargé à bord d'un navire emporte sa section avec lui.
**Valeurs** : suivi à 10 Hz.
**Réglage** : automatique.
**IA** : identique.
**Journal** : aucun ; la fiche de l'unité portée indique « À bord de {porteur} ».
**Limites** : le porteur ne devient pas plus lent ni plus vulnérable parce qu'il est chargé.
:::

:::fiche Porteur détruit
**Déclenchement** : le porteur est détruit alors qu'il a des unités à bord.
**Ce que fait l'unité** : avec un **aéronef** ou un **navire**, toutes les unités à bord sont perdues. Avec un **véhicule terrestre**, chaque unité à bord survit ou non selon un tirage propre : elle est alors posée sur place, à l'arrêt, en attente d'ordres ; sinon elle est perdue. Une unité portée qui portait elle-même d'autres unités les entraîne dans son sort.
**Valeurs** : probabilité de survie de **0,5** par unité à bord d'un véhicule terrestre ; 0 pour un aéronef ou un navire (hypothèses STORM).
**Réglage** : automatique.
**IA** : identique.
**Journal** : Journal des engagements, « {0} est perdu avec {1} » ou « {0} sort de l'épave de {1} ».
**Limites** : le tirage ne dépend ni de l'arme qui a détruit le porteur ni de la nature du coup ; une unité qui survit n'a pas de dégâts supplémentaires.
:::

### 4.7.4 Débarquer

:::fiche Débarquement
**Déclenchement** : ordre « Débarquer (à l'arrêt) » donné au porteur.
**Ce que fait l'unité** : l'ordre reste en attente sur le porteur tant qu'il roule, vole ou navigue. Dès qu'il est à l'arrêt ou posé, le délai court ; s'il repart avant la fin, le décompte reprend à zéro au prochain arrêt. Le délai écoulé, toutes les unités à bord sont déposées ensemble autour du porteur, sur un cercle, et attendent des ordres. Le point de dépose est le premier point de terre trouvé : la position du porteur si elle n'est pas dans l'eau, sinon des anneaux de 16 directions à 50 m, 100 m, 200 m, en doublant la distance jusqu'à la limite de recherche. Un navire dépose ainsi ses unités sur la côte la plus proche.
**Valeurs** :

| Grandeur | Valeur |
|---|---|
| Délai de débarquement | 60 s (véhicule), 120 s (aéronef), 600 s (navire) |
| Recherche de la terre, véhicule et aéronef | 200 m (anneaux de 50, 100 et 200 m) |
| Recherche de la terre, navire | 3 km (dernier anneau à 1,6 km) |
| Rayon du cercle de dépose | 30 m |

Toutes ces valeurs sont des hypothèses STORM.
**Réglage** : menu radial du porteur, sous-menu **Transport**. Un ordre de dépose donné plus tard remplace le précédent.
**IA** : l'IA l'emploie pour ses véhicules terrestres (4.7.7).
**Journal** : Journal des engagements, « {0} débarque de {1} » pour chaque unité ; « {1} ne trouve pas de terrain où déposer ses unités » quand aucune terre n'est à portée : les unités restent alors à bord et l'ordre est perdu.
**Limites** : seul le centre du cercle est contrôlé : avec plusieurs unités, l'une d'elles peut être posée dans l'eau au bord d'une rive. Pas de plage, de pente ni de radier : un navire dépose sur n'importe quelle côte. Sans données terrestres pour le théâtre, tout point est tenu pour de la terre.
:::

:::fiche Débarquement en un point de la route
**Déclenchement** : ordre « Débarquer ici » sur un point de la carte (volume 1, 12.8.2), ou clé `disembark_at` du porteur (volume 4, 5.2.9).
**Ce que fait l'unité** : le porteur poursuit ses ordres (destination, itinéraire, patrouille, mission). Quand il passe à moins de 300 m du point, il s'arrête aussitôt, attend son délai, dépose ses unités comme pour un débarquement, puis reprend sa tâche : il repart vers sa destination, ou reprend sa patrouille ou son itinéraire.
**Valeurs** : arrêt à 300 m du point ; délais, recherche de la terre et cercle de dépose comme ci-dessus (hypothèses STORM).
**Réglage** : menu radial sur un point de la carte, avec des porteurs chargés dans la sélection.
**IA** : l'IA ne donne pas cet ordre ; il sert aux scénarios.
**Journal** : comme le débarquement.
**Limites** : refusé pour un avion à voilure fixe (employez le largage). Si un autre ordre emmène le porteur pendant l'arrêt, la dépose est abandonnée. Un porteur qui ne passe jamais à 300 m du point garde ses unités. Une tâche autre qu'un déplacement, une route ou une patrouille n'est pas reprise après la dépose.
:::

### 4.7.5 Larguer

:::fiche Largage
**Déclenchement** : ordre « Larguer ici » à un aéronef chargé (volume 1, 12.8.2), ou clé `airdrop_at` (volume 4, 5.2.9).
**Ce que fait l'unité** : l'aéronef passe d'abord au-dessus du point, comme premier point de son chemin (déplacement, route, patrouille ou retour à la base, mission de ravitaillement comprise), puis reprend son chemin ; sur le chemin d'une base, seulement si le point est plus près que la base. Quand il passe à moins de 1 km du point, toutes ses unités sont déposées au sol d'un coup, sans délai, réparties sur un cercle autour du point, et attendent des ordres. Le centre du cercle est le premier point de terre trouvé autour du point de largage.
**Valeurs** : passage à 1 km du point ; recherche de la terre jusqu'à 1 km (dernier anneau à 800 m) ; cercle de dépose de 300 m (hypothèses STORM).
**Réglage** : menu radial sur un point de la carte, avec des aéronefs chargés dans la sélection.
**IA** : l'IA ne largue pas ; le largage sert aux scénarios.
**Journal** : Journal des engagements, « {0} est largué par {1} » ; « {1} ne trouve pas de terrain où déposer ses unités » sans terre à portée (les unités restent à bord).
**Limites** : la chute n'est pas modélisée : ni vent, ni altitude ou vitesse de largage, ni dispersion aléatoire, ni délai de regroupement. Un aéronef sans chemin (en attente en l'air) ne va pas au point : donnez-lui un déplacement, une route ou une mission. Un porteur amené par un événement de scénario (`reinforce`) entre en jeu avec ses passagers à bord.
:::

### 4.7.6 L'infanterie à pied

Une équipe ou une section d'infanterie n'a ni moteur ni carburant : elle **marche**. Sa vitesse est la vitesse de marche, multipliée par un facteur de terrain qui lui est propre, beaucoup moins sensible à la végétation et à la pente que celui des véhicules (4.1.2, 4.1.3).

:::fiche Marche à pied
**Déclenchement** : à chaque seconde, pour une équipe ou une section qui a reçu un ordre de mouvement.
**Ce que fait l'unité** : elle avance à la vitesse de marche multipliée par le facteur du terrain lu devant elle, comme un véhicule (4.1.1). Sur route, le facteur vaut 1, quelle que soit la classe de la route. Elle emprunte les routes et les ponts selon les mêmes règles d'itinéraire que les véhicules (4.1.6).
**Valeurs** : vitesse de marche **1,5 m/s** (5,4 km/h) sur route et en terrain dégagé (hypothèse STORM). Part conservée selon l'occupation du sol (hypothèses STORM) :

| Occupation du sol | Facteur |
|---|---|
| Prairie, sol nu | 1,0 |
| Cultures, zone bâtie | 0,9 |
| Broussailles, mousses et lichens | 0,8 |
| Forêt, neige et glace | 0,7 |
| Zone humide, mangrove | 0,4 |
| Eau | 0 |

Pente (hypothèses STORM) : en montée, facteur 1 − 0,5 × pente, soit la moitié de la vitesse à 100 % ; en descente, 1 − 0,3 × pente, jamais moins de 0,7 ; au-delà de 100 %, montée comme descente, la pente est infranchissable. Les facteurs de terrain et de pente se multiplient : en forêt sur une pente de 40 %, une section garde 0,7 × 0,8 = 0,56 de sa vitesse de marche, soit 3 km/h.
**Réglage** : automatique ; une destination se donne comme à un véhicule.
**IA** : identique.
**Journal** : aucun.
**Limites** : la marche ne connaît ni fatigue ni charge portée. L'eau arrête l'infanterie comme un véhicule ; un ruisseau de moins de 50 m se passe à gué, au facteur d'une zone humide, 0,4 (4.1.4). **Pas de couvert propre à l'infanterie** : à pied, une équipe ou une section est vue, prise pour cible et touchée selon les règles communes (4.3), avec la silhouette de sa fiche ; la forêt et les zones bâties la ralentissent moins mais ne la protègent pas davantage qu'un véhicule.
:::

:::conseil
À 5,4 km/h, une section met plus d'une heure à parcourir 6 km en terrain varié. Gardez-la à bord jusqu'à une distance où la marche reste courte, et faites-la débarquer hors de vue de l'ennemi : à pied, elle n'est pas mieux cachée qu'un véhicule.
:::

### 4.7.7 Ce que fait l'IA de ses porteurs

:::fiche Mise à terre et réembarquement par l'IA
**Déclenchement** : une fois par seconde, pour chaque véhicule terrestre d'un camp commandé par l'IA (dans le périmètre qui lui est confié) qui a des unités à bord.
**Ce que fait l'unité** : **mise à terre** : quand la destination du véhicule est à moins de 1,5 km, ou qu'un contact confirmé de la situation de son camp est à moins de 2 km de lui, l'IA lui donne l'ordre de débarquer ; le débarquement a lieu dès que le véhicule est à l'arrêt, après son délai (4.7.4). **Réembarquement** : l'IA se souvient des unités ainsi déposées ; quand leur véhicule est de nouveau à l'arrêt, sans contact confirmé à moins de 2 km, chacune de ces unités qui attend sans ordre, à 500 m au plus, rembarque (4.7.2).
**Valeurs** : 1,5 km de la destination, 2 km d'un contact (hypothèses STORM) ; délais et distances d'embarquement et de débarquement de 4.7.2 et 4.7.4.
**Réglage** : automatique pour l'IA ; les distances ne se règlent ni par la doctrine ni par unité.
**IA** : sans objet.
**Journal** : Journal des engagements (lignes d'embarquement et de débarquement) ; rien dans la fenêtre Décisions de l'IA.
**Limites** : seuls les véhicules terrestres : l'IA ne fait ni assaut héliporté, ni largage, ni débarquement amphibie, et ne fait pas embarquer une unité qu'elle n'a pas déposée elle-même ; ces emplois sont laissés aux clés du scénario (`embarked_in`, `disembark_at`, `airdrop_at`). Le véhicule n'est pas arrêté pour débarquer : au contact, la dépose attend qu'il s'arrête. Une unité déposée qui a reçu un ordre et ne l'a pas fini n'est pas reprise à bord.
:::

### 4.7.8 Limites

- Pas de véhicules amphibies ni d'engins de débarquement en navette entre un navire et la plage ; pas de plage reconnue par la pente ou la nature de la côte.
- Pas de missions de transport (navettes, zones de poser) : le transport se fait par les ordres et les clés décrits ici.
- Un hélicoptère dépose ses unités dès qu'il est à l'arrêt, posé ou non ; pas de zone de poser choisie selon la végétation ou la pente.
- Pas de combat propre à l'infanterie : ni couvert, ni vulnérabilité particulière aux éclats à découvert, ni combat en zone bâtie.
- Les passagers ne réduisent pas la vitesse ni l'autonomie du porteur.
