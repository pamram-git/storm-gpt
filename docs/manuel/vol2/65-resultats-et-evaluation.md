## 6.5 Résultats et évaluation

Un tir de STORM se termine toujours par une ligne du Journal des engagements : la munition a atteint son but, l'a manqué, a été leurrée, abattue ou s'est épuisée en vol. Quand elle atteint son but, le modèle de dégâts du domaine de la cible prend le relais (navires en 3.2, véhicules en 4.3, éclatements en 4.4, installations en 2.2). Ce sous-chapitre explique comment le logiciel décide qu'un coup porte, comment lire les lignes de résultat, ce que deviennent vos unités touchées, et ce que votre camp sait réellement des coups qu'il porte à l'ennemi.

Une règle domine tout le reste : **vous voyez la vérité sur vos unités, jamais sur celles de l'adversaire.** La fiche d'un ennemi, la carte et le Bilan des pertes ne montrent que ce que vos propres armes ont produit et que votre camp a pu constater. Seul le débriefing, à la fin de la simulation, montre la vérité de l'arbitre.

### 6.5.1 L'arrivée d'une munition

:::fiche Arrivée sur la cible
**Déclenchement** : une munition guidée passe au plus près de son but (son autodirecteur l'a accroché), ou une munition non guidée atteint son point visé.
**Ce que fait l'unité** : une munition accrochée sur une unité arrive sur elle. Sinon, l'unité ennemie la plus proche du domaine visé, à moins de 500 m de la munition, est retenue. S'il n'y en a aucune, le tir est perdu : « {0} de {1} : manqué ». Une munition sans autodirecteur propre (guidage par satellite ou inertiel) tirée sur un contact terrestre, ou sur un navire stoppé, frappe l'unité derrière le contact si elle se trouve à moins de 300 m du point d'arrivée, ou à défaut l'unité ennemie la plus proche dans ce rayon ; le point d'impact est alors tiré autour d'elle avec l'écart circulaire probable de l'arme.
**Valeurs** : rayon de recherche 500 m ; rayon d'une frappe sur coordonnées 300 m ; écart circulaire probable d'une munition guidée sans valeur publiée : 10 m (hypothèses STORM).
**Réglage** : automatique.
**IA** : identique.
**Journal** : la ligne de résultat (6.5.3).
**Limites** : une munition leurrée n'atteint sa cible que si celle-ci reste tout près du leurre : dans 2,5 rayons létaux pour un aéronef (leurre remorqué), dans 12 m pour une unité de surface ; sinon « leurré ». Une bombe à coordonnées ne suit pas un navire en route : contre lui, elle tombe sur le point visé.
:::

La **distance de passage**, affichée entre parenthèses dans le journal, combine l'écart géométrique au plus court passage et une erreur de guidage tirée au sort. Cette erreur dépend de l'autodirecteur, de la manœuvre de la cible et de la manœuvre qui reste au missile ; elle double quand le missile se guide sur un brouilleur (angles seuls), et croît quand un guidage par satellite est brouillé (8.3). Le modèle est le même que pour les intercepteurs (6.4.5).

### 6.5.2 Le coup au but selon la cible

Le coup porte si la distance de passage, ou le point d'impact, tombe dans la **zone de coup au but** de la cible. Elle dépend de la cible et de l'arme :

| Cible | Missile, bombe, roquette | Torpille, grenade anti-sous-marine | Rafale de canon |
|---|---|---|---|
| Aéronef | détruit avec une probabilité exp(−(passage / R)²), endommagé jusqu'à 2 R (R : rayon létal de la charge, 6.4.5) | — | nombre de coups au but tiré au sort sur une surface de 10 m² ; chaque coup peut le détruire selon la charge de l'obus |
| Navire de surface | demi-largeur de la coque vue de la trajectoire, 12 m au moins (fiche ci-dessous) | même zone, ou 60 % du rayon létal si c'est plus | surface présentée selon la taille du navire : 600 m² pour 4 000 t et plus |
| Sous-marin | 6 m | 6 m, ou 60 % du rayon létal si c'est plus | — |
| Véhicule, unité terrestre | 5 m, ou le rayon létal de la charge pour une bombe ou une roquette | — | 8 m² |
| Installation | rayon de son emprise, augmenté du rayon létal pour une bombe ou une roquette | — | 8 m², comme un véhicule |

Ces surfaces et rayons sont des hypothèses STORM. Une bombe ou une roquette tombe selon son écart circulaire probable (donnée de la base) ; une salve de grenades anti-sous-marines couvre le point visé selon sa gerbe (3.4). Les tirs directs entre unités terrestres suivent leur propre probabilité de toucher (4.3.2), et le tir indirect ses éclatements (4.4.4).

:::fiche Coup au but sur un navire : la coque vue de la trajectoire
**Déclenchement** : un missile, une bombe, une roquette ou une torpille arrive sur un navire de surface.
**Ce que fait l'unité** : la coque est un rectangle de longueur L (donnée de la base) et de largeur L / 8, orienté selon le cap du navire. La zone de coup au but est la moitié de la largeur que ce rectangle présente vu de la trajectoire de la munition : la moitié de la longueur quand la munition arrive par le travers, la moitié de la largeur quand elle arrive par l'étrave ou par la poupe, une valeur intermédiaire entre les deux.
**Valeurs** : rapport longueur sur largeur de 8 (les bâtiments de guerre vont de 7 à 9) ; jamais moins de 12 m (hypothèses STORM).
**Réglage** : automatique.
**IA** : identique.
**Journal** : « coup au but (passage {0} m) » ou « manqué (passage {0} m) » (6.5.3).
**Limites** : la coque n'a pas de hauteur : un missile qui passe au-dessus d'un petit navire, dans la zone, le touche. La superstructure n'est pas distinguée de la coque ; la tranche touchée est choisie ensuite par le modèle d'avaries selon le relèvement de l'arme (3.2.2).
:::

Calcul selon ces règles pour une frégate de 130 m : par le travers, la zone vaut 65 m ; à 45° de l'axe, environ 52 m ; par l'étrave, la demi-largeur de 8 m est portée au minimum de 12 m. Un missile dont l'erreur de guidage est de l'ordre de 10 m touche donc presque à coup sûr par le travers, et peut manquer par l'avant.

:::conseil
Un navire qui présente l'étrave à une salve réduit sa zone de coup au but à son minimum. Inversement, faites arriver vos missiles par le travers d'un navire dont vous connaissez le cap.
:::

### 6.5.3 Lire une ligne de résultat

Une ligne de résultat d'un tir de missile, de bombe, de roquette, de torpille ou de canon s'écrit « {arme} → {cible} : {résultat}{passage} ». La cible est nommée par son nom si c'est une de vos unités, par son numéro de contact (« contact C12 ») si votre camp la suit, sinon « une cible ».

| Texte | Sens |
|---|---|
| « coup au but (passage {0} m) », « {0} coups au but » | la munition, ou {0} obus d'une rafale, a porté ; les effets suivent le modèle de dégâts de la cible |
| « détruit (passage {0} m) » | aéronef abattu |
| « endommagé, mission avortée (passage {0} m) » | aéronef touché sans être abattu : il abandonne sa mission et rentre à sa base (2.1) |
| « manqué (passage {0} m) » | la munition est arrivée, mais hors de la zone de coup au but |
| « aucun obus au but sur {0} tirés » | aucun obus de la rafale n'a porté (pas de distance de passage pour une rafale) |
| « sans effet (pas de modèle d'effet de cette arme contre cette cible) » | arme qui n'a pas de modèle d'effet contre ce domaine : elle ne fait rien |
| « {0} de {1} : manqué » | aucune unité du domaine visé à l'arrivée |
| « {0} de {1} : cible disparue » | la cible visée (unité, unité derrière le contact, ou munition à intercepter) a déjà été détruite par un autre tir |
| « {0} de {1} : à court d'énergie », « … : hors de portée », « … : écrasé au sol » | munition épuisée ou perdue avant d'arriver (6.2.2) |
| « {0} de {1} : leurré », « {0} de {1} détourné par un leurre » | munition attirée par un leurre (6.4.6) |
| « {0} de {1} abattu en vol » | munition détruite par la défense adverse (6.4) |

Les tirs directs et les éclatements ont leurs propres lignes : « sans pénétration », « endommagé », « détruit », « détruit, explosion des munitions », avec la face et les épaisseurs (4.3.8) ; « {0} → {1} : sans effet (éclatement à … m) » pour un obus tombé trop loin (4.4.4).

**Touché sans effet.** Un coup au but n'est pas un dégât : il apporte ses points de dommage au modèle de la cible, qui peut n'en tirer aucune avarie visible. Un navire touché perd des points de dommage et peut ne perdre aucun système (3.2.3) ; un char touché de face peut ne pas être percé (« sans pénétration », 4.3.8) ; une installation ne passe hors service qu'au-delà de son seuil (6.5.4). Les avaries de vos unités suivent la ligne de résultat (« {0} : {1} hors service », « {0} : {1} détruit ») ; celles de l'ennemi n'apparaissent jamais dans le journal.

### 6.5.4 L'état d'une unité après un coup

Une unité passe par quatre états, qui ne se lisent pas de la même façon selon qu'elle est à vous ou à l'adversaire :

| État | Ce qui se passe | Où le lire pour vos unités |
|---|---|---|
| **Touchée** | un coup au but a porté, sans avarie visible | « coup au but » dans le journal ; barre d'intégrité de la fiche entamée |
| **Endommagée** | un système est hors service ou détruit, un incendie ou une voie d'eau est ouvert, un véhicule a perdu mobilité, armement, optique ou équipage | lignes d'avarie du journal ; bloc « État » de la fiche ; pictogrammes sous le symbole (5.3.4) |
| **Hors service** | une installation ou un système terrestre ne fonctionne plus jusqu'à sa remise en service | « hors service, remise en service dans {0} min » dans la fiche |
| **Détruite** | l'unité est perdue | « {0} coule » ou « {0} est détruit » ; épave sur la carte |

Les règles détaillées sont celles de chaque domaine : un navire peut être **hors de combat** (3.2.6) tout en restant à flot et en tirant ; un aéronef endommagé rentre ; un véhicule terrestre ne répare rien (4.3.8, 4.5).

:::fiche Hors service et remise en service
**Déclenchement** : une installation (piste, abri, hangar, réservoir, dépôt, site industriel, caserne, poste de commandement) perd une part de ses points de dommage au-delà de son seuil ; ou un système terrestre non blindé (lanceur, radar, site) est endommagé par un éclatement.
**Ce que fait l'unité** : ses capteurs s'éteignent, ses lanceurs ne tirent plus et ses salves en cours sont abandonnées jusqu'à la remise en service. Ensuite, ses capteurs reprennent l'état qu'ils avaient, un système terrestre retrouve sa mobilité et son armement, et une installation garde la moitié des dégâts qui l'avaient mise hors service (les cratères sont comblés, les débris restent). Elle n'est détruite que lorsque tous ses points sont perdus.
**Valeurs** : seuil et délai de réparation propres à chaque type d'installation (2.2.2).
**Réglage** : automatique.
**IA** : identique.
**Journal** : « {0} hors service (remise en service dans {1}) », puis « {0} remis en service » ; une installation ennemie mise hors service n'apparaît que si votre camp la suit.
**Limites** : une unité déjà hors service ne voit pas son délai prolongé par un nouveau coup ; seule sa destruction compte alors.
:::

Les systèmes d'un navire mis hors service reviennent d'eux-mêmes au bout de 10 minutes, sous conditions (3.2.3). Dans la fiche, le bloc **« État »** donne la barre d'intégrité et, pour un navire, le schéma **« Compartiments »** avec les zones touchées, en feu, envahies ou détruites (3.2.7) ; pour un véhicule, la **« Vue de dessus »** et les lignes mobilité, armement, optiques et équipage (vol. 1, 12.4.4). Dans la rubrique « Armement », un lanceur hors service porte la mention « hors service ».

:::conseil
Réglez l'arrêt automatique « dommages graves (plus de la moitié) » : le temps s'arrête dès qu'une de vos unités perd la moitié de ses points (« {0} gravement endommagé »), le temps de décider si elle se replie.
:::

### 6.5.5 L'évaluation vue par le camp

:::fiche Évaluation des dégâts infligés
**Déclenchement** : à chaque événement du journal qui concerne un coup de votre camp.
**Ce que fait l'interface** : elle attribue à chaque unité ennemie le niveau le plus haut que vos coups ont atteint, sans jamais le faire redescendre :

| Niveau | Fiche du contact | Atteint quand |
|---|---|---|
| aucun | « aucun dégât constaté » | aucune de vos munitions ne l'a atteint |
| touché | « touché, effet inconnu » | une de vos munitions, ou une de vos mines, l'a atteint |
| endommagé | « endommagé » | aéronef endommagé par vos coups, véhicule endommagé par votre tir direct, ou système mis hors service ou détruit sur une unité que vous aviez déjà touchée |
| détruit | « détruit » | abattu ou détruit par vos coups, ou coulé après les avoir reçus |

Les systèmes vus touchés sont listés par groupe (**Propulsion**, **Capteurs**, **Armes**, **Commandement**), chacun « touché » ou « détruit ».
**Valeurs** : sans objet.
**Réglage** : automatique.
**IA** : l'IA tient sa propre image ; cette évaluation est celle de votre camp.
**Journal** : bloc **« Dégâts constatés »** de la fiche d'un contact identifié (vol. 1, 7.3.4), avec la note « Ce que votre camp a pu constater des coups de ses propres armes ; l'état réel de l'unité n'est pas connu. » ; fenêtre Bilan des pertes, liste « Infligées ».
**Limites** : une unité ennemie touchée par d'autres que vous, ou qui répare ses avaries, garde le niveau que vous lui avez vu. Une avarie survenue après votre coup (incendie qui gagne, système qui lâche) compte comme constatée. Les éclatements du tir indirect n'entrent pas dans l'évaluation, et un véhicule frappé par une bombe ou un missile y reste « touché » quel que soit l'effet de l'éclatement : lisez alors le journal.
:::

Sur la fiche, une barre complète la mention : aux trois quarts pour « touché », à moitié pour « endommagé », pleine pour « détruit ». Pour un véhicule de combat identifié, la vue de dessus n'est colorée qu'au niveau constaté, jamais selon ses dégâts réels.

**Sur la carte**, le niveau s'écrit sous le contact : « touché » en jaune, « endommagé » en orange, « détruit » en rouge. Quand le niveau monte, un éclair ambré marque le contact (option « Éclairs d'impact sur la carte », vol. 1, 17) ; un éclair rouge marque de même une de vos unités qui vient d'être touchée.

**Quand le contact est perdu**, l'évaluation ne disparaît pas aussitôt. Dès que le contact n'est plus dessiné comme un point (perdu, réduit à un relèvement, ou vieux de plus de 10 minutes), la mention reste à l'endroit où il a été vu pour la dernière fois, **grisée**, précédée du signe ⊘ et suivie de l'heure du coup, par exemple « ⊘ endommagé · 10:42 ». Elle s'estompe en 5 minutes. La fiche du contact, elle, n'est plus accessible : « Contact perdu ou plus identifié. ». Dans le Bilan des pertes, l'unité garde le nom sous lequel vous la connaissiez, ou « contact perdu de vue ».

:::attention
« Touché » ne veut pas dire « neutralisé ». Un navire qui a encaissé un missile sans avarie visible reste « touché, effet inconnu » et peut encore tirer. Tant que la fiche ne dit pas « détruit », comptez la cible comme dangereuse.
:::

### 6.5.6 Après coup : le journal et le débriefing

Le **Journal des engagements** (vol. 1, 8.2) garde toute l'histoire des tirs. Pour relire l'issue d'un engagement :

- le filtre **coups au but** ne garde que les coups au but, les avaries et les pertes ; le filtre **tirs** montre au contraire les départs, les tirs manqués, leurrés ou perdus ;
- **Regrouper les répétitions** réunit en une ligne les résultats identiques rapprochés, distance de passage mise à part, avec leur nombre (« ×4 ») ;
- vos trois dernières pertes restent épinglées en tête de la fenêtre.

Le journal montre ce que votre camp connaît : vos tirs et leurs résultats, les coups que vos unités reçoivent, et la perte d'une unité ennemie que vous suiviez. Il ne montre ni les avaries de l'ennemi, ni le départ de ses munitions : un tir adverse n'apparaît qu'à son résultat sur l'une de vos unités.

Le **débriefing** (vol. 1, 16) reprend ces résultats sous deux formes :

| Onglet | Ce qu'il montre |
|---|---|
| **Pertes et munitions** | vos pertes réelles, les pertes infligées telles que votre camp les a constatées (même évaluation que 6.5.5), les munitions tirées |
| **Chronologie** | les coups au but, avaries et pertes, dans l'ordre du temps, sous la forme du journal ; les unités perdues hors combat en fin de liste |

En cours de simulation, la chronologie se limite à ce que sait votre camp (« Simulation en cours : le débriefing ne montre que ce que sait ton camp… »). À la fin, elle montre la vérité de l'arbitre, les deux camps compris : c'est là seulement que vous apprenez si le navire « touché, effet inconnu » avait perdu son radar, ou si le contact « détruit » l'était vraiment. L'onglet **Pertes et munitions**, lui, reste toujours celui de votre camp.

:::conseil
Après un engagement naval, comparez l'onglet **Pertes et munitions** et la **Chronologie** de fin : l'écart entre ce que vous avez cru infliger et ce qui s'est passé mesure la valeur de votre évaluation, et vous dit s'il fallait tirer une deuxième salve.
:::

### 6.5.7 Limites

- La zone de coup au but d'un navire est un rectangle plat ; ni la hauteur de la coque, ni la superstructure, ni la gîte n'interviennent.
- Le niveau constaté ne redescend jamais : une installation ennemie remise en service reste « endommagée » pour votre camp.
- L'évaluation ne tient compte que de vos coups : il n'y a pas de reconnaissance après frappe par drone ou satellite qui viendrait la corriger.
- Les surfaces présentées aux canons, les zones de coup au but et les rayons de recherche sont des hypothèses STORM.
