# 2. Votre première simulation

Ce chapitre vous fait conduire une première simulation de bout en bout, sur un scénario intégré court : **Raid sur la Baltique**. Il ne cherche pas à vous apprendre à la gagner, mais à vous faire passer une fois par chaque geste de base de l'interface : lancer un scénario, lire le briefing, sélectionner une unité, régler le temps, réagir à un arrêt, donner un ordre, suivre le journal, sauvegarder, lire le débriefing.

Chaque étape renvoie au chapitre qui la détaille. Vous pouvez suivre le pas-à-pas d'une traite, en une petite heure, ou vous arrêter à chaque renvoi pour lire le chapitre correspondant.

| Étape | Ce que vous faites | Chapitre |
|---|---|---|
| 1 | lancer le scénario depuis l'accueil | 1 |
| 2 | lire le briefing | 1 |
| 3 | regarder la carte et l'ordre de bataille | 5 |
| 4 | sélectionner un navire et lire sa fiche | 6 |
| 5 | régler les arrêts automatiques | 4 |
| 6 | lancer le temps et accélérer | 4 |
| 7 | réagir à un arrêt et ouvrir la fenêtre Contacts | 4 et 7 |
| 8 | donner un ordre de déplacement, puis une mission aux chasseurs | 6 et 9 |
| 9 | suivre le journal des engagements | 8 |
| 10 | avancer le temps jusqu'à une échéance | 4 |
| 11 | sauvegarder | 3 |
| 12 | lire le débriefing | 16 |

Les touches citées sont celles du jeu de touches par défaut (annexe A).

## 2.1 Le scénario

**Raid sur la Baltique** se déroule le 15 février 2027, à partir de 10:00 Z (11 h à l'heure locale), au milieu de la mer Baltique, entre l'île de Gotland et Kaliningrad. Sa description, telle que l'affiche l'écran d'accueil, annonce le programme : « Février 2027, 11 h : raid antinavire contre un groupe naval, combat aérien, sous-marin en embuscade ».

Vous commandez le camp bleu, soit cinq unités :

- trois navires : **Sachsen**, **Iver Huitfeldt** et **Visby** ;
- deux avions de combat Gripen, **Viking 1** et **Viking 2**, partis de la base de Ronneby, en Suède.

Le camp rouge suit des ordres écrits dans le scénario : l'écran d'accueil l'indique par la mention « forces adverses scriptées ». Ni l'accueil ni le briefing ne disent ce qu'il engage : vous le découvrirez au fil des contacts.

La simulation dure trois heures. Le scénario fixe quatre objectifs à votre camp : protéger la frégate **Sachsen**, la frégate **Iver Huitfeldt** et la corvette **Visby**, et couler le sous-marin **Kilo** qui attend en embuscade. Le camp rouge a les siens : couler vos deux frégates et garder son sous-marin. Le verdict se fera sur le score des objectifs de chaque camp (chapitre 16, section 16.2.3).

:::conseil
Si vous changez d'avis en cours de route, rien n'est perdu : vous pouvez relancer le scénario depuis l'accueil autant de fois que vous le voulez. Une simulation intégrée ne modifie jamais le scénario d'origine.
:::

## 2.2 Lancer la simulation

### Étape 1 : choisir le scénario

À l'ouverture de STORM, l'écran d'accueil s'affiche par-dessus la carte (chapitre 1, section 1.5). S'il est fermé, rouvrez-le par **STORM › Accueil**.

1. Cliquez sur **Nouvelle simulation**, à gauche, si la liste des scénarios n'est pas déjà affichée.
2. Sous l'onglet **Scénarios**, cliquez sur **Raid sur la Baltique**. Le résumé apparaît dans la colonne de droite : nom, date, description, vos forces, la mention « forces adverses scriptées » pour le camp rouge, la météo et vos quatre objectifs.
3. Cliquez sur **Lancer la simulation** (un double-clic sur la ligne fait la même chose).

Un écran de chargement s'affiche, la carte se cadre sur vos forces, puis la fenêtre **Briefing** s'ouvre. La simulation est **en pause** : rien ne bouge tant que vous ne lancez pas le temps.

### Étape 2 : lire le briefing

Le briefing reprend, de haut en bas :

- le nom du scénario, sa date de début et sa description ;
- **Vos forces**, comptées par nature d'unité : **aérien 2**, **surface 3** (section 1.5.4) ;
- **Météo** : « vent du 250° à 15 kt, couverture 3/8, visibilité 20 km, -2 °C » ;
- **Réalisme** : les réglages de réalisme en vigueur pour cette simulation (chapitre 17, section 17.2) ;
- **Vos objectifs** : les quatre objectifs du scénario, chacun avec sa nature (*protéger*, *détruire*) et son état, « en attente » au départ ;
- l'encadré **Pour commencer**, qui résume les gestes de base.

Comme le camp rouge n'est pas commandé par l'IA, le briefing n'a pas de rubrique **Adversaire**.

Ne cliquez pas encore sur **Lancer le temps** : vous allez d'abord faire le tour de vos forces. Fermez le briefing par sa croix, ou laissez-le ouvert dans un coin de l'écran. Vous le retrouverez à tout moment par **STORM › Briefing**.

## 2.3 Faire le tour de vos forces

### Étape 3 : la carte et l'ordre de bataille

Prenez le temps de regarder la carte (chapitre 5). Vos trois navires sont groupés au sud de Gotland ; vos symboles sont à la couleur de votre camp. Faites rouler la molette pour zoomer, faites glisser la carte pour la déplacer. Si les noms ne s'affichent pas, rapprochez la carte ou appuyez sur **\*** (**Affichage › Afficher / masquer les noms**).

Ouvrez ensuite l'**ordre de bataille** avec **F6** (chapitre 5, section 5.9). La fenêtre range vos unités par milieu : une branche **aérien** avec les deux Gripen, une branche **surface** avec les trois navires. Son titre donne le nombre d'unités en service sur le total : 5/5 pour l'instant.

:::conseil
Placez les fenêtres où elles vous gênent le moins, par exemple sur les bords de la carte. STORM les rouvre là où vous les avez laissées (chapitre 3, section 3.5).
:::

### Étape 4 : sélectionner un navire et lire sa fiche

Dans l'ordre de bataille, **double-cliquez** sur **Sachsen** : le navire est sélectionné et la carte se centre sur lui. Sur la carte, il est entouré ; au milieu du bandeau du bas, son nom s'affiche (chapitre 3, section 3.4.1).

Ouvrez la **fiche d'unité** avec **F2** (chapitre 6, section 6.2). Elle se lit de haut en bas :

- l'en-tête, avec la vignette, le nom et la classe du navire ;
- le bandeau d'état : **Tâche** (ce que fait le navire en ce moment), **État**, **Vitesse**, **Cap**, **Armement** et la jauge de carburant ;
- quatre onglets : **Situation** (raisonnement de l'unité, position, bloc **État** avec le schéma des compartiments), **Commandes** (**Conduite**), **Tactique** (**Armement**, **Règles**, **Émissions**, **Capteurs**) et **Matériel** (type, présentation repliable et photo). Cliquez sur chacun pour en faire le tour.

Les noms soulignés, comme celui d'une arme ou d'un capteur, ouvrent la fiche du matériel dans la base. Ce que valent ces capteurs et ces armes est décrit dans le volume 2 (chapitres 5 et 6).

Essayez ensuite **Début** et **Fin** : ces touches sélectionnent l'unité suivante ou précédente de votre camp et centrent la carte sur elle. La fiche suit la sélection. En passant sur **Viking 1**, regardez la case **Tâche** du bandeau : les deux Gripen ont reçu du scénario une patrouille aérienne au sud de Gotland. Leur bandeau montre aussi une case **Altitude** et un repère de retour sur la jauge de carburant, propres aux aéronefs (chapitre 6, section 6.2.1).

Pour voir ce que couvre une unité, cochez **Affichage › Portées de l'unité sélectionnée** : des cercles de portée de ses capteurs et de ses armes s'affichent autour d'elle (chapitre 5, section 5.4.2). Décochez-la quand vous avez vu.

## 2.4 Préparer le temps

### Étape 5 : régler les arrêts automatiques

Ouvrez **Temps › Arrêts automatiques…** (chapitre 4, section 4.2). Vérifiez que la première ligne, **Arrêts automatiques activés**, est cochée. Pour ce scénario, les réglages par défaut conviennent ; assurez-vous simplement que ces deux lignes sont cochées :

- **nouveau contact ennemi** ;
- **arme ennemie en approche (30 km)**.

Chaque clic coche ou décoche une ligne, et un message confirme le changement. Refermez la liste en cliquant ailleurs. Ces réglages sont conservés d'une session à l'autre.

## 2.5 Lancer le temps

### Étape 6 : lancer le temps et accélérer

Appuyez sur la **barre d'espace**, ou sur **Lancer le temps** dans le briefing s'il est encore ouvert : l'horloge part, et le briefing se ferme de lui-même. Le bandeau du temps, en haut, affiche l'heure de la simulation et le palier de compression, ×1 au départ (chapitre 3, section 3.3).

À ×1, une seconde réelle vaut une seconde simulée : vos navires avancent à peine. Appuyez deux ou trois fois sur **+** pour passer à ×5 ou ×15 (chapitre 4, section 4.1.2). La touche **−** revient au palier précédent. Les symboles se mettent à glisser sur la carte : les navires font route vers l'est, les Gripen tournent sur leur patrouille.

N'hésitez pas à remettre en pause avec la barre d'espace pour regarder la carte ou une fiche à tête reposée : toute l'interface reste disponible le temps arrêté.

## 2.6 Le premier arrêt

### Étape 7 : réagir à un arrêt, ouvrir la fenêtre Contacts

Tôt ou tard, l'horloge s'arrête d'elle-même. Un encart apparaît dans le bandeau du bas : « Arrêt automatique · » suivi de la raison, par exemple un nouveau contact (chapitre 4, section 4.2.1).

1. Cliquez sur **Aller à** dans l'encart : la carte se centre sur l'événement.
2. Ouvrez la fenêtre **Contacts** avec **F3** (chapitre 7, section 7.2). Chaque ligne est un contact que votre camp tient : son numéro (C1, C2…), son type, son stade de classification (« détecté », « classé » ou « identifié »), sa vitesse et son cap, l'erreur sur sa position, les capteurs qui le suivent et son âge.
3. Cliquez sur une ligne : la carte se centre sur le contact.
4. Sur la carte, passez le pointeur sur le symbole du contact pour lire son infobulle (chapitre 7, section 7.1.7). S'il est identifié, un clic sur lui ouvre sa fiche.

Ce que vos capteurs savent d'un contact, et pourquoi il passe d'un stade à l'autre, est expliqué dans le volume 2 (chapitre 5, section 5.4).

Quand vous avez vu ce qu'il fallait voir, relancez le temps avec la barre d'espace. Le palier de compression n'a pas changé. D'autres arrêts suivront : à chaque fois, le même réflexe, **Aller à**, un coup d'œil aux contacts, puis la barre d'espace.

:::attention
Si les arrêts deviennent trop fréquents, ne coupez pas l'interrupteur général : décochez plutôt l'événement qui revient sans cesse (chapitre 4, section 4.2.2). Sans arrêts automatiques, un engagement peut se dérouler entièrement pendant que la compression est élevée.
:::

## 2.7 Donner des ordres

### Étape 8 : un ordre de déplacement, puis une mission

Vos unités suivent déjà les ordres du scénario : les navires font route, les Gripen patrouillent. Rien ne vous oblige à les changer ; cette étape sert à découvrir les deux façons de donner un ordre. Mettez le temps en pause avec la barre d'espace.

**Envoyer un navire quelque part** (chapitre 6, section 6.5) :

1. Sélectionnez **Visby**, par exemple d'un clic sur son symbole ou dans l'ordre de bataille.
2. Sur la carte, à l'endroit où vous voulez l'envoyer, **maintenez le bouton gauche immobile** un court instant : un anneau se remplit sous le pointeur, puis le **menu radial** s'ouvre (chapitre 6, section 6.3).
3. Choisissez **Aller ici (1)**. La ligne **Tâche** de la fiche change aussitôt.

Vous pouvez aussi appuyer sur **Inser**, puis cliquer la destination. Par défaut, un simple clic sur la carte ne déplace pas l'unité : un message vous rappelle alors ces deux moyens. Pour arrêter le navire, appuyez sur **L**.

**Confier une patrouille aux Gripen** (chapitre 9, section 9.1) :

1. Dans l'ordre de bataille, cliquez sur **Viking 1**, puis **Ctrl** + clic sur **Viking 2** : les deux avions sont sélectionnés, et le bandeau affiche « groupe de 2 unités ».
2. Ouvrez la fenêtre **Missions et objectifs** avec **F11**.
3. Dans **Nouvelle mission**, laissez allumé **patrouille aérienne**, et l'altitude proposée. Vérifiez que la case **y affecter la sélection (2)** est cochée.
4. Cliquez sur **Tracer la zone sur la carte**. Le curseur passe en croix : **appuyez** au centre de la zone voulue, **glissez** pour en fixer le rayon, **relâchez**.

La zone de messages confirme la création. La mission reçoit un nom court, par exemple **CAP-1**. Sa zone est dessinée sur la carte à la couleur de votre camp, avec son nom, son type et le nombre d'unités affectées. Dans la fiche d'un des Gripen, la ligne **Mission** la mentionne désormais. Pour retirer un avion de sa mission, sélectionnez-le et appuyez sur **U**.

Ce que fait un avion en patrouille, et comment choisir la zone ou l'altitude, est décrit dans le volume 2 (chapitre 2, section 2.3). Relancez le temps.

## 2.8 Suivre les engagements

### Étape 9 : le journal des engagements

Ouvrez le **journal des engagements** avec **F4** (chapitre 8, section 8.2). Chaque ligne commence par l'heure de la simulation et décrit un événement : un tir, un coup au but, une avarie, une perte. Les lignes les plus récentes sont en haut.

La rangée de boutons filtre ce qui s'affiche : **tout**, **pertes**, **coups au but**, **tirs**… La case **mes unités seulement** ne garde que ce qui concerne votre camp. Les trois dernières pertes de vos unités restent épinglées en tête de la fenêtre.

Gardez le journal ouvert pendant les phases actives : il dit ce qui se passe quand la carte va trop vite pour le suivre. En complément, la fiche d'unité montre l'**État** de l'unité sélectionnée, et l'ordre de bataille marque « détruit » une unité perdue.

Vos unités tirent d'elles-mêmes selon leurs **règles d'engagement**, affichées dans la partie **Règles** de leur fiche (chapitre 8, section 8.1). Vous pouvez aussi désigner vous-même une cible : un clic droit sur un contact ouvre un menu dont la première entrée est **Attaquer (N)** (chapitre 6, section 6.6). Le fonctionnement des engagements est décrit au volume 2, chapitre 6.

## 2.9 Avancer et sauvegarder

### Étape 10 : avancer jusqu'à une échéance

Quand le calme revient, inutile de surveiller la carte minute par minute. Ouvrez **Temps › Avancer jusqu'à…** et choisissez **Avancer de 1 h** (chapitre 4, section 4.3). STORM passe au palier max, relance le temps et affiche « Avance rapide jusqu'à » suivi de l'heure visée. À l'heure atteinte, il remet en pause et revient à votre palier d'avant.

Les arrêts automatiques restent actifs pendant l'avance : si un nouveau contact apparaît, le temps s'arrête et l'avance est abandonnée.

### Étape 11 : sauvegarder

Appuyez sur **Ctrl+S** (**STORM › Sauvegarder**) à n'importe quel moment (chapitre 3, section 3.7). La simulation n'est pas interrompue. Un message confirme la sauvegarde, avec son nom, formé à partir du temps écoulé (par exemple `storm-J0-014500` pour 1 h 45 min après le début), et sa taille. Le fichier est rangé dans `Documents\STORM\sauvegardes`.

Pour reprendre plus tard, **Ctrl+O** (**STORM › Charger…**) ou le bouton **Charger une sauvegarde** de l'accueil.

## 2.10 La fin et le débriefing

### Étape 12 : lire le débriefing

À 13:00 Z, trois heures après le début, la simulation atteint sa fin. L'horloge s'arrête, l'encart du bandeau affiche « Fin de la simulation · heure de fin du scénario atteinte » suivi du verdict, et la fenêtre **Débriefing** s'ouvre d'elle-même (chapitre 4, section 4.4.2). Si la fin vous surprend en pleine avance rapide, l'avance est abandonnée.

Le débriefing a quatre onglets (chapitre 16) :

- **Résultat** : la fin atteinte, le verdict et, pour chaque camp, la part d'unités perdues. C'est le score des objectifs qui décide : le camp qui a le meilleur score l'emporte, et l'écart dit si la victoire est décisive (section 16.2.3) ; la liste des objectifs de chaque camp dit lesquels sont atteints ou manqués (section 16.2.4).
- **Pertes et munitions** : vos pertes, les coups que vous avez portés, les munitions tirées.
- **Chronologie** : les coups au but, avaries et pertes des deux camps, dans l'ordre du temps.
- **Intentions de l'IA** : sans objet ici, puisque le camp rouge n'est pas commandé par l'IA.

L'encart de fin propose aussi **Continuer quand même**, qui relance le temps sans changer le verdict : vous pouvez ainsi suivre vos Gripen jusqu'à leur retour (chapitre 4, section 4.4.3).

:::attention
Le débriefing montre la vérité de l'arbitre, les deux camps compris. Vous pouvez l'ouvrir en cours de simulation par **STORM › Débriefing**, mais il vous révélerait ce que votre image tactique ignore. Pour votre première simulation, gardez-le pour la fin.
:::

## 2.11 Si vous êtes perdu

Trois aides restent à portée de touche pendant toute la simulation :

| Touche | Fenêtre | Ce qu'elle vous dit |
|---|---|---|
| **Shift+F8** | À traiter | ce qui demande votre attention (chapitre 9, section 9.5) |
| **Shift+F10** | Raisonnement de l'unité | pourquoi une unité agit comme elle le fait (chapitre 9, section 9.6) |
| **Ctrl+K** | Palette de commandes | n'importe quelle commande, unité ou contact, retrouvé par son nom (chapitre 3, section 3.6) |

Une fois ce tour terminé, vous connaissez l'essentiel de l'interface. Les chapitres 3 à 9 reprennent chaque geste en détail. Pour un scénario plus riche, l'annexe B présente les onze autres scénarios intégrés. **Groupe aéronaval en Baltique** vous confie un porte-avions, son escorte et ses avions embarqués, **L'IA à Kaliningrad** vous oppose un adversaire commandé par l'IA (volume 3).
