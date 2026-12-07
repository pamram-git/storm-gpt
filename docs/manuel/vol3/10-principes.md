# 1. Ce qu'est l'IA de STORM

Ce volume explique comment pense et décide le camp que joue l'ordinateur. Le volume 2 décrit, domaine par domaine, ce que fait l'IA en l'air, en mer, au sol, dans l'espace et sur l'échiquier politique ; il donne les fiches de chaque comportement. Le présent volume prend le problème par l'autre bout : d'où viennent ces comportements, sur quelle information ils reposent, à quel rythme ils sont décidés, et ce que changent le profil et la difficulté choisis par le scénario.

Les cinq premiers chapitres forment un tout :

| Chapitre | Question |
|---|---|
| 1. Ce qu'est l'IA de STORM | Qui commande, avec quels droits, et que s'interdit-il ? |
| 2. La carte de situation | Que sait l'IA, et comment le tient-elle à jour ? |
| 3. Les trois niveaux | Comment passe-t-elle d'un objectif à des ordres ? |
| 4. Profils et difficulté | Qu'est-ce qui distingue un commandant prudent d'un agressif, une recrue d'un expert ? |
| 5. L'IA par domaine | Que fait-elle dans chaque milieu, et comment jouer contre elle ? |

Les chapitres de référence qui suivent détaillent les doctrines paramètre par paramètre, le journal des décisions et la façon de confier un camp à l'IA dans un scénario.

Les valeurs citées suivent les conventions du volume 2 : **hypothèse STORM** (règle choisie pour la simulation), **estimation** (valeur calculée par un modèle), **donnée de la base** (valeur publiée propre à un matériel).

## 1.1 Un commandant par camp

### 1.1.1 Un seul cerveau, pas une IA par unité

Chaque camp que le scénario confie à l'IA reçoit **un commandant**, et un seul. Ce commandant n'est pas la somme d'intelligences individuelles : les avions, navires et véhicules du camp n'ont pas chacun leur IA. Ils ont, comme les vôtres, des **réflexes d'équipage** (esquiver un missile, tirer sur une cible à portée selon les règles d'engagement, plonger sous la couche, tenir une patrouille avec relève) que le moteur applique à toutes les unités de tous les camps. Le commandant, lui, fait ce que vous faites devant la carte : il choisit où porter l'effort, définit des missions, y affecte des unités, donne des ordres d'attaque, allume ou éteint des brouilleurs, demande des images aux satellites, sollicite l'autorité politique.

Le scénario peut confier un camp à l'IA, ou les deux. Une simulation où l'IA commande les deux camps se regarde comme une démonstration ; elle sert aussi à comparer deux réglages.

Trois réglages définissent un commandant :

| Réglage | Ce qu'il fixe | Valeurs | Par défaut |
|---|---|---|---|
| **Doctrine** | la façon d'exécuter une tâche : tailles des missions, altitudes, rapport de forces exigé, préparation d'artillerie, minage, escortes… | OTAN, Russie | aucun (obligatoire) |
| **Profil** | le tempérament : goût du risque, part de réserve, attachement au plan en cours, escalade | prudent, agressif, méthodique, opportuniste | prudent |
| **Difficulté** | la qualité des décisions : vitesse de réaction, finesse de la coordination, nombre de plans comparés, mémoire | recrue, vétéran, expert | vétéran |

Le scénario peut aussi donner au commandant un **renseignement initial** : des groupes ennemis estimés, avec leur position approximative, leur milieu, leur nombre et l'incertitude sur leur position (chapitre 2).

### 1.1.2 Trois niveaux sur une même carte

Le commandant raisonne sur trois niveaux, qui lisent tous la même **carte de situation** (chapitre 2) :

| Niveau | Question | Rythme (recrue / vétéran / expert) | Produit |
|---|---|---|---|
| **Théâtre** | Où porter l'effort ? | 60 / 30 / 15 min, ou aussitôt sur une surprise | un effort principal, un effort secondaire, une réserve |
| **Opérationnel** | Avec quelles missions ? | 180 / 60 / 30 s | des missions créées, réparées, enchaînées, annulées |
| **Tactique** | Que faire tout de suite ? | chaque seconde | les réflexes du moteur, communs à tous ; quelques réflexes du commandant (brouilleurs, artillerie, contre-batterie) |

Le chapitre 3 décrit chaque niveau en détail.

### 1.1.3 Une réflexion par seconde

Le moteur consulte chaque commandant **une fois par seconde simulée**, juste après la mise à jour des capteurs et de l'image tactique, de sorte qu'il lit toujours une image fraîche. À chaque consultation, le commandant met à jour sa carte de situation, puis examine ce qui est dû : les tâches navales (une fois par minute), le plan de théâtre (à son rythme ou sur surprise), les missions (à son rythme), et à chaque fois ses brouilleurs, son artillerie, sa discrétion face aux satellites et ses affaires politiques.

Le commandant ne « voit » donc pas le monde en continu : il le relit chaque seconde, et ne décide vraiment qu'à ses cycles. Entre deux cycles opérationnels, ses missions se conduisent seules, comme les vôtres, et ses unités réagissent par leurs réflexes.

### 1.1.4 La prise de commandement

À sa première réflexion, le commandant :

1. écrit au journal des décisions : « Prise de commandement : {0} unités ; doctrine {1}, profil {2}, difficulté {3}. » ;
2. passe son camp en **armes libres**, sauf avec le profil prudent (le camp garde alors les règles d'engagement du scénario) ;
3. règle les tactiques aériennes et la logistique aérienne de son camp selon sa doctrine, et note chaque option qu'il change (« Doctrine du camp : logistique aérienne « {0} » activée. ») ;
4. tient pour connus d'emblée tous les contacts que l'image de son camp contient à cet instant (le délai de réaction ne s'applique qu'aux contacts apparus ensuite).

Il ne touche jamais aux unités que le scénario a placées dans ses propres missions : celles-ci restent aux ordres du scénario jusqu'à la fin de la mission.

## 1.2 Les mêmes règles que vous

### 1.2.1 Les mêmes unités, les mêmes lois

Les unités de l'IA sont tirées de la même base de matériels que les vôtres, avec les mêmes performances. Elles volent, naviguent, roulent, consomment, détectent, tirent et encaissent selon les mêmes modèles. Aucun réglage, et surtout pas la difficulté, ne leur donne de portée, de vitesse, de précision, de blindage ou de munitions supplémentaires. Leurs équipages ont les mêmes réflexes que les vôtres, réglés de la même façon (volume 2, 2.5 pour l'air, 3.4.5 pour l'immersion des sous-marins, 4.3 pour le tir direct, 6 pour les engagements).

### 1.2.2 Les mêmes ordres

Le commandant ne dispose d'aucun levier que vous n'ayez pas. Il agit uniquement par les ordres de l'interface :

| Famille | Ordres employés par l'IA |
|---|---|
| Missions | définir une mission, y affecter une unité, l'en retirer, l'annuler ; enchaîner une mission après une autre, l'annuler avec elle ; former un groupe de coordination ; fixer patrouilles, seuil de départ et heure sur l'objectif |
| Unités | aller à un point, s'arrêter, attaquer un contact, rentrer à la base, rester au sol, couper ou rétablir ses émissions, garder ou rompre le silence radio, allumer ou éteindre un brouilleur, mouiller des mines, se ravitailler à la mer, tremper un sonar |
| Camp | règles d'engagement du camp, tactiques aériennes, logistique aérienne, déclaration d'un chenal à travers ses champs de mines |
| Espace | demande de prise de vue, désignation d'un satellite à un lanceur antisatellite |
| Géopolitique et cyber | demande d'escalade, décision du menu (communiqué, démarche, mesure civile), opération cyber, posture de défense cyber |

Il ne peut ni créer une unité, ni déplacer une unité instantanément, ni modifier une donnée, ni donner un ordre à une unité d'un autre camp. Tout ordre qu'il tenterait de donner hors de son camp est refusé par le moteur.

### 1.2.3 Les mêmes délais

Les ordres de l'IA suivent exactement le chemin des vôtres (volume 2, 8.1) :

- ce qui relève de l'**état-major** est immédiat : définir, enchaîner, grouper, planifier ou annuler une mission, fixer les règles d'engagement du camp ;
- un ordre adressé à une **unité** (affectation à une mission comprise) traverse le réseau du camp, avec le délai de transmission, le temps d'échelon en réglage « réalistes », et le délai ajouté par un brouillage du commandement réussi ou par une posture cyber renforcée.

Une seule différence de traitement existe, et elle ne favorise pas l'IA : **un ordre de l'IA adressé à une unité hors de portée de son réseau est perdu**, alors que le vôtre est retenu jusqu'au retour de la liaison. Le commandant constate au cycle suivant que l'ordre n'a pas eu d'effet et décide à nouveau. Pour ne pas gaspiller ses ordres, il vérifie d'ailleurs, avant la plupart de ses ordres réflexes (brouilleurs, tâches navales, artillerie, discrétion, contre-batterie), que l'unité est joignable.

:::conseil
Couper les liaisons de l'adversaire le gêne autant que vous. Un brouillage de ses communications, une opération cyber de brouillage du commandement ou la simple destruction de ses relais allongent ou annulent ses ordres : ses missions déjà lancées continuent, mais il ne peut plus en affecter de nouvelles unités isolées.
:::

## 1.3 L'honnêteté

L'IA de STORM est **honnête** : elle ne sait de l'ennemi que ce que son camp sait. C'est la règle qui commande toute son architecture. Le commandant n'a qu'une seule porte sur le monde, la **vue de son camp**, qui contient ce que vous trouveriez à sa place sur votre écran, et rien d'autre.

### 1.3.1 Ce qu'elle voit

| Ce que l'IA lit | Équivalent pour vous |
|---|---|
| Ses propres unités, entièrement : position, carburant, munitions, état, mission, ordres en cours, ordres d'attaque envoyés et pas encore arrivés | la fiche d'unité, la fenêtre des missions |
| Les contacts **confirmés** de l'image tactique de son camp, avec leur position estimée, leur erreur, leur milieu, leur classement | la carte et la fenêtre Contacts |
| Le **type** d'un contact, seulement s'il est **identifié**, et alors la portée des armes de ce type (connaissance publique des matériels) | la fiche du contact identifié |
| Ses **souvenirs** des contacts perdus (chapitre 2) | ce que vous retenez vous-même |
| Le **renseignement initial** du scénario et les objectifs planifiés de son camp (volume 2, 5.4.7) | le briefing, les objectifs planifiés |
| Les produits de **ses** satellites une fois livrés, les passages connus des satellites adverses, les alertes avancées de son camp | les fenêtres Espace |
| Ses objectifs, sa phase, les niveaux d'escalade autorisés des deux camps, ses jauges, les intrusions cyber **détectées** | les fenêtres Objectifs et Géopolitique |
| Les profondeurs des cartes marines, les zones de brouillage du positionnement que son camp connaît, les mines adverses qu'il a trouvées | les couches de la carte |

### 1.3.2 Ce qu'elle ne voit pas

- La position réelle de vos unités : elle n'a que la position estimée, avec l'erreur de son image, et un contact perdu n'est plus qu'un souvenir.
- Vos unités qu'aucun de ses capteurs n'a détectées.
- Le type d'un contact seulement détecté ou classé : elle lui prête alors une portée d'armes standard selon son milieu (chapitre 2, 2.6).
- Les contacts dont son camp ne connaît qu'un relèvement : sans position, ils n'entrent pas dans sa situation.
- Vos missions, vos ordres, vos itinéraires, vos heures sur l'objectif, vos règles d'engagement, vos configurations d'armement, vos intentions.
- Vos mines tant qu'elle ne les a pas trouvées ; vos opérations cyber tant qu'elle ne les a pas détectées ; vos satellites dont les éléments ne sont pas publics.

### 1.3.3 Le test d'honnêteté

L'honnêteté n'est pas une promesse : elle est **vérifiée**. STORM fait tourner deux simulations identiques à une seule différence près : dans la seconde, une unité ennemie supplémentaire est placée hors de portée de tous les capteurs du camp de l'IA (un navire à plusieurs centaines de kilomètres, une batterie d'artillerie à 25 km derrière un relief). Les deux simulations doivent produire **exactement les mêmes décisions**, au même instant, et laisser le commandant dans **exactement le même état interne**, octet pour octet, carte de situation comprise. Une seule décision différente, et le test échoue.

Le même test porte sur la carte de situation (le commandant qui n'a vu qu'un navire doit croire la même chose dans les deux mondes) et sur la conduite de l'artillerie (une batterie ennemie jamais vue ne doit changer aucun tir).

Conséquence pratique : **si l'IA fait quelque chose, c'est qu'elle l'a vu, s'en souvient ou l'a appris de son renseignement**. Une frappe qui tombe sur une de vos unités que vous croyiez cachée signifie qu'un capteur de l'adversaire l'a détectée ; le journal des décisions et l'image du camp adverse, en mode Ares, vous diront lequel.

### 1.3.4 Le délai de réaction

À l'honnêteté s'ajoute une contrainte de réalisme : un contact nouveau n'entre pas dans la situation du commandant à l'instant où son camp le détecte. Il lui faut le temps de lire le compte rendu, d'y croire et de le peser. Ce **délai de réaction** dépend de la difficulté (90 s en moyenne pour une recrue, 30 s pour un vétéran, 5 s pour un expert) et il est tiré, pour chaque contact, entre la moitié et une fois et demie de cette moyenne. Le chapitre 2 le décrit en détail, le chapitre 4 le compare aux autres effets de la difficulté.

:::attention
Le délai de réaction ne concerne que les **décisions du commandant**. Les équipages de l'IA, eux, réagissent avec leurs réflexes dans les mêmes temps que les vôtres : un chasseur adverse esquive votre missile et tire sur votre avion sans attendre que son commandant ait « pris en compte » le contact.
:::

## 1.4 Le déterminisme

### 1.4.1 Mêmes causes, mêmes décisions

Avec le même scénario, la même graine et les mêmes ordres de votre part, l'IA prend **les mêmes décisions, à la même seconde**. Elle n'a pas d'humeur et ne tire pas de dés en cachette :

- elle n'utilise jamais l'horloge de la machine ; son temps est celui de la simulation ;
- son seul hasard est un tirage reproductible, calculé à partir de la graine du scénario, du camp et du numéro de contact : c'est lui qui fixe le délai de réaction de chaque contact ;
- quand deux choix se valent (deux avions à la même distance d'une zone, deux secteurs de même note), elle départage toujours de la même façon, par le numéro d'unité ou d'objectif le plus petit ;
- les quelques comportements « un sur deux » (la discrétion d'un vétéran pendant les passages de satellites) dépendent du satellite et de l'heure du passage, pas du hasard.

### 1.4.2 Sauvegardes et rejeux

L'état complet du commandant (sa mémoire, son plan, ses missions, ses tâches navales, ses demandes aux satellites, l'heure de sa dernière demande d'escalade) est enregistré avec la simulation. Une simulation rechargée reprend exactement où elle en était : le commandant ne « redémarre » pas, il ne perd pas ses souvenirs. Un rejeu fait tourner à nouveau le commandant, qui redonne les mêmes ordres au même instant.

:::conseil
Le déterminisme fait de STORM un bon outil d'apprentissage. Rejouez un passage en changeant un seul de vos ordres : toute différence dans la réaction adverse vient de ce changement. Inutile en revanche de recharger dans l'espoir que l'IA « se trompe » cette fois : sans changement de votre part, elle refera la même chose.
:::

## 1.5 Ce que l'IA ne fait pas

L'IA de STORM est volontairement sobre : elle applique des méthodes de doctrine sur une situation honnête. Il vaut mieux connaître ses angles morts que lui prêter des intentions qu'elle n'a pas.

**Elle ne triche pas.** Pas d'information cachée, pas de bonus de moyens, pas de délai raccourci, pas d'unité surgie de nulle part. La difficulté ne change que la qualité de ses décisions.

**Elle ne lit pas vos intentions.** Elle réagit à ce qu'elle voit et se rappelle ; elle n'extrapole pas votre manœuvre, ne devine pas votre prochain objectif et ne se méfie pas d'un secteur calme.

**Elle ne trompe pas.** Pas de feinte, pas de leurre délibéré, pas de fausse attaque, pas de mouvement de diversion.

**Elle ne manœuvre pas finement au sol.** Elle fixe et déborde, tient une réserve qu'elle reconstitue, enchaîne des phases et se replie (chapitre 5, 5.4.1), mais ne choisit pas de positions sur le terrain : le point de débordement ignore le relief et les routes, et ses garnisons ne quittent jamais leur secteur (volume 2, 4.6).

**Elle ne contourne pas les menaces en l'air.** Ses avions suivent le plan de vol que le moteur génère ; elle ne crée ni balayage ni itinéraire modifié, n'impose pas de configuration d'armement, et place son hippodrome de guet aérien sans tenir compte de vos défenses (volume 2, 2.7).

**Elle ne regarde que la phase en cours.** Les objectifs des phases suivantes n'existent pas pour elle tant que la phase n'a pas changé ; un objectif « durer » n'est pas un secteur.

**Elle ne commande pas l'immersion de ses sous-marins.** C'est l'immersion automatique des équipages, commune aux deux camps (volume 2, 3.4.5).

**Elle ne désescalade jamais d'elle-même** et ne commet jamais de dépassement du niveau d'escalade autorisé (volume 2, 9.0.10).

**Elle n'apprend pas d'une simulation à l'autre.** Chaque simulation repart du même commandant ; il ne garde rien de vos simulations précédentes.

**Elle ne réquisitionne pas les unités du scénario.** Les unités placées par le scénario dans une mission restent dans cette mission.

## 1.6 Où lire ses décisions

Chaque décision des niveaux théâtre et opérationnel, et une partie des décisions tactiques, est écrite au **journal des décisions** avec sa raison : le secteur choisi et les forces estimées, la mission créée et le nombre d'unités, l'enchaînement et son délai, le ravitailleur et le carburant qui manquait, le tir d'artillerie et la distance de l'unité amie appuyée.

En conduite normale, la fenêtre **Décisions de l'IA** (menu Fenêtres) reste vide : « Les intentions de l'IA ne se voient qu'en mode Ares (menu Affichage), puis au débriefing. » Le mode Ares révèle tout, la vérité des unités comme les intentions de l'adversaire ; réservez-le à l'apprentissage. Au débriefing, le journal complet est disponible dans l'ordre chronologique.

Un chapitre de référence, plus loin dans ce volume, décrit le journal message par message.

:::conseil
Après une simulation perdue, lisez le journal à rebours depuis l'événement qui vous a coûté la victoire. La ligne d'effort principal, la création de la mission, l'enchaînement et l'heure sur l'objectif vous diront quand l'adversaire a décidé, sur quelles forces estimées, et combien de temps vous aviez pour réagir.
:::
