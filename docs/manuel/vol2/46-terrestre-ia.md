## 4.6 L'IA au sol

### 4.6.1 Principes

Le camp commandé par l'IA obéit aux mêmes trois règles que dans les airs et en mer :

- il ne voit que ce que voit son camp : son image tactique, ce dont il se souvient des contacts perdus, et le renseignement initial que le scénario lui donne ;
- il donne les mêmes ordres que vous : missions terrestres (4.2.5), ordres de formation, ordres d'attaque ; ces ordres suivent son réseau et ses délais, échelon compris ;
- ses véhicules roulent, voient, tirent et encaissent selon les mêmes lois que les vôtres, réflexes compris. La difficulté ne change que la **qualité** de ses décisions, jamais ses moyens ni ce qu'il voit.

Il raisonne sur trois niveaux :

| Niveau | Rôle au sol | Rythme (recrue / vétéran / expert) |
|---|---|---|
| Théâtre | choisit l'effort principal parmi les objectifs de la phase | 60 / 30 / 15 min, ou aussitôt sur une surprise |
| Opérationnel | répartit ses formations entre garnisons, effort et réserve ; crée, répare et annule les missions | 180 / 60 / 30 s |
| Tactique | le tir direct automatique et les réflexes du moteur (4.3), partagés avec vos unités ; la conduite de son artillerie (4.6.6) | chaque seconde |

À sa prise de commandement, il passe son camp en **armes libres**, sauf avec le profil prudent (le camp reste alors en armes restreintes, mais ses unités en mission terrestre passent en armes libres en y entrant).

**Ce qu'il sait de l'ennemi.** Un contact nouveau n'entre dans sa situation qu'après un **délai de réaction** tiré entre la moitié et une fois et demie d'une moyenne de 90 s (recrue), 30 s (vétéran) ou 5 s (expert). Un ennemi perdu de vue reste en mémoire là où il a été vu, avec une incertitude qui grandit de 8 m/s pour une unité terrestre, pendant 30 min (recrue) ou 6 h (vétéran, expert). Le renseignement initial du scénario compte comme des ennemis vus au départ.

**Ce qu'il estime.** La puissance d'une unité terrestre, amie ou ennemie, vaut 0,5, plus 0,5 si elle porte une arme antiaérienne de plus de 20 km de portée (hypothèses STORM). Les forces d'un secteur sont la somme de ces puissances dans la zone de l'objectif élargie de 20 km.

### 4.6.2 L'effort principal

:::fiche Choix de l'effort principal
**Déclenchement** : cycle de théâtre, changement de phase, ou surprise (les forces ennemies estimées dans un secteur ont gagné au moins 1 et au moins la moitié de ce qu'elles valaient quand le plan a été fait).
**Ce que fait l'unité** : le commandant note les premiers objectifs de la phase (2 pour une recrue, 4 pour un vétéran, tous pour un expert). Un objectif **offensif** (prendre, détruire) vaut sa valeur × le poids offensif du profil × (1 + forces amies) / (1 + forces ennemies) ; un objectif **défensif** (tenir, interdire, protéger) vaut sa valeur × (forces ennemies + 0,5) / (forces amies + 1), divisée par le poids offensif. Le meilleur devient l'effort principal ; il ne remplace l'effort en cours que s'il le dépasse de l'inertie du profil.
**Valeurs** : poids offensif 1,4 (agressif), 0,7 (prudent), 1,0 (méthodique), 1,1 (opportuniste) ; inertie 25 %, 50 %, 10 %, 15 % ; délai minimal entre deux surprises 15, 5 ou 2 min selon la difficulté (hypothèses STORM).
**Réglage** : scénario (doctrine, profil, difficulté de l'IA ; objectifs, valeurs et phases).
**IA** : c'est le comportement de l'IA.
**Journal** : « Effort principal : {0} ({1} ; forces estimées {2} amies contre {3} ennemies). » ; « Changement d'effort : {0} → {1}. … » ; variantes « (surprise : l'ennemi se renforce à {…}) » ; « Effort maintenu sur {0} malgré {1} (note {2} contre {3}, inertie du profil). »
**Limites** : un objectif « durer » n'est pas un secteur. Un objectif défensif attire d'autant plus l'effort que l'ennemi y est fort : l'IA renforce ce qui est menacé.
:::

### 4.6.3 Garnisons et défense

:::fiche Garnisons
**Déclenchement** : au premier cycle opérationnel, puis à chaque cycle.
**Ce que fait l'unité** : le commandant classe une fois pour toutes ses formations : celle dont le centre se trouve, à la prise de commandement, dans un secteur défensif terrestre (élargi de 5 km) en devient la **garnison**. Chaque garnison reçoit une mission de **défense** de son secteur, dans un rayon d'au plus 3 km autour de son centre, qu'il soit ou non l'effort principal. Les autres formations **manœuvrent** (4.6.5).
**Valeurs** : 5 km de marge, rayon de défense plafonné à 3 km (hypothèses STORM).
**Réglage** : scénario (position des formations au départ, objectifs).
**IA** : c'est le comportement de l'IA.
**Journal** : « Mission {0} : {1} unité(s) pour {2}. »
**Limites** : une garnison ne quitte jamais son secteur, même si un autre est menacé. Seules les formations entières dont aucun véhicule n'est dans une mission écrite par le scénario (même différée par `delay_min`) sont employées ; une unité terrestre hors formation compte comme une formation à elle seule (« #numéro » au journal), sauf une unité fixe ou d'appui.
:::

### 4.6.4 Freinage en avant de la défense

:::fiche Freinage (IA)
**Déclenchement** : la doctrine prévoit un freinage (distance non nulle), le secteur a au moins deux garnisons, et l'ennemi y est estimé présent.
**Ce que fait l'unité** : la **première** garnison du secteur ne défend pas : elle reçoit une mission de **freinage** dans une zone de 1,5 km de rayon, placée en avant du centre du secteur vers l'ennemi terrestre connu le plus proche, à la distance de la doctrine (au plus à mi-chemin de cet ennemi). Elle s'y porte, armes libres, puis se replie sur le centre du secteur dès qu'un contact terrestre confirmé arrive à moins de 3 km (4.2.5). Les autres garnisons défendent.
**Valeurs** : 10 km en avant (doctrine russe ; l'OTAN n'en fait pas) ; zone de 1,5 km (hypothèses STORM).
**Réglage** : doctrine (`delay_ahead_km`).
**IA** : c'est le comportement de l'IA.
**Journal** : « Mission {0} : {1} unité(s) pour {2}. » (la mission est de type « freinage », code DELAY).
**Limites** : un seul bond de repli, sans nouvelle position. La zone de freinage est fixée à la création de la mission et n'est pas déplacée si l'ennemi arrive d'ailleurs.
:::

### 4.6.5 Effort principal, réserve et attaque

:::fiche Réserve (IA)
**Déclenchement** : cycle opérationnel, l'effort principal porte sur un secteur terrestre et le commandant a au moins deux formations qui manœuvrent.
**Ce que fait l'unité** : il classe ses formations de manœuvre par distance à l'effort principal et garde en **réserve** les plus éloignées, en nombre égal à la part de réserve de sa doctrine (arrondie, au moins une si cette part atteint 20 %). Les formations en réserve ne reçoivent pas de mission : elles restent où elles sont, et se défendent par leur tir automatique.
**Valeurs** : part de réserve 0,2 (OTAN) ou 0,3 (Russie), multipliée par 0,4 (agressif) ou 1,5 (prudent), plafonnée à 0,6.
**Réglage** : doctrine (`reserve`) et profil.
**IA** : c'est le comportement de l'IA.
**Journal** : aucun propre : la réserve se reconnaît aux formations qui ne reçoivent pas de mission.
**Limites** : sans la manœuvre de la doctrine (`maneuver_reserve` coupé), la réserve n'est pas engagée : elle ne reçoit une mission que lorsque les pertes réduisent le nombre de formations de manœuvre au point que la part de réserve tombe. Avec elle (les deux doctrines livrées), la réserve attend derrière l'effort et s'engage une fois : sur une zone défendue où l'ennemi est entré, où un ennemi plus fort que les forces du camp se trouve à moins de 5 km du bord (« ennemi plus fort aux abords de la zone défendue »), ou dont la garnison a perdu la moitié de ses unités ou se replie ; sinon pour exploiter un succès.
:::

:::fiche Attaque (IA)
**Déclenchement** : cycle opérationnel, l'effort principal est un objectif terrestre offensif.
**Ce que fait l'unité** : le commandant compare la puissance amie dans le secteur, augmentée de celle des formations qu'il engagerait (hors réserve), à la puissance ennemie estimée. Si le rapport atteint celui de sa doctrine, chaque formation engagée reçoit une mission d'**attaque** sur la zone de l'objectif (4.2.5) ; sinon l'attaque est différée, et le commandant le note une fois. Si l'effort principal est défensif, les formations engagées reçoivent une mission de **défense** de sa zone.
**Valeurs** : rapport minimal 2 (OTAN) ou 3 (Russie), multiplié par 0,7 (agressif) ou 1,3 (prudent) ; puissance ennemie comptée au moins 0,5.
**Réglage** : doctrine (`attack_ratio`) et profil.
**IA** : c'est le comportement de l'IA.
**Journal** : « Attaque de {0} différée : rapport de forces estimé {1} contre {2} exigé. » ; « Mission {0} : {1} unité(s) pour {2}. » ; quand l'effort change, « Mission {0} annulée : elle ne sert plus le plan. »
**Limites** : l'estimation ne distingue pas un char d'un camion (même puissance au sol). L'attaque est frontale, sur le centre de la zone ; pas de débordement, d'axe secondaire ni de coordination horaire entre formations.
:::

:::conseil
Le rapport de forces de l'IA repose sur ce qu'elle **voit** et **se rappelle**. Masquer vos forces (bois, bâti, défilement, émissions coupées) la pousse à attaquer trop tôt ; les montrer à dessein peut la faire différer son attaque, et la ligne « Attaque … différée » du débriefing vous dira de combien il s'en fallait.
:::

### 4.6.6 L'artillerie de l'IA

L'IA conduit son artillerie de campagne et ses lance-roquettes (armes de tir indirect de 100 km de portée au plus ; au-delà, les missiles de théâtre sont réservés aux frappes) par des **ordres d'attaque**, comme vous le feriez. Une pièce est disponible quand un ordre peut l'atteindre, qu'elle a des coups prêts, aucune salve en cours et aucun ordre d'attaque. Chaque seconde, trois comportements sont examinés dans cet ordre : appui, contre-batterie, préparation. Tous respectent les mêmes règles :

| Règle | Valeur |
|---|---|
| Distance de tir maximale | 75 % de la portée de la pièce (pour ne pas la mettre en route) |
| Distance minimale à une unité amie | 400 m |
| Erreur de position maximale du contact | 500 m |
| Pièces par contact | une à la fois ; la mission de tir du moteur fait le reste (4.4.2) |
| Escalade | jamais au-delà du niveau autorisé |

Ce sont des hypothèses STORM ; seuls les contacts terrestres présents dans l'image (non les souvenirs) sont pris à partie.

:::fiche Appui des unités au contact (IA)
**Déclenchement** : un contact terrestre ennemi est à moins de la distance d'appui de la doctrine d'une unité terrestre amie.
**Ce que fait l'unité** : les contacts ainsi engagés sont traités du plus proche au plus lointain de l'unité amie ; chacun reçoit la pièce disponible la plus proche qui l'atteint.
**Valeurs** : distance d'appui 3 km (OTAN, appel de feux de l'unité engagée) ou 5 km (Russie, destruction de l'ennemi avant le contact).
**Réglage** : doctrine (`artillery_support`, `artillery_support_km`).
**IA** : c'est le comportement de l'IA.
**Journal** : « Appui des unités au contact : la batterie {0} tire sur le contact {1}, à {3} km de l'unité amie {2} (tir à {4} km). »
**Limites** : la règle des 400 m empêche l'appui quand le contact est déjà au corps à corps : c'est à 400 m–3 km (OTAN) que l'appui joue.
:::

:::fiche Contre-batterie (IA)
**Déclenchement** : un contact identifié comme un type de matériel qui porte de l'artillerie de campagne ou des lance-roquettes.
**Ce que fait l'unité** : ces contacts sont traités du plus proche de ses pièces au plus lointain ; chacun reçoit la pièce disponible la plus proche qui l'atteint.
**Valeurs** : sans objet.
**Réglage** : doctrine (`artillery_counter_battery`).
**IA** : c'est le comportement de l'IA.
**Journal** : « Contre-batterie : la batterie {0} riposte sur l'artillerie ennemie localisée (contact {1}, tir à {2} km). »
**Limites** : sans radar de contre-batterie (4.4.5), l'IA ne riposte que sur l'artillerie que ses capteurs ont **identifiée**. Vos pièces qui tirent sans être vues ne risquent rien.
:::

:::fiche Préparation de l'attaque (IA)
**Déclenchement** : pendant la durée de préparation de la doctrine, après le début d'une mission d'attaque du commandant.
**Ce que fait l'unité** : les contacts terrestres de la zone de l'attaque, élargie de 2 km, sont traités du plus proche du centre au plus lointain ; chacun reçoit la pièce disponible la plus proche. Un contact dont le tir demanderait un niveau d'escalade non autorisé est épargné, et le commandant le note une fois par cycle opérationnel.
**Valeurs** : 10 min (OTAN, feux sur appel plutôt que longue préparation) ou 30 min (Russie, préparation d'artillerie de l'offensive) ; marge de 2 km.
**Réglage** : doctrine (`artillery_preparation`, `artillery_prep_min`).
**IA** : c'est le comportement de l'IA.
**Journal** : « Préparation de l'attaque {0} : la batterie {1} tire sur le contact {2} (tir à {3} km, encore {4} min de préparation). » ; « Préparation de l'attaque {0} retenue sur le contact {1} : ce tir demande le niveau d'escalade {2}, niveau {3} autorisé. »
**Limites** : la préparation commence avec la mission, non avant : les formations d'assaut se mettent en route en même temps que tombent les premiers obus.
:::

:::fiche Riposte sur un tir balistique (IA)
**Déclenchement** : l'alerte avancée de son camp vient de localiser le point de lancement d'un missile balistique (4.4.5).
**Ce que fait l'unité** : l'unité terrestre la plus proche du point, joignable par son réseau, sans ordre d'attaque et dont une arme l'atteint, reçoit l'ordre de l'attaquer. Ce peut être une pièce d'artillerie, un lance-roquettes ou un lanceur de missiles.
**Valeurs** : sans objet.
**Réglage** : automatique (espace actif).
**IA** : c'est le comportement de l'IA.
**Journal** : « Contre-batterie sur le point de lancement d'un missile balistique (contact {0}, à {1} km) »
**Limites** : le point de lancement est connu à environ 2 km près ; un lanceur qui a bougé n'y est plus.
:::

### 4.6.7 Discrétion pendant les passages de satellites

:::fiche Discrétion au passage d'un satellite (IA)
**Déclenchement** : un satellite adverse d'imagerie ou d'écoute connu du camp va passer au-dessus du théâtre dans la minute (espace actif).
**Ce que fait l'unité** : les unités terrestres sans mission et sans contact ennemi à moins de 15 km s'arrêtent et se taisent (radars et radio) ; à la fin du passage, elles reprennent leur route et leurs émissions.
**Valeurs** : 60 s d'avance, 15 km (hypothèses STORM) ; chaque passage pour un expert, un sur deux pour un vétéran, jamais pour une recrue.
**Réglage** : difficulté.
**IA** : c'est le comportement de l'IA.
**Journal** : « Passage d'un satellite d'observation adverse : {0} unités terrestres s'arrêtent et se taisent (environ {1} min) » ; « Fin du passage : {0} unités reprennent leur route et leurs émissions ».
**Limites** : les unités en mission (attaque, défense) ne se cachent pas.
:::

### 4.6.8 Doctrines et profils

| Paramètre | Clé | OTAN | Russie |
|---|---|---|---|
| Part de réserve | `reserve` | 0,2 | 0,3 |
| Rapport de forces pour attaquer | `attack_ratio` | 2 | 3 |
| Freinage en avant | `delay_ahead_km` | aucun | 10 km |
| Appui des unités au contact | `artillery_support`, `artillery_support_km` | oui, 3 km | oui, 5 km |
| Préparation de l'attaque | `artillery_preparation`, `artillery_prep_min` | oui, 10 min | oui, 30 min |
| Contre-batterie | `artillery_counter_battery` | oui | oui |

Le **profil** module la doctrine : agressif (réserve ×0,4, rapport ×0,7), prudent (réserve ×1,5, rapport ×1,3, pas d'armes libres à la prise de commandement), méthodique et opportuniste (inchangés). Exemple : un commandant russe agressif garde 12 % de réserve et attaque à 2,1 contre 1 ; un commandant OTAN prudent garde 30 % de réserve et attend 2,6 contre 1.

La **difficulté** règle les rythmes, le nombre d'options comparées, la mémoire, le délai de réaction et la discrétion face aux satellites (tableaux ci-dessus).

### 4.6.9 Lire le journal des décisions

La fenêtre **Décisions de l'IA** n'est lisible qu'en mode Ares (menu Affichage) pendant la simulation, puis au débriefing. Au sol, on y lit :

- **théâtre** : prise de commandement, effort principal, changements d'effort et surprises ;
- **opérationnel** : missions créées (« Mission ATK-12 : 4 unité(s) pour Objectif Nord »), annulées, échouées ou terminées, attaques différées, préparations d'artillerie, contacts nouveaux pris en compte (« {0} nouveau(x) contact(s) pris en compte dans la situation (délai de réaction moyen {1} s, niveau {2}). »), discrétion au passage des satellites ;
- **tactique** : appui et contre-batterie de l'artillerie.

:::conseil
Au débriefing, cherchez la suite « Effort principal » puis « Mission ATK-… » puis « Préparation de l'attaque … » : elle date la décision d'attaquer, le départ des formations et le début des feux. Une ligne « Attaque … différée » répétée sur un secteur indique que vos forces y suffisaient à dissuader.
:::

### 4.6.10 Limites

- Pas de manœuvre élaborée : ni débordement, ni enveloppement, ni attaque de flanc ; les formations vont au centre des zones.
- La réserve ne s'engage qu'une fois (menace, percée, exploitation) ; pas de contre-attaque planifiée.
- Pas de choix de positions défensives sur le terrain (crêtes, lisières, défilement) ni de mouvement tactique sous le feu.
- L'estimation des forces ne distingue pas les types de véhicules terrestres.
- L'IA n'emploie pas de fumigènes par décision (seulement par réflexe) et ne change pas le choix routes / tout-terrain de ses véhicules.
- Transport : l'IA met à terre et reprend à bord l'infanterie de ses véhicules terrestres (4.7.7), mais ne planifie ni assaut héliporté, ni largage, ni débarquement amphibie.
