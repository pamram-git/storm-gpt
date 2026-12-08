## 4.4 Appui indirect

Le tir indirect regroupe les obus d'artillerie, les roquettes d'artillerie et les missiles balistiques : des munitions tirées en trajectoire courbe sur un **point du sol**, sans que le tireur voie la cible. STORM suit chaque coup en vol, le fait éclater autour du point visé avec sa dispersion, puis calcule ce que le souffle et les éclats font à chaque unité terrestre à proximité, quel que soit son camp.

### 4.4.1 Les armes et leur précision

Chaque arme de tir indirect a, dans la base, une portée maximale contre la terre (et souvent une portée minimale), une masse d'explosif et une **précision** exprimée en écart circulaire probable (ECP : la moitié des coups tombe dans ce rayon) :

- une munition **non guidée** (obus classique, roquette non guidée) a un ECP proportionnel à la distance de tir ;
- une munition **guidée** (obus guidé, roquette guidée, missile balistique) a un ECP constant, quelle que soit la distance. Si sa navigation dépend des satellites, le brouillage GNSS le dégrade.

Cette distinction compte partout dans ce sous-chapitre : seuls les tirs **non guidés** sont conduits en salves et en missions de tir, et seuls eux échappent à toute interception.

### 4.4.2 Déclencher un tir

Un tir indirect part de trois façons :

| Origine | Ce qui est tiré |
|---|---|
| Engagement automatique | une unité en **armes libres** contre la terre tire sur les contacts terrestres confirmés de l'image de son camp qu'elle connaît (vus par elle-même ou reçus par la liaison tactique) |
| Ordre d'attaque | le contact désigné, quelles que soient les règles d'engagement ; une pièce hors de portée **se met en route** vers la cible jusqu'à 80 % de sa portée (4.2.4) |
| Ordre de tir | une salve d'un lanceur choisi sur un contact de l'image |

:::fiche Tir indirect automatique
**Déclenchement** : à chaque seconde, une unité dotée d'une arme de tir indirect, en armes libres contre la terre (ou avec un ordre d'attaque), et un contact terrestre confirmé dans sa portée.
**Ce que fait l'unité** : elle tire si le contact est au-delà de sa portée minimale, dans ses secteurs de tir, et à moins d'une part de sa portée maximale (90 % par défaut). Une arme **non guidée** tire une **salve de 6 coups** par contact ; une arme guidée tire le nombre de coups par cible de la doctrine d'emploi (1 contre la terre par défaut). Les coups déjà en vol ou commandés par le camp contre le même contact sont décomptés.
**Valeurs** : salve de 6 coups, 90 % de la portée par défaut (hypothèses STORM).
**Réglage** : règles d'engagement contre la terre ; doctrine d'emploi des armes (coups par cible de 1 à 8, distance de tir de 30 à 100 % de la portée), par camp ou par unité, dans la fenêtre Doctrine et ROE.
**IA** : identique ; l'IA conduit en plus son artillerie par des ordres d'attaque (4.6.5).
**Journal** : Journal des engagements, départ des coups ; « {0} → {1} : {2} (éclatement à {3} m) » à l'arrivée.
**Limites** : le tir vise le contact tel que l'image le place au moment du départ : un contact mal localisé reçoit ses obus à côté. Un tir automatique ne vérifie pas la proximité de vos propres unités (voir l'encadré plus bas).
:::

:::fiche Mission de tir et évaluation des dégâts
**Déclenchement** : tir **non guidé** d'un camp sur une même unité ennemie.
**Ce que fait l'unité** : le camp tire au plus **18 coups** (trois salves) sur la même unité ennemie en 5 min ; ensuite les pièces attendent l'évaluation des dégâts, jusqu'à ce que le plus ancien de ces coups sorte de la fenêtre de 5 min. Une unité ennemie détruite ne reçoit plus d'obus : l'observateur le rend compte. Deux contacts de la même unité partagent la même mission.
**Valeurs** : 18 coups en 300 s par camp et par unité ennemie (hypothèses STORM).
**Réglage** : automatique.
**IA** : identique.
**Journal** : aucun propre ; les départs et éclatements apparaissent au Journal des engagements.
**Limites** : la mission compte les coups du camp entier, toutes pièces confondues. Il n'y a pas de réglage du tir par un observateur : chaque salve est tirée sur la position du contact au moment du départ.
:::

### 4.4.3 Le vol et l'arrivée

:::fiche Trajectoire d'un coup indirect
**Déclenchement** : départ d'un coup.
**Ce que fait l'unité** : le coup suit une trajectoire balistique jusqu'au point visé, fixé au départ. La vitesse initiale est celle qui donne la portée maximale publiée sous un angle de 45° ; aux distances plus courtes, l'angle bas est retenu. La traînée de l'air est comprise dans cette vitesse équivalente.
**Valeurs** : un obus de 155 mm tiré à 30 km vole environ 78 s (estimation, juste à 20 % près) ; à mi-portée, sous l'angle bas, il ne vaut plus qu'un peu plus du tiers du temps de vol à portée maximale.
**Réglage** : automatique.
**IA** : identique.
**Journal** : aucun avant l'arrivée.
**Limites** : la flèche de la trajectoire est un peu haute pour les missiles, dont la trajectoire réelle est plus tendue. Une cible qui roule à 30 km/h parcourt plus de 600 m pendant le vol d'un obus à grande distance : le tir indirect non guidé convient mal contre une colonne en mouvement.
:::

:::fiche Éclatement et dispersion
**Déclenchement** : arrivée d'un coup au point visé.
**Ce que fait l'unité** : le point d'éclatement est tiré autour du point visé selon une loi normale circulaire de l'ECP de la munition (à la distance de tir pour une munition non guidée). Le souffle et les éclats atteignent **toutes les unités terrestres** à portée de l'éclatement, **amies comme ennemies**.
**Valeurs** : ECP, donnée de la base.
**Réglage** : automatique.
**IA** : identique.
**Journal** : « {0} → {1} : {2} (éclatement à {3} m) » pour chaque unité atteinte ; un coup qui n'atteint personne est « manqué ».
**Limites** : pas d'obus fumigènes, éclairants, à sous-munitions ou de mines dispersables. Les installations (bâtiments, pistes, dépôts) subissent leurs propres règles de dégâts.
:::

:::attention
Un tir indirect ne fait pas de différence entre amis et ennemis. Le tir automatique de vos pièces, comme celui de l'IA, épargne un contact à moins de 400 m d'une de vos unités terrestres ou d'un de vos navires. Un ordre d'attaque, lui, part quelle que soit la distance : c'est votre choix.
:::

### 4.4.4 Les effets du souffle et des éclats

:::fiche Effet d'un éclatement sur un véhicule blindé
**Déclenchement** : un éclatement à portée d'un char ou d'un véhicule de combat ou de transport.
**Ce que fait l'unité** : deux cas seulement font effet :
- éclatement **sur** le véhicule (à moins de la moitié de sa longueur, au moins 2 m) : l'obus frappe le **toit** avec toute sa perforation équivalente ;
- éclatement **proche** (dans le rayon létal du souffle) : il frappe le **flanc de caisse**, avec une perforation équivalente qui diminue comme l'inverse de la distance.
L'effet suit ensuite la marge de perforation, comme pour un coup direct (4.3.8). Au-delà du rayon létal, rien.
**Valeurs** : perforation équivalente de 33 mm par racine cubique de la masse d'explosif en kg ; rayon létal de 4 m par racine cubique (estimations). Pour un obus de 155 mm à 6,6 kg d'explosif : 62 mm et 7,5 m.
**Réglage** : automatique.
**IA** : identique.
**Journal** : « {0} → {1} : {2} (éclatement à {3} m) », avec {2} « sans effet », « endommagé », « détruit » ou « détruit, explosion des munitions ».
**Limites** : un char moderne, dont le toit dépasse 60 mm, ne craint guère que le coup direct d'un gros calibre ; les éclats ne mettent hors service ni ses optiques ni ses équipements extérieurs.
:::

:::fiche Effet d'un éclatement sur un véhicule léger ou un système
**Déclenchement** : un éclatement à portée d'un véhicule non blindé, d'un lanceur, d'un radar ou d'un site.
**Ce que fait l'unité** : la probabilité de le mettre hors de combat est calculée par un modèle physique de souffle et d'éclats : certaine si la surpression dépasse 100 kPa ; sinon, fonction du nombre d'éclats encore mortels qui l'atteignent. Un second tirage, avec la même probabilité, peut l'endommager : un véhicule est immobilisé, une autre unité voit sa vitesse maximale réduite de moitié.
**Valeurs** : surpression selon la loi de Kinney et Graham ; enveloppe d'acier du quart de la masse d'explosif, éclats de 10 g lancés à la vitesse de Gurney (environ 1 100 m/s) et freinés par l'air, mortels au-dessus de 500 m/s ; surface présentée de 4 m² (estimations). Pour un obus de 155 mm à 6,6 kg : destruction certaine à 6 m (souffle), une chance sur deux vers 16 m, effet nul au-delà d'environ 110 m.
**Réglage** : automatique.
**IA** : identique.
**Journal** : comme ci-dessus.
**Limites** : le terrain, les bois et les bâtiments ne protègent pas des éclats ; un véhicule en position abritée est aussi exposé qu'en terrain découvert.
:::

### 4.4.5 Contre-batterie

Un **radar de localisation d'armes** (de contre-batterie) allumé voit les obus, roquettes et missiles en vol et situe le point de départ : la batterie devient un contact classé à l'endroit estimé, que l'IA prend pour cible de contre-batterie. Sans un tel radar, le départ des coups ne situe pas la batterie à distance. En revanche, une pièce terrestre qui tire (artillerie, roquettes, missiles) est, comme un véhicule en tir direct, deux fois plus facile à voir pendant 10 s après chaque coup (lueur, fumée et poussière du départ). Pour riposter, il faut que vos capteurs (drones, avions de reconnaissance, satellites, unités au contact) **détectent et identifient** l'artillerie adverse ; elle devient alors un contact comme un autre, que vous attaquez par un ordre d'attaque ou par le tir automatique.

:::fiche Point de lancement d'un missile balistique
**Déclenchement** : un missile balistique (de type Iskander, ATACMS) est tiré alors que votre camp dispose d'un satellite d'alerte avancée au-dessus de l'horizon du point de lancement (espace actif).
**Ce que fait l'unité** : 30 s après le départ, votre camp est alerté ; le point de lancement devient un **contact** de votre image, localisé avec une erreur d'environ 2 km, que vous pouvez frapper.
**Valeurs** : alerte 30 s après le départ ; erreur de 1 km par axe (environ 2 km à deux écarts types) (hypothèses STORM).
**Réglage** : Options › Réalisme › Espace ; arrêt automatique « Tir balistique détecté ».
**IA** : l'IA frappe ce point avec son unité terrestre libre la plus proche qui l'atteint (4.6.5).
**Journal** : « Alerte avancée : tir de missile balistique, contact {0} ».
**Limites** : seuls les missiles balistiques sont vus ; les roquettes, même guidées, et les obus ne le sont pas. Un lanceur qui se déplace après le tir a quitté le point.
:::

:::fiche Mise en batterie et « tirer et partir »
**Déclenchement** : toute pièce d'artillerie de campagne ou lance-roquettes (arme de tir indirect portant à 100 km au plus) ; option « Tirer et partir » du camp ou de l'unité.
**Ce que fait l'unité** : elle ne tire pas en roulant. Après tout déplacement, elle se met en batterie avant de tirer : une salve ordonnée pendant ce temps attend. Une pièce qui n'a pas bougé depuis le début est en batterie. Avec « tirer et partir », dès qu'une mission de tir est terminée (plus de salve en cours), ou 2 min après son premier coup, la batterie quitte sa position pour une autre, à 0,5 à 2 km, dans une direction qui s'écarte de sa cible, puis se remet en batterie. Le radar de contre-batterie ennemi la situe quelques secondes après son premier coup (4.4.5) : partie avant l'arrivée de la riposte, elle n'est plus là.
**Valeurs** : mise en batterie 1 min (automoteur), 30 s (lance-roquettes), 3 min pour les pièces tractées (non simulées) ; déplacement de 0,5 à 2 km ; tir de 2 min au plus d'une même position (hypothèses STORM). Un lance-roquettes est reconnu à son lanceur qui porte plusieurs coups prêts.
**Réglage** : fenêtre Doctrine › Artillerie (camp) ; fiche de l'unité › Artillerie (unité : hériter, actif, inactif). Désactivé par défaut.
**IA** : la doctrine OTAN active « tirer et partir », la doctrine russe non (tirs massés depuis des positions tenues).
**Journal** : « Batterie {0} : tirer et partir, change de position ({1} km) après {2} s de tir. »
**Limites** : le déplacement se fait en tout-terrain, en ligne droite ; un ordre de mouvement du joueur l'interrompt ; l'ordre d'attaque en cours reste valable et reprend une fois la batterie remise en batterie.
:::

### 4.4.6 Défense contre le tir indirect

Les obus et roquettes **non guidés** ne sont jamais interceptés : il n'y a pas de défense contre roquettes, obus et mortiers. Les munitions guidées du tir indirect, en particulier les missiles balistiques, peuvent être engagées par les défenses sol-air comme tout missile (les systèmes antimissiles tirent sur l'alerte avancée avant que leur radar ne voie le missile).

### 4.4.7 Limites

- Pas de mortiers d'infanterie distincts ni de tir de harcèlement ou d'interdiction programmé ; pas de plan de feux.
- Pas d'observateur avancé ni de réglage du tir : chaque salve part sur la position que l'image tactique donne au contact.
- Pas de munitions spéciales (fumigènes, éclairantes, sous-munitions, mines, antichars guidées par le haut en tir indirect).
- Les pièces tractées ne sont pas simulées : leur mise en batterie (3 min) figure dans le modèle mais n'est pas utilisée.
- Le tir indirect automatique respecte le niveau d'escalade autorisé quand la géopolitique est active (9.0) ; un ordre d'attaque, non.
