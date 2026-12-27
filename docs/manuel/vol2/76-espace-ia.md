## 7.6 L'IA et l'espace

L'IA de STORM se sert de l'espace avec les mêmes moyens et les mêmes informations que vous. Ce sous-chapitre décrit ce qu'elle fait : se cacher des satellites adverses qu'elle connaît, demander des images et les lire, commander ses brouilleurs, choisir ses drones et ses avions selon le brouillage, riposter à une alerte avancée et, au plus haut niveau de difficulté, tirer sur un satellite.

### 7.6.1 Principes

- L'IA ne connaît que les satellites et les passages que son camp connaît (7.0.4) : les vôtres s'ils ont des éléments publics, jamais ceux qui n'en ont pas.
- Elle ne reçoit des satellites que ce que ses propres satellites lui rapportent, avec les mêmes délais, les mêmes nuages et les mêmes quotas que vous.
- Elle donne les mêmes ordres que vous (arrêt, coupure des radars, silence radio, demande de prise de vue, brouillage, attaque, tir antisatellite), et ces ordres ne parviennent qu'aux unités que son réseau peut joindre.
- La difficulté ne change que deux comportements spatiaux : la discrétion pendant les passages et le tir antisatellite.

| Comportement | Rythme | Recrue | Vétéran | Expert |
|---|---|---|---|---|
| Discrétion pendant les passages adverses (7.6.2) | à chaque réflexion de l'IA | jamais | un passage sur deux | chaque passage |
| Demandes de prises de vue (7.6.3) | au début, puis chaque minute | oui | oui | oui |
| Lecture des produits (7.6.4) | dès leur réception | oui | oui | oui |
| Brouilleurs GNSS et de liaisons satellites, lasers d'éblouissement (7.6.5) | à chaque réflexion | oui | oui | oui |
| Drones et frappes en zone brouillée (7.6.6) | à la création des missions | oui | oui | oui |
| Contre-batterie sur alerte avancée (7.6.7) | dans la seconde | oui | oui | oui |
| Tir antisatellite (7.6.8) | chaque minute | non | non | oui |

### 7.6.2 La discrétion pendant les passages

:::fiche Discrétion pendant un passage adverse (IA)
**Déclenchement** : un passage d'un satellite de **renseignement** adverse connu de l'IA (optique, radar, écoute ou surveillance océanique) au-dessus du point de référence du théâtre ou de la zone d'un des objectifs de son camp commence dans moins d'une minute, ou est en cours. La décision est prise une seule fois par passage :
- en **Expert**, à chaque passage ;
- en **Vétéran**, un passage sur deux (le choix dépend du satellite et de l'heure du passage, sans hasard) ;
- en **Recrue**, jamais.
**Ce que fait l'unité** : chaque unité **terrestre** de l'IA que son réseau peut joindre, sans mission, sans ordre d'attaque et sans contact ennemi à moins de 15 km :
1. s'arrête si elle faisait route ;
2. coupe ses radars (émissions en silence) ;
3. passe en silence radio.
Elle reste ainsi jusqu'à 30 s après la fin du passage. Elle reprend plus tôt si elle reçoit une mission ou si un contact ennemi apparaît à moins de 15 km. Elle reprend alors sa route vers la même destination à la même vitesse (si elle n'a pas reçu de mission entre-temps) et retrouve ses réglages d'émission d'avant.
**Valeurs** : préavis d'une minute ; contact à moins de 15 km ; reprise 30 s après la fin du passage (hypothèses STORM).
**Réglage** : difficulté de l'IA.
**IA** : sans objet.
**Journal** (Décisions de l'IA, niveau opérationnel) :
- « Passage d'un satellite d'observation adverse : {0} unités terrestres s'arrêtent et se taisent (environ {1} min) » — {1} est le temps restant jusqu'à la fin du passage ;
- « Fin du passage : {0} unités reprennent leur route et leurs émissions ».
**Limites** : seules les unités terrestres se cachent : les navires, les aéronefs et les unités engagées dans une mission continuent. L'IA ne cherche pas de couvert (forêt, relief) : elle s'arrête sur place. Elle ne se cache pas des satellites qu'elle ne connaît pas. Les passages sont ceux du point de référence et des zones des objectifs de l'IA (un même survol vu des deux ne compte qu'une fois), pas ceux de chaque unité. Le journal parle de « satellite d'observation » même pour un satellite d'écoute.
:::

:::conseil
En mode Ares, la ligne « … s'arrêtent et se taisent » vous dit que l'adversaire a vu passer votre satellite. Si vous possédez un satellite **sans élément public**, demandez vos images sur ses passages à lui : l'IA ne s'en cache pas. Et une unité adverse qui s'arrête et se tait pendant votre passage d'écoute ne sera pas entendue : préférez l'imagerie, au radar si le temps est couvert.
:::

### 7.6.3 Les demandes de prises de vue

:::fiche Demandes de prises de vue (IA)
**Déclenchement** :
- au **début** de la simulation, une fois : sur la zone de chacun de ses objectifs (tenir, prendre, interdire, détruire) ;
- puis **chaque minute** : sur chaque groupe ennemi de sa carte de situation qu'elle n'a pas revu depuis environ **6 h**, du plus ancien au plus récent.
**Ce que fait l'unité** : l'IA envoie des demandes de priorité **Prioritaire**, sur un cercle de **10 km** de rayon, en sautant toute cible située à moins de 20 km d'une demande déjà en attente. Elle ne garde jamais plus de **4 demandes en attente**. Ses demandes sont ensuite planifiées et servies comme les vôtres (7.2.2).
**Valeurs** : 6 h (moins deux minutes) sans nouvelle d'un groupe ; 10 km de rayon ; 4 demandes en attente au plus ; écart de 20 km entre deux demandes (hypothèses STORM).
**Réglage** : automatique ; rien si le camp n'a pas de satellite d'imagerie.
**IA** : sans objet.
**Journal** (Décisions de l'IA, niveau opérationnel) : « {0} demandes de prises de vue aux satellites ».
**Limites** : l'IA ne fait jamais de demande urgente ni de routine. Elle ne redemande pas ses objectifs après le début. Elle ne cherche pas vos forces là où elle ne les a jamais vues : elle ne revisite que ce qu'elle connaît déjà.
:::

### 7.6.4 La lecture des produits

:::fiche Lecture des produits spatiaux (IA)
**Déclenchement** : un produit du camp de l'IA est reçu (imagerie, écoute électronique ou surveillance océanique).
**Ce que fait l'unité** : chaque objet du produit devient une **estimation** dans la carte de situation de l'IA, à la position et avec l'erreur données par le produit, comme toute observation ; le type de l'objet n'est connu que s'il a été identifié. Ce n'est pas une piste tactique : l'estimation vieillit comme les autres souvenirs de l'IA.
**Valeurs** : celles du produit (7.2).
**Réglage** : automatique.
**IA** : sans objet.
**Journal** : aucun en propre ; les produits de l'IA sont visibles en mode Ares dans la fenêtre Espace.
**Limites** : l'IA date l'estimation de l'heure de la **prise de vue**, non de celle de la réception : avec le délai de 1 h de ses demandes, l'estimation a déjà une heure quand elle la reçoit, et vieillit d'autant plus vite.
:::

### 7.6.5 Les brouilleurs

:::fiche Brouilleurs GNSS (IA)
**Déclenchement** : à chaque réflexion de l'IA, pour chacune de ses unités portant un brouilleur GNSS que son réseau peut joindre.
**Ce que fait l'unité** : l'IA allume le brouilleur dès qu'un **contact ennemi** connu, de n'importe quel milieu, est à moins de **1,5 fois** son rayon « en vol », et l'éteint quand il n'y en a plus (le brouilleur gênerait aussi ses propres forces). Elle le laisse éteint tant que ses propres **drones** dépendant du GNSS volent dans ce rayon, ou que ses propres **frappes** (frappe, suppression des défenses) visent une zone dans ce rayon, sauf si la menace est **aérienne** (un contact aérien à portée).
**Valeurs** : 1,5 fois le rayon « en vol » du brouilleur (hypothèse STORM).
**Réglage** : automatique.
**IA** : sans objet.
**Journal** (Décisions de l'IA, niveau tactique), {0} étant 1,5 fois le rayon en kilomètres :
- « Brouilleur GNSS allumé : contact ennemi à moins de {0} km. » ;
- « Brouilleur GNSS éteint : plus de contact ennemi à moins de {0} km (il gênerait aussi nos forces). » ;
- « Brouilleur GNSS éteint : nos drones ou nos frappes opèrent à moins de {0} km, sans menace aérienne. »
**Limites** : l'IA ne règle pas son brouillage en fonction de vos armes guidées ni de vos drones ; elle réagit à toute présence ennemie proche.
:::

:::fiche Brouilleurs de liaisons satellites (IA)
**Déclenchement** : à chaque réflexion de l'IA, pour chacune de ses unités portant un brouilleur de liaisons satellites que son réseau peut joindre.
**Ce que fait l'unité** : même règle que pour le GNSS, avec la portée du brouilleur : allumé quand un contact ennemi est à moins de 1,5 fois la portée, éteint quand il n'y en a plus, laissé éteint tant que ses propres **drones pilotés par satellite** sont à portée, sauf menace aérienne. Avec la géopolitique active, il reste éteint tant que le niveau d'escalade autorisé est inférieur à 2. Une unité qui porte les deux sortes de brouilleurs a un interrupteur par famille : chacun suit sa propre règle.
**Valeurs** : 1,5 fois la portée (hypothèse STORM).
**Réglage** : automatique.
**IA** : sans objet.
**Journal** (Décisions de l'IA, niveau tactique) :
- « Brouilleur des liaisons satellite allumé : contact ennemi à moins de {0} km. » ;
- « Brouilleur des liaisons satellite éteint : plus de contact ennemi à moins de {0} km (il gênerait aussi nos terminaux). » ;
- « Brouilleur des liaisons satellite éteint : nos drones pilotés par satellite opèrent à moins de {0} km. »
**Limites** : l'IA n'allume pas son brouilleur exprès pour un passage de vos satellites d'imagerie ; elle ne gêne vos prises de vue que si le brouilleur est déjà allumé face à une menace et que sa règle « armes spatiales » le permet (7.5.4).
:::

:::fiche Lasers d'éblouissement (IA)
**Déclenchement** : à chaque réflexion de l'IA, pour chacune de ses unités portant un laser d'éblouissement que son réseau peut joindre.
**Ce que fait l'unité** : l'IA allume le laser quand un passage d'un satellite de renseignement adverse qu'elle connaît (le même que pour la discrétion, 7.6.2) commence dans moins d'une minute ou est en cours, et seulement si la règle « armes spatiales » de son camp est au moins « Réversibles » ; elle l'éteint ensuite.
**Valeurs** : préavis d'une minute (hypothèse STORM).
**Réglage** : automatique ; règle « armes spatiales » donnée par le scénario.
**IA** : sans objet.
**Journal** (Décisions de l'IA, niveau tactique) : « Laser {0} allumé : passage d'un satellite d'observation ou d'écoute ennemi. » ; « Laser {0} éteint : plus de passage ennemi (ou armes spatiales non autorisées). »
**Limites** : le laser n'éblouit que les satellites optiques (7.5.3) ; allumé pour un satellite radar ou d'écoute, il ne sert à rien. Les lasers partent éteints au début de la simulation.
:::

### 7.6.6 Drones et frappes en zone brouillée

:::fiche Choix des appareils selon le brouillage (IA)
**Déclenchement** : l'IA crée une mission aérienne et choisit ses appareils.
**Ce que fait l'unité** : l'IA évalue le brouillage GNSS **qu'elle connaît** sur la zone de la mission : les zones du scénario, ses propres brouilleurs allumés et les brouilleurs ennemis qu'elle a repérés.
- Brouillage d'au moins 0,5 (rayon « en vol ») : elle n'y envoie **pas de drone** dépendant du GNSS ; un avion piloté le remplace, ou la mission attend.
- Frappe ou suppression des défenses dans une zone de **plein effet** (intensité 1), avec des avions qui portent des **armes guidées par satellite** : elle ajoute **un avion** à la mission, ces armes y étant moins précises.
- Un drone dont la liaison satellite est coupée, ou qui rentre faute de liaison, n'est jamais choisi.
**Valeurs** : seuils de 0,5 et de 1 ; un avion de plus (hypothèses STORM).
**Réglage** : automatique.
**IA** : sans objet.
**Journal** (Décisions de l'IA, niveau opérationnel) :
- « Mission {0} : zone brouillée, drones écartés. » ;
- « Mission {0} : zone de plein brouillage, un avion de plus (armes guidées par satellite moins précises). »
**Limites** : l'IA ne tient pas compte de la qualité de fond de la navigation (nombre de satellites) dans ce choix, seulement du brouillage connu.
:::

### 7.6.7 La contre-batterie sur alerte avancée

:::fiche Contre-batterie sur alerte avancée (IA)
**Déclenchement** : le camp de l'IA vient d'être prévenu d'un tir de missile balistique (7.3.1).
**Ce que fait l'unité** : pour chaque alerte, l'IA choisit, parmi ses unités terrestres que son réseau peut joindre, qui n'ont pas déjà un ordre d'attaque et qui peuvent attaquer le contact du point de lancement, la **plus proche** de ce point, et lui ordonne de l'attaquer. Une même unité ne reçoit qu'une alerte à la fois.
**Valeurs** : aucune.
**Réglage** : automatique.
**IA** : sans objet.
**Journal** (Décisions de l'IA, niveau tactique) : « Contre-batterie sur le point de lancement d'un missile balistique (contact {0}, à {1} km) ».
**Limites** : la riposte part sur le point estimé, à 2 km près (7.3.3). L'IA n'emploie pas d'avions pour cette riposte. Si aucune unité terrestre ne peut atteindre le point, l'alerte reste sans réponse.
:::

### 7.6.8 Le tir antisatellite

:::fiche Tir antisatellite (IA)
**Déclenchement** : chaque minute, en difficulté **Expert** seulement, si le scénario donne au camp de l'IA la règle « armes spatiales » **Tout** (l'IA ne la relève jamais d'elle-même) et, avec la géopolitique active, si le niveau d'escalade autorisé est au moins **4**.
**Ce que fait l'unité** : chaque lanceur antisatellite de l'IA qui a un missile, aucun ordre en cours et que son réseau peut joindre reçoit pour cible le satellite de **renseignement** adverse connu, non détruit, qui passera sous le plafond du missile dans les 6 heures et qui passe **le plus souvent** au-dessus du théâtre (point de référence et zones de ses objectifs) dans les 24 heures. Le tir suit ensuite les règles de 7.5.2.
**Valeurs** : horizon de 6 h pour le plafond, de 24 h pour le compte des passages (hypothèses STORM).
**Réglage** : difficulté Expert ; règle « Tout » dans le scénario.
**IA** : sans objet.
**Journal** (Décisions de l'IA, niveau théâtre) : « Tir antisatellite ordonné sur le satellite d'observation adverse le plus présent : {0} ».
**Limites** : l'IA ne vise ni les satellites d'alerte avancée, ni ceux de navigation ou de télécommunications. Elle ne vise que vos satellites à éléments publics.
:::

:::attention
Contre une IA Expert dotée d'un lanceur antisatellite et autorisée à tout, votre satellite de renseignement le plus présent au-dessus du théâtre est en danger dès le début. Les satellites sans élément public sont à l'abri.
:::

### 7.6.9 Lire le journal des décisions

Les lignes citées dans les fiches ci-dessus se lisent dans la fenêtre **Décisions de l'IA**, en mode Ares pendant la simulation, puis dans le débriefing ; leur niveau (théâtre, opérationnel, tactique) est indiqué dans chaque fiche. Les prises de vue, produits, tirs antisatellites et alertes de l'IA paraissent en outre dans le Journal des engagements lu en mode Ares.

### 7.6.10 Limites

En plus des limites propres à chaque fiche, l'IA ne déplace pas ses unités pour profiter des trous entre vos passages (elle se contente de s'arrêter pendant ceux qu'elle connaît), ne change jamais sa règle « armes spatiales », n'a pas de comportement propre envers vos stations sol, et ses navires comme ses aéronefs ne se cachent pas des satellites.
