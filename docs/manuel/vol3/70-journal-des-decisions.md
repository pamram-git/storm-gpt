# 7. Lire les décisions de l'IA

## 7.1 Où l'IA s'explique

L'IA de STORM écrit chacune de ses décisions, avec sa raison, dans un **journal des décisions**. Ce journal est la vérité de l'arbitre : il dévoile les intentions de l'adversaire. Il n'est donc pas lisible en partie normale, seulement en **mode Ares** et au **débriefing**.

Quatre fenêtres parlent de ce que font les unités ; elles ne montrent pas la même chose.

| Fenêtre | Accès | Ce qu'elle montre | Visible sans le mode Ares |
|---|---|---|---|
| **Journal des engagements** | Fenêtres, F4 | Tirs, coups au but, pertes, leurres, départs des patrouilles d'une frappe, lancement et annulation des missions enchaînées ; vu depuis votre camp | oui (votre camp) ; en mode Ares, les deux camps |
| **Décisions de l'IA** | Fenêtres, F5 | Les 80 dernières lignes du journal des décisions, tous camps confondus | non |
| **Raisonnement de l'unité** | Fenêtres, F10, et fiche d'unité | Ce que fait à l'instant chaque unité sélectionnée et pourquoi elle tire ou ne tire pas | oui |
| **Débriefing**, onglet « Intentions de l'IA » | menu STORM, Débriefing | Tout le journal des décisions depuis le début, tous camps, avec un filtre par niveau | oui (voir 7.6) |

Le journal des décisions ne contient pas que les décisions du commandant IA. Le moteur y écrit aussi les décisions automatiques des équipages et des escadrons de **tous les camps**, y compris le vôtre : tactiques aériennes et logistique aérienne (volume 2, 2.5 et 2.6), immersion automatique des sous-marins (volume 2, 3.4.5), départs et retours des avions de frappe et la fin de ces missions (7.8.16), brouillage d'accompagnement des escortes, ravitaillement des bases par avion de transport d'un camp IA. Les lignes propres aux tactiques et à la logistique aérienne sont décrites au volume 2 ; ce chapitre catalogue toutes les autres (7.8).

:::conseil
**Décisions automatiques de vos unités.** Les lignes automatiques de **vos** unités (tactiques aériennes, logistique aérienne, immersion automatique des sous-marins, ravitaillement des bases) se lisent aussi sans le mode Ares, dans le **journal des engagements** (F4), filtre « automatismes ». Elles y nomment vos unités par leur nom et les contacts sous la forme « C12 », comme sur la carte. Les lignes de l'adversaire et les intentions de l'IA restent réservées au mode Ares et à la fin de la simulation.
:::

## 7.2 Le mode Ares

Le mode Ares montre la vérité du théâtre : toutes les unités des deux camps, à leur position réelle, et les intentions de l'IA. Il est réservé au contrôle, à l'arbitrage et à l'apprentissage.

### 7.2.1 L'activer et le quitter

| Moyen | Effet |
|---|---|
| Menu Affichage, « Mode Ares (la vérité, toutes les unités) » | bascule le mode |
| Fenêtre Décisions de l'IA (F5), bouton « Passer en mode Ares » | demande le mode ; le bouton « Quitter le mode Ares » de la même fenêtre le quitte |
| Ouvrir la fenêtre Décisions de l'IA hors mode Ares | ouvre la fenêtre et demande aussitôt le mode |
| Indicateur « ARES » de la barre d'état | rappelle que le mode est actif ; un clic le quitte |

À la première demande de la session, un écran « ACCÈS RESTREINT — MODE ARES » réclame un **code d'accès**. Une fois le code validé (« ACCÈS AUTORISÉ »), il n'est plus demandé jusqu'à la fermeture de l'application. Un code erroné affiche « CODE REFUSÉ ».

### 7.2.2 Ce que le mode Ares dévoile

| Élément | Hors mode Ares | En mode Ares |
|---|---|---|
| Carte | vos unités et vos contacts | toutes les unités des deux camps |
| Couche « Missions » (menu Affichage) | les zones de vos missions | les zones des missions des deux camps, celles de l'IA comprises, avec leur état (en attente ou active) |
| Plan des missions | vos missions | les missions de tous les camps, chaque ligne marquée de la couleur de son camp |
| Décisions de l'IA | « Les intentions de l'IA ne se voient qu'en mode Ares (menu Affichage), puis au débriefing. » | les 80 dernières décisions |
| Journal des engagements | vu depuis votre camp | les deux camps, marqué « mode Ares » |
| Fenêtres Renseignement, Géopolitique, Espace | votre camp | les deux camps, marquées « mode Ares » |

:::attention
Le mode Ares ne change rien à la simulation : l'IA ne sait pas que vous la regardez, et ses décisions sont identiques avec ou sans lui. En revanche, il fausse votre simulation : ce que vous y voyez, votre camp ne le sait pas. Pour apprendre à lire l'IA, lancez une simulation en mode Ares, ou rejouez une simulation terminée.
:::

## 7.3 La fenêtre « Décisions de l'IA »

La fenêtre affiche les **80 dernières lignes** du journal des décisions, la plus récente en haut, rafraîchies toutes les deux secondes. L'en-tête donne le nombre de lignes affichées. Chaque ligne commence par l'heure de la simulation et le camp, suivis du texte de la décision.

Les lignes de niveau **théâtre** ressortent en caractères plus marqués ; celles des niveaux opératif et tactique sont en texte courant. La fenêtre n'a pas de filtre : pour trier par niveau ou remonter au-delà des 80 dernières lignes, utilisez le débriefing (7.6).

### 7.3.1 Les trois niveaux

| Niveau | Rythme | Ce qu'on y lit |
|---|---|---|
| **Théâtre** | à chaque cycle de théâtre (60, 30 ou 15 min selon la difficulté), aussitôt sur une surprise ou un changement de phase ; décisions politiques toutes les 10 min | prise de commandement, réglages de doctrine, choix et changement de l'effort principal, absence d'objectif, demandes d'escalade, décisions politiques, posture cyber, tir antisatellite |
| **Opératif** | à chaque cycle opérationnel (180, 60 ou 30 s) ; tâches navales chaque minute ; ravitaillement des bases toutes les 10 min | missions créées, réparées, annulées ; liens, groupes, heures sur l'objectif ; guet aérien et ravitailleurs ; attaques différées ; tâches navales ; préparation d'artillerie ; discrétion face aux satellites ; opérations cyber ; logistique aérienne des escadrons |
| **Tactique** | chaque seconde, au fil des événements | brouilleurs allumés ou éteints, appui d'artillerie et contre-batterie, hélicoptère qui rentre, immersion des sous-marins, tactiques aériennes des équipages |

### 7.3.2 Comment l'IA désigne les choses

- **Missions** : par leur code suivi d'un numéro (CAP-12, STRIKE-14, SEAD-13, ESCORT-15, AEW-3, AAR-4, RECCE-2…). Les missions de ravitaillement des bases s'appellent LOG-n.
- **Groupes de coordination** : « ia: » suivi du nom du secteur (par exemple « ia:Prendre le couloir de Suwałki »).
- **Secteurs** : par le nom de l'objectif du scénario qui les définit.
- **Unités** : dans les lignes navales, d'artillerie et des sous-marins, par leur **numéro** et non par leur nom (« l'unité 37 », « la batterie 112 »).
- **Contacts** : par leur numéro seul (« contact 12 »), alors que le Journal des engagements et la fenêtre Raisonnement écrivent « C12 ».
- **Forces** : en unités de puissance estimée, avec une décimale. Un avion compte 1, un navire de surface 3, un sous-marin 2, une unité terrestre 0,5 ; une unité non aérienne armée contre les avions à plus de 20 km compte 0,5 de plus. Ces chiffres sont des **estimations** à partir de ce que le camp voit et se rappelle, pas la vérité.
- **Note** : le score d'un secteur dans le choix de l'effort (chapitre 3).

## 7.4 La fenêtre « Raisonnement de l'unité »

La fenêtre Raisonnement (Fenêtres, F10) explique ce que font les unités sélectionnées, jusqu'à douze à la fois ; le même bloc figure dans la fiche de vos unités. Elle ne lit pas le journal des décisions : elle interroge l'état de l'unité à l'instant. C'est l'outil pour comprendre pourquoi **votre** unité ne tire pas ; elle ne révèle pas les intentions de l'IA.

Chaque ligne a une couleur : information, action en cours favorable (elle tire ou va tirer), ou empêchement.

| Ligne | Signification |
|---|---|
| « Détruite. » | l'unité n'existe plus |
| « {0} ordre(s) en attente : unité hors de portée de son réseau, transmis dès que la liaison revient. » | des ordres attendent la liaison |
| « Rentre à sa base : carburant au seuil de retour (bingo). » / « … batterie au seuil de retour (bingo). » / « Rentre à sa base. » | retour à la base, et pourquoi |
| « Esquive un missile : virage serré à pleine vitesse. » | réflexe d'esquive en cours |
| « Au sol, ravitaillement : repart dans {0} min. » | remise en œuvre à la base |
| « Mission {0} ({1}) : en route vers la zone. » / « … sur zone. » / « … retour ou mission achevée. » | étape de la mission |
| « Attaque C{0} : à portée ({1} km), tire dès qu'une arme est prête. » / « Attaque C{0} : hors de portée ({1} km pour {2} km), s'en rapproche. » | ordre d'attaque en cours |
| « Munitions épuisées : ne peut plus tirer. » | plus rien à tirer |
| « Aucun contact à portée de ses armes ; le plus proche, C{0}, est à {1} km. » / « Aucun contact connu que ses armes puissent atteindre. » | rien à engager |
| « Armes libres : engage les {0} contact(s) à portée. » | engagement automatique |
| « Ses {1} canaux de conduite de tir guident déjà des munitions ({0} en vol) : le tir suivant attend qu'un canal se libère. » / « Ses missiles demandent une conduite de tir (illumination) et aucun canal n'est disponible (radar de conduite éteint ou détruit). » | limite de conduite de tir |
| « Dernier tir : {0} sur C{1}, il y a {2} s (…). » / « Dernier tir : {0}, il y a {1} s. » | dernier tir des deux dernières minutes |
| « Armes restreintes : {0} contact(s) à portée mais non identifié(s), pas de tir (…). » / « Armes restreintes : {0} contact(s) à portée ; tir seulement sur ordre (Attaquer, Tirer). » / « Armes tenues : {0} contact(s) à portée, aucun tir sauf ordre d'attaque. » | règles d'engagement qui retiennent le tir |
| « Radars éteints (émissions réduites) : voit par ses capteurs passifs et par la liaison de son camp. » | émissions coupées |
| « Immersion automatique : {0} m, … » (lancement, menace anti-sous-marine, schnorchel, sous la couche, cachée, vacation radio, patrouille) | raison de l'immersion choisie par l'immersion automatique d'un sous-marin |
| « Immersion automatique coupée pour ce sous-marin (ordre d'immersion ou réglage de sa fiche). Pour la rétablir : … » / « Immersion automatique coupée pour le camp (Doctrine) … » | l'immersion automatique ne pilote plus ce sous-marin |
| « Rien à signaler. » | aucune des situations ci-dessus |

## 7.5 Ce que le journal ne dit pas

- Les **estimations** citées (forces, distances, contacts) sont celles du camp IA au moment de la décision : elles peuvent être fausses, périmées ou fondées sur le renseignement initial du scénario.
- Le journal écrit les décisions **prises**, pas les ordres **exécutés**. Un ordre de l'IA suit le réseau et les délais d'ordres de son camp ; un ordre destiné à une unité hors de portée de son réseau est **perdu** (l'IA ne le garde pas en attente comme vous) et ne sera redonné qu'au cycle suivant si la situation le demande encore.
- Beaucoup de décisions ne sont écrites qu'une fois : une mission de reconnaissance renouvelée n'est annoncée qu'à sa création, une attaque différée l'est une fois jusqu'à ce qu'elle parte, un minage offensif retenu par l'escalade une fois par secteur.
- Le maintien de l'effort principal sur le même secteur n'est **pas** écrit (sauf s'il résiste à un meilleur secteur par inertie) : l'absence de ligne de théâtre signifie que le plan tient.

## 7.6 Le débriefing et les intentions révélées

Le débriefing (menu STORM, Débriefing) s'ouvre de lui-même à la fin du scénario, et à tout moment depuis le menu. Son onglet **« Intentions de l'IA »** reprend tout le journal des décisions depuis le début de la simulation, dans l'ordre chronologique, tous camps confondus, avec un filtre :

| Bouton | Lignes affichées |
|---|---|
| Toutes | tout le journal |
| Théâtre | décisions de théâtre (effort, escalade, posture cyber…) |
| Opératif | missions, liens, tâches navales, préparation d'artillerie… |
| Tactique | brouilleurs, appui et contre-batterie, sous-marins, tactiques aériennes |

En l'absence de décision : « Aucune décision de l'IA enregistrée. » Le pied de la fenêtre rappelle que le débriefing montre la vérité de l'arbitre, les deux camps compris : pertes, objectifs et décisions de l'IA.

:::attention
Ouvert en cours de simulation hors mode Ares, le débriefing ne montre pas le journal des décisions : l'onglet « Intentions de l'IA » indique qu'elles sont révélées à la fin de la simulation (ou en mode Ares), et les autres onglets se limitent à ce que sait votre camp.
:::

### 7.6.1 Méthode de lecture

1. **Filtrez sur Théâtre** pour retrouver la colonne vertébrale de la simulation : où l'IA a porté son effort, quand elle en a changé, et pourquoi (forces estimées, surprise).
2. **Repérez les attaques différées** (« Attaque de … différée : rapport de forces estimé … contre … exigé. ») : elles montrent ce que l'IA voulait faire et ce qui l'en a empêchée. Souvent, c'est votre force estimée, pas votre force réelle.
3. **Suivez une mission par son nom** en filtre Opératif : création, enchaînement, groupe, seuil de départ, puis fin (terminée, échouée, annulée).
4. **Comparez avec le Journal des engagements** : l'heure de création d'une frappe et l'heure de ses premiers tirs donnent son délai réel (décollage, transit, attente du seuil).
5. **Lisez les lignes « … nouveau(x) contact(s) pris en compte … »** : elles montrent combien de temps l'IA a mis à réagir à ce qu'elle a vu.

## 7.7 Lire en cours de simulation (mode Ares)

| Vous voyez | Ce que cela annonce |
|---|---|
| « Effort principal : … » ou « Changement d'effort : … » | les missions des cycles suivants se concentrent sur ce secteur |
| « Mission SEAD-n … » puis « Mission STRIKE-n enchaînée après la suppression … » | une frappe suivra la suppression de quelques minutes, sur la même zone |
| « Groupe … : heure sur l'objectif dans {1} min … » | heure d'arrivée commune des avions et des missiles du paquet |
| « Mission … : patrouilles de 2 avions, départ quand 4 avions sont prêts. » | rien ne décolle avant que quatre avions soient prêts |
| « Préparation de l'attaque … » | une attaque terrestre vient de commencer ; les feux durent 10 ou 30 min |
| « Passage d'un satellite d'observation adverse : … s'arrêtent et se taisent » | l'IA sait quand vos satellites passent |
| « Demande à l'autorité politique de passer au niveau … » | l'adversaire cherche à monter d'un cran l'escalade |

## 7.8 Catalogue des lignes du journal

Les éléments entre accolades `{…}` sont remplacés par les valeurs du moment. La colonne « Niv. » donne le niveau : **T** théâtre, **O** opératif, **Ta** tactique.

### 7.8.1 Mots insérés dans les lignes

Ces mots ne forment pas une ligne à eux seuls ; ils complètent d'autres lignes.

| Mot | Emploi |
|---|---|
| « OTAN », « Russie » | doctrine, dans la ligne de prise de commandement |
| « agressif », « prudent », « méthodique », « opportuniste » | profil, même ligne |
| « recrue », « vétéran », « expert » | difficulté, dans la prise de commandement et la ligne de réaction |
| « offensif », « défensif » | nature du secteur choisi comme effort principal |
| « escorte anti-sous-marine (sous-marins ennemis connus) », « escorte de surface » | raison du choix d'un escorteur de transport |

### 7.8.2 Textes de l'interface

| Texte | Où |
|---|---|
| « Les intentions de l'IA ne se voient qu'en mode Ares (menu Affichage), puis au débriefing. » | fenêtre Décisions de l'IA hors mode Ares |
| « Aucune décision » | fenêtre Décisions de l'IA, journal vide |
| « Passer en mode Ares » | bouton de la fenêtre Décisions de l'IA |
| « Quitter le mode Ares » | bouton de la fenêtre Décisions de l'IA en mode Ares |

### 7.8.3 Prise de commandement et réaction

| Niv. | Ligne | Ce qui la provoque |
|---|---|---|
| T | « Prise de commandement : {0} unités ; doctrine {1}, profil {2}, difficulté {3}. » | première seconde du commandant ; {0} est le nombre d'unités vivantes du camp |
| T | « Doctrine du camp : comportement aérien « {0} » désactivé. » | la doctrine désactive une tactique aérienne (aucune doctrine livrée ne le fait) |
| T | « Doctrine du camp : logistique aérienne « {0} » activée. » | la doctrine active une logistique aérienne que le moteur laisse inactive par défaut ; avec les doctrines livrées : « patrouilles continues » et « relève par les aéronefs de la base » |
| T | « Doctrine du camp : logistique aérienne « {0} » désactivée. » | la doctrine désactive une logistique aérienne active par défaut (aucune doctrine livrée ne le fait) |
| O | « {0} nouveau(x) contact(s) pris en compte dans la situation (délai de réaction moyen {1} s, niveau {2}). » | une fois par cycle opérationnel, s'il est entré dans la situation de l'IA des contacts vus pour la première fois depuis le cycle précédent ; chaque contact y entre après un délai tiré entre la moitié et une fois et demie la moyenne de la difficulté (90, 30 ou 5 s) |

### 7.8.4 Théâtre : l'effort principal

| Niv. | Ligne | Ce qui la provoque |
|---|---|---|
| T | « Effort principal : {0} ({1} ; forces estimées {2} amies contre {3} ennemies). » | premier choix d'effort, ou choix après une période sans effort ; {1} vaut « offensif » ou « défensif » ; forces estimées autour du secteur (zone agrandie de 20 km) |
| T | « Effort principal : {0} (surprise : l'ennemi se renforce à {4}) ({1} ; forces estimées {2} amies contre {3} ennemies). » | même cas, plan rouvert par une surprise : la force ennemie estimée dans un secteur a gagné au moins 1 et au moins la moitié depuis le dernier plan |
| T | « Changement d'effort : {0} → {1}. Forces estimées dans le secteur : {2} amies contre {3} ennemies ; note {4} contre {5}. » | un autre secteur l'emporte sur l'effort en cours au-delà de l'inertie du profil, ou un changement de phase ; {4} est la note du nouvel effort, {5} celle de l'ancien |
| T | « Changement d'effort : {0} → {1} (surprise : l'ennemi se renforce à {6}). Forces estimées dans le secteur : {2} amies contre {3} ennemies ; note {4} contre {5}. » | même cas, déclenché par une surprise |
| T | « Effort maintenu sur {0} malgré {1} (note {2} contre {3}, inertie du profil). » | un secteur mieux noté existe, mais pas assez pour vaincre l'inertie du profil ; répété à chaque cycle de théâtre tant que la situation dure |
| T | « Effort maintenu sur {0}. » | prévue pour un plan confirmé sans changement ; en pratique jamais écrite, l'IA n'écrivant que les changements |
| T | « Effort maintenu sur {0} (surprise : l'ennemi se renforce à {1}). » | prévue pour une surprise qui confirme l'effort en cours ; en pratique jamais écrite |
| T | « Plus d'objectif dans cette phase : les forces restent sur place. » | la phase en cours n'a plus d'objectif exploitable (aucun objectif, seulement des objectifs « durer », ou des unités à protéger toutes perdues) alors qu'un effort existait ; les avions sans emploi rentrent à leur base |

### 7.8.5 Forces terrestres

| Niv. | Ligne | Ce qui la provoque |
|---|---|---|
| O | « Attaque de {0} différée : rapport de forces estimé {1} contre {2} exigé. » | effort offensif dont le rapport (forces amies dans le secteur plus formations engageables, contre forces ennemies estimées) est sous le seuil de la doctrine corrigé par le profil ; écrite une fois, jusqu'à ce que l'attaque parte |

### 7.8.6 Missions : création, réparation, annulation

| Niv. | Ligne | Ce qui la provoque |
|---|---|---|
| O | « Mission {0} : {1} unité(s) pour {2}. » | mission créée pour un secteur ; {2} est le nom de l'objectif |
| O | « Mission {0} : {1} unité(s). » | mission créée hors secteur, par exemple une frappe d'opportunité sur un navire |
| O | « Mission {0} terminée. » | une mission voulue s'est achevée ; elle est remplacée dans la même seconde |
| O | « Mission {0} échouée. » | une mission voulue a échoué ; elle est remplacée |
| O | « Mission {0} arrêtée. » | une mission voulue a cessé pour une autre raison (annulée par le moteur, sans mission liée en cause) ; elle est remplacée |
| O | « Mission {0} annulée : elle ne sert plus le plan. » | une mission active ne correspond plus au plan (effort déplacé, objectif atteint, menace disparue). Les frappes, suppressions, escortes, frappes d'opportunité et lanceurs en cours sont laissés finir |

### 7.8.7 Liens, paquets et coordination

| Niv. | Ligne | Ce qui la provoque |
|---|---|---|
| O | « Mission {0} enchaînée après la suppression {1} : départ {2} min après sa fin, annulée avec elle. » | une frappe est créée alors qu'une suppression existe sur le même secteur (niveaux vétéran et expert) |
| O | « Mission {0} : partie sans attendre la fin de la suppression {1} (niveau recrue). » | même cas au niveau recrue : pas d'enchaînement |
| O | « Escorte {0} : attend le départ de {1}, annulée avec elle. » | l'escorte d'une frappe enchaînée attend le même déclencheur que sa frappe (vétéran et expert) |
| O | « Groupe de coordination {0} : {1} (heure commune sur l'objectif). » | au moins deux missions de frappe ou de suppression d'un même secteur partent ensemble ; leurs escortes rejoignent le groupe |
| O | « Secteur {0} : missions {1} lancées chacune de son côté, sans groupe de coordination ni heure commune sur l'objectif (niveau recrue). » | même cas au niveau recrue |
| O | « Groupe {0} : heure sur l'objectif dans {1} min (avion le plus loin à {2} min, marge {3} min). » | groupe comprenant des lanceurs à longue portée et n'attendant aucune autre mission ; marge de la doctrine |
| O | « Mission {0} : patrouilles de {1} avions, départ quand {2} avions sont prêts. » | frappe ou suppression d'au moins deux avions ; au niveau recrue, {2} vaut 0 (les avions partent dès qu'ils sont prêts) |
| O | « Mission {0} : seuil de départ ramené à {1} avions (pertes en attente). » | des avions ont été perdus avant le départ et le seuil n'est plus atteignable |
| O | « Mission {0} : {1} lanceur(s) à longue portée tirent depuis leur position, avec {2}. » | navires, sous-marins ou unités terrestres libres dont les armes atteignent le secteur rejoignent la frappe {2} ; ils suivent son enchaînement |
| O | « Mission {0} : {1} lanceur(s) à longue portée frappent {2} depuis leur position (aucun avion disponible). » | même cas sans frappe aérienne ; {2} est le secteur |
| O | « Mission {0} annulée avec {1} (annulation liée). » | la mission {1} à laquelle elle était liée a échoué ou a été annulée ; elle sera remplacée si elle est encore voulue |
| O | « Mission {0} annulée : son déclencheur ne peut plus partir. » | mission en attente d'un enchaînement qui ne se produira plus ; annulée, puis remplacée si elle est encore voulue |

### 7.8.8 Guet aérien et ravitailleurs

| Niv. | Ligne | Ce qui la provoque |
|---|---|---|
| O | « Mission {0} : hippodrome de guet aérien en arrière du secteur {1}, à {2} km de son centre vers les bases. » | création d'une mission de guet aérien |
| O | « Mission {0} : il manque {3} kg de carburant aux {1} mission(s) de {2} sur toute leur durée ({4} avions ; jusqu'à {5} kg consommés chacun pour {6} kg de réservoirs) ; {7} ravitailleur(s) en station ({8} kg à donner chacun), {9} avec la relève ; hippodrome à {10} km des bases. » | création d'un hippodrome de ravitaillement par la planification : besoin calculé, ravitailleurs nécessaires, emplacement |
| O | « Mission {0} : {1} ravitailleur(s) voulu(s), {2} libre(s). » | le camp n'a pas assez de ravitailleurs libres pour cet hippodrome |
| O | « Mission {0} : hippodrome reculé de {1} km vers les bases, hors de portée d'une défense aérienne connue ({2} km). » | l'emplacement prévu était à portée d'une défense sol-air connue (plus 30 km de marge) |
| O | « Mission {0} : avion ennemi à {1} km de l'hippodrome ; couvert par la patrouille de {2}. » | menace aérienne à moins de 250 km, déjà couverte par une patrouille existante |
| O | « Mission {0} : avion ennemi à {1} km de l'hippodrome et aucune patrouille ne le couvre ; une patrouille est demandée au-dessus. » | même menace, sans couverture |
| O | « Mission {0} : patrouille au-dessus de l'hippodrome de ravitaillement de {1} (avion ennemi à {2} km). » | création de la patrouille de protection demandée |
| O | « Mission {0} : une patrouille à {1} km des bases (au-delà de {2} km) reçoit un hippodrome de ravitaillement à {3} km des bases. » | ancienne règle de placement, employée seulement sans planification des ravitailleurs ; jamais écrite avec les doctrines livrées |

### 7.8.9 Brouilleurs et navigation par satellite

| Niv. | Ligne | Ce qui la provoque |
|---|---|---|
| Ta | « Brouilleur GNSS allumé : contact ennemi à moins de {0} km. » | un contact ennemi est connu à moins d'une fois et demie le rayon d'action aérien du brouilleur |
| Ta | « Brouilleur GNSS éteint : plus de contact ennemi à moins de {0} km (il gênerait aussi nos forces). » | plus aucun contact dans ce rayon |
| Ta | « Brouilleur GNSS éteint : nos drones ou nos frappes opèrent à moins de {0} km, sans menace aérienne. » | des drones guidés par satellite ou une frappe amie active opèrent dans le rayon, sans contact aérien ennemi proche |
| Ta | « Brouilleur des liaisons satellite allumé : contact ennemi à moins de {0} km. » | même règle pour un brouilleur de liaisons satellite (jamais sous le niveau d'escalade 2 quand la géopolitique est active) |
| Ta | « Brouilleur des liaisons satellite éteint : plus de contact ennemi à moins de {0} km (il gênerait aussi nos terminaux). » | plus aucun contact dans le rayon |
| Ta | « Brouilleur des liaisons satellite éteint : nos drones pilotés par satellite opèrent à moins de {0} km. » | des drones amis pilotés par satellite opèrent dans le rayon, sans menace aérienne |
| O | « Mission {0} : zone de plein brouillage, un avion de plus (armes guidées par satellite moins précises). » | frappe ou suppression vers une zone brouillée connue, avec des armes guidées par satellite à bord |
| O | « Mission {0} : zone brouillée, drones écartés. » | les drones qui perdraient leur navigation dans la zone sont exclus de la mission |
| Ta | « Brouilleur radar allumé : avion ou navire ennemi à moins de {0} km. » | un avion ou un navire ennemi est connu à moins de 100 km d'une unité qui porte un brouilleur de radar (sauf escorte qui brouille ou soutien électronique) |
| Ta | « Brouilleur radar éteint : plus d'avion ni de navire ennemi à moins de {0} km. » | plus aucun dans ce rayon |
| Ta | « Brouilleur de communications allumé : force ennemie à moins de {0} km. » | une force ennemie de surface ou terrestre est connue à moins de 30 km |
| Ta | « Brouilleur de communications éteint : plus de force ennemie à moins de {0} km. » | plus aucune dans ce rayon |
| Ta | « Aéronef {0} (escorte {1}) : brouilleur radar allumé, le dispositif escorté entre dans une défense aérienne connue (piste {2}). » | brouillage d'accompagnement d'une escorte, de tous les camps, y compris les vôtres (volume 2, 2.4.6) |
| Ta | « Aéronef {0} (escorte {1}) : brouilleur radar éteint, le dispositif escorté n'est plus dans une défense aérienne connue. » | le dispositif est sorti des défenses connues et ses dernières munitions sont arrivées ; la ligne nomme l'escorte même terminée |

### 7.8.10 Missions navales

| Niv. | Ligne | Ce qui la provoque |
|---|---|---|
| O | « Zone maritime à interdire {1} : l'unité {0} mouille un champ défensif de {2} mines, rayon {3} km. » | minage défensif d'une zone à interdire en mer |
| O | « Un chenal de {0} m de large est laissé à travers le champ de {2}, au relèvement {1}° (route maritime du camp). » | chenal ouvert dans un champ défensif, dans l'axe des autres navires du camp |
| O | « Eaux ennemies {1} : l'unité {0} mouille un champ offensif de {2} mines, rayon {3} km (le niveau d'escalade {4} le permet). » | minage offensif d'un secteur offensif en mer |
| O | « Minage offensif de {0} différé : il demande le niveau d'escalade {1}, niveau {2} autorisé. » | le niveau d'escalade autorisé est insuffisant ; écrite une fois par secteur |
| O | « L'unité {0} est envoyée neutraliser {2} mine(s) connue(s) à {1} km, sur le passage des navires du camp. » | mines connues à moins de 20 km des navires ou des zones maritimes du camp |
| O | « Un navire a sauté sur une mine : l'unité {0} est envoyée fouiller la zone, à {1} km. » | un navire du camp a heurté une mine dans les 6 dernières heures |
| O | « Unité {0} : zone déminée, fin de la chasse aux mines. » | plus de mine connue dans la zone, ou fouille achevée |
| O | « Le navire {0}, à {1} % de son combustible, se ravitaille à la mer auprès du pétrolier {2} ({3} km) au lieu de rentrer au port. » | navire de surface sous 40 % de combustible, pétrolier ami à moins de 300 km |
| O | « Le pétrolier {0} se tient à {2} km en arrière des navires de la mission {1}. » | un pétrolier libre est affecté à une patrouille navale active |
| O | « L'hélicoptère {0} trempe son sonar sur un cercle de {2} km autour des navires de la mission {1}. » | hélicoptère à sonar trempé libre affecté à une patrouille anti-sous-marine active |
| Ta | « L'hélicoptère {0}, à {1} % de son carburant, cesse ses stations de trempage et rentre. » | carburant sous 30 % |
| O | « L'unité {0} escorte le transport {1} en route ({2} km) : {3}. » | transport ou navire de soutien en route sans son nombre d'escorteurs |
| O | « Unité {0} : transport {1} arrivé ou perdu, fin de l'escorte. » | le transport est arrivé ou a été perdu |

### 7.8.11 Sous-marins : immersion automatique

Ces lignes sont écrites par le **réflexe d'immersion** des équipages, pour les sous-marins de **tous les camps**, le vôtre compris. Une ligne n'est écrite que lorsque la raison change ou que l'immersion varie de plus de 10 m. Le détail des règles est au volume 2 (3.4.5).

| Niv. | Ligne | Ce qui la provoque |
|---|---|---|
| Ta | « Sous-marin {0} : immersion {1} m pour lancer ses missiles. » | sous-marin dans une frappe active avec des missiles à longue portée : immersion de lancement (30 m) |
| Ta | « Sous-marin {0} : immersion profonde {1} m et vitesse silencieuse, {2} menace(s) anti-sous-marine(s) connue(s). » | menace anti-sous-marine connue à portée (plus 20 km) : 80 % de l'immersion opérationnelle, 5 nœuds hors mission |
| Ta | « Sous-marin {0} : immersion périscopique {1} m pour recharger au schnorchel (batterie {2} %). » | batterie d'un sous-marin classique sous 30 % : 15 m jusqu'à 90 % |
| Ta | « Sous-marin {0} : immersion {1} m, sous la couche (thermocline à {2} m), à l'abri des sonars de coque. » | navire de surface ennemi connu à moins de 60 km : 30 m sous la couche |
| Ta | « Sous-marin {0} : immersion {1} m, sous la couche supposée à {2} m (pas de données océaniques). » | même cas sans données océaniques : couche supposée à 50 m |
| Ta | « Sous-marin {0} : immersion {1} m pour se cacher des navires de surface (pas de couche exploitée). » | même cas, données océaniques sans couche : moitié de l'immersion opérationnelle |
| Ta | « Sous-marin {0} : immersion {1} m pour prendre la vacation radio (dernière fenêtre il y a {2} h). » | réseaux actifs, pas de passage au-dessus de 20 m depuis 2 h : 18 m pendant 10 min |
| Ta | « Sous-marin {0} : immersion de patrouille {1} m. » | aucune des raisons précédentes : immersion du scénario ou dernier ordre, sinon 50 m |
| Ta | « Sous-marin {0} : immersion limitée à {1} m par le fond ({2} m). » | l'immersion voulue est coupée par la limite du fond |
| Ta | « Sous-marin {0} : immersion {1} m ordonnée, immersion automatique désactivée pour lui jusqu'à sa remise en service. » | un ordre d'immersion explicite (joueur ou scénario) désactive le réflexe pour ce sous-marin |

### 7.8.12 Artillerie

| Niv. | Ligne | Ce qui la provoque |
|---|---|---|
| Ta | « Appui des unités au contact : la batterie {0} tire sur le contact {1}, à {3} km de l'unité amie {2} (tir à {4} km). » | contact terrestre ennemi à la distance d'appui de la doctrine (3 ou 5 km) d'une unité terrestre amie |
| Ta | « Contre-batterie : la batterie {0} riposte sur l'artillerie ennemie localisée (contact {1}, tir à {2} km). » | contact ennemi identifié comme artillerie ou lance-roquettes |
| O | « Préparation de l'attaque {0} : la batterie {1} tire sur le contact {2} (tir à {3} km, encore {4} min de préparation). » | contact ennemi dans la zone d'une attaque terrestre de l'IA, pendant la fenêtre de préparation |
| O | « Préparation de l'attaque {0} retenue sur le contact {1} : ce tir demande le niveau d'escalade {2}, niveau {3} autorisé. » | tir de préparation retenu par l'escalade ; une fois par cycle opérationnel |
| Ta | « Contre-batterie sur le point de lancement d'un missile balistique (contact {0}, à {1} km) » | alerte avancée d'un lancement balistique localisé par les satellites du camp ; l'unité terrestre libre la plus proche qui l'atteint tire |

### 7.8.13 Espace

| Niv. | Ligne | Ce qui la provoque |
|---|---|---|
| O | « Passage d'un satellite d'observation adverse : {0} unités terrestres s'arrêtent et se taisent (environ {1} min) » | passage imminent d'un satellite d'imagerie ou d'écoute adverse ; unités terrestres sans mission ni contact à moins de 15 km (expert : chaque passage ; vétéran : un sur deux) |
| O | « Fin du passage : {0} unités reprennent leur route et leurs émissions » | fin du passage, ou unité qui reçoit une mission ou un contact |
| O | « {0} demandes de prises de vue aux satellites » | demandes au départ sur les objectifs, puis sur les groupes ennemis non vus depuis près de 6 h (4 demandes en attente au plus) |
| T | « Tir antisatellite ordonné sur le satellite d'observation adverse le plus présent : {0} » | niveau expert, règle d'engagement spatiale « tout » donnée par le scénario, et niveau d'escalade 4 si la géopolitique est active |

### 7.8.14 Géopolitique et cyber

| Niv. | Ligne | Ce qui la provoque |
|---|---|---|
| T | « Demande à l'autorité politique de passer au niveau {0} » | demande d'escalade selon le profil, seulement au contact de l'ennemi et avec une légitimité suffisante (chapitre 4) |
| T | « Communiqué pour soutenir l'opinion » | l'opinion a perdu 10 points depuis le début (vétéran et expert) |
| T | « Démarche diplomatique pour la légitimité et la cohésion » | légitimité à moins de 15 points du seuil, ou cohésion sous 45 |
| T | « Mesure civile pour l'opinion » | opinion sous 35 |
| O | « Opération cyber « {0} » contre le contact {1} » | équipe cyber libre (vétéran : une à la fois ; expert : toutes) : neutralisation d'un radar près de ses zones de frappe, brouillage du commandement, coupure de réseau d'une unité au contact, reconnaissance d'un ennemi non vu depuis une heure, chaque fois au niveau d'escalade permis |
| T | « Posture cyber : {0} » | changement de posture après des intrusions détectées : « Renforcée » après une intrusion dans les 6 h, « Maximale » après deux (expert), « Normale » après 12 h sans intrusion |

### 7.8.15 Logistique des bases

| Niv. | Ligne | Ce qui la provoque |
|---|---|---|
| O | « Ravitaillement de {0} depuis {1} : {2} munitions » | une base du camp IA est tombée sous la moitié de son stock initial d'une munition ; une mission LOG-n de transport part de la base qui peut en céder le plus (au-delà de la moitié de son propre stock initial). Examen toutes les 10 min, un ravitaillement à la fois par base |

### 7.8.16 Frappes et suppressions : départs, retours et fin

Ces lignes suivent chaque avion des frappes et des suppressions des défenses, celles de l'IA comme les vôtres. {0} est le numéro de l'avion, {1} le nom de la mission.

| Niv. | Ligne | Ce qui la provoque |
|---|---|---|
| O | « Aéronef {0} ({1}) : départ vers la zone de frappe, à {2} km. » | l'avion commence son transit ; {2} est la distance au bord de la zone |
| O | « Aéronef {0} ({1}, groupe de coordination) : départ vers la zone de frappe, à {2} km, heure sur l'objectif dans {3} min. » | même départ pour une mission d'un groupe de coordination, avec l'heure commune |
| O | « Aéronef {0} ({1}) : retour, munitions tirées sur ses cibles ({2} restantes, altitude {3} m). » | l'avion n'a plus de munitions contre les domaines visés |
| O | « Aéronef {0} ({1}) : retour, 5 min dans la zone sans tir sur ses cibles ({2} munitions restantes, altitude {3} m). » | rien à tirer depuis 5 min dans la zone : cibles inconnues, hors de la zone ou trop imprécises |
| O | « Aéronef {0} ({1}) : retour hors de la zone, carburant ou rappel ({2} munitions restantes, altitude {3} m). » | seuil de carburant, avion endommagé ou mission annulée avant d'avoir atteint ou après avoir quitté la zone |
| O | « Aéronef {0} ({1}) — départ vers la ligne de largage. » | frappe à distance de sécurité : départ |
| O | « Aéronef {0} ({1}) — ligne de largage atteinte. » | l'avion ouvre sa fenêtre de tir |
| O | « Aéronef {0} ({1}) — largage effectué, retour à la base. » | il a tiré au moins une munition contre les domaines visés |
| O | « Aéronef {0} ({1}) — retour sans largage. » | aucune cible à portée depuis la ligne, ou avion déjà à l'intérieur |
| O | « Mission {0} terminée : au moins un tir sur ses cibles. » | la mission s'achève accomplie |
| O | « Mission {0} échouée : ses avions sont rentrés sans tir sur ses cibles. » | la mission s'achève sans un tir contre ses domaines |
| O | « Mission {0} échouée : tous ses avions sont perdus. » | aucun avion n'est revenu |

:::conseil
Une frappe qui rentre « 5 min dans la zone sans tir » manquait de cibles connues : envoyez une reconnaissance, ou vérifiez que les cibles sont bien dans la zone tracée (une frappe ne tire pas au-delà de son bord).
:::
