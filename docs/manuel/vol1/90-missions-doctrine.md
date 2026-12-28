# 9. Missions et doctrine

Une mission confie une tâche à un groupe d'unités : tenir une patrouille dans une zone, frapper, escorter, défendre un secteur. La doctrine fixe les règles communes à tout votre camp, à une mission ou à une formation : quand tirer, quoi émettre, comment employer les armes. Ce chapitre décrit les six fenêtres qui servent à les régler et à les suivre :

| Fenêtre | Ouverture | Ce qu'elle montre |
|---|---|---|
| Missions et objectifs | **F11** ; **Ctrl+F11** ; **Commandement › Nouvelle mission…** ; **Fenêtres › Missions** | création des missions, leur liste et leurs réglages ; les objectifs |
| Plan des missions | **Fenêtres › Plan des missions (chronologie)** ; **Commandement › Plan des missions…** | les missions sur une ligne de temps |
| Objectifs et phases | **Fenêtres › Objectifs et phases** ; **Commandement › Objectifs et phases…** | la même fenêtre que Missions et objectifs |
| Doctrine et ROE | **Ctrl+F9** ou **Ctrl+Maj+F9** ; **Fenêtres › Doctrine et ROE** ; **Commandement › Doctrine et ROE du camp…** | règles d'engagement, émissions, emploi des armes, réglages du camp |
| À traiter | **Maj+F8** ; **Fenêtres › À traiter** | ce qui demande votre attention |
| Raisonnement de l'unité | **Maj+F10** ; **Fenêtres › Raisonnement de l'unité** | pourquoi vos unités agissent comme elles le font |

Les touches sont celles du jeu de touches par défaut ; l'annexe A donne aussi celles du jeu « STORM d'origine ». Le chapitre décrit les écrans et leurs boutons. Ce que font les unités une fois en mission, et le sens de chaque réglage, sont expliqués dans le volume 2 : missions aériennes au chapitre 2 (section 2.3), missions navales aux sections 3.5.8 et 3.6, missions terrestres à la section 4.2, règles d'engagement et emploi des armes au chapitre 6. Le volume 3 (chapitre 6) décrit les doctrines de l'IA adverse.

## 9.1 La fenêtre Missions et objectifs

![La fenêtre Missions et objectifs (Aérien 5 bis) : les objectifs par phase à gauche, les missions au centre (escorte de brouillage, suppression des défenses, frappes avec leur heure sur l'objectif) et les aéronefs disponibles en dessous, le détail de la suppression des défenses à droite](img/missions-window.webp)

La fenêtre **Missions et objectifs** réunit tout ce qui concerne les missions et les objectifs de votre camp. Elle s'ouvre par **F11**, par le bouton **Missions…** du briefing, par les menus (tableau ci-dessus) ou depuis la carte (section 9.1.9). Elle se lit en trois colonnes, de gauche à droite :

- les **Objectifs**, rangés par phase (section 9.1.1) ;
- les **Missions**, rangées par paquet, et sous elles les **Aéronefs disponibles** (sections 9.1.3 et 9.1.4) ;
- le **détail** de la mission choisie (sections 9.1.5 à 9.1.8).

**La barre du haut** porte le titre, le groupe date-heure et la phase en cours (« phase 1 »), un champ **Rechercher…** qui filtre les missions et les objectifs par leur nom, quatre boutons de milieu, **Tout**, **Air**, **Mer** et **Terre**, qui filtrent les missions par type, et le bouton **+ Mission**.

**La barre du bas** rappelle que « Les modifications s'appliquent au fur et à mesure » : la fenêtre n'a aucun bouton « Appliquer », chaque réglage part dès que vous le changez (un nombre, dès que vous cessez de le taper). Quand la simulation refuse un ordre, la raison s'affiche à sa place pendant quelques secondes (par exemple « Ordre refusé : un aéronef ne peut pas tenir, retarder ou couvrir le terrain (mission terrestre). »). À droite, les raccourcis de la fenêtre :

| Touche | Effet |
|---|---|
| N | ouvre la création d'une mission |
| O | ouvre la création d'un objectif |
| Échap | referme la création en cours, sinon la fenêtre |

Ces touches n'agissent que lorsque la fenêtre a le focus et qu'aucun champ de texte n'est en cours de saisie.

### 9.1.1 Les objectifs

![La colonne des objectifs (Aérien 5 bis) : nature, valeur, état, avancement en chiffres et missions qui servent chaque objectif ; en bas, un objectif créé par le joueur, avec ses boutons ⌖, ✎ et ×](img/objectives-progress.webp)

La colonne de gauche, **Objectifs**, porte le nombre d'objectifs de votre camp et le bouton **+ Objectif** (section 9.3.2). Les objectifs sont rangés par **phase**, dans des cadres que l'on replie ou déplie d'un clic sur leur titre ; la phase en cours est marquée « en cours » et ouverte d'office.

Chaque objectif tient en quelques lignes :

- un **cadenas** devant le nom d'un objectif du scénario, la pastille **À moi** après celui d'un objectif que vous avez créé ;
- le bouton **⌖** (**Localiser**), qui centre la carte sur sa zone, et, pour vos objectifs, le bouton **✎** (**Modifier cet objectif**, section 9.3.3) et le bouton **✕** qui le retire ;
- son type, sa valeur et son état : **en cours**, **atteint** ou **manqué** ;
- son **avancement en chiffres**, sur une ligne à part (tableau ci-dessous) ;
- les **missions qui y concourent** (section 9.1.8), un bouton chacune, suivies de ⏹ pour celles qui s'arrêteront une fois l'objectif tranché ; un clic ouvre le détail de la mission ;
- pour un objectif en cours que plus aucune mission ne sert, la mention **⚠ Aucune mission ne le sert** et le bouton **Planifier**, qui ouvre la création d'une mission de **frappe** rattachée à cet objectif. La mission que vous tracez ensuite sur la carte est rattachée à l'objectif, où que soit sa zone.

Une mission « sert » un objectif quand elle lui est rattachée (section 9.1.8) et qu'elle est en cours ou en attente. Un objectif **protéger** est aussi servi quand chacune des unités qu'il protège, encore en vie, est affectée à une mission en cours ou en attente, quelle qu'elle soit : un ravitailleur escorté, un avion de brouillage dans un paquet. Il ne porte alors pas l'alerte.

**L'avancement** se lit ainsi selon le type :

| Type | Exemple | Ce que disent les chiffres |
|---|---|---|
| détruire | « 2/5 détruits » | unités ennemies visées détruites, sur celles qui sont ou étaient dans la zone |
| neutraliser | « 3/4 hors de combat » | unités ennemies visées détruites ou hors de combat |
| protéger | « 1/1 en vie » | unités protégées encore en vie |
| tenir, interdire | « 1 ennemie(s) dans la zone, 2 tolérée(s) · tenu 25/60 min » | unités ennemies dans la zone, nombre toléré (0 sans tolérance), temps tenu sans interruption sur l'heure demandée |
| prendre | « 2 unité(s) à vous, 0 ennemie(s) dans la zone » | vos unités terrestres et les unités terrestres ennemies dans la zone |
| durer | « 95 min restantes » | temps jusqu'à l'échéance |

Un objectif détruire ou neutraliser sans aucune cible affiche « aucune cible dans la zone ». Ces chiffres sont ceux de l'arbitre : ils comptent les unités réelles, même celles que votre camp n'a pas détectées, comme l'état de l'objectif lui-même. Le même avancement figure sur la carte, à côté de la zone de l'objectif (section 9.1.9).

**Un clic sur un objectif filtre les missions** : la colonne centrale ne montre plus que celles qui le servent, et son titre porte le nom de l'objectif suivi de **✕**, qui retire le filtre. Un second clic sur l'objectif le retire aussi.

### 9.1.2 Créer une mission

![La fenêtre Nouvelle mission : les types de mission en trois groupes, Air, Mer et Terre, l'altitude et le bouton qui fait tracer la zone](img/mission-types.webp)

Le bouton **+ Mission** (ou la touche **N**) ouvre une fenêtre de création **Nouvelle mission** au-dessus de la fenêtre. Ses types sont rangés en trois groupes, **Air**, **Mer** et **Terre** (la reconnaissance est avec l'air, le ravitaillement des bases avec la terre). Le bouton allumé est le type choisi. Quand des unités de votre camp sont sélectionnées et que la case **y affecter la sélection** est cochée, seuls les types que ces unités peuvent accomplir sont proposés ; les autres sont grisés.

Ouverte par le bouton **Planifier** d'un objectif, la fenêtre de création porte le nom de l'objectif après le signe ◎ : la mission créée lui sera rattachée.

| Bouton | Milieu | Ce que demande la création |
|---|---|---|
| patrouille aérienne | air | altitude, puis une zone |
| balayage | air | altitude, puis une zone |
| frappe | air | altitude, cibles, puis une zone |
| suppression des défenses | air | altitude, puis une zone |
| escorte | air | la mission à escorter, sans zone |
| guet aérien | air | altitude, puis une zone |
| ravitaillement en vol | air | altitude, puis une zone |
| soutien électronique | air | altitude, station (zone ou axe), vitesse et heures facultatives, puis une zone ou un axe |
| reconnaissance | tous | une zone |
| patrouille de surface | mer | une zone |
| patrouille anti-sous-marine | mer | une zone |
| minage | mer | nombre de mines et espacement, puis une zone |
| chasse aux mines | mer | une zone |
| dragage | mer | une zone |
| convoyage | mer | vitesse et seuil de pertes, puis un point de rassemblement et une destination |
| attaque | terre | une zone |
| défense | terre | une zone |
| freinage | terre | une zone, puis un point de repli |
| couverture | terre | profondeur et rapport de repli, puis une ligne et un point de repli |
| soutien | terre | la mission soutenue, sans zone |
| ravitaillement | logistique | une base de départ, une base d'arrivée et un chargement |

Selon le type, des lignes s'ajoutent sous les boutons :

- **Altitude**, pour les types aériens à zone : cinq boutons, **150 m**, **1 000 m**, **3 000 m**, **6 000 m** (choix par défaut) et **9 000 m**. Choisir **guet aérien** ou **soutien électronique** allume de lui-même 9 000 m ; choisir **frappe** ou **suppression des défenses**, 3 000 m. Une **frappe** a six boutons, avec **300 m** en plus. L'altitude allumée est celle donnée à la mission.
- **Cibles**, pour une frappe : deux cases, **surface** et **terrestre**, cochées par défaut.
- Pour un **soutien électronique** : **Station**, deux boutons **Zone** (par défaut) et **Axe** ; **Vitesse (kt)**, vide pour la vitesse de patrouille ; **Brouilleurs en marche dans (min)** et **Fin dans (min)**, comptés à partir de maintenant et vides par défaut. Sans heure de mise en marche, les brouilleurs se mettent en marche quand une mission liée est engagée, sinon dès l'arrivée sur zone ; sans fin, la mission s'achève avec ses missions liées ou à son annulation (volume 2, 2.3.2).
- Pour un **minage** : **Mines**, de 1 à 500 (20 par défaut), et **Espacement (m)**, de 50 à 2 000 (150 par défaut).
- Pour un **convoyage** : **Vitesse (nœuds)**, de 1 à 40 (10 par défaut), et **Seuil de pertes (%)**, de 0 à 100 (50 par défaut) : le convoi échoue dès que la part de ses navires perdus dépasse ce seuil.
- Pour les quatre types navals de minage, de déminage et de convoyage, une ligne rappelle ce que font les unités affectées (volume 2, 3.5.8 et 3.6.4).
- **y affecter la sélection (n)** : case cochée par défaut ; entre parenthèses, le nombre d'unités de votre camp sélectionnées. Cochée, elle affecte ces unités à la mission dès sa création.

Le bouton d'action, en bas à droite, dépend du type ; **Annuler** referme la fenêtre de création sans rien créer :

- **Tracer la zone sur la carte**, pour tous les types à zone. Le curseur passe en croix et un message rappelle le geste : **appuyez au centre** de la zone, **glissez** pour en fixer le rayon (affiché pendant le glissé, « Rayon 35 km »), **relâchez**. Un simple clic donne une zone de 20 km de rayon. **Échap** abandonne le tracé. Pour un **freinage**, un second message demande ensuite de **cliquer le point de repli**. Pour un **convoyage**, le centre de la zone est le point de rassemblement ; un second message demande ensuite de **cliquer la destination**. Pour un **soutien électronique** en station **Axe**, cliquez les points de l'axe et terminez par un double clic : le premier et le dernier point sont les extrémités de l'hippodrome. Pour une **couverture**, le geste trace une ligne : **appuyez** à une extrémité, **relâchez** à l'autre (un simple clic donne une ligne de 10 km vers l'est), puis **cliquez le point de repli**. Deux cases précèdent le tracé : **Profondeur (m)**, 2 000 par défaut, et **Rapport de repli**, 3 par défaut.
- **Créer le soutien**, pour un soutien. La ligne **Mission soutenue** propose les missions en cours ou en attente de votre camp, sauf les autres soutiens.
- **Créer l'escorte**, pour une escorte. La ligne **Mission escortée** propose les missions aériennes en cours de votre camp, sauf les autres escortes ; s'il n'y en a aucune, le bouton est grisé et la fenêtre l'indique.
- **Créer le ravitaillement**, pour un ravitaillement : la fenêtre affiche un formulaire **De … vers …** (deux listes de vos bases aériennes), le stock de munitions de la base de départ avec une case de quantité par arme, et la case **Rotations jusqu'à annulation**. Le bouton reste grisé tant qu'aucune quantité n'est saisie, ou au-delà de quatre armes. Il faut au moins deux bases aériennes de votre camp ; le chapitre 11 décrit ce formulaire.

La mission créée reçoit un nom court formé d'un code et d'un numéro, par exemple **CAP-1** pour une patrouille aérienne ; elle prend place dans la liste et son détail s'affiche. Pendant le tracé sur la carte, la fenêtre se réduit si elle occupait tout l'écran. Une **escorte** ou un **soutien** rejoint le paquet (groupe de coordination, section 9.1.7) de la mission qu'il suit.

La fenêtre s'ouvre aussi depuis la carte. Le menu radial, sur un point de la carte, propose **Nouvelle mission ici** (section 6.3.3), avec quatorze types : patrouille aérienne, balayage, frappe, guet aérien, ravitaillement en vol, soutien électronique, reconnaissance, patrouille de surface, patrouille anti-sous-marine, minage, chasse aux mines, dragage, attaque et défense. Le choix d'un type ouvre cette fenêtre de création, sur ce type, avec le point retenu comme **centre de la zone** : l'en-tête porte ses coordonnées après le signe ⌖ (« ⌖ 54°36′N 018°12′E ») et un bouton **✕** (**Tracer la zone ailleurs**) qui oublie ce point. Vous réglez l'altitude, les cibles ou la case **y affecter la sélection** comme d'habitude, puis **Tracer la zone sur la carte** : un cercle de 20 km en tirets s'affiche autour du point, et un message rappelle le geste (« Mission … centrée sur le point choisi : appuyez n'importe où pour le rayon, ou glissez (Échap : renoncer) »). Le rayon est la distance entre le centre et l'endroit où vous appuyez, ou relâchez après un glissé, 2 km au moins. La bulle d'information d'un point de la carte et le menu d'une de vos unités ouvrent aussi la création (section 9.1.9).

![Nouvelle mission ici : l'en-tête « ⌖ » donne les coordonnées du point choisi sur la carte, le type est déjà choisi](img/mission-here.webp)

#### Couverture et soutien

**Couverture.** Les unités terrestres de la mission prennent des postes répartis à intervalles égaux le long de la ligne (dans l'ordre de leurs numéros), s'y rendent et les tiennent. Elles signalent au journal chaque contact terrestre que votre camp connaît à moins de la profondeur plus 5 km de la ligne, une fois par contact ; la ligne de la mission dans la liste indique le nombre de contacts signalés. Quand les contacts terrestres ennemis à moins de 5 km de ses unités atteignent le rapport de repli multiplié par le nombre d'unités de la couverture (3 pour 1 par défaut), toute la couverture se replie vers le point de repli, le dit au journal et y reste ; elle ne revient pas d'elle-même sur la ligne. Une unité perdue libère son poste : les postes sont répartis de nouveau entre les unités restantes. La mission ne change pas les règles d'engagement de ses unités et dure jusqu'à son annulation. Sur la carte, la ligne est tracée en tirets et le point de repli porte une étiquette.

**Soutien.** Les unités d'artillerie (canons et lance-roquettes de 100 km de portée au plus) affectées à un soutien tirent d'abord pour les unités de la mission soutenue, puis pour les autres unités terrestres de votre camp. Une demande de tir est un contact terrestre ennemi connu de votre camp, localisé à 500 m près, à moins de 4 km d'une unité terrestre amie et à plus de 400 m de toute unité amie. Chaque demande reçoit l'unité prête la plus proche qui l'atteint aux trois quarts de sa portée, par un ordre d'attaque ordinaire : le tir, ses effets et l'évaluation des dégâts sont ceux du moteur. Les règles d'engagement en vigueur s'appliquent (armes restreintes : contact identifié ou hostile à l'IFF ; armes tenues : aucun tir), ainsi que le niveau d'escalade permis quand la géopolitique est active. Chaque tir donné pour la mission soutenue est inscrit au journal. Le journal signale aussi, une fois à chaque changement, qu'une pièce sert une autre unité que la mission soutenue, et, quand une pièce quitte un ordre de tir que vous lui aviez donné pour une demande de la mission soutenue, que votre ordre a été remplacé. Le soutien se termine (accompli) quand la mission soutenue se termine, et ses unités s'arrêtent. L'IA ne donne pas d'ordre de tir aux unités d'un soutien.

### 9.1.3 La liste des missions

La colonne centrale, **Missions**, porte le nombre de missions montrées. Elles sont rangées ainsi :

- un cadre par **paquet** (groupe de coordination, section 9.1.7), titré **⇄ Paquet *nom***, avec l'heure sur l'objectif commune (« HSO 1042Z ») et, en ambre, le plus grand retard de ses missions ;
- le cadre **Hors paquet** pour les autres missions en cours ou en attente ;
- **Terminées · n**, replié par défaut : un clic le déplie et montre les missions accomplies, échouées ou annulées.

Chaque mission tient sur une ligne :

| Élément | Contenu |
|---|---|
| icône | la famille de la mission (frappe, reconnaissance, station, mines, mer, terre…) |
| nom | « CAP-1 », « STRIKE-2 »… |
| état | **en cours**, **en attente**, **accomplie**, **échouée** ou **annulée** ; en ambre quand quelque chose ne va pas |
| unités | « 4 F-35A » quand ce sont des avions d'un même type, sinon « 3 unités » |
| heures | l'heure de départ et, après ◆, l'heure sur l'objectif ; pour une mission terminée, l'heure de sa fin |
| barre | l'avancement entre le départ et l'heure sur l'objectif |
| boutons | **Localiser** centre la carte sur sa zone ; **Abandonner** l'annule, après confirmation |

La bulle d'une ligne donne le type de la mission, ce qu'elle attend si elle est en attente (« attend que CAP-1 soit accomplie, puis 10 min ») et ses alertes : **retard**, **en attente de n avion(s)**, « ne partira pas », **Aucune unité affectée**. Un clic sur la ligne ouvre son détail à droite.

:::attention
Une mission annulée ne se rétablit pas : il faut en créer une nouvelle. La fenêtre demande confirmation avant d'annuler.
:::

#### La vue frise

Les deux boutons **Liste** et **Frise**, en tête de la colonne, changent sa présentation ; le choix est gardé d'une partie à l'autre. En **frise**, la colonne s'élargit et montre les missions en cours ou en attente sur un axe du temps qui part du moment présent (trait vertical) ; l'échelle s'adapte d'elle-même aux heures sur l'objectif à venir (**Auto**) ou se fixe à 2, 4, 8, 12 ou 24 h.

- Chaque **paquet** a sa ligne de tête, **⇄ Paquet *nom* · n**, qu'un clic replie ou déplie ; ses missions sont dessous. Viennent ensuite les **Autres missions**, puis à part les **Missions permanentes** (patrouilles aériennes, guet aérien, ravitailleurs, appui électronique, reconnaissance, patrouilles navales, défense, écran).
- Chaque mission est une **barre** de son départ à son heure sur l'objectif (frappe, SEAD) ou à sa fin prévue ; une barre qui s'estompe à droite n'a pas de fin connue. En **pointillés** : la mission attend des avions ou un déclenchement, ou ses avions sont encore au sol. Un trait fin après le losange figure le retour.
- Le **losange ◆** d'une frappe ou d'une SEAD se **fait glisser** sur l'axe, par pas de 5 minutes, pour changer son heure sur l'objectif ; il est ambre en cas de retard. Le **losange creux ◇** marque l'heure **au plus tôt** que ses avions peuvent tenir (depuis leur position ou leur disponibilité, décollage et transit compris) : une heure plus tôt est refusée et ramenée à celle-ci, avec un message dans la barre du bas.
- Le losange d'une **ligne de paquet** déplace d'un coup les heures sur l'objectif de toutes ses frappes en gardant leurs écarts ; si le paquet a une heure commune (section 9.1.6), c'est elle qui change, et faire glisser le losange d'une de ses missions la change aussi.

Un clic sur une ligne ouvre le détail de la mission à droite ; les aéronefs disponibles se glissent sur les lignes de la frise comme sur la liste. Le plan des missions (section 9.2) reste la vue détaillée, vol par vol, en lecture seule.

### 9.1.4 Les aéronefs disponibles

Sous la liste, le cadre **Aéronefs disponibles** montre vos aéronefs sans mission, pour les **glisser sur une mission** :

- la ligne **Sélection**, quand des unités de votre camp sont sélectionnées : une pastille **toute la sélection (n)** et une pastille par unité (six au plus) ;
- puis une ligne par base (**Sans base** pour les aéronefs qui n'en ont pas), avec une pastille par type et par état : « 2 F-35A · prêt(s) » ; les états sont **en vol**, **prêt(s)** (au sol, en alerte), **prêt(s) dans 12 min** (en remise en œuvre), **au sol** et **à la base** (avant le premier instant de la simulation).

**Appuyez** sur une pastille, **déplacez** le pointeur jusqu'à une mission de la liste ou jusqu'au détail, qui s'éclaire, et **relâchez** : les aéronefs sont affectés à la mission. Un appui sans déplacement sélectionne ces aéronefs. Quand aucun n'est libre, le cadre indique « Aucun aéronef libre ».

Deux autres gestes affectent des unités à une mission existante : le bouton **Affecter la sélection (n)** de la rubrique **Unités** du détail (section 9.1.5), et, sur la carte, l'entrée **Mission** du menu d'une de vos unités (section 6.3.2) ou **Ajouter des aéronefs** du menu de la zone (section 9.1.9). Pour retirer une unité de sa mission : **U** (**Commandement › Quitter sa mission**), ou **Quitter sa mission** dans le menu d'une unité.

Une unité n'a qu'une mission : l'affecter à une autre la retire de la sienne. Pendant le glissé, l'étiquette qui suit le pointeur nomme la mission quittée (« quitte CAP-1 ») ; après l'affectation, la barre du bas, le journal et le bandeau de la carte le disent (« F-16C 1 retiré de CAP-1 (désormais dans CAP-2) »).

Une affectation que la simulation refuse est expliquée dans la barre du bas : un aéronef ne peut pas recevoir une mission terrestre de défense, de freinage ou de couverture, et seul un ravitailleur peut tenir une mission de ravitaillement en vol.

### 9.1.5 Le détail d'une mission

La colonne de droite montre la mission choisie dans la liste (par défaut, la première en cours).

**L'en-tête** donne son nom, son état, l'objectif qu'elle sert (◎ *nom*, un clic filtre la liste sur cet objectif) et le bouton **Localiser**.

**La frise.** Quand la mission a une heure sur l'objectif, une frise place son début, le moment présent et cette heure : « début 0930Z », « maintenant 0948Z », « HSO 1015Z ».

**Les réglages fixés** sont rappelés avec le moment où ils prennent effet :

| Réglage | Prise d'effet |
|---|---|
| **Type** (suivi de la mission escortée pour une escorte) | — |
| **Altitude** : un champ en mètres, de 30 à 20 000 | Immédiat (touche **Entrée**) |
| **Zone** (rayon) et le bouton **Redessiner sur la carte** | Immédiat |
| **Emport *type*** : une liste par type d'avion, **libre (choix automatique)** ou une configuration publiée | Après l'atterrissage |

**Changer la zone ou l'altitude en cours de route.** Pour une mission en cours ou en attente, l'altitude se tape dans son champ et part à la touche **Entrée** (**Échap** rend la valeur en vigueur) ; la zone de messages confirme « … : nouvelle altitude envoyée. ». Les avions en route ou en station prennent aussitôt la nouvelle altitude. **Redessiner sur la carte** fait tracer une nouvelle zone, avec le geste de la création (appui au centre, glissé jusqu'au bord, rayon de 1 à 500 km ; **Échap** annule) ; les unités déjà affectées s'y dirigent, et une zone tracée en polygone redevient un cercle. Un plan de vol que vous avez modifié (section 9.1.6) est gardé tel quel. La zone d'une escorte, d'un ravitaillement, d'un convoyage, d'une couverture, d'un soutien, d'une mission de minage ou de déminage et d'un soutien électronique sur un axe ne se déplace pas : la ligne garde la mention « Fixé à la création ». Une mission terminée ne se modifie plus.

![Le haut du détail d'une mission : l'altitude se tape dans son champ, le bouton Redessiner sur la carte trace une nouvelle zone](img/mission-altitude.webp)

**L'état.** Une ligne dit si tout va bien (« ● Plan correct », ou ce qu'attend une mission en attente) ou énumère ce qui ne va pas, après ⚠ : retard, avions manquants, condition impossible, mission sans unités. Un clic la déplie : heure sur l'objectif en vigueur et son origine (choisie ou calculée par les départs), liens de la mission, avancement d'une mission navale, lanceurs sélectionnés, groupe date-heure du début.

**Les rubriques**, repliables, viennent ensuite selon le type : **Planification**, **Logistique aérienne**, **Plan de vol** (section 9.1.6), **Liens** (9.1.7), **Objectif** (9.1.8), puis **Unités · n**, ouverte par défaut. Cette dernière porte les boutons **Affecter la sélection (n)** et **Sélectionner ses unités**, et un tableau de ses unités (**Unité**, **Carburant**, **Munitions**, **Tâche**) ; un clic sur une ligne sélectionne l'unité et centre la carte sur elle. Une mission terminée ne montre que ses unités.

**Le pied** porte **Abandonner la mission** (effet immédiat, après confirmation) et, pour une frappe ou une suppression des défenses, **Nouvelle frappe** : une nouvelle frappe sur la même zone, de même rayon, avec le même contour si la zone était un polygone, à la même altitude, sur les mêmes cibles (surface, terrestre) et rattachée au même objectif. Le bouton reste offert quand la mission est terminée : c'est le moyen le plus rapide de frapper à nouveau une cible manquée.

### 9.1.6 Planification, logistique aérienne et plan de vol

Pour une frappe, une suppression des défenses et les autres missions aériennes, le détail affiche ces rubriques. Leur rôle est expliqué au volume 2 : planification et heure sur l'objectif à la section 2.3, tir à distance de sécurité à la section 2.3.7, plan de vol à la section 2.4, logistique aérienne à la section 2.6.

- **Planification** : les champs **Avions par patrouille** (0 à 48) et **Avions prêts avant départ** (0 à 96) pour une mission aérienne ; pour une frappe, **Heure sur l'objectif** : une case **choisie** fait apparaître un champ date et heure et trois boutons **+30 min**, **+60 min**, **+120 min** ; une ligne **En vigueur** rappelle l'heure appliquée. Une mission d'un groupe de coordination a aussi une ligne **Heure du groupe**. Le bouton **Retirer** efface ces réglages. La liste **Lanceurs (tirent depuis leur position)** énumère les unités qui tireront depuis leur position, avec leurs tirs prévus ; un clic sur un nom sélectionne l'unité.
- **Tir à distance de sécurité**, dans la planification d'une frappe : une case, **activé** ou **désactivé**. Activée, elle fait apparaître **Distance de largage (km)**, de 1 à 2 000 (par défaut trois fois le rayon de la zone, 20 km au moins), et **Durée de vol des munitions (min)**, facultative : les avions larguent alors cette durée avant l'heure sur l'objectif. Les avions volent jusqu'à la **ligne de largage**, un cercle de ce rayon autour du centre de la zone, y tirent sur les cibles de la zone et rentrent sans la franchir ; ceux qui sont déjà à l'intérieur rentrent. La ligne est tracée sur la carte (section 9.1.9). Volume 2, section 2.3.7.

![La rubrique Planification d'une frappe : avions par patrouille, heure sur l'objectif choisie, et le tir à distance de sécurité activé avec sa distance de largage et la durée de vol des munitions](img/mission-standoff.webp)

- **Logistique aérienne** : quatre réglages au plus, **Configuration automatique**, **Patrouille continue**, **Ravitaillement en vol** et **Relève par la base** (les deux du milieu pour les missions de station seulement), un par ligne. Chacun montre son état en vigueur et une liste **hérité**, **actif**, **inactif**. Le choix de configuration par type d'avion se fait dans les réglages fixés, en tête du détail (section 9.1.5). Quand la base n'a aucune configuration publiée pour ces avions, une note le dit : ils gardent l'armement que leur donne le scénario.
- **Plan de vol** : un tableau d'un point par ligne (**Point**, **Position**, **Alt. (m)**, **Vitesse (nd)**, **Régime**, **Branche**), marqué **généré** ou **modifié**, et la durée prévue du départ au retour. Les champs d'altitude, de vitesse et de régime se modifient dans le tableau. Le bouton **Modifier sur la carte** ouvre la modification des points (section 6.5.2) ; **Terminer la modification** la ferme ; **Revenir au plan généré** efface vos changements. Le plan d'une escorte est affiché sans pouvoir être modifié ; il porte la case **Brouillage d'accompagnement** : ses avions porteurs d'un brouilleur radar l'allument quand un avion du dispositif escorté entre dans une défense aérienne connue (volume 2, 2.4.6). Une frappe à distance de sécurité n'a pas de plan modifiable : ses avions vont droit à la ligne de largage.

### 9.1.7 Les liens entre missions

La partie **Liens**, dans le détail de toute mission en cours ou en attente, relie cette mission à d'autres :

| Champ | Choix |
|---|---|
| Après la mission | **aucune**, ou une mission de votre camp : la mission attendra celle-ci |
| Condition | **accomplie**, **échouée** ou **terminée** (accomplie ou échouée) ; affiché quand une mission est choisie au-dessus |
| Délai après déclenchement (min) | un nombre de minutes, par pas de 5 |
| Reprendre les unités de la mission précédente | case à cocher |
| Annulation liée | **aucune**, ou la mission dont l'échec ou l'annulation annulera celle-ci |
| Groupe de coordination | un nom libre ; la liste propose les groupes déjà créés |

Chaque changement part aussitôt ; **Retirer les liens** efface les trois liens et le groupe. Pour une mission déjà en cours avec des unités, les quatre premiers champs sont grisés et une note le rappelle : seuls l'annulation liée et le groupe de coordination se modifient encore. Un message sous le bouton confirme l'envoi ou explique un refus.

### 9.1.8 L'objectif d'une mission

La rubrique **Objectif**, dans le détail de toute mission en cours ou en attente, rattache la mission à un objectif de votre camp (section 9.3) : choisissez-le dans la liste, ou **aucun** pour retirer le rattachement. Une fois un objectif choisi, la ligne **Une fois tranché** propose deux boutons :

- **Continuer** (par défaut) : la mission se poursuit quand l'objectif est tranché ;
- **S'arrêter** : la mission se termine dès que l'objectif est tranché, **accomplie** s'il est atteint, **annulée** s'il a échoué. Ses avions rentrent à leur base, ses autres unités s'arrêtent, et le journal l'indique (« Mission … terminée : objectif … atteint »).

Un objectif **tenir** ou **interdire** est atteint après avoir tenu une heure sans interruption ; tout objectif d'une phase dépassée compte comme atteint ; un objectif **protéger** échoue à la destruction d'une unité protégée et n'est atteint qu'au passage de sa phase. Une mission accomplie sur son objectif déclenche les missions enchaînées qui l'attendent (9.1.7).

Dans l'en-tête du détail, une mission rattachée porte le nom de son objectif après le signe ◎, suivi de ⏹ si elle doit s'arrêter ; la colonne des objectifs la cite sous le sien. Les missions que l'IA adverse crée se rattachent d'elles-mêmes à l'objectif de leur camp le plus proche de leur zone.

### 9.1.9 Les missions sur la carte

![La zone de la mission CAP-1 sur la carte : un cercle à la couleur de votre camp, avec son nom, son type et son nombre d'unités](img/mission-map.webp)

Les zones de vos missions sont dessinées en permanence sur la carte, à la couleur de votre camp, avec une étiquette au centre : nom, type, entre parenthèses le nombre d'unités, puis le rayon (« CAP-1 · patrouille aérienne (2) · 16 km »). Une zone sans unité est plus pâle. Une mission en attente est tracée en tirets, plus pâle encore, avec la mention « en attente ». Une fine ligne en tirets relie la zone d'une mission à celle de chaque mission enchaînée après elle (section 9.1.7). Les hippodromes de ravitaillement en vol et de guet aérien ont un tracé propre, décrit par la légende de la carte (section 5.8).

**Les zones des objectifs.** Les zones des objectifs de votre camp sont tracées en tirets, avec une étiquette au centre : « ◎ », le nom, le type et l'avancement (section 9.1.1), par exemple « ◎ Port de Gdynia · interdire · 1 ennemie(s) dans la zone, 2 tolérée(s) · tenu 12/60 min ».

![La zone d'un objectif tenir sur la carte : cercle en tirets et étiquette au centre, avec l'avancement](img/objective-zone.webp)

**La ligne de largage.** Une frappe à distance de sécurité (section 9.1.6) ajoute un cercle fin en tirets autour du centre de sa zone, au rayon de la distance de largage, avec une petite étiquette à son point nord : « Ligne de largage · STRIKE-1 · 40 km ».

![Des frappes à distance de sécurité sur la carte (Aérien 5) : les zones des missions autour de Kaliningrad et les cercles en tirets de leurs lignes de largage, à 265 km](img/release-line.webp)

La couche **Missions** du menu **Affichage** ajoute, en mode Ares seulement, les zones des missions de l'autre camp, en tirets à sa couleur (chapitre 10).

**Le menu d'une zone.** Un **clic droit** dans la zone d'une de vos missions en cours ou en attente (ou sur la ligne d'une couverture, l'axe d'un soutien électronique, la route d'un convoi) ouvre son menu, titré du nom de la mission ; quand plusieurs zones se superposent, c'est la plus petite qui répond :

| Entrée | Effet |
|---|---|
| Modifier | ouvre la fenêtre Missions et objectifs sur le détail de la mission |
| Ajouter des aéronefs (n en sélection) | affecte à la mission les unités sélectionnées (« Ajouter des unités » pour une mission qui n'est pas aérienne) ; grisé sans sélection |
| Nouvelle frappe | pour une frappe ou une suppression des défenses : une nouvelle frappe sur la même zone (section 9.1.5) |
| Annuler la mission | annule la mission, après confirmation |

![Le menu d'une zone de mission ouvert par un clic droit : Modifier, Ajouter des aéronefs, Nouvelle frappe et Annuler la mission](img/zone-menu.webp)

**Créer depuis la carte.** Deux autres gestes ouvrent la création dans la fenêtre :

- dans le menu d'une de vos unités, **Nouvelle mission** liste les types que la sélection peut accomplir ; le choix ouvre la création sur ce type (section 6.3.2) ;
- un clic droit sur un point vide de la carte ouvre sa bulle d'information, qui porte en tête deux boutons, **Nouvelle mission ici…** et **Nouvel objectif ici…**. Le premier ouvre la création d'une mission centrée sur ce point, comme l'entrée **Nouvelle mission ici** du menu radial (section 9.1.2) ; le second ouvre la création d'un objectif.

Dans tous les cas, la zone se trace ensuite sur la carte, comme depuis la fenêtre.

## 9.2 Le plan des missions

La fenêtre **Plan des missions** place les missions sur une ligne de temps. Elle se consulte seulement : on n'y modifie rien. Son titre rappelle ce qu'elle montre, **votre camp** ou, en mode Ares, **toutes les forces (mode Ares)**, suivi du groupe date-heure.

La barre d'outils règle la période affichée :

- **Durée affichée** : **1 h**, **3 h**, **6 h** (par défaut), **12 h** ou **24 h** ;
- **◀** et **▶** décalent la période d'un quart de sa durée ; **Maintenant** revient au temps présent, que la fenêtre suit ensuite ;
- sur le graphique, **Ctrl + molette** change la durée affichée et **Maj + molette** fait défiler le temps.

Chaque mission occupe une rangée : à gauche son nom (précédé d'un carré de couleur si elle appartient à un groupe de coordination) et son type ; à droite, une voie par patrouille d'avions (« P1 · 4 »), une voie par ravitailleur, une voie **lanceurs** si des unités tirent depuis leur position. Un trait vertical marque **Maintenant**. Une légende, sous le graphique, nomme les signes : **en attente de déclenchement**, **attente au sol**, **transit**, **heure sur l'objectif**, **retour**, **sur l'hippodrome (ravitailleur)**, **rendez-vous de ravitaillement**, **tir d'un lanceur → arrivée**, **enchaînement**, **en retard**, **conflit**. Les éléments en retard sont en ambre, les conflits en rouge. Une mission en attente montre son départ estimé, en plus pâle. Survoler un élément affiche une bulle avec ses heures.

Sous la légende, deux listes : **Conflits**, les appareils prévus dans deux missions à la fois, et **Rendez-vous de ravitaillement en vol**. Chacune affiche une phrase quand elle est vide.

## 9.3 Objectifs et phases

Les entrées **Objectifs et phases** des menus Fenêtres et Commandement ouvrent la fenêtre Missions et objectifs. Sa colonne de gauche, **Objectifs**, liste ceux de votre camp et permet d'en ajouter.

### 9.3.1 Lire les objectifs

Les objectifs sont rangés par phase, la phase en cours ouverte (section 9.1.1). Chacun donne son **nom**, son **type**, sa **valeur** et son état, **en cours**, **atteint** ou **manqué**. Le bouton **⌖** d'un objectif de zone centre la carte sur cette zone. Les objectifs que vous avez créés portent la pastille **À moi** et un bouton **✕** qui les retire ; ceux du scénario, marqués d'un cadenas, ne se retirent pas. Sans objectif, la colonne indique « Aucun objectif dans ce scénario ».

Sous un objectif, un bouton par mission qui y concourt (section 9.1.8), suivi de ⏹ pour celles qui s'arrêteront une fois l'objectif tranché ; un clic sur l'une d'elles ouvre son détail. Un objectif en cours qu'aucune mission ne sert le signale et propose le bouton **Planifier**.

La phase en cours est rappelée dans la barre du haut de la fenêtre. Les objectifs du scénario sont aussi présentés au briefing (chapitre 1) et jugés au débriefing (chapitre 16). Ce que demande chaque type est rappelé ci-dessous ; le jugement complet figure au volume 4, chapitre 10.

| Type | Atteint quand… | Manqué quand… |
|---|---|---|
| tenir | aucune unité terrestre ennemie dans la zone, une heure sans interruption | à la fin, si une unité terrestre ennemie est dans la zone |
| prendre | vos unités terrestres sont dans la zone et aucune unité terrestre ennemie n'y est | à la fin, s'il n'est pas atteint |
| interdire | au plus le nombre toléré d'unités ennemies des milieux choisis dans la zone (aucune sans tolérance), une heure sans interruption | à la fin, s'il n'est pas atteint |
| détruire | plus aucune unité ennemie visée dans la zone | à la fin, s'il n'est pas atteint |
| neutraliser | toutes les unités ennemies visées de la zone sont détruites ou hors de combat ; jugé à chaque instant | à la fin, s'il n'est pas atteint à ce moment |
| protéger | toutes les unités protégées sont en vie | l'une d'elles est **détruite** |
| durer | l'échéance est atteinte | à la fin, si l'échéance n'est pas atteinte |

**Règle du jeu pour « protéger ».** Seule la destruction fait échouer l'objectif. Une unité protégée hors de combat mais réparable (une installation hors service, un radar en panne, un véhicule immobilisé) compte encore comme protégée : l'objectif reste tenu tant qu'elle n'est pas détruite.

**La tolérance d'« interdire ».** Un objectif interdire peut tolérer quelques unités ennemies : avec une tolérance de 2, il tient tant qu'il n'y a pas plus de deux unités ennemies des milieux choisis dans la zone. Il faut, comme sans tolérance, que cela dure une heure sans interruption ; une troisième unité qui entre remet le compte à zéro. C'est l'objectif à donner quand un barrage parfait est hors de portée : un drone isolé ou une vedette qui se glisse dans la zone ne fait pas tout perdre.

### 9.3.2 Créer un objectif

![La fenêtre Nouvel objectif : les sept types, la valeur, la phase et le bouton qui fait tracer la zone](img/objective-new.webp)

Le bouton **+ Objectif** (ou la touche **O**) ouvre la fenêtre de création **Nouvel objectif**. Elle propose sept types : **tenir**, **prendre**, **interdire**, **détruire**, **neutraliser**, **protéger** et **durer**. Deux champs les accompagnent tous : **Valeur** (0 à 1 000, par pas de 10 ; 100 par défaut), qui pèse dans le score, et **Phase** (0 à 9, la phase en cours par défaut). Une ligne rappelle ce que demande le type choisi (« Aucune unité terrestre ennemie dans la zone » pour tenir, par exemple).

- **tenir**, **prendre**, **interdire**, **détruire** et **neutraliser** portent sur une zone : le bouton **Tracer la zone sur la carte** fait tracer la zone comme pour une mission (appui au centre, glissé pour le rayon) ; la zone de messages confirme « Objectif créé ». Pour **interdire**, quatre cases choisissent les milieux interdits (aérien, surface, sous-marin, terrestre) et le champ **Tolérance**, de 0 à 1 000 (0 par défaut), le nombre d'unités ennemies tolérées dans la zone (section 9.3.1). **Neutraliser** vise toutes les unités ennemies de la zone, quel que soit leur milieu : elles doivent être détruites ou hors de combat (« Mettre hors de combat les forces ennemies de la zone »).
- **protéger** porte sur les unités sélectionnées : le bouton **Protéger la sélection (n)** crée un objectif par unité ; il est grisé sans sélection.
- **durer** demande une **Durée (min)** et se crée par **Créer l'objectif**.

La bulle d'information d'un point de la carte propose aussi **Nouvel objectif ici…** (section 9.1.9). **Annuler** ou **Échap** referme la création.

### 9.3.3 Modifier un objectif

![Le formulaire ✎ d'un objectif créé par le joueur : valeur, phase, rayon et Redessiner la zone](img/objective-edit.webp)

Le bouton **✎** (**Modifier cet objectif**) n'apparaît que sur les objectifs que vous avez créés, ceux qui portent la pastille **À moi** ; les objectifs du scénario, marqués d'un cadenas, ne se modifient pas. Il déplie sous l'objectif un petit formulaire ; un second clic sur ✎ le replie. L'objectif garde son type ; le formulaire propose ce que ce type permet :

| Champ | Types | Effet |
|---|---|---|
| **Valeur**, **Phase** | tous | comme à la création (section 9.3.2) |
| **Rayon (km)**, de 0,5 à 500, et le bouton **Redessiner la zone** | objectifs à zone | change le rayon autour du même centre, ou fait tracer une nouvelle zone sur la carte, avec le geste de la création |
| **Tolérance** | interdire | nombre d'unités ennemies tolérées dans la zone, de 0 à 1 000 |
| **Minutes restantes** | durer | temps jusqu'à la nouvelle échéance, compté à partir de maintenant |
| **Protéger plutôt l'unité sélectionnée** | protéger | case à cocher : l'objectif protège l'unité de votre camp sélectionnée (une seule) au lieu de la sienne |

**Appliquer** envoie les changements et referme le formulaire, **Annuler** le referme sans rien changer ; après un nouveau tracé de la zone, la zone de messages confirme « Objectif modifié ». Un nouveau rayon ou une nouvelle zone remet à zéro le temps tenu d'un objectif tenir ou interdire : l'heure sans interruption recommence. Un changement que la simulation refuse est expliqué dans la barre du bas.
## 9.4 Doctrine et ROE

La fenêtre **Doctrine et ROE** règle les consignes à trois niveaux : le **camp**, chaque **mission** et chaque **formation**. Le quatrième niveau, l'unité, se règle dans sa fiche (onglet Tactique, section 6.2.4). Son titre indique combien d'unités ont un réglage propre et, s'il y en a, combien de réglages sont **en attente** : un réglage changé part au moteur quand l'horloge avance ; horloge arrêtée, il attend la reprise. Sa ligne reste marquée jusque-là, et sa bulle le rappelle.

### 9.4.1 L'héritage

Une note en tête de fenêtre rappelle la règle : chaque unité prend le réglage le plus proche, le sien d'abord, puis celui de sa formation, de sa mission, enfin du camp. Sous chaque ligne de règles, un choix par milieu de contact (aérien, surface, sous-marin, terrestre) l'emporte sur la règle générale de ce niveau. Dans la fiche d'unité, l'origine du réglage en vigueur est écrite à côté du titre **Règles** (« réglage propre », « mission CAP-1 », « formation … », « camp ») ; le bouton **hériter** y apparaît quand l'unité a son propre réglage et le lui retire.

La case **Appliquer à toutes les unités concernées (écraser les réglages unité par unité)**, en tête, change l'effet d'un clic : décochée, les unités réglées une par une gardent leur réglage ; cochée, le nouveau réglage les remplace.

### 9.4.2 Les parties de la fenêtre

![La fenêtre Doctrine et ROE, en haut : le camp, les zones d'engagement, l'emploi des armes, l'économie des munitions et les tactiques aériennes](img/doctrine.webp)

![La suite de la fenêtre : les règles de jeu aériennes, l'immersion des sous-marins, l'artillerie, la logistique aérienne, les missions et les formations](img/doctrine-2.webp)

Les lignes qui portent un réglage propre sont mises en évidence.

| Partie | Ce qu'elle contient |
|---|---|
| Camp | la ligne **Toutes les unités du camp**, avec trois boutons **Libres**, **Restreintes**, **Tenues** ; une liste par milieu (**hériter**, **Libres**, **Restreintes**, **Tenues**) ; une ligne **Émissions** à quatre boutons : **Silence**, **Nav.**, **Radars**, **Tout actif** |
| Zones d'engagement | une note, trois boutons **Libres**, **Restreintes**, **Tenues** pour la règle de la prochaine zone, puis **Tracer un cercle** (appuyer au centre et faire glisser jusqu'au rayon) et **Tracer un polygone** ; ensuite une ligne par zone : son nom, sa forme, sa règle (modifiable), **◎** pour centrer la carte et **✕** pour la supprimer. La règle d'une zone vaut pour les contacts qui s'y trouvent ; elle prime sur celles du camp, de la formation et de la mission, jamais sur le réglage propre d'une unité ; là où des zones se chevauchent, la plus restrictive s'applique. La couche **Affichage › Zones d'engagement** les montre sur la carte (section 5.4) |
| Emploi des armes | une ligne par domaine de cible (aérien, surface, terrestre, sous-marin) : **Coups par cible** (« défaut », puis 1 à 8 coups) et **Distance de tir (part de la portée)** (« défaut », puis 100 % à 30 %) |
| Économie des munitions | une note, la case **camp**, puis la liste **Réglage par unité** et, l'unité choisie, **hériter**, **actif** ou **inactif** (section 8.3.1) |
| Tactiques aériennes | **Crank**, **Notch**, **Silence par menace**, **Profil d'attaque** : chacun sur **défaut (actif)**, **actif** ou **inactif**. L’altitude de la mission de frappe fixe aussi le seuil de largage des bombes (voir volume 2). |
| Immersion des sous-marins | **Immersion automatique** : **défaut (actif)**, **actif** ou **inactif** |
| Artillerie | **Tirer et partir** : **défaut (inactif)**, **actif** ou **inactif** ; actif, une batterie change de position (0,5 à 2 km) après chaque mission de tir, puis se remet en batterie |
| Logistique aérienne | **Configuration automatique**, **Patrouille continue**, **Ravitaillement en vol**, **Relève par la base** : chacun sur son défaut, **actif** ou **inactif** |
| Missions en cours | une ligne par mission, avec son nombre d'unités, quatre boutons **hériter**, **Libres**, **Restreintes**, **Tenues**, le choix par milieu et les émissions (avec **hériter**) |
| Formations | les mêmes lignes, une par formation de votre camp |

Une bulle décrit chaque tactique et chaque réglage logistique au survol. Les trois états d'armes sont présentés au chapitre 8 ; ce qu'ils changent au tir, ainsi que l'emploi des armes, au volume 2, chapitre 6 ; les tactiques aériennes au volume 2, section 2.5 ; l'immersion automatique à la section 3.4 ; la logistique aérienne à la section 2.6. Le réglage propre d'un aéronef ou d'un sous-marin, dans sa fiche, l'emporte sur celui du camp ; celui d'une mission, dans la fenêtre Missions et objectifs, l'emporte sur la logistique aérienne du camp.

### 9.4.3 Les règles de jeu aériennes

Deux règles de jeu complètent les tactiques aériennes. Elles sont **désactivées par défaut** et se règlent sous les tactiques aériennes de la fenêtre Doctrine et ROE (« Batterie connue par son radar », « Plan de vol avant la ligne de largage » : défaut (inactif), actif, inactif) et, pour un aéronef, dans sa fiche (hériter, actif, inactif) ; un scénario peut aussi les activer (volume 4, section 7.2). Le réglage est enregistré dans la sauvegarde.

| Règle | Activée, elle change ceci |
|---|---|
| **Batteries connues par leur radar** | Une batterie sol-air dont votre camp a identifié le radar ou le poste de commandement, mais aucun lanceur, compte comme une défense connue pour la coupure des radars face à une menace (silence par menace) et pour le profil d'attaque (vol bas, contournement). Sans la règle, elle ne compte que pour le brouillage d'accompagnement. |
| **Plan de vol d'abord** | Pour une frappe à distance de sécurité (section 9.1.6) dotée d'un plan de vol personnalisé (points de route donnés par le scénario), le plan guide l'avion jusqu'à la ligne de largage ; arrivé là, la règle de la ligne s'applique : tir, puis retour. L'heure de départ suit la durée du plan. Sans la règle, la ligne passe avant le plan : les avions vont droit à la ligne. |

## 9.5 À traiter

![La fenêtre À traiter (To do) : deux navires sans ordre ni mission](img/todo.webp)

La fenêtre **À traiter** liste ce qui demande votre attention. Son titre donne le nombre total d'éléments, suivi d'une pastille par genre : **avaries**, **missions**, **carburant**, **munitions**, **inactives**. La liste est triée dans cet ordre, puis par nom, et un carré de couleur marque chaque genre : rouge pour les avaries, bleu pour les missions, ambre pour le carburant et les munitions, gris pour les unités inactives.

| Ce qui apparaît | Texte |
|---|---|
| unité endommagée | « avarie · n de dégâts », « immobilisée », « radar hors service » |
| carburant ou batterie au seuil | « carburant au seuil · n », « batterie au seuil · n » |
| munitions | « munitions épuisées » |
| aéronef ou navire sans tâche | « inactive, sans ordre ni mission » |
| mission en cours sans unité | « mission sans moyens : aucune unité affectée », ou « … unités perdues » |
| mission en attente qui ne partira pas | « mission en attente qui ne partira pas : condition impossible » |

Un clic sur une ligne d'unité sélectionne l'unité et centre la carte sur elle ; un clic sur une ligne de mission centre la carte sur sa zone. Un véhicule terrestre qui tient sa position ou une installation ne sont pas comptés comme inactifs. Quand tout va bien, la fenêtre affiche « Rien à traiter ».

## 9.6 Raisonnement de l'unité

![La fenêtre Raisonnement de l'unité (Unit reasoning) : un chasseur en station sur sa patrouille, sans contact à portée](img/why.webp)

La fenêtre **Raisonnement de l'unité** explique, ligne par ligne, ce que fait chaque unité sélectionnée de votre camp et pourquoi. Son titre donne le nombre d'unités détaillées : douze au plus, les premières de la sélection, et une note le signale au-delà. Sans sélection, elle demande de sélectionner une ou plusieurs de vos unités.

Pour chaque unité, son nom (un clic centre la carte sur elle), puis une liste de phrases précédées d'un petit carré : gris pour une information, vert quand l'unité tire ou peut tirer (attaque à portée, armes libres, dernier tir), ambre pour une alerte (unité détruite, ordres en attente de liaison, esquive d'un missile, munitions épuisées, tir retenu par ses règles d'engagement). Les phrases portent notamment sur l'étape de sa mission, l'attaque en cours avec les distances, les contacts à portée face à ses règles d'engagement, le retour sur carburant et le dernier tir. Une unité sans rien de particulier affiche « Rien à signaler. » La fenêtre se met à jour chaque seconde.

Le même texte figure dans la fiche d'unité, en tête de l'onglet **Situation** (section 6.2.2). Les comportements que ces phrases décrivent sont expliqués au volume 2.
