# 17. Les options

Les réglages de STORM sont réunis dans une seule fenêtre, la fenêtre **Options**. On y choisit le niveau de réalisme des prochaines simulations, l'affichage de la carte, les arrêts automatiques, les unités de mesure, l'heure, la langue, le son et les raccourcis clavier. Ce chapitre décrit cette fenêtre section par section, dans l'ordre où elle les présente, et dit pour chaque réglage à quel moment il prend effet.

Seules les données géographiques ont leur propre fenêtre ; elle est présentée au chapitre 1 (section 1.3.3).

## 17.1 La fenêtre Options

### 17.1.1 L'ouvrir

Plusieurs commandes ouvrent la même fenêtre :

| Commande | Où |
|---|---|
| Options… | menu Options |
| Réalisme (délais, réseaux, réflexes)… | menu Options |
| Carte et affichage… | menu Options |
| Unités de mesure… | menu Options |
| Heure Zulu ou locale… | menu Options |
| Raccourcis clavier… | menu Options |
| Raccourcis | menu Aide |

Quelle que soit la commande choisie, la fenêtre s'ouvre en entier : les sections se suivent de haut en bas et vous faites défiler la fenêtre jusqu'à celle qui vous intéresse. Comme les autres fenêtres de STORM, elle se place où vous voulez, y compris sur un second écran (section 3.5).

### 17.1.2 Sa présentation

![Le haut de la fenêtre Options : la section Réalisme (prochaine simulation), l'Espace et le début de l'Affichage](img/options.webp)

![Plus bas dans la fenêtre : fin de la simulation, unités et heure, langue, dossiers et début du Son](img/options-2.webp)

La fenêtre comprend neuf sections, toujours dans cet ordre :

1. **Réalisme (prochaine simulation)** ;
2. **Espace** ;
3. **Affichage** ;
4. **Arrêts automatiques** ;
5. **Fin de simulation** ;
6. **Unités et heure** ;
7. **Dossiers** ;
8. **Son** ;
9. **Raccourcis clavier**.

Chaque réglage occupe une ligne : son libellé à gauche, ses choix à droite, sous la forme d'une rangée de boutons dont celui qui est allumé indique la valeur en vigueur. Un clic sur un autre bouton change la valeur ; il n'y a pas de bouton « Appliquer » ni « Valider ». Sous certains réglages, une petite note rappelle ce que fait chaque choix.

### 17.1.3 Quand un réglage prend effet

| Section | Prise d'effet |
|---|---|
| Réalisme | au lancement de la **prochaine** simulation |
| Espace (orbites des satellites) | au chargement du **prochain** scénario |
| Affichage | immédiatement |
| Arrêts automatiques | immédiatement |
| Fin de simulation | durée maximale : au lancement de la **prochaine** simulation ; sauvegarde automatique : immédiatement |
| Unités et heure | immédiatement, dans toutes les fenêtres |
| Dossiers | au **prochain lancement** de STORM |
| Son | immédiatement, dans toutes les fenêtres |
| Raccourcis clavier | immédiatement ; les menus affichent aussitôt vos touches |

Les réglages qui prennent effet immédiatement s'appliquent aussi aux fenêtres déjà ouvertes : vous voyez par exemple la fiche d'unité changer d'unités de mesure pendant que vous cliquez.

## 17.2 Réalisme (prochaine simulation)

Cette section fixe la façon dont le moteur traite le commandement, les réflexes des équipages, l'espace et la géopolitique. Elle ne décrit pas leur fonctionnement : le volume 2 s'en charge, et les renvois du tableau indiquent où.

| Réglage | Choix | Par défaut | Ce qu'il active | Pour aller plus loin |
|---|---|---|---|---|
| Réseaux de commandement | complets, simplifiés, désactivés | complets | le calcul des réseaux qui relient vos unités à leur poste de commandement | volume 2, chapitre 8 |
| Délais d'ordres | selon le scénario, aucun, simplifiés, réalistes | selon le scénario | le temps que met un ordre à atteindre l'unité et à être exécuté | volume 2, section 8.1 |
| Réflexes de mes unités | oui, non | oui | les réactions automatiques de vos unités : esquive des missiles, retour sans munitions, dégagement devant une torpille, fumigènes | volume 2, section 2.5 |
| Espace (satellites) | oui, non | oui | le calcul des orbites et des passages des satellites au-dessus du théâtre | volume 2, chapitre 7 |
| Géopolitique et cyber | oui, non | oui | l'échelle d'escalade, les jauges et les opérations cyber, pour les scénarios qui les prévoient | volume 2, chapitre 9 |
| Délai des produits spatiaux | selon la priorité, aucun | selon la priorité | le délai entre une prise de vue d'un satellite et la remise de son produit | volume 2, section 7.2 |

Quelques précisions sur les choix :

- **Réseaux de commandement.** La note sous le réglage résume les trois niveaux. « Complets » tient compte du relief entre unités au sol et de l'écoute des communications ; « simplifiés » ne retient que la portée et l'horizon, recalculés toutes les 30 secondes ; « désactivés » donne à votre camp une image parfaitement partagée et des ordres sans délai.
- **Délais d'ordres.** « Selon le scénario » reprend le choix de l'auteur du scénario. Les délais n'existent que si les réseaux sont actifs : avec des réseaux désactivés, les ordres sont toujours immédiats.
- **Espace (satellites).** Sur « non », aucun calcul spatial n'est fait : pas de satellites sur la carte, pas de renseignement spatial, et les arrêts liés à l'espace sont sans objet. Le chapitre 14 décrit ce que l'espace ajoute à l'écran.
- **Géopolitique et cyber.** Ce réglage n'a d'effet que pour les scénarios qui comportent une partie géopolitique. Le chapitre 15 décrit la fenêtre correspondante.
- **Délai des produits spatiaux.** La note donne les délais : 15 minutes pour une demande urgente, 1 heure pour une demande prioritaire, 4 heures pour la routine, 1 heure pour l'écoute électronique. Sur « aucun », le produit vous parvient dès la prise de vue.

:::attention
Ces réglages sont **fixés au lancement de chaque simulation et enregistrés avec elle**. Les changer pendant une simulation ne modifie pas celle-ci : ils serviront à la prochaine que vous lancerez. Une sauvegarde rechargée garde les réglages de réalisme avec lesquels sa simulation a été lancée.
:::

Pour savoir où en est la simulation ouverte, lisez la phrase qui conclut la section : « Simulation en cours : réseaux…, délais…, réflexes…, espace…, produits spatiaux…, géopolitique… ». Elle donne les réglages réellement en vigueur, qui peuvent différer de ceux que vous venez de choisir.

:::conseil
Pour une première simulation, gardez les réglages par défaut. Si vous voulez d'abord vous concentrer sur l'interface, passez les réseaux sur « désactivés » : vos ordres s'appliquent alors sans délai, et vous n'avez pas à vous soucier des liaisons de vos unités.
:::

### 17.2.1 Espace : les orbites des satellites

La section **Espace** indique les orbites que prendront les satellites du prochain scénario chargé : « CelesTrak du JJ/MM/AAAA » quand des orbites publiques ont été téléchargées, sinon « orbites de référence STORM (aucun fichier téléchargé) ». Le bouton **Mettre à jour les orbites** télécharge les orbites du jour depuis CelesTrak ; l'avancement puis le résultat s'affichent dessous. Une simulation en cours et vos sauvegardes gardent leurs propres orbites. Le détail est au chapitre 14 (section 14.1.1).

## 17.3 Affichage

Les réglages de cette section changent l'aspect de la carte et des fenêtres, ou la façon dont la souris donne des ordres. Ils s'appliquent immédiatement.

| Réglage | Choix | Par défaut | Effet |
|---|---|---|---|
| Portées affichées | armes et capteurs, armes, capteurs | armes et capteurs | les cercles de portée tracés autour de l'unité sélectionnée |
| Fenêtres condensées | oui, non | non | resserre les lignes et allège les caractères de toutes les fenêtres |
| Éclairs d'impact | oui, non | oui | affiche un éclair sur la carte à l'endroit d'un impact |
| Trait munition – tireur | oui, non | oui | trace un trait pointillé très fin entre une munition en vol et son tireur |
| Déplacer par simple clic | oui, non | non | un clic sur la carte envoie la sélection à l'endroit cliqué |
| Fil d'altitude des aéronefs | oui, non | oui | sur la carte inclinée, dessine chaque aéronef à son altitude, relié au sol par un fil |
| Délai du menu radial | de 0,3 à 1,5 s | 0,6 s | le temps d'appui avant l'ouverture du menu radial |

**Portées affichées.** Les cercles de portée n'apparaissent que si la couche « Portées de l'unité sélectionnée » est active dans le menu Affichage (section 5.4). Ce réglage choisit seulement lesquels sont tracés : ceux des armes, ceux des capteurs, ou les deux. Ce que représentent ces cercles est expliqué au volume 2, section 6.2.

**Fenêtres condensées** et **Éclairs d'impact** existent aussi comme cases à cocher dans le menu Options ; les deux endroits agissent sur le même réglage. Le mode condensé est utile sur un petit écran ou quand de nombreuses fenêtres entourent la carte (section 3.5.4).

**Trait munition – tireur.** Le trait n'apparaît que lorsque le tireur est sélectionné ou que vous survolez la munition avec la souris. Il permet de savoir d'un coup d'œil qui a tiré quoi quand plusieurs munitions sont en vol.

**Déplacer par simple clic.** Par défaut, un clic sur un point vide de la carte ne donne aucun ordre de déplacement. Vous envoyez alors une unité par l'entrée « Aller ici » du menu radial, ou par la commande « Aller à (cliquer la destination) » (touche **Inser**) suivie d'un clic sur la destination (chapitre 6). Si vous activez le réglage, un simple clic sur la carte envoie directement la sélection à l'endroit cliqué.

:::attention
Avec « Déplacer par simple clic » activé, un clic de trop sur la carte déplace l'unité sélectionnée. Si vous cliquez souvent sur la carte pour la parcourir ou pour désélectionner, laissez ce réglage sur « non ».
:::

**Fil d'altitude des aéronefs.** Ce réglage concerne la carte inclinée : chaque aéronef (les vôtres, les groupes aériens et les contacts aériens) y est dessiné à son altitude et relié au sol par un fil léger. Il correspond à l'entrée « Avions en altitude (vue inclinée) » du menu Affichage (section 5.5).

**Délai du menu radial.** Le curseur va de 0,3 à 1,5 seconde par pas de 0,1 seconde ; la valeur choisie s'affiche à droite. Un délai court ouvre le menu radial plus vite, mais au risque de l'ouvrir sans le vouloir ; un délai long fait l'inverse. Le menu radial est décrit au chapitre 6.

## 17.4 Arrêts automatiques et fin de simulation

### 17.4.1 Arrêts automatiques

La section reprend les réglages de la fenêtre **Temps › Arrêts automatiques…**, décrite au chapitre 4 (section 4.2) :

- en tête, l'interrupteur général **Arrêt automatique sur événement** (« oui » par défaut) ;
- dessous, un réglage oui / non par type d'événement : nouveau contact ennemi, arme ennemie en approche, perte d'une unité, dommages graves, mission accomplie ou échouée, mission lancée par son enchaînement, carburant au seuil, satellite adverse, dépassement adverse, intrusion cyber détectée, jauge critique, événement du scénario, unité attaquée sans pouvoir riposter.

Tous les types sont réglés sur « oui » par défaut, sauf « Satellite adverse ». Quand l'interrupteur général est sur « non », les lignes par type s'affichent grisées et ne se modifient plus : le temps ne s'arrête plus de lui-même, mais vos réglages par type sont conservés pour le jour où vous rallumez l'interrupteur.

Les deux endroits agissent sur les mêmes réglages. Seul l'arrêt « Tir balistique détecté » ne figure pas ici : il se règle depuis le menu Temps (section 4.2.3).

### 17.4.2 Fin de simulation

Le champ **Durée maximale sans fin prévue** fixe, en heures simulées, la durée au bout de laquelle une simulation s'arrête quand son scénario ne prévoit aucune fin. La valeur par défaut est 96 heures ; 0 signifie « jamais ». Les flèches du champ avancent de 12 heures en 12 heures, et vous pouvez aussi taper une valeur.

Ce réglage s'applique à la **prochaine** simulation lancée. Le chapitre 4 (section 4.4.4) explique cette fin de sécurité et le chapitre 16 montre où la lire dans le débriefing.

Le champ **Sauvegarde automatique** fixe, en minutes simulées, l'intervalle des sauvegardes automatiques : 15 par défaut, 0 pour n'en faire aucune, 1 440 au plus. Les trois dernières sont gardées dans le dossier des sauvegardes (`storm-auto-1` à `storm-auto-3`). Le réglage prend effet dans les secondes qui suivent (section 3.7.1).

## 17.5 Unités et heure

### 17.5.1 Unités de mesure

Quatre systèmes sont proposés. Sous le réglage, un exemple montre une distance, une altitude, une vitesse d'aéronef et une vitesse de véhicule terrestre dans le système choisi ; il change dès que vous cliquez.

| Système | Distances | Altitudes et profondeurs | Vitesses |
|---|---|---|---|
| **mixtes** (par défaut) | kilomètres et mètres | mètres | nœuds en mer et dans les airs, km/h à terre |
| **métriques** | kilomètres et mètres | mètres | km/h partout |
| **nautiques** | milles nautiques (NM), mètres pour les très courtes distances | pieds | nœuds |
| **impériales** | miles (mi), pieds pour les courtes distances | pieds | mph |

En unités mixtes, la règle de la carte donne les distances à la fois en milles nautiques et en kilomètres (section 5.7). Le changement d'unités s'applique immédiatement à la carte et à toutes les fenêtres ouvertes.

### 17.5.2 Heure

Deux choix : **Zulu (UTC)**, par défaut, et **locale**. L'heure locale est celle du fuseau de votre ordinateur. Le groupe date-heure du bandeau du temps suit votre choix : sa lettre de fuseau devient A pour UTC+1, B pour UTC+2, et ainsi de suite (section 3.3). Le changement est immédiat.

L'heure locale est celle de votre ordinateur, pas celle du théâtre : si vous simulez un théâtre situé dans un autre fuseau que le vôtre, l'heure Zulu reste la référence la plus simple à partager avec le briefing.

### 17.5.3 Langue

Deux boutons, **Français** et **English**, changent la langue de l'interface : menus, fenêtres, messages, et noms des unités et des matériels lorsqu'ils existent dans les deux langues. Le changement est immédiat et le choix est conservé d'une session à l'autre. La même commande existe dans le menu **Options › Langue**. L'interface est en français au premier lancement.

## 17.6 Raccourcis clavier

### 17.6.1 Le jeu de touches

Le réglage **Jeu de touches** propose deux ensembles complets de raccourcis :

- **Wargame**, par défaut : touches de fonction pour les parties de la fiche d'unité et lettres pour les ordres, comme dans les wargames navals et aériens ;
- **STORM d'origine** : une touche de fonction par fenêtre, sans lettres pour les ordres.

Les deux jeux partagent les touches de base : Espace pour la pause, + et − pour la compression, Ctrl+S et Ctrl+O pour sauvegarder et charger, Ctrl+K pour la palette, Page préc. et Page suiv. pour le zoom, Début et Fin pour l'unité suivante ou précédente, T pour suivre l'unité, R pour la règle, Inser pour « Aller à ». Ils diffèrent surtout ainsi :

| Action | Wargame | STORM d'origine |
|---|---|---|
| Attaquer le contact sous le curseur | F1 | — |
| Décisions de l'IA | Shift+F5 | F5 |
| À traiter | Shift+F8 | F8 |
| Missions | F11 | F9 |
| Raisonnement de l'unité | Shift+F10 | F10 |
| Doctrine et ROE | Ctrl+F9 | F11 |
| Parties de la fiche (armes, affûts, capteurs, avaries) | F5, F8, F9, F10 | — |
| Ordres de la sélection (armes tenues, annuler l'attaque, arrêter, quitter sa mission) | A, E, L, U | — |
| Mode Ares | Ctrl+Shift+A | — |

L'annexe A donne la liste complète des raccourcis du jeu Wargame.

:::attention
Changer de jeu de touches **efface toutes vos modifications** de raccourcis. Choisissez d'abord votre jeu, puis personnalisez-le.
:::

### 17.6.2 Changer une touche

Sous le choix du jeu, la fenêtre liste les actions qui peuvent recevoir un raccourci, chacune avec sa touche actuelle (un tiret « — » signifie qu'elle n'en a pas). Pour en changer :

1. cliquez sur la touche affichée en face de l'action ; le bouton affiche « touche ? » ;
2. appuyez sur la touche voulue, éventuellement avec Ctrl ou Shift.

Deux touches ont un rôle particulier pendant cette saisie : **Suppr** retire le raccourci de l'action, **Échap** annule sans rien changer. Une touche ne peut servir qu'à une action : si elle était déjà prise, elle passe à la nouvelle action et l'ancienne n'a plus de raccourci.

Vos touches s'appliquent tout de suite : les menus affichent les nouveaux raccourcis, et le chapitre 3 rappelle que les tableaux de ce manuel donnent ceux du jeu par défaut.

Quelques touches ne figurent pas dans la liste et ne se modifient pas : les seconds raccourcis du jeu Wargame (Ctrl+Entrée pour la pause, Ctrl+Shift+M pour le journal des engagements, Ctrl+Shift+F9 pour la doctrine) et les chiffres du pavé numérique, réservés aux vues retenues de la carte (section 5.1).

### 17.6.3 Rétablir

Le bouton **Rétablir**, sur la ligne du titre de la section, efface vos modifications et rend au jeu de touches choisi ses raccourcis d'origine.

## 17.7 Données géographiques

La commande **Options › Données géographiques…** ouvre une fenêtre à part, où vous installez ou retirez les packs de données de chaque théâtre. Elle est décrite au chapitre 1 (section 1.3.3).

La section **Dossiers** indique où STORM lit ses données géographiques et écrit ses journaux de diagnostic : pour chacun, tapez un dossier ou cliquez sur **Choisir…**, puis relancez STORM ; la ligne dit si des données géographiques y sont trouvées, et **Par défaut** revient au dossier d'origine (`geo` à côté de l'application, ou `Documents\STORM\geo` ; `Documents\STORM\journaux`).

## 17.8 Son

STORM signale les événements importants par des sons enregistrés : un son par événement, 68 en tout, rangés en dix domaines. Ils ne portent que sur ce que votre camp sait : un contact que vos capteurs n'ont pas détecté, ou une munition adverse que personne n'a vue partir, reste silencieux (en mode Ares, tout s'entend, comme tout se voit). Pendant le rejeu, aucun son n'est joué. Une musique d'ambiance discrète, jouée en boucle, peut s'y ajouter.

La section **Son** des options donne les réglages d'ensemble ; la fenêtre **Sons** règle chaque son (section 17.8.2).

### 17.8.1 Les réglages de la section Son

| Réglage | Choix | Par défaut |
|---|---|---|
| Volume général | 0, 25, 50, 75, 100 % | 60 % |
| Musique d'ambiance | oui ou non, volume de 0 à 100 % | oui, 15 % |
| Alertes | oui ou non, volume de 0 à 100 % : tous les sons d'événement | oui, 70 % |
| Sons par événement | bouton **Ouvrir la fenêtre Sons…** ; la note rappelle le profil en vigueur | profil Standard |

Le volume général à 0 % coupe tous les sons, musique comprise. Les réglages s'appliquent aussitôt, dans toutes les fenêtres.

**La musique d'ambiance** est un fichier audio joué en boucle, très bas, par la fenêtre de la carte. STORM joue d'abord votre propre musique : placez un fichier audio (mp3, ogg, wav ou flac) dans le dossier `Documents\STORM\musique` ; il est pris au prochain lancement. Sinon, il joue celle livrée avec l'application. La note sous le réglage dit quel fichier est joué et depuis quel dossier ; retirez votre fichier de ce dossier pour revenir à la musique de STORM.

### 17.8.2 La fenêtre Sons

![La fenêtre Sons : le profil, le volume général, le dossier des sons et ses trois boutons, les onglets des domaines et la liste des sons de l'onglet Air](img/sounds.webp)

La fenêtre **Sons** s'ouvre par le bouton **Ouvrir la fenêtre Sons…** de la section Son. De haut en bas :

- **Profil** : **Sobre**, **Standard** (par défaut) ou **Complet**, qui choisit les niveaux entendus (tableau ci-dessous). **Personnalisé** s'allume dès que vous cochez ou décochez un son à la main. Choisir un profil remet chaque son à son niveau et efface vos choix.
- **Volume général** : le même réglage que dans les options, au curseur.
- le chemin de votre dossier des sons et trois boutons : **Ouvrir le dossier**, **Relire les fichiers**, **Sons d'origine** (section 17.8.3) ;
- un avertissement quand les alertes sont coupées dans les options ou le volume général à 0 % ;
- un onglet par domaine, avec son nombre de sons, puis l'onglet **Matrice**.

| Niveau | Sens | Entendu avec le profil |
|---|---|---|
| **Critique** | danger immédiat ou perte | Sobre, Standard, Complet |
| **Nécessaire** | à traiter vite | Standard, Complet |
| **Souhaité** | information, confort | Complet |

**Un onglet de domaine** porte en tête l'interrupteur du domaine (« Tous les sons « Air » », avec « n sur m actifs » ou « domaine coupé »), le curseur **Volume du domaine** et un filtre par niveau : **Tous**, **Critique**, **Nécessaire**, **Souhaité**. Dessous, une ligne par son : la case **Actif**, l'**Événement**, le **Niveau**, le **Fichier** et un bouton de lecture, **Écouter**, qui joue le son aussitôt, même si son domaine est coupé. Le fichier porte la mention « votre fichier » quand vous l'avez remplacé, « absent (son de secours) » quand il manque.

**L'onglet Matrice** résume les dix domaines : l'interrupteur de chacun, le nombre de sons actifs par niveau (« 2 / 3 ») et le nombre de sons réellement entendus. Un clic sur le nom d'un domaine ouvre son onglet.

| Domaine | Sons | Exemples |
|---|---|---|
| Air | 16 | décollages, missile en approche d'un de vos avions, avion abattu, nouveau raid hostile, carburant |
| Mer | 12 | missile antinavire en approche, navire touché ou coulé, mine, convoi perdu, embarquement |
| Sous-marin | 6 | contact sonar, torpille détectée, sonar actif ennemi, sous-marin touché |
| Terrestre | 9 | contact hostile, unité sous le feu, artillerie entrante, véhicule détruit, riposte impossible |
| Espace | 4 | passage d'un satellite ennemi, tir balistique, imagerie reçue, tir antisatellite |
| GE & cyber | 4 | GNSS perdu, leurrage GNSS, intrusion cyber, opération cyber |
| Munitions | 2 | munition ennemie en approche, tir impossible |
| Missions | 6 | mission accomplie ou échouée, objectif atteint ou échoué, événement de scénario, message |
| Géopolitique | 4 | l'adversaire franchit un niveau, dépassement, jauge critique, cessez-le-feu des alliés |
| Système | 5 | ordre refusé, fin, défaite, sauvegarde échouée, moteur arrêté |

Les résultats de mission et d'objectif sont annoncés à la voix ; un carillon signale un événement de scénario.

### 17.8.3 Vos propres sons

Les sons ne sont pas dans l'application. Ils sont dans votre dossier `Documents\STORM\sons`, un sous-dossier par domaine (`air`, `mer`, `sous-marin`, `terre`, `espace`, `ge-cyber`, `munitions`, `missions`, `geopolitique`, `systeme`), un fichier par événement, au nom donné par la colonne **Fichier** : `air/avion-abattu.mp3`, par exemple.

- STORM copie ses sons dans ce dossier à l'ouverture de la fenêtre Sons, sans jamais remplacer un fichier présent.
- Pour changer un son, remplacez son fichier par le vôtre, sous le même nom (mp3, ogg, wav, flac ou m4a), puis cliquez sur **Relire les fichiers**.
- **Sons d'origine** remet tous les sons de STORM dans votre dossier, à la place des vôtres.
- Un son absent de votre dossier est pris dans les fichiers livrés avec STORM ; à défaut, un son de synthèse le remplace.

### 17.8.4 Quand le son se tait

- **Aux fortes compressions du temps**, à partir de ×60, seuls les sons critiques restent audibles.
- **Quand beaucoup d'événements arrivent ensemble**, par exemple une salve de missiles, un même son ne sonne qu'une fois par seconde, à 1,5 s d'intervalle au moins pour un son critique, 2,5 s pour les autres ; les répétitions sont regroupées et sonnent une fois, un instant plus tard. Quatre sons enregistrés au plus jouent en même temps.
- **Les messages parlent chacun leur tour** : résultats de mission et d'objectif, événement de scénario, message, fin, défaite. Le résultat d'une mission passe avant celui de son objectif ; un message qui attend plus de 15 s est abandonné. Les alertes de danger n'attendent pas.
- **Un domaine coupé, ou à volume nul, se tait**, comme un son décoché.

Le son démarre au premier clic ou à la première touche pressée après le lancement de STORM.

## 17.9 Où les options sont conservées

STORM conserve vos options d'une session à l'autre : vous les retrouvez telles que vous les avez laissées au lancement suivant. Elles sont communes à toutes les fenêtres de l'application, et un changement fait dans la fenêtre Options atteint aussitôt la carte et les autres fenêtres ouvertes.

Les réglages de réalisme ont une seconde vie : au lancement d'une simulation, ceux en vigueur sont copiés dans la simulation elle-même et enregistrés avec ses sauvegardes (section 17.2). Vos options courantes peuvent donc différer des réglages d'une simulation en cours ou d'une sauvegarde rechargée ; la phrase « Simulation en cours… » de la section Réalisme lève le doute.
