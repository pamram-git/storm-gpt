## 2.8 Le combat air-air

Ce sous-chapitre réunit les règles qui décident quand un avion tire sur un autre, et ce que devient son missile. Elles valent pour tous les camps, IA comprise. Ce sont des hypothèses de STORM, choisies pour qu'un tir bien préparé tue une fois sur deux, et qu'un tir mal préparé (trop loin, sur une piste imprécise) ne parte pas. Les réflexes des équipages (esquive, leurres, crank, notch, coupure des émissions) sont au sous-chapitre 2.5 ; la portée cinématique et les cercles de portée au chapitre 6.

### 2.8.1 Quand un avion tire

:::fiche Tir air-air automatique
**Déclenchement** : chaque seconde, pour un avion en vol armé de missiles air-air, en armes libres contre l'aérien (en armes restreintes, sur un contact identifié ou jugé hostile par l'IFF), ou sur un contact qu'on lui a ordonné d'attaquer.
**Ce que fait l'unité** : il juge le tir sur l'**avion derrière le contact** (sa distance, son aspect, son altitude), parce que son missile lui sera guidé par liaison de données, et non sur l'estimation du contact. Il tire quand cet avion est à moins d'une part de la plus courte entre la portée publiée et la portée cinématique de son missile (6.2.2) : 45 % si l'avion vient vers lui, 25 % s'il s'éloigne. Il ne tire pas :
- sur un contact dont la position n'est pas **mesurée** (position estimée sur un relèvement), même sur ordre d'attaque ;
- sur un contact dont l'erreur de position dépasse **5 km**, même sur ordre d'attaque : il attend une meilleure piste ;
- de lui-même, sur un contact aérien né depuis moins de **5 s** (un contact né d'une destruction ou d'un nuage de paillettes ne vaut pas une salve) ;
- de lui-même, sur un avion vers lequel vole déjà un missile air-air de son camp, quel que soit le contact sur lequel ce missile a été tiré : **un missile à la fois par avion ennemi** ;
- tant qu'il est au sol ;
- de lui-même, une fois endommagé : il abandonne sa mission, rentre et perd son ordre d'attaque ; un ordre d'attaque redonné après le coup le fait tirer.
**Valeurs** : 45 % de la portée sur une cible qui se rapproche, 25 % sur une cible qui s'éloigne ; erreur de piste 5 km au plus ; contact de 5 s au moins (hypothèses STORM). Une distance de tir fixée par la doctrine d'emploi des armes contre l'aérien remplace les 45 %, et la part contre une cible qui s'éloigne est réduite dans la même proportion.
**Réglage** : règles d'engagement ; fenêtre Doctrine et ROE › Emploi des armes › aérien ; ordre d'attaque.
**IA** : identique.
**Journal** : Raisonnement de l'unité : « Tire sur un aéronef à {2} km ({3} % de la portée de ses missiles) ; le contact le plus proche, C{0}, est à {1} km. » ; « {0} contact(s) aérien(s) à distance de tir mais trop imprécis (erreur supérieure à {1} km) : attend une meilleure piste. »
**Limites** : un raid (plusieurs avions en un contact, 5.4.4) est jugé sur l'avion qu'il désigne ; les autres avions du raid ne reçoivent un missile que lorsque leur contact les distingue.
:::

Exemple : un chasseur à 10 000 m et 300 m/s porte des AIM-120C, dont la portée publiée est de 90 km et la portée cinématique, dans ces conditions, d'environ 90 km aussi (6.2.2). Face à un avion qui vient vers lui au même niveau, il tire vers 40 km (45 % de 90 km) ; contre un avion qui s'éloigne, vers 22 km. Un contact vu par un avion radar à 250 km, avec 2,5 km d'erreur, suffit : le missile est guidé vers l'avion lui-même.

:::fiche Radar allumé pour tirer
**Déclenchement** : un avion dont la coupure des émissions par la menace a éteint le radar (2.5.6), armé de missiles air-air, en armes libres ou sous ordre d'attaque.
**Ce que fait l'unité** : il rallume son radar quand un contact aérien hostile entre dans 115 % de sa distance de tir (45 % de sa portée), et le garde allumé tant qu'une cible reste à moins d'une fois et demie cette distance : le radar ne s'allume et ne s'éteint plus toutes les quelques secondes au gré de l'estimation du contact.
**Valeurs** : 115 % à l'allumage, 150 % pour rester allumé (hypothèses STORM).
**Réglage** : tactique « Silence par menace ».
**IA** : identique.
**Journal** : aucun propre.
**Limites** : un radar éteint par vous reste éteint.
:::

### 2.8.2 Le missile en vol : la règle forfaitaire

:::fiche Règle forfaitaire des missiles air-air
**Déclenchement** : un missile air-air tiré par un avion sur un contact aérien, ou un missile à guidage radar (actif, semi-actif, à impact direct) tiré par un navire ou une unité terrestre sur un contact aérien.
**Ce que fait l'unité** : le missile est guidé par liaison de données vers l'avion derrière le contact. Il s'accroche à lui dès le tir et le garde : ni leurre, ni creux Doppler, ni perte d'accrochage ne le détournent. S'il l'atteint, l'issue est tirée au sort une fois : l'avion est **abattu** une fois sur deux, **endommagé** une fois sur dix, indemne sinon. Leurres, mise en faisceau et manœuvre de la cible sont compris dans ces chiffres.
**Valeurs** : abattu 50 %, endommagé 10 % (hypothèses STORM).
**Réglage** : automatique.
**IA** : identique.
**Journal** : Journal des engagements : tir, puis « abattu », « endommagé » ou « manqué ».
**Limites** : le missile vole selon son modèle de vol : tiré trop loin, ou sur un avion qui s'enfuit, il peut manquer d'énergie et ne jamais l'atteindre. Les règles détaillées du sous-chapitre 2.5 (leurres, creux Doppler, soutien par le radar du tireur) s'appliquent aux autres cas : missile tiré sur une unité désignée, autodirecteur infrarouge d'un missile sol-air.
:::

Hors de cette règle, quelques réglages complètent la fin de course d'un missile air-air tiré par un avion : son autodirecteur cherche dans un cône une fois et demie plus large que celui de la base ; il voit encore une cible dans le creux Doppler, moins souvent (7 fois sur 10), et n'y perd son accrochage qu'à 15 % par seconde. Contre un missile radar, chaque gerbe de paillettes d'un avion le séduit avec une chance fixe de 15 %.

:::conseil
Le tir air-air dépend de la **qualité de la piste** plus que de la portée affichée par les cercles. Un avion radar en arrière de vos chasseurs leur donne des pistes précises bien au-delà de ce que voient leurs propres capteurs ; un contact connu par relèvement ne permet aucun tir. Restez au-dessus de l'ennemi et faites face : 45 % de la portée face à face, c'est presque deux fois plus loin que 25 % en poursuite.
:::

### 2.8.3 Tirs air-sol automatiques et canons

:::fiche Tir automatique d'un avion contre la surface et le sol
**Déclenchement** : un avion tire de lui-même sur un navire ou une cible au sol (armes libres, mission de frappe).
**Ce que fait l'unité** : il ne tire que sur un contact dont l'erreur de position ne dépasse pas 1 km ; un contact plus imprécis (un relèvement de radar, une piste ancienne) attend une meilleure piste. Un ordre d'attaque passe outre : c'est votre choix.
**Valeurs** : 1 km (hypothèse STORM).
**Réglage** : règles d'engagement ; ordre d'attaque.
**IA** : identique.
**Journal** : Journal des engagements.
**Limites** : en frappe, la cible doit aussi être dans la zone de la mission (2.3.6).
:::

**Canons.** Une arme sans modèle de vol (canon, arme provisoire) ne tire pas sur une cible déjà hors de sa portée : le reste d'une rafale s'arrête quand la cible en sort.

### 2.8.4 Avions contre drones et missiles de croisière

Trois règles du jeu fixent ce que font vos avions face aux cibles lentes : missiles de croisière, drones d'attaque, leurres et drones de reconnaissance. Ce sont des simplifications de STORM, qui ne modélisent aucune arme réelle ; elles valent pour tous les camps.

:::fiche Avions contre les munitions lentes et basses
**Déclenchement** : un avion en vol, qui porte un missile air-air ou un canon, voit par son camp une munition adverse lente et basse.
**Ce que fait l'unité** : il la prend à partie comme une unité de défense (6.4.3), avec ses missiles air-air et son canon. Il ne vise que les missiles de croisière et les drones d'attaque ; jamais un missile balistique ou rapide, une bombe, une roquette. Une patrouille en station s'approche d'elle-même de la cible lente la plus proche détectée dans sa zone, pour son canon.
**Valeurs** : moins de 340 m/s et moins de 3 000 m d'altitude (hypothèse STORM).
**Réglage** : la doctrine « Coups par cible » aérienne limite les intercepteurs par munition, comme pour les navires (6.4.3).
**IA** : identique.
**Journal** : comme pour la défense contre les munitions (6.4.3).
**Limites** : un avion ne voit que ce que voit son camp ; un missile de croisière au ras du sol hors de la couverture radar n'est pas engagé. Un missile infrarouge ne vise pas une munition de moins de 0,05 m² ; l'économie des munitions, si elle est active, retient les missiles coûteux face aux drones lents (6.4.4).
:::

:::fiche Missile air-air d'un avion contre une munition
**Déclenchement** : un missile air-air tiré par un avion sur une munition (missile de croisière, drone d'attaque) arrive sur elle pendant que son camp la suit encore.
**Ce que fait l'unité** : la munition est détruite une fois sur deux, quels que soient le missile et la munition, au lieu du calcul de passage de la défense contre les munitions (6.4.5).
**Valeurs** : 50 % (règle du jeu).
**Réglage** : aucun.
**IA** : identique.
**Journal** : « {0} de {1} abat {2} (passage {3} m) » ou « {0} de {1} manque {2} (passage {3} m) ».
**Limites** : contre une petite cible qui louvoie, et avec des missiles rapides qui la dépassent, le calcul de passage ne réussirait qu'environ une fois sur cinq ; la règle forfaitaire rend le tir lisible. Elle ne vaut pas pour les missiles sol-air et mer-air, qui gardent le calcul de passage (6.4.5).
:::

:::fiche Le canon d'abord contre les cibles lentes
**Déclenchement** : un chasseur (un avion qui porte un missile air-air et un canon) a encore au moins une rafale de canon et voit un contact aérien lent.
**Ce que fait l'unité** : il ne tire aucun missile air-air sur ce contact ; il s'en approche pour le canon. La vitesse retenue est celle de l'aéronef que nomme le contact, ou sa vitesse maximale s'il vient d'être abattu, sinon celle de la piste. Une fois ses obus épuisés, il reprend ses missiles. Une rafale tirée à moins de 500 m abat la cible une fois sur quatre, moitié moins de nuit.
**Valeurs** : contact à moins de 100 m/s ; rafale de 20 coups ; 25 % par rafale, 12,5 % de nuit (règle du jeu, hypothèses STORM).
**Réglage** : règles d'engagement.
**IA** : identique.
**Journal** : les rafales d'un même tireur sur une même cible sont regroupées en une ligne (volume 1, 8.2).
**Limites** : les avions rapides restent à la charge des missiles ; un contact qui réunit un leurre lent et un avion rapide est jugé sur l'aéronef qu'il nomme.
:::

### 2.8.5 Appui aérien rapproché : désignation, canons et roquettes

Cinq règles du jeu encadrent le tir des aéronefs contre le sol et le tir des chars contre les aéronefs. Ce sont des simplifications de STORM, qui ne modélisent aucun système réel ; elles valent pour tous les camps. Leurs lignes vont à la fenêtre Décisions de l'IA (filtre « automatismes » pour votre camp).

:::fiche Désignation laser
**Déclenchement** : tir d'une arme à guidage laser (bombe, missile ; la base le dit pour chaque arme : GBU-12, AGM-65E, Hellfire…) sur une cible terrestre, par un aéronef ou par toute autre unité.
**Ce que fait l'unité** : le tir ne part que si un **désignateur** de son camp éclaire la cible : un aéronef vivant qui porte une nacelle ou une tourelle de désignation (la base le dit pour chaque capteur : Sniper, AN/AAS-52, EOTS, TADS…), à moins de 15 km de la cible le jour, 7,5 km la nuit. La nuit, seul un désignateur à voie infrarouge convient. Il doit voir la cible au moment du tir : le relief ne doit pas la masquer. Le tireur se désigne lui-même s'il le peut ; sinon, l'aéronef ami de plus petit numéro qui convient. Pendant le vol, chaque seconde, un désignateur doit rester à portée du point visé ; sinon la munition manque sa cible. Un missile de tir direct (Hellfire d'un hélicoptère) demande en plus que le désignateur voie la cible à l'arrivée.
**Valeurs** : 15 km de jour, 7,5 km de nuit, en distance horizontale (hypothèses STORM). La nuit est comptée au soleil sous l'horizon, au point visé.
**Réglage** : automatique ; placez un aéronef désignateur près de la cible.
**IA** : identique.
**Journal** : « Unité {0} — désignation laser passive par l'unité {1} (15 km). Visibilité vérifiée au tir, et aussi à l'arrivée pour un missile de tir direct. » ; la nuit, « désignation thermique de nuit par l'unité {1} (7,5 km) » ; « Unité {0} — tir de {1} refusé, aucune désignation alliée. » ; « Unité {0} — désignation perdue en vol, {1} manque sa cible. »
**Limites** : pas de désignation par une équipe au sol, ni de code laser, ni de brouillage du faisceau. Un désignateur n'a pas à émettre : il n'apparaît pas aux détecteurs adverses.
:::

:::fiche Rafale de canon d'un avion contre le sol
**Déclenchement** : un avion tire au canon sur une cible terrestre.
**Ce que fait l'unité** : il ne tire qu'en passe basse, à 500 m au plus au-dessus de la cible, et s'il lui reste au moins une rafale entière. La rafale porte avec une chance forfaitaire de 40 %, divisée par deux la nuit ; un coup au but suit le modèle de dégâts de la cible.
**Valeurs** : rafale de 20 obus ; 500 m au-dessus de la cible ; 40 % de jour, 20 % de nuit (règle du jeu, hypothèses STORM).
**Réglage** : règles d'engagement ; ordre d'attaque.
**IA** : identique.
**Journal** : « Unité {0} — passe basse, rafale de 20 obus de {1}. » ; la nuit, « Unité {0} — tir de nuit, précision réduite pour {1}. »
**Limites** : la passe basse expose l'avion à toute la défense rapprochée.
:::

:::fiche Roquettes et canons d'un aéronef la nuit
**Déclenchement** : un aéronef tire des roquettes sur une cible terrestre, ou un hélicoptère tire au canon automatique de sa trousse de tir direct, de nuit au point visé.
**Ce que fait l'unité** : une roquette tirée de nuit manque une fois sur deux d'office ; sinon, elle suit son modèle ordinaire. Le canon et les roquettes de la trousse d'un hélicoptère voient leur chance de toucher divisée par deux.
**Valeurs** : la moitié (règle du jeu, hypothèse STORM).
**Réglage** : automatique.
**IA** : identique.
**Journal** : « Unité {0} — tir de nuit, précision réduite pour {1}. »
**Limites** : les missiles guidés et les bombes ne sont pas concernés ; une arme à guidage laser suit la règle de désignation.
:::

:::fiche Hélicoptère d'attaque : distance de tir
**Déclenchement** : un hélicoptère (ou un aéronef doté d'une trousse de tir direct) engage un véhicule terrestre.
**Ce que fait l'unité** : au-delà de 1,5 km, il emploie d'abord ses missiles ; son canon automatique ne tire pas au-delà de 1,5 km. En deçà, il suit l'ordre ordinaire du tir direct (4.3).
**Valeurs** : 1,5 km (hypothèse STORM).
**Réglage** : règles d'engagement ; ordre d'attaque.
**IA** : identique.
**Journal** : « Unité {0} — tir à distance de {1}, riposte antiaérienne possible. » ou « Unité {0} — tir rapproché de {1}, riposte antiaérienne possible. » : simple rappel, sans effet sur le tir.
**Limites** : la règle ne tient pas compte de la portée des défenses adverses.
:::

:::fiche Mitrailleuse de char contre un aéronef
**Déclenchement** : la mitrailleuse d'un char tire sur un aéronef.
**Ce que fait l'unité** : elle ne tire qu'à 1 km au plus, en distance oblique (hauteur comprise), ou moins si sa portée publiée est plus courte. Chaque rafale arrivée endommage l'aéronef avec une chance de 2 % ; elle ne l'abat pas. Les mitrailleuses des chars ne tirent jamais sur les munitions en vol.
**Valeurs** : 1 km ; 2 % (règle du jeu, hypothèses STORM).
**Réglage** : règles d'engagement.
**IA** : identique.
**Journal** : Journal des engagements.
**Limites** : un aéronef endommagé abandonne sa mission et rentre (2.8.1).
:::
