# 12. Les unités terrestres

Les unités terrestres se commandent avec les mêmes gestes que les navires et les aéronefs : on les sélectionne (chapitre 6), on leur donne une destination, on règle leurs armes et on les suit dans les fenêtres. Ce chapitre réunit ce qui leur est propre à l'écran : leur représentation sur la carte, la fiche d'une formation et celle d'un véhicule, les quelques ordres réservés au sol et les indicateurs à surveiller.

Comment une formation se déplace sur les routes ou à travers le terrain, comment se règle un combat direct, ce que fait l'artillerie et comment l'IA manœuvre ses forces au sol : tout cela est décrit au volume 2, chapitre 4 (sections 4.1 à 4.6).

## 12.1 Sur la carte

### 12.1.1 Une formation ou ses véhicules

Le scénario regroupe les véhicules en **formations** : une section, une compagnie, un bataillon. La carte les montre de deux façons selon le zoom :

- **carte éloignée** : chaque formation tient en un seul symbole, placé au centre de ses véhicules en service. Son nom apparaît dessous, suivi de deux nombres entre parenthèses : les véhicules en service et le total, par exemple « 2e compagnie (9/10) » ;
- **carte rapprochée** : le symbole de la formation disparaît et chaque véhicule reprend sa place, avec son propre symbole et, plus près encore, son nom.

Le passage de l'un à l'autre est automatique : il suffit de zoomer ou de dézoomer. Les noms des formations apparaissent plus tôt que ceux des véhicules (section 5.3.3).

Le symbole d'une formation est toujours dessiné en **APP-6**, avec la marque de son échelon, même quand la carte affiche les véhicules en NTDS.

Une formation qui a perdu des véhicules porte un **anneau fin** autour de son symbole, dans la couleur de ce qui lui reste : jaune, orange, puis rouge à mesure que ses rangs s'éclaircissent. Une formation intacte n'en a pas. Une formation sélectionnée est entourée de l'anneau de sélection ; carte rapprochée, ce sont ses véhicules qui sont entourés.

### 12.1.2 Les symboles des véhicules

En **APP-6**, chaque véhicule porte le symbole OTAN de sa catégorie (section 5.3.1).

En **NTDS**, les unités terrestres sont dessinées dans un cadre plein : un **rectangle** pour une unité amie, un **losange** pour une unité hostile. Un signe noir à l'intérieur indique la catégorie :

| Signe | Catégorie |
|---|---|
| croix (diagonales du cadre) | infanterie |
| ovale arrondi | blindés |
| croix et ovale | infanterie mécanisée |
| arc de cercle avec un point | artillerie antiaérienne (canons) |
| arc de cercle avec une ogive | défense sol-air (missiles) |
| point au centre | artillerie |
| ogive seule | missiles sol-sol |
| arc et trait brisé | radar |
| lettre M | autre unité mobile |

Un **double cadre** désigne un symbole d'unité constituée plutôt que d'un véhicule isolé. Les installations ont un dessin à part, une grille sans fond (chapitre 11). Comme pour les autres milieux, un **trait de vitesse** part du symbole NTDS d'un véhicule en mouvement, dans le sens de sa marche.

Les marques de dégâts (barre d'état sous le symbole, pictogrammes, épave) sont les mêmes que pour toutes les unités : voir la section 5.3.4.

## 12.2 Sélectionner

Les gestes de la section 6.1 valent pour le sol, avec deux particularités :

- **carte éloignée**, un clic sur le symbole d'une formation sélectionne **toute la formation** ; **Ctrl + clic** l'ajoute à la sélection en cours, ou l'en retire ;
- **carte rapprochée**, un clic sur un véhicule ne sélectionne que lui. La touche **F**, ou l'entrée **Sa formation** du menu radial, étend alors la sélection à toute sa formation.

Dans l'**ordre de bataille** (F6), les véhicules sont rangés dans la branche **terrestre**, regroupés sous le nom de leur formation ; un clic sur ce nom sélectionne la formation entière (section 5.9.3).

Quand une formation est sélectionnée, le bandeau de sélection affiche son nom et son nombre de véhicules (« 2e compagnie · 10 véhicules »). Pour une formation qui n'est pas à vous, le bandeau précise « unité hors de votre commandement », et sa fiche ne propose aucun ordre.

## 12.3 La fiche d'une formation

La fiche d'une formation (**F2**) est présentée à la section 6.2.4. Pour une formation terrestre, elle se lit ainsi.

**L'en-tête** donne le nom de la formation et son échelon : **section**, **compagnie** ou **bataillon**.

**Les ordres communs**, pour une formation de votre camp :

- **Règles** : **Libres**, **Restreintes**, **Tenues** pour tous ses véhicules (chapitre 8) ;
- **Arrêter** : tous les véhicules s'arrêtent ;
- **Fumigènes** : chaque véhicule qui en a encore tire une salve de fumigènes ;
- **Itinéraire** : **routes** ou **tout-terrain**, le choix qu'utilisera la formation pour sa prochaine destination.

Un bouton allumé signale un réglage commun à tous les véhicules en service ; un bouton à demi marqué, un réglage que seuls certains partagent.

**La conduite du groupe** propose un curseur de **vitesse** en km/h, limité à la vitesse du véhicule le plus lent, dont le nom et la vitesse sont rappelés dessous (« Vitesse limitée par l'unité la plus lente : … »). Le **cap** est affiché au milieu d'une rangée de boutons de **−90°** à **+90°**. **En avant au cap** envoie la formation droit devant, au cap affiché, à une quinzaine de kilomètres ; **Arrêter** la retient. La formation se déplace alors d'un seul bloc, selon son réglage d'itinéraire. Les véhicules immobilisés sont exclus de la conduite.

**Le tableau** donne :

- **Véhicules** : le nombre en service sur le total, et combien sont en mouvement ;
- **Composition** : une ligne par type de véhicule, avec le nombre en service sur le total et, s'il y en a, le nombre d'endommagés (« 2 endommagé(s) »). Un type dont tous les exemplaires sont perdus est grisé.

:::conseil
Pour donner un ordre à un seul véhicule d'une formation, zoomez jusqu'à voir les véhicules et cliquez celui que vous voulez : sa fiche remplace celle de la formation.
:::

## 12.4 La fiche d'un véhicule

La fiche d'un véhicule suit le plan général de la section 6.2 : en-tête avec photo, informations générales, tableau de l'unité, bloc État et commandes. Voici les lignes qui ne concernent que les véhicules terrestres.

### 12.4.1 Tâche, vitesse et conduite

- La ligne **Tâche** indique, pour un véhicule en route, s'il roule sur une route, avec le nom ou le type de la route (« sur route · … »), ou à travers le terrain (« en route · hors route »).
- La ligne **Vitesse** suit le système d'unités choisi (section 17.5) ; le curseur du bloc **Conduite**, lui, est toujours gradué en km/h.
- Le bloc **Conduite** propose ce curseur de **vitesse**, par pas de 1 km/h jusqu'à la vitesse maximale du véhicule, avec la vitesse actuelle à côté, et les deux boutons d'**itinéraire**, **routes** et **tout-terrain**. Il n'y a pas de boutons de cap pour un véhicule : sa direction suit la destination que vous lui donnez.

### 12.4.2 Les caractéristiques du véhicule

Sous les lignes communes, la fiche détaille le véhicule :

| Ligne | Ce qu'elle affiche |
|---|---|
| **Classe** | **char**, **char (carrousel)**, **véhicule de combat ou transport** ou **véhicule léger** |
| **Blindage** | un petit tableau à sept lignes, **caisse av.**, **caisse fl.**, **caisse ar.**, **tour. av.**, **tour. fl.**, **tour. ar.** et **toit**, et deux colonnes, **flèche** et **ch. creuse** ; les valeurs sont en mm équivalent acier |
| **Réactif** | le type de blindage réactif (léger, lourd ou Relikt), le nombre de briques restantes et, le cas échéant, la mention « (comprises dans le blindage) » |
| **Protection active** | **destructive** ou **brouillage**, et le nombre de charges restantes |
| **Fumigènes** | le nombre de salves restantes, et un bouton **Tirer** pour en tirer une |
| **Conduite de tir** | le télémètre (laser, optique, hausse simple ou aucun), la stabilisation, la caméra thermique s'il y en a une, et une qualité sur 100 |
| **Équipage** | les membres valides sur l'effectif complet, par exemple « 3 / 4 » |
| **État** | le nombre de coups reçus et les dégâts subis (**immobilisé**, **armement hors service**, **optique hors service**), dès qu'il y en a |
| **Tir direct** | une ligne par arme de bord, allumée quand elle est prête à tirer, avec ses munitions par type (**flèche**, **perf.**, **ch. creuse**, **expl.**) ou son nombre de missiles ; survoler la ligne donne le genre d'arme et sa portée |

Les lignes **Réactif** et **Protection active** n'apparaissent que pour un véhicule qui en est équipé. Ce que valent ces protections et ces armes au combat est expliqué au volume 2, section 4.3.

### 12.4.3 L'armement et les tirs

Les armes qui ne sont pas des armes de bord (missiles sol-air, pièces d'artillerie, lance-roquettes, munitions rôdeuses) figurent dans la ligne **Armement**, avec leurs munitions prêtes et en réserve. Chaque arme utilisable porte un bouton **Tirer**, qui ouvre la liste des contacts à portée (section 6.6). Une arme de **tir indirect** se déclenche de la même façon, sur un contact. Une munition rôdeuse porte en plus un bouton **Rôder**, qui demande de tracer sur la carte la zone de recherche (section 6.3.3).

L'effet des tirs indirects et leur délai sont décrits au volume 2, section 4.4.

### 12.4.4 Le bloc État

Le bloc **État** d'un véhicule commence par la barre d'intégrité, verte, jaune, orange ou rouge, et le pourcentage qui lui correspond. La mention **hors service**, avec le délai de remise en service s'il est connu, s'y ajoute le cas échéant. Dessous, le groupe **Véhicule** énumère :

- **mobilité**, **armement** et **optiques**, chacun marqué **détruit** s'il est perdu ;
- **équipage**, avec le nombre de membres valides sur l'effectif ;
- le nombre d'**impact(s) reçu(s)**.

La touche **F10** ouvre la fiche directement sur ce bloc (section 6.2).

## 12.5 Les ordres au sol

Les unités terrestres reçoivent les ordres décrits au chapitre 6 :

- **une destination** : **Inser** puis un clic sur la carte, ou **Aller ici** dans le menu radial (section 6.5.1). Une formation calcule elle-même son itinéraire, par les routes ou à travers le terrain selon le réglage de sa fiche ;
- **l'itinéraire** : boutons **routes** et **tout-terrain** de la fiche, ou les entrées **Itinéraire : routes** et **Itinéraire : tout-terrain** du sous-menu **Conduite** du menu radial, pour toute la sélection ;
- **l'arrêt** : **L**, l'entrée **Arrêter** du menu d'une unité, ou le bouton de la fiche ;
- **les fumigènes** : bouton **Fumigènes** de la fiche de formation, ou bouton **Tirer** de la ligne Fumigènes d'un véhicule ;
- **l'attaque** d'un contact : **F1**, **Maj+F1** ou le bouton **Tirer** d'une arme (section 6.6) ;
- **les règles d'engagement** : chapitre 8.

Une formation peut aussi recevoir une mission d'**attaque**, de **défense** ou de **freinage**, créée dans la fenêtre Missions (section 9.1).

L'interface ne propose pas d'ordre de posture ni de formation de marche : la disposition des véhicules et leurs réactions sous le feu relèvent de la simulation (volume 2, section 4.2).

## 12.6 Suivre l'état de vos forces

Plusieurs écrans permettent de suivre une force terrestre sans ouvrir chaque fiche :

- **sur la carte**, l'anneau d'une formation entamée (section 12.1.1) et la barre d'état sous un véhicule touché (section 5.3.4) ;
- **la vue formation** (**F7**) : sélectionnez la formation et lisez les colonnes **Carburant**, **Munitions** et **Avaries** ; les valeurs critiques y sont mises en évidence (section 6.8.2) ;
- **la fenêtre À traiter** (**F8**), qui signale un véhicule **immobilisé**, à **carburant au seuil** ou à **munitions épuisées** (section 9.5) ;
- **le journal des engagements** (**F4**), pour les tirs et les coups reçus (chapitre 8) ;
- **le bilan des pertes** (**F12**), pour les véhicules perdus de part et d'autre (section 16.6).

Les unités terrestres ne sont pas ravitaillées en cours de simulation : elles disposent de ce qu'elles emportent au début du scénario (section 11.7).

:::attention
Un véhicule immobilisé reste en place, même si sa formation repart : il n'est plus compté dans la conduite du groupe. Repérez-le dans la fenêtre À traiter.
:::

## 12.7 Les forces terrestres adverses

Les véhicules ennemis que vos capteurs ont détectés apparaissent comme des **contacts**, avec les symboles et les stades décrits au chapitre 7. Un véhicule **identifié** peut être affiché dans la fiche d'unité : elle donne alors son type, sa classe et les caractéristiques publiées de sa plateforme, ainsi que le bloc **Dégâts constatés**, qui ne rapporte que ce que votre camp a pu observer de ses propres tirs (section 7.3).

Le mode Ares, qui montre la situation réelle de tous les camps, est présenté au chapitre 10.
