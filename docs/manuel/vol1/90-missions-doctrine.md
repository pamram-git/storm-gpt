# 9. Missions et doctrine

Une mission confie une tâche à un groupe d'unités : tenir une patrouille dans une zone, frapper, escorter, défendre un secteur. La doctrine fixe les règles communes à tout votre camp, à une mission ou à une formation : quand tirer, quoi émettre, comment employer les armes. Ce chapitre décrit les six fenêtres qui servent à les régler et à les suivre :

| Fenêtre | Ouverture | Ce qu'elle montre |
|---|---|---|
| Missions et objectifs | **F11** ; **Ctrl+F11** ; **Commandement › Nouvelle mission…** ; **Fenêtres › Missions** | création des missions, leur liste et leurs réglages ; les objectifs |
| Plan des missions | **Fenêtres › Plan des missions (chronologie)** ; **Commandement › Plan des missions…** | les missions sur une ligne de temps |
| Objectifs et phases | **Fenêtres › Objectifs et phases** ; **Commandement › Objectifs et phases…** | la même fenêtre que Missions et objectifs |
| Doctrine et ROE | **Ctrl+F9** ou **Ctrl+Shift+F9** ; **Fenêtres › Doctrine et ROE** ; **Commandement › Doctrine et ROE du camp…** | règles d'engagement, émissions, emploi des armes, réglages du camp |
| À traiter | **Shift+F8** ; **Fenêtres › À traiter** | ce qui demande votre attention |
| Raisonnement de l'unité | **Shift+F10** ; **Fenêtres › Raisonnement de l'unité** | pourquoi vos unités agissent comme elles le font |

Les touches sont celles du jeu de touches par défaut ; l'annexe A donne aussi celles du jeu « STORM d'origine ». Le chapitre décrit les écrans et leurs boutons. Ce que font les unités une fois en mission, et le sens de chaque réglage, sont expliqués dans le volume 2 : missions aériennes au chapitre 2 (section 2.3), missions navales aux sections 3.5.8 et 3.6, missions terrestres à la section 4.2, règles d'engagement et emploi des armes au chapitre 6. Le volume 3 (chapitre 6) décrit les doctrines de l'IA adverse.

## 9.1 La fenêtre Missions et objectifs

La fenêtre porte le titre **Missions et objectifs**, suivi de la **phase** en cours du scénario (« phase 1 »). Elle se lit de haut en bas en quatre rubriques : **Nouvelle mission**, la bande de glisser-déposer quand des unités sont sélectionnées, la liste **Missions**, puis **Objectifs** (section 9.3).

### 9.1.1 Créer une mission

La rubrique **Nouvelle mission** propose vingt et un types, un bouton chacun. Le bouton allumé est le type choisi.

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

- **Altitude**, pour les types aériens à zone : cinq boutons, **150 m**, **1 000 m**, **3 000 m**, **6 000 m** (choix par défaut) et **9 000 m**. Choisir **guet aérien** ou **soutien électronique** allume de lui-même 9 000 m. Une **frappe** a six boutons, avec **300 m** en plus, allumé de lui-même quand vous choisissez ce type. L'altitude allumée est celle donnée à la mission.
- **Cibles**, pour une frappe : deux cases, **surface** et **terrestre**, cochées par défaut.
- Pour un **soutien électronique** : **Station**, deux boutons **Zone** (par défaut) et **Axe** ; **Vitesse (kt)**, vide pour la vitesse de patrouille ; **Brouilleurs en marche dans (min)** et **Fin dans (min)**, comptés à partir de maintenant et vides par défaut. Sans heure de mise en marche, les brouilleurs se mettent en marche quand une mission liée est engagée, sinon dès l'arrivée sur zone ; sans fin, la mission s'achève avec ses missions liées ou à son annulation (volume 2, 2.3.2).
- Pour un **minage** : **Mines**, de 1 à 500 (20 par défaut), et **Espacement (m)**, de 50 à 2 000 (150 par défaut).
- Pour un **convoyage** : **Vitesse (nœuds)**, de 1 à 40 (10 par défaut), et **Seuil de pertes (%)**, de 0 à 100 (50 par défaut) : le convoi échoue dès que la part de ses navires perdus dépasse ce seuil.
- Pour les quatre types navals de minage, de déminage et de convoyage, une ligne rappelle ce que font les unités affectées (volume 2, 3.5.8 et 3.6.4).
- **y affecter la sélection (n)** : case cochée par défaut ; entre parenthèses, le nombre d'unités de votre camp sélectionnées. Cochée, elle affecte ces unités à la mission dès sa création.

Le bouton d'action dépend du type :

- **Tracer la zone sur la carte**, pour tous les types à zone. Le curseur passe en croix et un message rappelle le geste : **appuyez au centre** de la zone, **glissez** pour en fixer le rayon (affiché pendant le glissé, « Rayon 35 km »), **relâchez**. Un simple clic donne une zone de 20 km de rayon. **Échap** abandonne le tracé. Pour un **freinage**, un second message demande ensuite de **cliquer le point de repli**. Pour un **convoyage**, le centre de la zone est le point de rassemblement ; un second message demande ensuite de **cliquer la destination**. Pour un **soutien électronique** en station **Axe**, cliquez les points de l'axe et terminez par un double clic : le premier et le dernier point sont les extrémités de l'hippodrome. Pour une **couverture**, le geste trace une ligne : **appuyez** à une extrémité, **relâchez** à l'autre (un simple clic donne une ligne de 10 km vers l'est), puis **cliquez le point de repli**. Deux cases précèdent le tracé : **Profondeur (m)**, 2 000 par défaut, et **Rapport de repli**, 3 par défaut.
- **Créer le soutien**, pour un soutien. La ligne **Mission soutenue** propose les missions en cours ou en attente de votre camp, sauf les autres soutiens.
- **Créer l'escorte**, pour une escorte. La ligne **Mission escortée** propose la liste des missions aériennes en cours de votre camp ; s'il n'y en a aucune, le bouton est grisé et la fenêtre l'indique.
- **Créer le ravitaillement**, pour un ravitaillement : la fenêtre affiche un formulaire **De … vers …** (deux listes de vos bases aériennes), le stock de munitions de la base de départ avec une case de quantité par arme, et la case **Rotations jusqu'à annulation**. Le bouton reste grisé tant qu'aucune quantité n'est saisie, ou au-delà de quatre armes. Il faut au moins deux bases aériennes de votre camp ; le chapitre 11 décrit ce formulaire.

La zone de messages confirme la création. La mission reçoit un nom court formé d'un code et d'un numéro, par exemple **CAP-1** pour une patrouille aérienne.

La fenêtre n'est pas le seul moyen de créer une mission : le menu radial, sur un point de la carte, propose **Nouvelle mission ici**, qui crée une mission de 20 km de rayon centrée sur ce point et y affecte la sélection (section 6.3.3). Sa liste offre quatorze types : patrouille aérienne, balayage, frappe, guet aérien, ravitaillement en vol, soutien électronique, reconnaissance, patrouille de surface, patrouille anti-sous-marine, minage, chasse aux mines, dragage, attaque et défense. Les réglages prennent leur valeur par défaut. Les autres types (suppression des défenses, escorte, freinage, couverture, soutien, convoyage, ravitaillement) se créent seulement dans la fenêtre.

#### Couverture et soutien

**Couverture.** Les unités terrestres de la mission prennent des postes répartis à intervalles égaux le long de la ligne (dans l'ordre de leurs numéros), s'y rendent et les tiennent. Elles signalent au journal chaque contact terrestre que votre camp connaît à moins de la profondeur plus 5 km de la ligne, une fois par contact ; la ligne de la mission dans la liste indique le nombre de contacts signalés. Quand les contacts terrestres ennemis à moins de 5 km de ses unités atteignent le rapport de repli multiplié par le nombre d'unités de la couverture (3 pour 1 par défaut), toute la couverture se replie vers le point de repli, le dit au journal et y reste ; elle ne revient pas d'elle-même sur la ligne. Une unité perdue libère son poste : les postes sont répartis de nouveau entre les unités restantes. La mission ne change pas les règles d'engagement de ses unités et dure jusqu'à son annulation. Sur la carte, la ligne est tracée en tirets et le point de repli porte une étiquette.

**Soutien.** Les unités d'artillerie (canons et lance-roquettes de 100 km de portée au plus) affectées à un soutien tirent d'abord pour les unités de la mission soutenue, puis pour les autres unités terrestres de votre camp. Une demande de tir est un contact terrestre ennemi connu de votre camp, localisé à 500 m près, à moins de 4 km d'une unité terrestre amie et à plus de 400 m de toute unité amie. Chaque demande reçoit l'unité prête la plus proche qui l'atteint aux trois quarts de sa portée, par un ordre d'attaque ordinaire : le tir, ses effets et l'évaluation des dégâts sont ceux du moteur. Les règles d'engagement en vigueur s'appliquent (armes restreintes : contact identifié ou hostile à l'IFF ; armes tenues : aucun tir), ainsi que le niveau d'escalade permis quand la géopolitique est active. Chaque tir donné pour la mission soutenue est inscrit au journal. Le journal signale aussi, une fois à chaque changement, qu'une pièce sert une autre unité que la mission soutenue, et, quand une pièce quitte un ordre de tir que vous lui aviez donné pour une demande de la mission soutenue, que votre ordre a été remplacé. Le soutien se termine (accompli) quand la mission soutenue se termine, et ses unités s'arrêtent. L'IA ne donne pas d'ordre de tir aux unités d'un soutien.

### 9.1.2 La mission sur la carte

![La zone de la mission CAP-1 sur la carte : un cercle à la couleur de votre camp, avec son nom, son type et son nombre d'unités](img/mission-map.webp)

Les zones de vos missions sont dessinées en permanence sur la carte, à la couleur de votre camp, avec une étiquette au centre : nom, type et, entre parenthèses, le nombre d'unités. Une zone sans unité est plus pâle. Une mission en attente est tracée en tirets, plus pâle encore, avec la mention « en attente ». Une fine ligne en tirets relie la zone d'une mission à celle de chaque mission enchaînée après elle (section 9.1.6). Les hippodromes de ravitaillement en vol et de guet aérien ont un tracé propre, décrit par la légende de la carte (section 5.8).

La couche **Missions** du menu **Affichage** ajoute, en mode Ares seulement, les zones des missions de l'autre camp, en tirets à sa couleur (chapitre 10).

### 9.1.3 Affecter des unités

Trois gestes affectent des unités à une mission existante :

- dans la fenêtre, quand des unités sont sélectionnées, la bande **Glisser sur une mission :** affiche une pastille **toute la sélection (n)** et une pastille par unité (six au plus). **Appuyez** sur une pastille, **déplacez** le pointeur jusqu'à une mission de la liste, qui s'éclaire, et **relâchez** ;
- dans le détail d'une mission (section 9.1.4), le bouton **Affecter la sélection (n)** ;
- sur la carte, l'entrée **Mission** du menu contextuel d'une de vos unités, qui liste les missions en cours de votre camp (section 6.3.2).

Pour retirer une unité de sa mission : **U** (**Commandement › Quitter sa mission**), ou **Quitter sa mission** dans le menu contextuel.

### 9.1.4 La liste des missions

La liste **Missions** montre les missions en cours et en attente. La case **terminées et annulées**, à droite du titre, y ajoute les autres. Chaque mission tient sur une ligne :

- son **nom** ;
- son **type**, suivi de l'altitude pour une mission aérienne, ou du nom de la mission escortée pour une escorte ;
- son **état** et son nombre d'unités : **en cours**, **en attente**, **accomplie**, **échouée** ou **annulée** ;
- pour une mission en attente, ce qu'elle attend (« attend que CAP-1 soit accomplie, puis 10 min »), ou « ne partira pas » si sa condition ne peut plus être remplie ;
- des **badges** : **→ nom** pour chaque mission enchaînée après elle, **⇄ groupe** pour son groupe de coordination, **✕ si nom** pour une annulation liée, **HSO hh:mm** pour l'heure sur l'objectif en vigueur, **⚠ retard** en ambre, **en attente de n avion(s)**, **patrouilles de n**, **lanceurs n**.

Un clic sur la ligne ouvre le **détail** de la mission ; un second clic le referme. Le détail commence par la liste de ses unités (un clic sur un nom sélectionne l'unité et centre la carte sur elle), puis, pour une mission en cours ou en attente, quatre boutons :

| Bouton | Effet |
|---|---|
| Affecter la sélection (n) | ajoute à la mission les unités sélectionnées |
| Sélectionner ses unités | sélectionne toutes les unités de la mission |
| Centrer | centre la carte sur la zone de la mission |
| Annuler la mission | annule la mission, sans confirmation |

Viennent ensuite, selon le type, les parties **Planification**, **Logistique aérienne**, **Plan de vol** et **Liens**, décrites ci-dessous. Une mission terminée ou annulée ne montre que ses unités.

:::attention
**Annuler la mission** agit immédiatement : la fenêtre ne demande pas de confirmation. Une mission annulée ne se rétablit pas ; il faut en créer une nouvelle.
:::

### 9.1.5 Planification, logistique aérienne et plan de vol

Pour une frappe, une suppression des défenses et les autres missions aériennes, le détail affiche des réglages supplémentaires. Leur rôle est expliqué au volume 2 : planification et heure sur l'objectif à la section 2.3, plan de vol à la section 2.4, logistique aérienne à la section 2.6.

- **Planification** : les champs **Avions par patrouille** (0 à 48) et **Avions prêts avant départ** (0 à 96) pour une mission aérienne ; pour une frappe, **Heure sur l'objectif** : une case **choisie** fait apparaître un champ date et heure et trois boutons **+30 min**, **+60 min**, **+120 min**, et une ligne **En vigueur** rappelle l'heure appliquée. Une mission d'un groupe de coordination a aussi une ligne **Heure du groupe**. Les boutons **Appliquer** et **Retirer** transmettent ou effacent ces réglages. La liste **Lanceurs** énumère les unités qui tireront depuis leur position, avec leurs tirs prévus ; un clic sur un nom sélectionne l'unité.
- **Logistique aérienne** : quatre réglages au plus, **Configuration automatique**, **Patrouille continue**, **Ravitaillement en vol** et **Relève par la base** (les deux du milieu pour les missions de station seulement). Chacun montre son état en vigueur et une liste **hérité**, **actif**, **inactif**. Sous **Configuration imposée**, une liste par type d'avion de la mission : **libre (choix automatique)** ou l'une de ses configurations publiées.
- **Plan de vol** : un tableau d'un point par ligne (**Point**, **Position**, **Alt. (m)**, **Vitesse (nd)**, **Régime**, **Branche**), marqué **généré** ou **modifié**, et la durée prévue du départ au retour. Les champs d'altitude, de vitesse et de régime se modifient dans le tableau. Le bouton **Modifier sur la carte** ouvre la modification des points (section 6.5.2) ; **Terminer la modification** la ferme ; **Revenir au plan généré** efface vos changements. Le plan d'une escorte est affiché sans pouvoir être modifié.

### 9.1.6 Les liens entre missions

La partie **Liens**, dans le détail de toute mission en cours ou en attente, relie cette mission à d'autres :

| Champ | Choix |
|---|---|
| Après la mission | **aucune**, ou une mission de votre camp : la mission attendra celle-ci |
| Condition | **accomplie**, **échouée** ou **terminée** (accomplie ou échouée) ; affiché quand une mission est choisie au-dessus |
| Délai après déclenchement (min) | un nombre de minutes, par pas de 5 |
| Reprendre les unités de la mission précédente | case à cocher |
| Annulation liée | **aucune**, ou la mission dont l'échec ou l'annulation annulera celle-ci |
| Groupe de coordination | un nom libre ; la liste propose les groupes déjà créés |

**Appliquer les liens** transmet le tout ; **Retirer les liens** efface les trois liens. Pour une mission déjà en cours avec des unités, les quatre premiers champs sont grisés et une note le rappelle : seuls l'annulation liée et le groupe de coordination se modifient encore. Un message sous les boutons confirme l'envoi ou explique un refus.

### 9.1.7 L'objectif d'une mission

La rubrique **Objectif**, dans le détail de toute mission en cours ou en attente, rattache la mission à un objectif de votre camp (section 9.3) : choisissez-le dans la liste, ou **aucun** pour retirer le rattachement. Une fois un objectif choisi, la ligne **Une fois tranché** propose deux boutons :

- **Continuer** (par défaut) : la mission se poursuit quand l'objectif est tranché ;
- **S'arrêter** : la mission se termine dès que l'objectif est tranché, **accomplie** s'il est atteint, **annulée** s'il a échoué. Ses avions rentrent à leur base, ses autres unités s'arrêtent, et le journal l'indique (« Mission … terminée : objectif … atteint »).

Un objectif **tenir** ou **interdire** est atteint après avoir tenu une heure sans interruption ; tout objectif d'une phase dépassée compte comme atteint ; un objectif **protéger** échoue à la perte d'une unité protégée et n'est atteint qu'au passage de sa phase. Une mission accomplie sur son objectif déclenche les missions enchaînées qui l'attendent (9.1.6).

Dans la liste, une mission rattachée porte le nom de son objectif après le signe ◎, suivi de ⏹ si elle doit s'arrêter. Les missions que l'IA adverse crée se rattachent d'elles-mêmes à l'objectif de leur camp le plus proche de leur zone.

## 9.2 Le plan des missions

La fenêtre **Plan des missions** place les missions sur une ligne de temps. Elle se consulte seulement : on n'y modifie rien. Son titre rappelle ce qu'elle montre, **votre camp** ou, en mode Ares, **toutes les forces (mode Ares)**, suivi du groupe date-heure.

La barre d'outils règle la période affichée :

- **Durée affichée** : **1 h**, **3 h**, **6 h** (par défaut), **12 h** ou **24 h** ;
- **◀** et **▶** décalent la période d'un quart de sa durée ; **Maintenant** revient au temps présent, que la fenêtre suit ensuite ;
- sur le graphique, **Ctrl + molette** change la durée affichée et **Maj + molette** fait défiler le temps.

Chaque mission occupe une rangée : à gauche son nom (précédé d'un carré de couleur si elle appartient à un groupe de coordination) et son type ; à droite, une voie par patrouille d'avions (« P1 · 4 »), une voie par ravitailleur, une voie **lanceurs** si des unités tirent depuis leur position. Un trait vertical marque **Maintenant**. Une légende, sous le graphique, nomme les signes : **en attente de déclenchement**, **attente au sol**, **transit**, **heure sur l'objectif**, **retour**, **sur l'hippodrome (ravitailleur)**, **rendez-vous de ravitaillement**, **tir d'un lanceur → arrivée**, **enchaînement**, **en retard**, **conflit**. Les éléments en retard sont en ambre, les conflits en rouge. Une mission en attente montre son départ estimé, en plus pâle. Survoler un élément affiche une bulle avec ses heures.

Sous la légende, deux listes : **Conflits**, les appareils prévus dans deux missions à la fois, et **Rendez-vous de ravitaillement en vol**. Chacune affiche une phrase quand elle est vide.

## 9.3 Objectifs et phases

Les entrées **Objectifs et phases** des menus Fenêtres et Commandement ouvrent la fenêtre Missions et objectifs. Sa dernière rubrique, **Objectifs**, liste ceux de votre camp et permet d'en ajouter.

### 9.3.1 Lire les objectifs

Chaque objectif tient sur une ligne : son **nom**, son **type**, sa **phase** et sa **valeur**, puis son état, **en cours**, **atteint** ou **manqué**. Un objectif d'une phase à venir est atténué. Un clic sur le nom d'un objectif de zone centre la carte sur cette zone. Les objectifs que vous avez créés portent un bouton **✕** qui les retire ; ceux du scénario ne se retirent pas. Sans objectif, la fenêtre indique « Aucun objectif dans ce scénario ».

Sous un objectif, la ligne **Missions :** nomme les missions qui y concourent (section 9.1.7), suivies de ⏹ pour celles qui s'arrêteront une fois l'objectif tranché ; un clic sur l'une d'elles ouvre son détail.

La phase en cours est rappelée dans le titre de la fenêtre. Les objectifs du scénario sont aussi présentés au briefing (chapitre 1) et jugés au débriefing (chapitre 16).

### 9.3.2 Créer un objectif

La rubrique **Nouvel objectif** propose six types : **tenir**, **prendre**, **interdire**, **détruire**, **protéger** et **durer**. Deux champs les accompagnent tous : **Valeur** (0 à 1 000, par pas de 10 ; 100 par défaut), qui pèse dans le score, et **Phase** (0 à 9).

- **tenir**, **prendre**, **interdire** et **détruire** portent sur une zone : le bouton **Tracer la zone sur la carte** fait tracer la zone comme pour une mission (appui au centre, glissé pour le rayon) ; la zone de messages confirme « Objectif créé ». Pour **interdire**, la ligne **Milieux interdits** propose quatre cases : aérien, surface, sous-marin, terrestre.
- **protéger** porte sur les unités sélectionnées : le bouton **Protéger la sélection (n)** crée un objectif par unité ; il est grisé sans sélection.
- **durer** demande une **Durée (min)** et se crée par **Créer l'objectif**.

## 9.4 Doctrine et ROE

La fenêtre **Doctrine et ROE** règle les consignes à trois niveaux : le **camp**, chaque **mission** et chaque **formation**. Le quatrième niveau, l'unité, se règle dans sa fiche (section 6.2.3). Son titre indique combien d'unités ont un réglage propre.

### 9.4.1 L'héritage

Une note en tête de fenêtre rappelle la règle : chaque unité prend le réglage le plus proche, le sien d'abord, puis celui de sa formation, de sa mission, enfin du camp. Sous chaque ligne de règles, un choix par milieu de contact (aérien, surface, sous-marin, terrestre) l'emporte sur la règle générale de ce niveau. Dans la fiche d'unité, l'origine du réglage en vigueur est écrite à côté du titre **Règles** (« réglage propre », « mission CAP-1 », « formation … », « camp ») ; le bouton **hériter** y apparaît quand l'unité a son propre réglage et le lui retire.

La case **Appliquer à toutes les unités concernées (écraser les réglages unité par unité)**, en tête, change l'effet d'un clic : décochée, les unités réglées une par une gardent leur réglage ; cochée, le nouveau réglage les remplace.

### 9.4.2 Les parties de la fenêtre

Les lignes qui portent un réglage propre sont mises en évidence.

| Partie | Ce qu'elle contient |
|---|---|
| Camp | la ligne **Toutes les unités du camp**, avec trois boutons **Libres**, **Restreintes**, **Tenues** ; une liste par milieu (**hériter**, **Libres**, **Restreintes**, **Tenues**) ; une ligne **Émissions** à quatre boutons : **Silence**, **Nav.**, **Radars**, **Tout actif** |
| Emploi des armes | une ligne par domaine de cible (aérien, surface, terrestre, sous-marin) : **Coups par cible** (« défaut », puis 1 à 8 coups) et **Distance de tir (part de la portée)** (« défaut », puis 100 % à 30 %) |
| Tactiques aériennes | **Crank**, **Notch**, **Silence par menace**, **Profil d'attaque** : chacun sur **défaut (actif)**, **actif** ou **inactif** |
| Immersion des sous-marins | **Immersion automatique** : **défaut (actif)**, **actif** ou **inactif** |
| Logistique aérienne | **Configuration automatique**, **Patrouille continue**, **Ravitaillement en vol**, **Relève par la base** : chacun sur son défaut, **actif** ou **inactif** |
| Missions en cours | une ligne par mission, avec son nombre d'unités, quatre boutons **hériter**, **Libres**, **Restreintes**, **Tenues**, le choix par milieu et les émissions (avec **hériter**) |
| Formations | les mêmes lignes, une par formation de votre camp |

Une bulle décrit chaque tactique et chaque réglage logistique au survol. Les trois états d'armes sont présentés au chapitre 8 ; ce qu'ils changent au tir, ainsi que l'emploi des armes, au volume 2, chapitre 6 ; les tactiques aériennes au volume 2, section 2.5 ; l'immersion automatique à la section 3.4 ; la logistique aérienne à la section 2.6. Le réglage propre d'un aéronef ou d'un sous-marin, dans sa fiche, l'emporte sur celui du camp ; celui d'une mission, dans la fenêtre Missions et objectifs, l'emporte sur la logistique aérienne du camp.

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

Le même texte figure dans la fiche d'unité, partie **Raisonnement de l'unité** (section 6.2.3). Les comportements que ces phrases décrivent sont expliqués au volume 2.
