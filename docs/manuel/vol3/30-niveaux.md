# 3. Les trois niveaux

## 3.1 Vue d'ensemble

Le commandant de l'IA décompose son travail comme un état-major : un niveau **théâtre** qui choisit où porter l'effort, un niveau **opérationnel** qui traduit ce choix en missions, un niveau **tactique** qui réagit dans la seconde. Les trois lisent la même carte de situation (chapitre 2) ; chacun a son rythme.

| Niveau | Entrée | Sortie | Rythme |
|---|---|---|---|
| Théâtre | secteurs de la phase, forces estimées, profil | effort principal, effort secondaire | 60 / 30 / 15 min (recrue / vétéran / expert), à chaque changement de phase, et sur surprise |
| Opérationnel | plan de théâtre, unités libres, doctrine | missions voulues ; missions créées, gardées, réparées, annulées ; enchaînements, groupes, heures sur l'objectif | 180 / 60 / 30 s, et aussitôt après chaque décision de théâtre |
| Tactique | image du camp, unités, missions en cours | réflexes du moteur (pour tous les camps) ; réflexes du commandant (brouilleurs, artillerie, contre-batterie, discrétion) | chaque seconde |

Au cours d'une même réflexion, l'ordre est fixe :

1. mise à jour de la carte de situation ;
2. **tâches navales** (une fois par minute) : les unités qui en reçoivent une sont mises à part ;
3. **théâtre**, s'il est dû ;
4. **opérationnel**, s'il est dû ;
5. brouilleurs de positionnement et de liaisons satellite, contre-batterie sur alerte avancée, artillerie ;
6. espace (discrétion, prises de vue, tir antisatellite) ;
7. géopolitique et cyber.

## 3.2 Le niveau théâtre

### 3.2.1 Les secteurs

Le niveau théâtre ne voit pas des unités mais des **secteurs** : les objectifs du camp pour la phase en cours, avec leur zone, leur valeur, leur caractère offensif ou défensif et les milieux qu'ils concernent (chapitre 2, 2.8). Il ne regarde jamais les phases futures. Quand la phase change, il replanifie aussitôt. Quand la phase n'a plus aucun secteur, il le note (« Plus d'objectif dans cette phase : les forces restent sur place. ») et n'a plus d'effort principal.

### 3.2.2 La note d'un secteur

:::fiche Notation des secteurs
**Déclenchement** : cycle de théâtre, changement de phase ou surprise.
**Ce que fait l'IA** : elle mesure, dans la zone du secteur agrandie de 20 km, les forces amies et ennemies estimées (chapitre 2, 2.7), puis calcule une note :
- secteur **offensif** (prendre, détruire, neutraliser) : valeur × poids offensif × (1 + forces amies) / (1 + forces ennemies) ;
- secteur **défensif** (tenir, interdire, protéger) : valeur × (forces ennemies + 0,5) / (forces amies + 1) / poids offensif.
Elle ne note que les premiers secteurs de la phase, dans l'ordre du scénario : 2 pour une recrue, 4 pour un vétéran, tous pour un expert.
**Valeurs** : poids offensif 1,4 (agressif), 0,7 (prudent), 1,0 (méthodique), 1,1 (opportuniste) ; marge de 20 km (hypothèses STORM).
**Réglage** : scénario (objectifs, valeurs, ordre, phases) ; profil et difficulté de l'IA.
**IA** : c'est le comportement de l'IA.
**Journal** : la note apparaît dans les changements d'effort (« note {4} contre {5} »).
**Limites** : la note ne regarde ni la distance des forces au secteur, ni la logistique, ni le terrain.
:::

Les deux formules traduisent deux logiques opposées :

- un objectif **offensif** attire l'effort quand on y est fort et que l'ennemi y est faible : le commandant attaque là où il a l'avantage ;
- un objectif **défensif** attire l'effort quand l'ennemi y est fort et qu'on y est faible : le commandant renforce ce qui est menacé.

Exemple : deux secteurs de valeur 10. « Port » est à tenir ; l'ennemi y est estimé à 3,5 (un navire non identifié), le camp à 1. « Colline » est à prendre ; le camp y a 2 (quatre véhicules), l'ennemi 0,5. Pour un commandant méthodique (poids 1,0), Port vaut 10 × 4 / 2 = 20, Colline vaut 10 × 3 / 1,5 = 20 : égalité, départagée par le numéro d'objectif. Pour un commandant agressif (poids 1,4), Port tombe à 14,3 et Colline monte à 28 : il attaque. Pour un prudent (poids 0,7), Port monte à 28,6 et Colline tombe à 14 : il défend.

### 3.2.3 Effort principal, effort secondaire

Le secteur le mieux noté devient l'**effort principal** ; le suivant, l'**effort secondaire**. L'effort principal commande tout le niveau opérationnel : c'est là que vont les formations de manœuvre, la patrouille aérienne de l'effort, les frappes, les lanceurs à longue portée, l'escorte, le guet aérien.

L'effort secondaire est désigné et conservé dans le plan. Il oriente la **reconnaissance** : les secteurs terrestres de l'effort principal et de l'effort secondaire ont toujours leur avion de reconnaissance, les autres seulement quand les capteurs du camp ne les couvrent pas (2.9). Les autres secteurs que l'effort principal reçoivent sinon leurs missions permanentes (garnisons, patrouilles au-dessus des zones défendues, patrouilles navales, champs de mines).

### 3.2.4 La réserve

Le plan de théâtre garde une part des forces de manœuvre en **réserve**. La part vient de la doctrine (20 % OTAN, 30 % Russie), multipliée selon le profil (×0,4 agressif, ×1,5 prudent), plafonnée à 60 %. Elle s'applique au niveau opérationnel (3.3.3) : ce sont les formations de manœuvre les plus éloignées de l'effort principal. Avec la manœuvre de la doctrine (`maneuver_reserve`, les deux doctrines livrées), elle attend derrière l'effort et s'engage une fois, raison écrite au journal : pour colmater une zone défendue (ennemi dans la zone, ennemi plus fort que les forces du camp à moins de 5 km de son bord, garnison réduite de moitié ou en repli), sinon pour exploiter un succès (volume 2, 4.6.5).

### 3.2.5 L'inertie

Un commandant qui changerait d'effort à chaque variation de ses estimations ferait des allers-retours inutiles. Le plan en cours est donc **conservé** tant qu'un autre secteur ne le dépasse pas nettement : le nouveau meilleur secteur doit avoir une note supérieure à celle de l'effort en cours multipliée par (1 + inertie).

| Profil | Inertie | Le nouvel effort doit faire mieux de… |
|---|---|---|
| Agressif | 0,25 | 25 % |
| Prudent | 0,5 | 50 % |
| Méthodique | 0,1 | 10 % |
| Opportuniste | 0,15 | 15 % |

Chaque revue du plan est écrite au journal, y compris quand l'effort ne change pas : « Effort maintenu sur {0}. » (ou, sur une surprise, « Effort maintenu sur {0} (surprise : l'ennemi se renforce à {1}). »). Quand l'inertie retient le plan, le journal l'écrit : « Effort maintenu sur {0} malgré {1} (note {2} contre {3}, inertie du profil). » L'inertie ne joue qu'à l'intérieur d'une même phase et seulement si l'effort en cours fait partie des secteurs comparés.

### 3.2.6 La replanification sur surprise

:::fiche Surprise
**Déclenchement** : à chaque réflexion, le commandant compare, pour chaque secteur, les forces ennemies estimées maintenant et celles qu'il estimait quand il a fait son plan. Il y a **surprise** quand elles ont gagné au moins 1 **et** au moins la moitié de leur valeur d'alors (comptée au moins 0,5).
**Ce que fait l'IA** : elle rouvre aussitôt le plan de théâtre, sans attendre son cycle, puis lance un cycle opérationnel. Elle ne le fait pas plus souvent que le délai minimal de sa difficulté depuis la dernière décision de théâtre ; une surprise survenue avant reste en attente jusqu'à ce délai (si elle dure).
**Valeurs** :

| Difficulté | Délai minimal entre deux réexamens sur surprise | Cycle normal de théâtre |
|---|---|---|
| Recrue | 15 min | 60 min |
| Vétéran | 5 min | 30 min |
| Expert | 2 min | 15 min |

Seuils : +1 et +50 % (hypothèses STORM).
**Réglage** : difficulté.
**IA** : c'est le comportement de l'IA.
**Journal** : quand l'effort change ou est désigné : « Changement d'effort : {0} → {1} (surprise : l'ennemi se renforce à {6}). … » ou « Effort principal : {0} (surprise : l'ennemi se renforce à {4}) … ».
**Limites** : une surprise qui ne change pas l'effort ne laisse pas de trace au journal. Le seuil porte sur la puissance estimée (2.7) : un seul navire non identifié (3,5) qui apparaît dans un secteur vide est une surprise ; un véhicule terrestre de plus (0,5) dans un secteur qui en comptait déjà quatre (2) n'en est pas une.
:::

La surprise est le mécanisme qui rend l'IA réactive sans script : si vous portez soudain vos forces sur un secteur défensif de l'adversaire, ses forces estimées y bondissent, la note du secteur aussi, et l'effort principal s'y déplace, entraînant formations de manœuvre, patrouilles et frappes.

## 3.3 Le niveau opérationnel

### 3.3.1 Le principe : une liste de missions voulues

À chaque cycle opérationnel, le commandant ne « modifie » pas ses missions : il dresse la **liste complète des missions qu'il veut** compte tenu du plan et de la situation, chacune désignée par une clé (la nature de la mission et le secteur, la formation ou le contact qu'elle concerne). Puis il **rapproche** cette liste de ce qui existe (3.3.4). Une mission qui reste voulue continue ; une mission qui ne l'est plus est annulée ; une mission voulue qui n'existe pas, ou plus, est créée.

Cette façon de faire rend le niveau opérationnel robuste : une mission perdue, détruite ou terminée est naturellement remplacée tant qu'elle reste utile, sans que le commandant ait besoin de « se souvenir » qu'il fallait la refaire.

### 3.3.2 Les méthodes de la doctrine

Chaque type de secteur se traduit en missions par des **méthodes** que la doctrine paramètre. Voici la liste, dans l'ordre où le commandant affecte ses unités : une mission placée plus haut sert ses unités en premier.

| Ordre | Mission voulue | Condition | Taille | Détail |
|---|---|---|---|---|
| 1 | **Défense** (ou **freinage**) par chaque garnison | formation qui se trouvait dans un secteur défensif terrestre à la prise de commandement | la formation | volume 2, 4.6.3 et 4.6.4 |
| 2 | **Attaque** ou **défense** de l'effort principal par chaque formation de manœuvre engagée | effort principal terrestre ; attaque si le rapport de forces le permet | la formation | volume 2, 4.6.5 |
| 3 | **Patrouille aérienne** au-dessus de l'effort principal | toujours | doctrine (2 avions) | volume 2, 2.7.2 |
| 4 | **Suppression des défenses** | cibles connues dans l'effort, doctrine qui le demande, une défense aérienne connue ou supposée (pas un avion) atteignant le centre du secteur à 5 km au moins | doctrine (2) | idem |
| 5 | **Frappe** | cibles de surface ou au sol connues dans l'effort (zone agrandie de 20 km) | doctrine (4) | idem |
| 6 | **Lanceurs à longue portée** | navires, sous-marins, unités terrestres libres dont les armes portent jusqu'à l'effort | 4 au plus, les plus proches | idem |
| 7 | **Escorte** | une frappe existe et l'adversaire a des avions connus | doctrine (2) | idem |
| 8 | **Patrouille aérienne** au-dessus de chaque autre zone défendue | doctrine OTAN ; avion ennemi connu, ou ennemi armé contre les navires à moins de 300 km | doctrine (2) | idem |
| 9 | **Guet aérien** en arrière de l'effort | avions de guet disponibles | 2 avec la patrouille continue, 1 sinon | volume 2, 2.7.3 |
| 10 | **Ravitailleurs** (et patrouille de protection) | ravitailleurs disponibles, missions à court de carburant | selon le besoin | idem |
| 11 | **Reconnaissance** de chaque secteur terrestre | toujours | 1 avion | volume 2, 2.7.2 |
| 12 | **Patrouille navale** (surface ou anti-sous-marine) de chaque secteur défensif maritime | toujours | 2 navires | volume 2, 3.7 |
| 13 | **Frappe d'opportunité** sur chaque navire ennemi vu | profil agressif ou opportuniste, avion d'attaque libre à moins de 400 km | 2 avions | volume 2, 2.7.2 |

En résumé, les méthodes par type d'objectif :

| Objectif | Ce que le commandant en fait |
|---|---|
| Tenir | garnison en défense (et freinage russe) ; s'il est l'effort principal, formations de manœuvre en défense, patrouille aérienne, frappes sur l'ennemi connu dans la zone ; reconnaissance ; patrouille aérienne OTAN s'il est menacé par air |
| Prendre | s'il est l'effort principal : attaque des formations de manœuvre quand le rapport de forces le permet, frappes, suppression, lanceurs, escorte ; reconnaissance |
| Interdire (mer) | patrouille de surface, ou anti-sous-marine si l'objectif vise les sous-marins ; champ de mines défensif avec chenal ; patrouille aérienne OTAN si menacé |
| Détruire | s'il est l'effort principal : frappes, suppression, lanceurs, escorte (contre la surface si la zone est en mer, contre le sol si elle est à terre, les deux si la carte du camp ne le dit pas) ; minage offensif s'il est en mer et que l'escalade le permet ; reconnaissance s'il est à terre |
| Protéger | comme une zone défendue mobile autour des unités protégées, dans leurs seuls milieux : patrouille navale pour des navires, reconnaissance et défense pour des unités terrestres, patrouille aérienne OTAN |

### 3.3.3 Le choix des unités

Le commandant ne dispose que de ses unités **libres** :

- vivantes ;
- qui ne sont pas dans une mission écrite par le scénario ;
- qui ne sont pas déjà dans une de ses missions en cours ou en attente ;
- qui ne sont pas réservées à une tâche navale.

Au sol, il n'emploie que des **formations entières** dont aucun véhicule n'est dans une mission du scénario (même une mission qu'il ne recevra qu'après son délai `delay_min`) ni dans une tâche navale ; une unité terrestre rattachée à aucune formation compte comme une formation à elle seule, sauf une unité fixe ou d'appui (artillerie, lanceurs, défense aérienne). Il les classe une fois pour toutes, au premier cycle, en garnisons et formations de manœuvre. Parmi les formations de manœuvre, triées par distance à l'effort principal, il garde en réserve les plus éloignées : leur nombre est la part de réserve multipliée par le nombre de formations de manœuvre, arrondie, et au moins une si la part atteint 20 % (pas de réserve avec une seule formation de manœuvre).

En l'air et en mer, il choisit, pour chaque mission, **les unités du bon rôle les plus proches de la zone** :

| Rôle | Unités | Missions |
|---|---|---|
| Avion d'attaque | avion portant une arme contre la surface ou le sol | frappe, suppression, frappe d'opportunité ; patrouille faute de chasseurs |
| Chasseur | avion ne portant que des armes air-air | patrouille, escorte, protection des ravitailleurs |
| Reconnaissance | avion sans arme qui voit le sol | reconnaissance |
| Ravitailleur, avion de guet | réservés à leurs missions | ravitaillement, guet aérien |
| Navire | navire ou sous-marin armé | patrouille navale, lanceur à longue portée |
| Autre | navires de transport et pétroliers | jamais dans les patrouilles : réservés aux tâches navales |

Il écarte en outre les unités qui rentrent à leur base, les drones dont la liaison satellite est coupée, et les drones dépendant du positionnement par satellite au-dessus d'une zone de plein brouillage connue ; une frappe dont les avions portent des armes guidées par satellite au-dessus d'une zone brouillée reçoit un avion de plus (volume 2, 2.7.2 et 7.6.6). Les égalités de distance sont départagées par le numéro d'unité.

Une mission qui ne trouve **aucune** unité n'est pas créée ; elle sera retentée au cycle suivant. Une mission qui en trouve moins que voulu est créée avec ce qu'il y a.

### 3.3.4 Le rapprochement et la réparation des missions

:::fiche Réparation des missions
**Déclenchement** : cycle opérationnel.
**Ce que fait l'IA** : elle compare la liste des missions voulues à ses missions existantes :
1. **Mission qui n'est plus voulue** : annulée, ses unités libérées. Exception : une frappe, une suppression, une escorte, une frappe d'opportunité ou une mission de lanceurs **en cours** est laissée finir (elle s'achève d'elle-même quand elle ne trouve plus rien), de même qu'un paquet en attente de sa suppression.
2. **Mission voulue et en cours** (ou en attente d'un déclencheur qui peut encore partir) : gardée. Si des pertes ont fait tomber le nombre d'avions sous le seuil de départ, le seuil est abaissé au nombre d'avions restants.
3. **Mission voulue qui a échoué, s'est achevée ou a été arrêtée** : remplacée par une nouvelle, avec de nouvelles unités libres.
4. **Mission en attente dont le déclencheur ne peut plus partir** (sa suppression a été annulée ou a échoué) : annulée, puis remplacée si elle reste voulue.
5. **Mission voulue qui n'existe pas** : créée.
Les reconnaissances, renouvelées en continu, ne sont écrites au journal qu'à leur première création.
**Valeurs** : sans objet.
**Réglage** : automatique.
**IA** : c'est le comportement de l'IA.
**Journal** : « Mission {0} : {1} unité(s) pour {2}. » ; « Mission {0} échouée. » ; « Mission {0} terminée. » ; « Mission {0} arrêtée. » ; « Mission {0} annulée : elle ne sert plus le plan. » ; « Mission {0} annulée avec {1} (annulation liée). » ; « Mission {0} annulée : son déclencheur ne peut plus partir. » ; « Mission {0} : seuil de départ ramené à {1} avions (pertes en attente). »
**Limites** : une mission remplacée repart de zéro : nouvelles unités, nouveau plan de vol, nouveau numéro. Le commandant ne tire pas de leçon d'un échec : si les conditions restent les mêmes, il refait la même mission.
:::

Les missions de l'IA portent le code de leur nature suivi d'un numéro : CAP, STRIKE, SEAD, ESCORT, RECCE, AEW, AAR pour l'air, SUW et ASW pour les patrouilles navales, ATK, DEF et DELAY au sol.

### 3.3.5 Enchaînements et coordination

Une frappe moderne est un paquet : suppression des défenses, frappe, escorte, missiles tirés à distance. Le commandant les lie dans le même cycle, selon sa doctrine et sa difficulté :

| Lien | Vétéran, expert | Recrue |
|---|---|---|
| La frappe part quelques minutes après la **fin** de la suppression, et est annulée avec elle | oui (5 min OTAN, 3 min Russie) | non : la frappe part tout de suite, à côté de la suppression |
| L'escorte attend le départ de sa frappe, et est annulée avec elle | oui | non |
| Les lanceurs à longue portée suivent l'enchaînement de la frappe | oui | sans objet (la frappe n'est pas enchaînée) |
| Suppression, frappe, lanceurs et escorte forment un **groupe de coordination** « ia:<secteur> » | oui | non |
| Un paquet avec lanceurs reçoit une **heure sur l'objectif** commune | oui : transit de l'avion le plus éloigné (plus le décollage s'il est au sol) + marge de la doctrine (10 min OTAN, 15 min Russie) | non |
| Les avions partent par **patrouilles** et attendent un **seuil de départ** | oui : patrouilles de 2, départ à 2 (OTAN) ou 4 (Russie) avions prêts | patrouilles de 2, sans seuil : chaque avion part dès qu'il est prêt |

Le détail de ces mécanismes est au volume 2, 2.3 et 2.7.4. L'essentiel, pour comprendre l'IA, est que la coordination est une **compétence** : la doctrine dit comment coordonner, la difficulté dit si le commandant y parvient.

### 3.3.6 Les plans complets

Le profil décide si une frappe attend d'être complète. Un commandant **prudent** ou **méthodique** ne lance sa frappe que si son escorte peut voler : il lui faut, quand l'adversaire a des avions connus, assez de chasseurs libres pour la patrouille et l'escorte, ou une escorte déjà en place. Un commandant **agressif** ou **opportuniste** frappe sans attendre (volume 2, 2.7.2, fiche « Plans complets et profils »).

### 3.3.7 La logistique

Le commandant s'occupe de la logistique comme un état-major, par des réglages et des missions :

- **logistique aérienne** : à la prise de commandement, il règle les options de son camp selon sa doctrine : configuration d'armement automatique, patrouilles continues, ravitaillement en vol, relève par les avions de la base (volume 2, 2.6) ; ensuite, ce sont les escadrons qui gèrent relèves et ravitaillements, par les mêmes mécanismes que les vôtres ;
- **ravitailleurs et guet aérien** : il calcule le carburant qui manque à ses patrouilles et frappes, place ses hippodromes hors des défenses connues et les fait protéger (volume 2, 2.7.3) ;
- **réapprovisionnement des bases** : toutes les 10 min, pour chaque base dont le stock d'une munition est tombé sous la moitié de sa dotation initiale, un avion de transport libre va chercher le complément dans la base qui en a le plus en surplus (volume 2, 2.3.2) ;
- **avions désœuvrés** : un avion libre sans mission rentre à sa base et y reste 2 h, plutôt que de voler jusqu'à la panne sèche ; les hélicoptères à sonar trempé restent disponibles quand un secteur vise les sous-marins ;
- **mer** : ravitaillement à la mer, pétroliers en station derrière les patrouilles, escorte des transports (3.3.8).

### 3.3.8 Les tâches navales

Une fois par minute, **avant** les missions, le commandant passe en revue ses moyens navals et leur confie des **tâches** : mouiller un champ de mines, chasser des mines, se ravitailler à la mer, tenir une station de pétrolier, tremper un sonar, escorter un transport. Une unité qui reçoit une tâche quitte d'abord la mission de l'IA où elle se trouvait, puis reste à l'écart des missions tant que la tâche dure. Chaque tâche est activable par la doctrine ; ni le profil ni la difficulté ne les modifient (volume 2, 3.7).

## 3.4 Le niveau tactique

### 3.4.1 Les réflexes d'équipage, identiques pour tous

L'essentiel du niveau tactique n'appartient pas à l'IA : ce sont les **réflexes du moteur**, appliqués de la même façon à vos unités et aux siennes, avec les mêmes réglages et le même journal. La difficulté de l'IA ne les change pas.

| Réflexe | Volume 2 |
|---|---|
| Esquive des missiles et leurres | 2.5.2 |
| Tir puis dégagement, mise en faisceau, émissions selon la menace, profils d'attaque | 2.5.4 à 2.5.8 |
| Conduite des missions : patrouille, frappe, escorte, reconnaissance, attaque et défense terrestres | 2.3, 4.2 |
| Patrouilles continues, relèves, ravitaillement en vol, réarmement | 2.6 |
| Engagement automatique selon les règles d'engagement, défense de zone, défense contre les munitions | 6 |
| Tir direct au sol, fumigènes par réflexe | 4.3 |
| Immersion automatique des sous-marins | 3.4.5 |
| Plafonnement des tirs sous le niveau d'escalade autorisé | 9.0.4 |

Seule différence : sous géopolitique active, le moteur plafonne **tous** les tirs du camp de l'IA, y compris ceux qui seraient des ordres explicites chez vous, si bien qu'elle ne commet jamais de dépassement.

### 3.4.2 Les réflexes du commandant

Quelques décisions du commandant sont prises **chaque seconde**, hors des cycles, parce qu'elles ne souffrent pas d'attendre :

| Décision | Règle résumée | Volume 2 |
|---|---|---|
| Brouilleurs de positionnement | allumés tant qu'un contact ennemi est connu à moins de 1,5 fois leur rayon, éteints sinon ; éteints si ses propres drones ou frappes opèrent dans le rayon, sauf menace aérienne | 7.6.5 |
| Brouilleurs de liaisons satellite | même règle ; jamais sous le niveau d'escalade 2 | 7.6.5 |
| Contre-batterie sur alerte avancée | le point de lancement d'un missile balistique localisé par ses satellites est pris à partie par l'unité terrestre la plus proche qui peut l'atteindre | 7.6.7 |
| Artillerie | appui des unités au contact, puis contre-batterie sur l'artillerie identifiée, puis préparation des attaques | 4.6.6 |
| Discrétion aux passages | ses unités terrestres sans mission ni contact s'arrêtent et se taisent pendant le passage d'un satellite adverse (selon la difficulté) | 7.6.2 |

Ces décisions lisent la même carte, avec le même délai de réaction : une batterie de l'IA ne tire pas sur un contact que son commandant n'a pas encore « pris en compte ».

## 3.5 Cycles et rythmes

| Activité | Rythme | Recrue | Vétéran | Expert |
|---|---|---|---|---|
| Lecture de l'image, mise à jour de la carte | chaque seconde | oui | oui | oui |
| Plan de théâtre | cycle | 60 min | 30 min | 15 min |
| Réexamen sur surprise | au plus tous les | 15 min | 5 min | 2 min |
| Missions | cycle | 180 s | 60 s | 30 s |
| Tâches navales | chaque minute | oui | oui | oui |
| Brouilleurs, artillerie, contre-batterie | chaque seconde | oui | oui | oui |
| Discrétion aux passages de satellites | à chaque passage | jamais | un sur deux | chaque |
| Prises de vue | au début, puis chaque minute | oui | oui | oui |
| Tir antisatellite | chaque minute | non | non | oui |
| Réapprovisionnement des bases | toutes les 10 min | oui | oui | oui |
| Demande d'escalade | toutes les 3 min (selon le profil) | oui | oui | oui |
| Décisions géopolitiques | toutes les 10 min | non | oui | oui |
| Opérations cyber | toutes les 5 min | non | une à la fois | toutes équipes |
| Posture cyber | toutes les 5 min | oui | oui | oui (maximale possible) |

Deux enchaînements sont automatiques : chaque décision de théâtre est suivie, dans la même seconde, d'un cycle opérationnel ; chaque changement de phase provoque une décision de théâtre.

:::conseil
Le temps de réaction réel du commandant est la somme du délai de réaction (le contact doit entrer dans sa situation) et de l'attente du cycle suivant. En moyenne, environ 3 min pour une recrue, 1 min pour un vétéran, 20 s pour un expert, auxquelles s'ajoutent les délais de transmission de ses ordres. Contre une recrue, une attaque menée en moins de trois minutes peut être terminée avant que son état-major ait réagi ; ses équipages, eux, se défendront dès la première seconde.
:::
