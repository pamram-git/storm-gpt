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
