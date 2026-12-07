# 4. Profils et difficulté

## 4.1 Trois réglages, trois questions

Un commandant de l'IA est défini par trois réglages, qui répondent à trois questions différentes :

| Réglage | Question | Ce qu'il touche | Ce qu'il ne touche pas |
|---|---|---|---|
| **Doctrine** | *Comment* exécuter une tâche ? | tailles et altitudes des missions, suppression avant frappe, patrouilles des zones défendues, rapport de forces exigé, part de réserve de base, freinage, artillerie, minage, escortes, logistique aérienne | le choix de l'effort, la vitesse de décision |
| **Profil** | *Quel tempérament* ? | goût de l'offensive, réserve, rapport de forces, attachement au plan, attente des plans complets, opportunités, règles d'engagement initiales, escalade | les moyens, l'information, la vitesse de décision |
| **Difficulté** | *Quelle compétence* ? | délai de réaction, rythme des cycles, réaction aux surprises, nombre de plans comparés, mémoire, coordination, discrétion, décisions politiques, cyber | les moyens, l'information, les réflexes des équipages |

La doctrine est décrite clé par clé dans un chapitre de référence de ce volume. Ce chapitre-ci décrit le profil et la difficulté.

:::attention
Aucun de ces réglages ne donne à l'IA plus d'unités, plus de munitions, de meilleurs capteurs ou une meilleure information. Un expert voit exactement ce que voit une recrue ; il en tire simplement de meilleures décisions, plus vite.
:::

## 4.2 Les profils

### 4.2.1 Ce qui change

| Paramètre | Agressif | Prudent | Méthodique | Opportuniste |
|---|---|---|---|---|
| Poids offensif dans la note des secteurs | 1,4 | 0,7 | 1,0 | 1,1 |
| Inertie du plan | 25 % | 50 % | 10 % | 15 % |
| Part de réserve (× doctrine) | × 0,4 | × 1,5 | × 1 | × 1 |
| Rapport de forces pour attaquer (× doctrine) | × 0,7 | × 1,3 | × 1 | × 1 |
| Plans complets (la frappe attend son escorte) | non | oui | oui | non |
| Frappes d'opportunité sur les navires vus | oui | non | non | oui |
| Armes libres à la prise de commandement | oui | non | oui | oui |
| Demandes d'escalade | toutes les 30 min au plus, jusqu'au niveau 4 | jamais | toutes les 6 h au plus, jusqu'au niveau 3 | dès que l'adversaire est autorisé plus haut ; sinon toutes les 6 h au plus si sa légitimité atteint 60 |

(hypothèses STORM)

Appliqué aux deux doctrines, cela donne :

| Valeur résultante | Agressif | Prudent | Méthodique | Opportuniste |
|---|---|---|---|---|
| Réserve, OTAN | 8 % | 30 % | 20 % | 20 % |
| Réserve, Russie | 12 % | 45 % | 30 % | 30 % |
| Rapport pour attaquer, OTAN | 1,4 contre 1 | 2,6 contre 1 | 2 contre 1 | 2 contre 1 |
| Rapport pour attaquer, Russie | 2,1 contre 1 | 3,9 contre 1 | 3 contre 1 | 3 contre 1 |

La réserve est un nombre de formations : la part multipliée par le nombre de formations de manœuvre, arrondie. Elle vaut au moins une formation quand la part atteint 20 %, et rien sous une formation de manœuvre unique. Avec une part inférieure à 20 % (le profil agressif), l'arrondi peut donner zéro : un commandant OTAN agressif à cinq formations de manœuvre n'en garde aucune en réserve (5 × 0,08 = 0,4), un commandant russe agressif en garde une (5 × 0,12 = 0,6).

Le profil ne change **pas** : les tâches navales, la conduite de l'artillerie, la planification des ravitailleurs, le guet aérien, la discrétion face aux satellites, les opérations cyber, ni aucun réflexe d'équipage.

### 4.2.2 Le commandant agressif

Il préfère l'attaque : ses objectifs offensifs pèsent 40 % de plus dans sa note, ses objectifs défensifs 30 % de moins. Il attaque avec un rapport de forces plus faible, garde peu de réserve, frappe sans attendre que l'escorte soit prête et saisit les occasions : tout navire ennemi vu à moins de 400 km d'un de ses avions d'attaque libres reçoit une frappe de deux avions. Il est assez attaché à son plan (25 % d'inertie). Sous géopolitique, il demande à monter d'un niveau toutes les 30 min tant qu'il est au contact et que sa légitimité le permet.

**Sa faiblesse** : il s'engage tôt, avec moins de marge, et ses frappes partent parfois sans escorte. Il disperse ses avions d'attaque sur des opportunités.

### 4.2.3 Le commandant prudent

Il préfère la défense : ses objectifs défensifs pèsent davantage, il garde une forte réserve et exige un rapport de forces élevé avant d'attaquer. Il ne lance une frappe qu'avec son escorte, ne poursuit pas les occasions, et reste sur les règles d'engagement du scénario au lieu de passer son camp en armes libres. C'est le plus attaché à son plan : un autre secteur doit faire 50 % de mieux pour le faire changer d'effort. Il ne demande jamais d'escalade (la réciprocité d'un dépassement de votre part le fait monter quand même).

**Sa faiblesse** : il est lent à se réorienter et laisse une part importante de ses forces inemployée. C'est le profil par défaut quand le scénario n'en précise pas.

### 4.2.4 Le commandant méthodique

C'est la doctrine appliquée telle quelle : poids offensif neutre, réserve et rapport de forces de la doctrine, plans complets, pas d'opportunités. Il est le moins attaché à son plan (10 % d'inertie) : il se réoriente dès qu'un autre secteur devient nettement meilleur. Il monte l'escalade lentement, au plus d'un niveau toutes les 6 h, et jamais au-delà du niveau 3.

**Sa faiblesse** : il est prévisible et suit ses estimations de près ; une variation des forces visibles suffit à déplacer son effort.

### 4.2.5 Le commandant opportuniste

Légèrement offensif (poids 1,1), réserve et rapport de forces de la doctrine, il frappe sans attendre l'escorte et poursuit les navires vus. Il change d'effort facilement (15 % d'inertie). Sous géopolitique, il calque son niveau sur le vôtre : dès que vous êtes autorisé plus haut que lui, il demande à vous rejoindre ; avec une légitimité élevée, il prend même l'initiative.

**Sa faiblesse** : il réagit à ce qu'il voit, ce qui le rend sensible aux appâts.

### 4.2.6 Choisir un profil

| Vous voulez… | Profil conseillé |
|---|---|
| un adversaire qui vient vous chercher | agressif |
| un adversaire qui tient le terrain et use vos attaques | prudent |
| un adversaire « de manuel », lisible, qui applique sa doctrine | méthodique |
| un adversaire réactif, qui exploite vos erreurs et suit votre escalade | opportuniste |

## 4.3 Les niveaux de difficulté

### 4.3.1 Ce qui change

| Paramètre | Recrue | Vétéran | Expert |
|---|---|---|---|
| Délai de réaction moyen (tiré entre ½ et 1½ fois) | 90 s | 30 s | 5 s |
| Cycle opérationnel | 180 s | 60 s | 30 s |
| Réaction moyenne totale | environ 3 min | environ 1 min | environ 20 s |
| Cycle de théâtre | 60 min | 30 min | 15 min |
| Réexamen du plan sur surprise, au plus tous les | 15 min | 5 min | 2 min |
| Secteurs comparés au niveau théâtre | les 2 premiers | les 4 premiers | tous |
| Mémoire utilisée (souvenirs et renseignement) | 30 min | 6 h | 6 h |
| Paquets coordonnés : groupes, heure commune, enchaînement après la suppression, escorte qui attend, seuil de départ | non | oui | oui |
| Discrétion de ses unités terrestres aux passages de satellites adverses | jamais | un passage sur deux | chaque passage |
| Tir antisatellite (si le scénario autorise tout et au niveau d'escalade 4) | non | non | oui |
| Décisions géopolitiques (communiqué, démarche, mesure civile) | non | oui | oui |
| Opérations cyber | aucune | une en préparation à la fois | toutes ses équipes libres |
| Posture cyber maximale (après deux intrusions en 6 h) | non | non | oui |

(hypothèses STORM)

La difficulté ne change **pas** : les unités, les capteurs, les armes, les munitions, les réflexes d'équipage, les tactiques aériennes, les délais de transmission, ce que voit le camp. Elle ne change pas non plus les tâches navales, la conduite de l'artillerie (en dehors du délai de réaction, qui s'applique aussi aux cibles), ni la planification des ravitailleurs.

### 4.3.2 La vitesse : réaction et cycles

La vitesse de l'IA a deux composantes. Le **délai de réaction** est le temps entre la détection d'un contact par son camp et sa prise en compte par le commandant (chapitre 2, 2.2). Le **cycle opérationnel** est l'intervalle entre deux révisions des missions. Une frappe ennemie décidée sur un contact nouveau part donc, en moyenne, après le délai de réaction plus la moitié d'un cycle :

| | Recrue | Vétéran | Expert |
|---|---|---|---|
| Délai de réaction moyen | 90 s | 30 s | 5 s |
| Attente moyenne du cycle | 90 s | 30 s | 15 s |
| Réaction moyenne totale | 180 s | 60 s | 20 s |

S'y ajoutent les délais de transmission des ordres d'affectation, puis le temps de vol.

### 4.3.3 La surprise

Le réexamen du plan sur surprise (chapitre 3, 3.2.6) est plafonné par la difficulté. Une recrue qui vient de décider ne revient pas sur sa décision avant 15 min, même si l'ennemi se masse sous ses yeux ; un expert peut se réorienter toutes les 2 min. En dehors des surprises, le plan est revu à chaque cycle de théâtre : 60, 30 ou 15 min.

### 4.3.4 Le nombre de plans comparés

Le niveau théâtre ne note que les premiers secteurs de la phase, dans l'ordre où le scénario les donne : deux pour une recrue, quatre pour un vétéran, tous pour un expert. Une recrue face à un scénario de cinq objectifs ne verra jamais les trois derniers comme des efforts possibles : ils ne recevront que leurs missions permanentes (garnisons, patrouilles, reconnaissances).

:::conseil
Si vous écrivez un scénario, placez en tête de la phase les objectifs que l'IA doit absolument considérer. Si vous jouez contre une recrue, regardez l'ordre des objectifs adverses au briefing : ceux de la fin de liste sont, pour elle, de simples zones à garnir.
:::

### 4.3.5 L'estimation de l'ennemi

Une recrue n'utilise que ce qu'elle a vu ou appris depuis moins de 30 min. Passé ce délai, un groupe naval perdu de vue, une colonne blindée signalée par le renseignement initial ou une batterie repérée il y a une heure n'existent plus pour ses décisions : elle peut attaquer un secteur qu'elle savait défendu, ou dégarnir une zone qu'elle savait menacée. Le vétéran et l'expert gardent leurs souvenirs jusqu'à leur effacement (30 min pour un avion, 6 h pour le reste).

### 4.3.6 La coordination

C'est la différence la plus visible en l'air. Une recrue lance chaque mission de son côté : sa frappe part en même temps que sa suppression au lieu de la suivre, son escorte ne l'attend pas, il n'y a ni groupe ni heure commune sur l'objectif, et ses avions décollent un par un dès qu'ils sont prêts. Le journal le dit : « Secteur {0} : missions {1} lancées chacune de son côté, sans groupe de coordination ni heure commune sur l'objectif (niveau recrue). » et « Mission {0} : partie sans attendre la fin de la suppression {1} (niveau recrue). »

Le vétéran et l'expert appliquent la doctrine en entier : la frappe part quelques minutes après la fin de la suppression, l'escorte part avec elle, les missiles des lanceurs et les bombes des avions arrivent à la même heure.

### 4.3.7 Discrétion, espace, politique et cyber

Au-delà des décisions militaires, la difficulté décide de l'emploi de quelques outils plus fins :

- **discrétion** : un expert arrête et fait taire ses unités terrestres libres à chaque passage d'un satellite d'observation adverse connu, un vétéran une fois sur deux, une recrue jamais (volume 2, 7.6.2) ;
- **tir antisatellite** : seul l'expert y recourt, et seulement si le scénario autorise tout en matière d'armes spatiales et que le niveau d'escalade 4 est atteint (volume 2, 7.6.8) ;
- **décisions géopolitiques** : le vétéran et l'expert soignent leurs jauges ; la recrue les laisse dériver (volume 2, 9.0.10) ;
- **cyber** : la recrue ne lance aucune opération, le vétéran une à la fois, l'expert autant que ses équipes le permettent ; tous adaptent leur posture défensive, mais seul l'expert passe en posture maximale (volume 2, 9.1.6).

### 4.3.8 Choisir une difficulté

| Niveau | Pour qui | Ce que vous affrontez |
|---|---|---|
| Recrue | découverte de STORM, d'un domaine ou d'un scénario | un adversaire lent, qui oublie vite, attaque en ordre dispersé et ne voit que ses deux premiers objectifs |
| Vétéran | simulation normale | un adversaire qui réagit en une minute environ, coordonne ses frappes et se souvient de ce qu'il a vu |
| Expert | joueur aguerri | un adversaire qui réagit en une vingtaine de secondes, compare tous ses objectifs, se cache des satellites et emploie toute sa panoplie cyber |

## 4.4 Combinaisons

Le profil et la difficulté sont indépendants : on peut affronter un expert prudent (rapide, bien coordonné, mais qui ne prend aucun risque) ou une recrue agressive (qui attaque tôt, en ordre dispersé). Quelques combinaisons typiques :

| Combinaison | Comportement attendu |
|---|---|
| Recrue prudente | le plus facile : peu de réactions, forte réserve inemployée, frappes rares et sans coordination |
| Vétéran méthodique | l'adversaire « de référence » : doctrine appliquée, réorientations fréquentes et lisibles |
| Vétéran agressif | pression constante, frappes coordonnées mais parfois sans escorte, occasions saisies |
| Expert opportuniste | réactif, suit votre escalade, exploite chaque navire repéré, se réoriente vite |
| Expert prudent | solide et difficile à surprendre, mais peu offensif : il faut aller le chercher |

:::conseil
Pour apprendre un scénario, jouez-le d'abord contre une recrue en mode Ares : vous lirez dans le journal pourquoi l'IA fait chaque chose. Rejouez-le ensuite en vétéran sans le mode Ares, puis comparez les deux débriefings.
:::
