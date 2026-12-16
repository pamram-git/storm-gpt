# 6. Sélectionner et donner des ordres

Commander dans STORM se fait en deux temps : vous désignez une ou plusieurs de vos unités, puis vous leur dites quoi faire. Ce chapitre décrit les gestes de l'interface qui servent à l'un et à l'autre. Ce que les unités font de ces ordres (monter, manœuvrer, détecter, tirer) est expliqué dans le volume 2 ; les missions sont présentées au chapitre 9.

## 6.1 Sélectionner

### 6.1.1 À la souris

| Geste | Effet |
|---|---|
| clic sur une de vos unités | la sélectionne, seule |
| clic sur le symbole d'une formation | sélectionne la formation entière |
| **Ctrl** + clic sur une unité | l'ajoute à la sélection, ou l'en retire si elle y est déjà |
| **Ctrl** + clic sur une formation | ajoute ou retire d'un coup tous ses véhicules |
| **Maj** + glisser | trace un cadre : toutes vos unités et formations qu'il contient sont sélectionnées |
| **Échap** | vide la sélection |

Le cadre ne retient que les unités de votre camp. S'il réunit exactement une formation complète, c'est la formation qui est sélectionnée.

Un clic sur un **contact identifié** ouvre sa fiche (chapitre 7) ; un clic sur un contact n'est jamais un ordre de déplacement. L'unité sélectionnée est entourée sur la carte, et le bandeau rappelle ce qui est sélectionné (chapitre 3, section 3.4.1).

:::attention
Par défaut, un simple clic sur une partie vide de la carte **ne déplace pas** la sélection. Pour l'envoyer quelque part, utilisez « Aller ici » du menu radial ou la touche **Inser** (section 6.5). Si vous cliquez quand même sur la carte avec une unité sélectionnée, un message vous rappelle ces deux moyens. L'option **Déplacer par simple clic** des Options (chapitre 17) rétablit l'envoi par simple clic ; c'est à ce réglage que correspond le rappel « cliquer sur la carte pour l'y envoyer » du bandeau.
:::

### 6.1.2 Depuis les fenêtres

- Dans l'**ordre de bataille** (**F6**), un clic sur une unité la sélectionne, un double clic la sélectionne et centre la carte sur elle ; un clic sur le nom d'une formation la sélectionne entière (chapitre 5, section 5.9).
- Dans la **vue formation** (**F7**), un clic sur une ligne sélectionne cette unité et centre la carte sur elle (section 6.8).
- Dans la fiche d'unité, la ligne **Formation** porte un bouton **Sélectionner** qui sélectionne la formation de l'unité.

### 6.1.3 Au clavier

| Touche | Effet |
|---|---|
| Début / Fin | sélectionne votre unité suivante / précédente et centre la carte sur elle |
| F | depuis un véhicule sélectionné, sélectionne toute sa formation |
| Ctrl + 1 à 9 (rangée du haut) | mémorise la sélection actuelle comme groupe 1 à 9 |
| 1 à 9 (rangée du haut) | rappelle ce groupe |
| 1 à 9, deux fois rapidement | rappelle le groupe et centre la carte sur lui |
| Échap | vide la sélection |

**Les groupes.** **Ctrl** et un chiffre de la rangée du haut du clavier mémorisent la sélection en cours sous ce chiffre ; un message confirme « Groupe N : … unité(s) ». Le chiffre seul rappelle le groupe, et deux appuis rapprochés centrent en plus la carte sur lui. **Ctrl** et un chiffre sans aucune sélection vident le groupe correspondant. Ne confondez pas ces chiffres avec ceux du **pavé numérique**, qui servent aux vues de la carte (chapitre 5, section 5.1.2).

Les groupes valent pour la session en cours : ils ne sont pas enregistrés avec la sauvegarde.

La sélection peut donc être **une unité**, **une formation** ou **un groupe** de plusieurs unités ; la fiche d'unité s'adapte à chaque cas (section 6.2).

## 6.2 La fiche d'unité

La fiche d'unité s'ouvre par **F2** ou par **Fenêtres › Fiche d'unité**. Elle montre la sélection en cours et se met à jour d'elle-même pendant que la simulation tourne. Sans sélection, elle affiche « Sélectionnez une unité sur la carte. »

Elle ne comporte pas d'onglets : c'est une seule colonne qui se lit de haut en bas, et dont certaines parties n'apparaissent que si l'unité est concernée (un navire n'a pas de ligne d'altitude, un avion n'a pas de compartiments). Quatre touches ouvrent la fiche directement sur une partie : **F5** et **F8** l'armement, **F9** les capteurs, **F10** l'état ; la partie visée est brièvement mise en évidence.

Les noms soulignés (type, capteurs, armes, moyens de liaison) ouvrent la fiche du matériel dans la base (**Ctrl+I**).

### 6.2.1 L'en-tête et les informations générales

![Le haut de la fiche d'un bâtiment : en-tête avec vignette, nom et classe, bloc « Informations générales » (General information) déplié, photo avec son crédit, bloc « Sources et justification » (Sources and justification) replié](img/card-info.webp)

- **L'en-tête** donne une vignette de la plateforme, le nom de l'unité, sa classe ou son type, et son camp.
- **Informations générales** est un bloc repliable : une présentation de la plateforme en quelques paragraphes. Il reste ouvert ou fermé d'une unité à l'autre, comme vous l'avez laissé.
- **La photo** de la plateforme, avec son auteur et sa licence.
- **Sources et justification**, bloc repliable lui aussi, indique d'où viennent les valeurs de la plateforme dans la base ; son titre donne le nombre de valeurs tracées.

### 6.2.2 Le tableau de l'unité

Viennent ensuite les lignes de l'unité. Voici celles que l'on rencontre le plus souvent, dans leur ordre d'apparition :

| Ligne | Ce qu'elle montre |
|---|---|
| Type | catégorie et nations qui emploient le matériel |
| Tâche | ce que fait l'unité en ce moment |
| Position | latitude et longitude |
| Altitude | pour un aéronef : altitude, niveau de vol et, s'il monte ou descend, sa vitesse verticale |
| Immersion | pour un sous-marin en plongée |
| Vitesse, Cap | vitesse actuelle et cap |
| Capteurs | chaque capteur et son genre ; carré plein : en service, carré creux : éteint, couleur ambre : il émet |
| Formation | la formation de l'unité, avec un bouton **Sélectionner** |
| Mission | la mission à laquelle elle appartient |
| Réflexes | réflexes automatiques actifs ou désactivés pour le camp |
| Retour à la base | pour un aéronef : retour automatique au seuil de carburant (bingo) |
| Réseau | sa place dans le réseau de communication, avec un bouton **Silence radio** |
| Communications | ses moyens de liaison |
| GNSS | qualité de la navigation par satellite |
| Brouillage | pour une unité qui porte un brouilleur : un bouton de mise en marche |
| Armement | chaque arme, avec ses munitions prêtes (et en réserve), et un bouton **Tirer** |

D'autres lignes s'ajoutent selon l'unité (batterie, cargaison, sonar trempé, mines, délais d'ordres…) ; un véhicule terrestre montre en plus sa classe, son blindage, ses protections et son équipage.

Sous le tableau, une jauge segmentée donne le **carburant** (ou la batterie) en quantité et en pourcentage ; pour un aéronef, un repère marque le seuil de retour. Le bloc **État** suit : barre d'intégrité, équipements par groupe et, pour un navire, schéma des **compartiments**. Leur signification est expliquée dans le volume 2.

### 6.2.3 Les commandes de la fiche

![La fiche d'un bâtiment, partie basse : carburant, état et compartiments, raisonnement de l'unité, conduite (vitesse et cap), règles d'engagement par milieu, émissions](img/card-ship-2.webp)

Le bas de la fiche regroupe les commandes. Elles n'apparaissent que pour une unité de votre camp encore en service :

- **Raisonnement de l'unité** : pourquoi l'unité agit comme elle le fait (chapitre 9) ;
- **Attaque en cours** : présent seulement pendant une attaque ; il donne le contact visé et un bouton **Annuler l'attaque** (section 6.6) ;
- **Conduite** : vitesse, altitude ou immersion, cap (section 6.4) ;
- **Règles** : les règles d'engagement de l'unité, **Libres**, **Restreintes** ou **Tenues**, avec leur origine, un bouton **hériter** quand l'unité a son propre réglage, et un choix par milieu de contact (aérien, surface, sous-marin, terrestre). Leur réglage est décrit au chapitre 8 ;
- **Tactiques aériennes** pour un aéronef, **Immersion des sous-marins** pour un sous-marin : des réglages propres à l'unité, chacun sur « hériter », « actif » ou « inactif » ; leur effet est expliqué au volume 2 ;
- **Émissions** : section 6.7.

### 6.2.4 La fiche d'un aéronef et celle d'une formation

![La fiche d'un aéronef : altitude et niveau de vol, retour automatique au seuil bingo, armement, jauge de carburant avec le repère bingo, conduite avec curseur d'altitude et altitudes préréglées](img/card-air-2.webp)

La fiche d'un **aéronef** suit le même plan, avec en plus l'altitude, le retour à la base et le repère de bingo.

![La fiche d'une formation terrestre : règles, Arrêter et Fumigènes, itinéraire par routes ou tout-terrain, conduite du groupe (vitesse tenue à celle du véhicule le plus lent, cap, En avant au cap), véhicules et composition](img/card-formation.webp)

La fiche d'une **formation** (ou d'un groupe) est plus courte. Elle donne :

- les **règles** communes, avec les boutons **Arrêter** et **Fumigènes** ;
- pour des unités terrestres, l'**itinéraire** : **routes** ou **tout-terrain** ;
- la **conduite du groupe** : un curseur de vitesse limité à celle de l'unité la plus lente (son nom est rappelé dessous), le cap avec des boutons de −90° à +90° autour du cap moyen, et, si le groupe compte des aéronefs ou des sous-marins, leur altitude ou leur immersion ; les boutons **En avant au cap** et **Arrêter** ;
- le nombre de **véhicules** en service et en mouvement, et la **composition** par type, avec les unités endommagées.

Un bouton allumé signale le choix que partagent toutes les unités ; un bouton à demi marqué, un choix que seules certaines ont.

## 6.3 Le menu contextuel et le menu radial

STORM offre deux menus d'ordres à la souris. Ils proposent les mêmes ordres, présentés autrement.

- Le **menu contextuel** s'ouvre par un **clic droit** sur un contact ou sur une de vos unités. Un clic droit sur un point vide de la carte n'ouvre pas ce menu mais la bulle d'information du terrain ou de la mer (chapitre 5, section 5.1.4).
- Le **menu radial** s'ouvre en **maintenant le bouton gauche immobile** un court instant, sur un contact, sur une de vos unités ou sur n'importe quel point de la carte. Un anneau se remplit sous le pointeur pendant l'attente ; si la souris bouge, le menu ne s'ouvre pas. Le délai se règle dans les Options (**Délai du menu radial**, de 0,3 à 1,5 s, 0,6 s par défaut).

![Le menu contextuel d'un contact : titre « Contact C9 », puis Attaquer (1), Attaquer avec… et Centrer](img/ctxmenu.webp)

Le menu radial présente les ordres en secteurs autour du pointeur ; le titre ou le nom du secteur survolé s'affiche au centre. Un secteur marqué d'un petit triangle ouvre une liste à côté de l'anneau. Un secteur grisé n'est pas disponible. **Échap** ou un clic ailleurs ferme le menu ; au clavier, **Entrée** choisit le secteur actif.

![Le menu radial sur un contact : trois secteurs, Attaquer, Attaquer avec… (marqué du triangle) et Centrer ; le centre affiche le secteur survolé](img/radial.webp)

### 6.3.1 Sur un contact

Le titre est le numéro du contact (« Contact C9 »). Les entrées :

| Entrée | Effet |
|---|---|
| Attaquer (N) | la sélection attaque ce contact ; N est le nombre de vos unités sélectionnées ; grisé sans sélection |
| Attaquer avec… | choix de l'arme et de la salve (section 6.6) ; seulement quand une seule unité est sélectionnée |
| Centrer | centre la carte sur le contact |
| Opération cyber | seulement quand la géopolitique est active : liste des opérations possibles contre l'unité derrière le contact (chapitre 15) |

### 6.3.2 Sur une de vos unités

Le titre est le nom de l'unité. Si elle fait partie de la sélection, le menu agit sur toute la sélection et le titre ajoute « Groupe de N unités » ; sinon, il n'agit que sur elle.

| Entrée | Effet |
|---|---|
| Sélectionner | sélectionne cette unité seule |
| Semblables | sélectionne toutes vos unités en service de la même plateforme |
| Sa formation | sélectionne sa formation (grisé si elle n'en a pas) |
| Conduite | liste : vitesse ¼, ½, ¾ ou max ; altitudes de 150 à 9 000 m pour les aéronefs ; immersion surface, périscope, 100 m ou 200 m pour les sous-marins ; itinéraire routes ou tout-terrain pour les unités terrestres |
| Mission | liste des missions actives de votre camp à rejoindre, et **Quitter sa mission** |
| Arrêter | arrête les unités sur place |
| Annuler l'attaque (N) | annule les attaques en cours ; grisé si aucune |

Une entrée supplémentaire, **Ravitailler N bâtiment(s) à couple**, apparaît sur un bâtiment qui transporte du carburant : les autres bâtiments de surface de la sélection viennent se ravitailler auprès de lui.

Une entrée **Transport** apparaît sur une unité qui peut porter des troupes ou des véhicules, quand la sélection contient des unités qui peuvent monter à bord, ou quand une unité de la sélection a des unités à bord : **Embarquer la sélection (N)** et **Débarquer (à l'arrêt)** (section 12.8).

### 6.3.3 Sur un point de la carte (menu radial seulement)

Le titre donne les coordonnées du point. Les entrées :

| Entrée | Effet |
|---|---|
| Aller ici (N) | envoie la sélection à ce point (section 6.5) ; grisé sans sélection |
| Nouvelle mission ici | crée une mission centrée sur ce point, du type choisi dans la liste, et y affecte la sélection (chapitre 9) |
| Eau ou terrain ici | ouvre la bulle d'information du point (chapitre 5, section 5.1.4) |
| Centrer | centre la carte sur le point |

Quand une seule unité est sélectionnée, trois entrées peuvent s'ajouter selon ce qu'elle emporte : **Rôder sur zone** (une munition rôdeuse, avec un rayon de 1 à 5 km), **Mouiller des mines ici** (rayon de 0,5 à 2 km) et **Tremper le sonar ici** (hélicoptère à sonar trempé). Une unité terrestre, sur un point à moins de 300 m d'un pont intact, a aussi **Faire sauter le pont** : le pont saute 15 min après réception de l'ordre si elle est alors encore à moins de 300 m de lui. L'emploi de ces moyens est décrit au volume 2.

Quand la sélection contient des porteurs qui ont des unités à bord, **Débarquer ici (N)** s'ajoute, et **Larguer ici (N)** pour les aéronefs chargés (section 12.8.2).

## 6.4 Cap, vitesse et altitude

La partie **Conduite** de la fiche (section 6.2.3) règle la marche d'une unité :

- **Vitesse** : un curseur de zéro à la vitesse maximale de l'unité, en nœuds en mer et dans les airs, en km/h à terre. La valeur choisie s'affiche pendant que vous faites glisser le curseur ; l'ordre part quand vous le relâchez.
- **Altitude** (aéronefs) : un curseur jusqu'au plafond de l'appareil, avec l'altitude et le niveau de vol, et des boutons préréglés **150 m**, **1 000 m**, **3 000 m**, **6 000 m**, **9 000 m** et **plafond** (seuls ceux qui restent sous le plafond sont proposés).
- **Immersion** (sous-marins) : un curseur jusqu'à l'immersion maximale, et des boutons **surface**, **périscope**, **50 m**, **100 m**, **200 m** et **max**. Quand le fond est trop proche, une ligne indique l'immersion limitée par le fond.
- **Itinéraire** (unités terrestres) : **routes** ou **tout-terrain**.
- **Cap** (unités qui ne sont pas terrestres) : le cap actuel et six boutons qui le modifient de **−90°**, **−30°**, **−10°**, **+10°**, **+30°** ou **+90°**.

À côté de la valeur ordonnée, la fiche affiche la valeur actuelle tant que l'unité ne l'a pas atteinte : un avion met le temps qu'il faut pour monter, un sous-marin pour plonger. Le rythme auquel chaque plateforme exécute ces ordres est décrit dans le volume 2. Pour plusieurs unités à la fois : conduite du groupe (6.2.4), menu **Conduite** (6.3.2) ou vue formation (6.8).

## 6.5 Destinations et points de route

### 6.5.1 Envoyer la sélection quelque part

Deux gestes donnent une destination :

- **Inser** (**Commandement › Aller à**), puis un clic sur la carte : le pointeur change et un message vous invite à cliquer la destination ; **Échap** y renonce ;
- **Aller ici** dans le menu radial, ouvert sur le point voulu (section 6.3.3).

Chaque ordre fixe une destination unique. Un **groupe** garde sa forme : chaque unité se rend au point visé décalé de sa position par rapport au centre du groupe. Une **formation** terrestre prend son propre itinéraire, par les routes ou à travers le terrain selon le réglage de sa fiche.

Pour arrêter : **L** (**Commandement › Arrêter (sélection)**), l'entrée **Arrêter** du menu d'une unité, ou le bouton **Arrêter** d'une fiche de formation. **Ctrl+L** arrête toutes vos unités. **U** retire la sélection de sa mission.

### 6.5.2 Modifier un plan de vol

Les itinéraires à plusieurs points de route sont ceux des **plans de vol** des missions aériennes. On les ouvre depuis la fenêtre des missions, avec le bouton **Modifier sur la carte** (chapitre 9). Pendant la modification, la carte affiche les points du plan et un message rappelle les gestes :

- **faire glisser** un point le déplace ;
- **cliquer sur une branche** insère un point ;
- **clic droit** sur un point le supprime ;
- **Échap** termine la modification.

Le départ, l'objectif et le retour restent en place ; un message explique toute modification refusée. Le vol lui-même est décrit au volume 2, chapitre 2.

## 6.6 Attaquer

Trois gestes lancent une attaque, et un quatrième l'annule :

| Ordre | Comment |
|---|---|
| Attaquer | **F1** avec le pointeur sur un contact, ou **Attaquer (N)** dans le menu contextuel ou radial du contact |
| Attaquer avec… | **Maj+F1** avec le pointeur sur un contact, ou **Attaquer avec…** dans le menu du contact |
| Tirer | bouton **Tirer** d'une arme dans la fiche d'unité |
| Annuler l'attaque | **E**, l'entrée **Annuler l'attaque** du menu d'une unité, ou le bouton du bloc **Attaque en cours** de la fiche ; **Ctrl+E** pour toutes vos unités |

**Attaquer avec…** ouvre une liste : chaque arme de l'unité pouvant viser ce genre de cible, avec sa portée, et une ligne par salve (1, 2 ou 4, dans la limite des munitions prêtes). Une arme grisée indique pourquoi elle ne peut pas tirer (cible trop proche ou hors de portée) ; si aucune arme ne convient, la liste le dit. Avec plusieurs unités sélectionnées, **Maj+F1** propose les armes de la première.

Le bouton **Tirer** de la fiche ouvre un petit panneau « Tirer : » suivi du nom de l'arme. Il donne le nombre de munitions prêtes et la liste des contacts, du plus proche au plus éloigné, avec leur distance : pour chaque contact à portée, trois boutons **1**, **2** et **4** choisissent la salve ; les autres sont marqués « hors de portée ».

Les états d'armes et le journal des engagements sont présentés au chapitre 8 ; ce que deviennent les tirs est expliqué au volume 2, chapitre 6.

## 6.7 Émissions

Les commandes d'émission se trouvent dans la fiche d'unité :

- La partie **Émissions**, en bas de la fiche, a quatre boutons : **Silence**, **Nav.**, **Radars** et **Tout actif**. Le bouton allumé est l'état en vigueur. Un état demandé pendant une pause est marqué en attente, avec une note : l'ordre est envoyé et sera appliqué à la reprise du temps. Quand une consigne vient de la doctrine ou de la mission, elle est rappelée à côté du titre, avec son origine.
- La ligne **Réseau** porte le bouton **Silence radio** ; une fois le silence radio pris, le même bouton devient **Émettre** pour le lever.
- La ligne **Brouillage**, pour les unités qui portent un brouilleur, est un bouton qui indique son état et l'inverse : « arrêté — mettre en marche » ou « en marche — arrêter ».

Ce que chaque état allume ou éteint, et ce qu'il change pour la détection, est expliqué au volume 2, chapitre 5 ; le brouillage et les réseaux, au volume 2, chapitre 8.

## 6.8 Formations et vue formation

### 6.8.1 Les formations

Le scénario réunit les unités terrestres en **formations** (une compagnie, par exemple) ; vous pouvez aussi former vos propres groupes (section 6.8.3). Carte éloignée, une formation tient en un symbole ; carte rapprochée, on voit ses véhicules, entourés quand elle est sélectionnée. Ses ordres communs se donnent dans sa fiche (section 6.2.4) ; son comportement au sol est décrit au volume 2, chapitre 4.

### 6.8.2 La vue formation

La **vue formation** (**F7**, ou **Fenêtres › Vue formation**) présente la sélection en cours sous forme de tableau, une ligne par unité. Son titre donne le nombre d'unités.

![La vue formation (Formation view) de trois bâtiments : boutons de règles et Arrêter, vitesse ¼, ½, ¾, max, puis une ligne par unité](img/table.webp)

Les colonnes : **Unité**, **Plateforme**, **Activité** (avec le contact visé pendant une attaque et la mission), **Vitesse**, **Altitude**, **Carburant**, **Munitions**, **Avaries**, **ROE** et **Émissions**. Un clic sur un titre de colonne trie le tableau ; un clic sur une ligne sélectionne l'unité et centre la carte sur elle. Les valeurs qui demandent votre attention (carburant au seuil, munitions épuisées, avaries) sont mises en évidence.

Au-dessus du tableau, des ordres s'appliquent à toute la sélection :

- **Règles** : **Libres**, **Restreintes**, **Tenues** ;
- **Arrêter** ;
- **Annuler les attaques (N)**, quand certaines unités attaquent ;
- **Vitesse** : **¼**, **½**, **¾** ou **max**, chaque unité prenant cette part de sa propre vitesse maximale ;
- **Altitude (avions)** de 150 à 9 000 m, et **Immersion (sous-marins)** surface, périscope, 100 m ou 200 m, quand la sélection en contient.

:::conseil
Sélectionnez une force au cadre et gardez la vue formation ouverte à côté de la carte : vous suivez d'un coup d'œil son carburant, ses munitions et ses avaries.
:::

### 6.8.3 Former, modifier et dissoudre un groupe

En cours de simulation, vous pouvez réunir vos unités en **groupes** qui se commandent comme une formation. Un groupe ne prend que des unités vivantes de votre camp et d'un même milieu : aéronefs, bâtiments (de surface ou sous-marins) ou unités terrestres.

**Former un groupe.** Sélectionnez les unités (cadre, ou Maj + clic), la première sélectionnée devenant le **chef de file**. La fiche de la sélection montre une rubrique **Groupe** : **Former un groupe (n)** demande un nom, puis crée le groupe. Si la sélection mêle les milieux, la rubrique l'indique et ne propose rien.

**Commander le groupe.** Sélectionné (un clic sur son symbole, ou **F** depuis une de ses unités), le groupe reçoit les ordres d'une formation : une destination donnée sur la carte, **Arrêter**, les règles, la conduite (vitesse, cap, altitude, immersion). Sa fiche ajoute :

- pour des bâtiments, la **Formation de route** : **Ligne de front**, **Ligne de file** ou **En chevron** ; pour des aéronefs, la **Formation de patrouille** : **Ligne de front**, **En colonne** ou **En V**. À chaque destination, chaque unité reçoit sa place dans cette forme autour du point visé, 1 km entre bâtiments et 500 m entre avions ; le groupe s'y rend à la vitesse de son unité la plus lente ;
- **Mission** : la liste des missions en cours ou en attente de votre camp, où le choix d'une mission y affecte toutes les unités du groupe, et **Quitter la mission** ;
- la liste des unités, le chef de file marqué ★ : le bouton **★** d'une autre unité la nomme chef de file, le bouton **✕** la retire du groupe ;
- **Dissoudre le groupe**, après confirmation : les unités restent où elles sont, avec leurs ordres.

**Ajouter des unités.** Sélectionnez le groupe et les unités à ajouter (Maj + clic), puis, dans la fiche de la sélection, choisissez le groupe sous **Ajouter à** et cliquez **Ajouter**. Une unité n'appartient qu'à un groupe : en rejoindre un la retire de l'autre. **Retirer de leur groupe (n)** fait sortir les unités sélectionnées de leur groupe. Le dernier membre retiré dissout le groupe.

Les formations du scénario se modifient de la même façon. Les groupes et leurs réglages sont enregistrés avec la sauvegarde.
