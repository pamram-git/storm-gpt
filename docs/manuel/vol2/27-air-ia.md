## 2.7 L'IA dans les airs

### 2.7.1 Principes

Le camp commandé par l'IA obéit à trois règles :

- il ne voit que ce que voit son camp (son image tactique, ses souvenirs, le renseignement initial du scénario) ;
- il donne les mêmes ordres que vous : il crée des missions, y affecte des avions, fixe des liens, des patrouilles, des heures sur l'objectif ; ses ordres suivent son réseau et ses délais ;
- ses avions volent, consomment, esquivent et se ravitaillent selon les mêmes lois que les vôtres. La difficulté ne change que la **qualité** de ses décisions, jamais ses moyens ni ce qu'il voit.

Il raisonne sur trois niveaux :

| Niveau | Rôle dans les airs | Rythme |
|---|---|---|
| Théâtre | choisit l'effort principal parmi les objectifs de la phase | 60 min (recrue), 30 min (vétéran), 15 min (expert), ou aussitôt sur une surprise |
| Opérationnel | traduit le plan en missions aériennes, les répare, les annule | 180 s, 60 s ou 30 s |
| Tactique | les réflexes, tactiques aériennes et la logistique aérienne du moteur (2.5, 2.6), partagés avec vos unités | en continu |

À sa prise de commandement, il passe son camp en **armes libres** (sauf profil prudent) et applique les réglages de logistique aérienne de sa doctrine.

### 2.7.2 Les missions que crée l'IA

À chaque cycle opérationnel, l'IA dresse la liste des missions qu'elle veut, garde celles qui tournent, annule celles qui ne servent plus (une frappe en cours est laissée finir) et remplace celles qui ont échoué ou se sont achevées. Elle nomme ses missions par leur code suivi d'un numéro : CAP, SWEEP, STRIKE, ESCORT, SEAD, RECCE, AEW, AAR, LOG.

:::fiche Missions aériennes de l'IA
**Déclenchement** : cycle opérationnel.
**Ce que fait l'unité** : l'IA veut, dans cet ordre :
1. une **patrouille** au-dessus de son effort principal (zone d'au moins 30 km de rayon) ;
2. si des cibles de surface ou au sol y sont connues : une **suppression** quand la doctrine la demande et qu'une défense aérienne y est connue, une **frappe** (zone agrandie de 20 km), une mission de **lanceurs à longue portée** avec les navires, sous-marins et unités terrestres libres dont les armes portent jusqu'au secteur, et une **escorte** si l'adversaire a des avions ;
3. une **frappe d'appui** (appui aérien rapproché, sans escorte) au-dessus de chaque secteur terrestre où des forces terrestres ennemies sont localisées, dans le secteur ou à 20 km autour, s'il n'a pas déjà sa frappe ;
4. en doctrine OTAN, une **patrouille** au-dessus de chaque zone défendue menacée par air (avion ennemi connu, ou unité ennemie dont les armes portent contre les navires à moins de 300 km de la zone) ;
5. un **guet aérien** en arrière de l'effort principal, s'il dispose d'avions de guet ;
6. des **ravitailleurs**, s'il en dispose (2.7.3) ;
7. une **reconnaissance** d'un avion (zone agrandie de 15 km), renouvelée en continu, au-dessus des secteurs terrestres de l'effort principal et de l'effort secondaire, et des autres secteurs terrestres que ses capteurs ne couvrent pas ; un vol en cours va à son terme ;
8. avec un profil agressif ou opportuniste, une **frappe d'opportunité** de deux avions sur tout navire ennemi vu à moins de 400 km d'un avion d'attaque libre.
Elle choisit les avions les plus proches de la zone selon leur rôle : avion d'attaque s'il porte une arme contre la surface ou le sol, chasseur s'il ne porte que des armes air-air, reconnaissance s'il voit le sol ; ravitailleurs et avions de guet sont réservés à leurs missions. Faute de chasseurs, des avions d'attaque complètent une patrouille. Un hélicoptère d'attaque compte pour les frappes contre le sol avec les armes de sa trousse de tir direct (missiles, roquettes, canon). Elle n'affecte ni un avion à son bingo, ni un drone dont la liaison par satellite est coupée. Les avions qu'elle n'emploie pas rentrent à leur base et y restent 2 h.
**Valeurs** : tailles et altitudes de la doctrine :

| Paramètre | OTAN | Russie |
|---|---|---|
| Patrouille | 2 avions à 9 000 m | 2 avions à 8 000 m |
| Frappe | 4 avions à 6 000 m | 4 avions à 5 000 m |
| Suppression avant la frappe | oui, 2 avions | non |
| Escorte | 2 avions | 2 avions |
| Patrouilles sur les zones défendues | oui | non |
| Frappe après la suppression | 5 min après sa fin | 3 min (si une suppression est prévue) |
| Patrouilles de frappe / seuil de départ | 2 / 2 | 2 / 4 |
| Lanceurs à longue portée dans les frappes | oui | oui |
| Marge de l'heure sur l'objectif | 10 min | 15 min |

**Réglage** : doctrine (`otan`, `russie`), profil et difficulté de l'IA dans le scénario.
**IA** : —
**Journal** : « Mission {0} : {1} unité(s). » ou « Mission {0} : {1} unité(s) pour {2}. » ; « Mission {0} terminée. », « Mission {0} échouée. », « Mission {0} annulée : elle ne sert plus le plan. », « Mission {0} arrêtée. » ; « Mission {0} : patrouilles de {1} avions, départ quand {2} avions sont prêts. » ; « Mission {0} : {1} lanceur(s) à longue portée tirent depuis leur position, avec {2}. » ; « Mission {0} : {1} lanceur(s) à longue portée frappent {2} depuis leur position (aucun avion disponible). »
**Limites** : l'IA ne crée ni balayage ni plan de vol modifié ; elle n'impose pas de configuration d'armement.
:::

:::fiche Plans complets et profils
**Déclenchement** : une frappe est voulue alors que l'adversaire a des avions et que l'escorte manque.
**Ce que fait l'unité** : un commandant prudent ou méthodique attend, pour lancer sa frappe, d'avoir assez de chasseurs libres pour la patrouille et l'escorte (ou que l'escorte existe déjà). Un commandant agressif ou opportuniste frappe sans attendre.
**Valeurs** : chasseurs libres ≥ taille de patrouille + taille d'escorte.
**Réglage** : profil de l'IA dans le scénario.
**IA** : —
**Journal** : aucun propre.
**Limites** : aucune.
:::

:::fiche Brouillage de positionnement et drones
**Déclenchement** : le camp connaît un brouillage du positionnement par satellite au-dessus de la zone d'une mission.
**Ce que fait l'unité** : dans une zone de plein brouillage, l'IA écarte ses drones ; une frappe dont les avions portent des armes guidées par satellite reçoit un avion de plus.
**Valeurs** : un avion supplémentaire.
**Réglage** : automatique.
**IA** : —
**Journal** : « Mission {0} : zone de plein brouillage, un avion de plus (armes guidées par satellite moins précises). » ; « Mission {0} : zone brouillée, drones écartés. »
**Limites** : aucune.
:::

### 2.7.3 Guet aérien, ravitailleurs et leur protection

:::fiche Guet aérien de l'IA
**Déclenchement** : l'IA a un effort principal et des avions de guet (radar portant à 250 km ou plus).
**Ce que fait l'unité** : elle place un hippodrome de 20 km de rayon à 150 km en arrière de la zone de l'effort principal (au-delà de son rayon), vers le barycentre de ses bases, sans dépasser 80 % du chemin, à 9 000 m ; deux avions avec la patrouille continue, un sinon.
**Valeurs** : recul 150 km, altitude 9 000 m (doctrine).
**Réglage** : doctrine.
**IA** : —
**Journal** : « Mission {0} : hippodrome de guet aérien en arrière du secteur {1}, à {2} km de son centre vers les bases. »
**Limites** : l'hippodrome ne tient pas compte des défenses ennemies connues.
:::

:::fiche Planification des ravitailleurs
**Déclenchement** : l'IA dispose de ravitailleurs et ses patrouilles, frappes, suppressions ou escortes voulues manquent de carburant.
**Ce que fait l'unité** :
- **besoin** : pour chaque mission, elle compare le carburant que chaque avion brûlera sur toute la mission à ses réservoirs : aller et retour en croisière (avec 15 % de marge), temps sur zone (1 h de patrouille au débit d'attente ; 15 min de combat à 2,5 fois le débit d'attente pour une frappe, une suppression ou une escorte), réserve de 10 %. Une mission à qui il manque moins de 1 000 kg n'a pas besoin de ravitailleur ;
- **emplacement** : un point de ravitaillement sur la route des bases à la zone, 150 km avant le bord de la zone et au moins à mi-chemin, mais au moins au cinquième du trajet depuis les bases ; les points à moins de 150 km l'un de l'autre partagent un hippodrome (au barycentre pondéré par les besoins) ; un hippodrome à portée d'une défense sol-air connue plus 30 km recule vers les bases par pas de 10 km jusqu'à en sortir ;
- **nombre** : ravitailleurs en station = besoin de l'hippodrome divisé par ce que donne un ravitailleur à pleins réservoirs (moyenne des ravitailleurs du camp), arrondi au-dessus, au moins un ; autant en réserve si l'hippodrome sert une patrouille et que la patrouille continue est demandée ; jamais plus que les ravitailleurs libres.
**Valeurs** :

| Paramètre | Valeur (hypothèses STORM) |
|---|---|
| Temps sur zone d'une patrouille | 1 h |
| Combat d'une frappe | 15 min à 2,5 fois le débit d'attente |
| Besoin minimal | 1 000 kg |
| Point de ravitaillement | 150 km avant le bord de la zone |
| Regroupement | 150 km |
| Marge sur les défenses sol-air | 30 km, recul par pas de 10 km |
| Altitude de l'hippodrome | 8 000 m (doctrine) |
| Rayon de l'hippodrome | 20 km |

**Réglage** : doctrine (`tanker_planning`, `air_refuel`, `tanker_alt`). Sans planification, l'IA place un hippodrome pour chaque patrouille à plus de 300 km de ses bases.
**IA** : —
**Journal** : « Mission {0} : il manque {3} kg de carburant aux {1} mission(s) de {2} sur toute leur durée ({4} avions ; jusqu'à {5} kg consommés chacun pour {6} kg de réservoirs) ; {7} ravitailleur(s) en station ({8} kg à donner chacun), {9} avec la relève ; hippodrome à {10} km des bases. » ; « Mission {0} : {1} ravitailleur(s) voulu(s), {2} libre(s). » ; « Mission {0} : hippodrome reculé de {1} km vers les bases, hors de portée d'une défense aérienne connue ({2} km). » ; sans planification : « Mission {0} : une patrouille à {1} km des bases (au-delà de {2} km) reçoit un hippodrome de ravitaillement à {3} km des bases. »
**Limites** : un seul ravitaillement par avion et par sortie est prévu ; tous les receveurs sont compatibles avec tous les ravitailleurs.
:::

:::fiche Protection des ravitailleurs
**Déclenchement** : un avion ennemi connu à moins de 250 km d'un hippodrome de ravitaillement.
**Ce que fait l'unité** : si une patrouille dont la zone s'étend à moins de 100 km du centre de l'hippodrome le couvre (voulue ou en cours), l'IA s'en contente ; sinon elle demande une patrouille de deux chasseurs au-dessus de l'hippodrome (zone de 30 km, altitude de patrouille).
**Valeurs** : menace 250 km ; couverture 100 km ; patrouille de protection de 2 avions.
**Réglage** : doctrine (`tanker_protect`, `tanker_escort_size`).
**IA** : —
**Journal** : « Mission {0} : avion ennemi à {1} km de l'hippodrome ; couvert par la patrouille de {2}. » ; « Mission {0} : avion ennemi à {1} km de l'hippodrome et aucune patrouille ne le couvre ; une patrouille est demandée au-dessus. » ; « Mission {0} : patrouille au-dessus de l'hippodrome de ravitaillement de {1} (avion ennemi à {2} km). »
**Limites** : la patrouille de protection passe après les autres patrouilles dans l'attribution des chasseurs.
:::

### 2.7.4 Coordination et difficulté

:::fiche Paquets de l'IA
**Déclenchement** : l'IA crée dans un même cycle une suppression, une frappe, des lanceurs et une escorte pour un secteur.
**Ce que fait l'unité** : au niveau vétéran ou expert, elle enchaîne la frappe après la suppression (annulée avec elle), fait attendre l'escorte avec sa frappe, réunit le tout dans un groupe de coordination « ia:<secteur> » et, si le paquet comporte des lanceurs, lui fixe une heure sur l'objectif. Au niveau recrue, elle lance chaque mission de son côté, sans groupe, sans heure commune, sans seuil de départ, et la frappe part sans attendre la suppression.
**Valeurs** : heure sur l'objectif = transit de l'avion le plus éloigné (plus 60 s s'il est au sol) + marge de la doctrine.
**Réglage** : difficulté de l'IA.
**IA** : —
**Journal** : « Groupe {0} : heure sur l'objectif dans {1} min (avion le plus loin à {2} min, marge {3} min). » ; au niveau recrue : « Secteur {0} : missions {1} lancées chacune de son côté, sans groupe de coordination ni heure commune sur l'objectif (niveau recrue). » et « Mission {0} : partie sans attendre la fin de la suppression {1} (niveau recrue). » ; liens : « Mission {0} annulée avec {1} (annulation liée). », « Mission {0} annulée : son déclencheur ne peut plus partir. »
**Limites** : aucune.
:::

:::fiche Niveaux de difficulté
**Déclenchement** : réglage du scénario.
**Ce que fait l'unité** : la difficulté règle la vitesse et la finesse des décisions :

| Paramètre | Recrue | Vétéran | Expert |
|---|---|---|---|
| Délai moyen avant qu'un nouveau contact entre dans la situation | 90 s | 30 s | 5 s |
| Cycle opérationnel | 180 s | 60 s | 30 s |
| Réaction moyenne totale | environ 3 min | environ 1 min | environ 20 s |
| Réexamen du plan sur une surprise, au plus tous les | 15 min | 5 min | 2 min |
| Plans comparés au niveau théâtre | 2 | 4 | tous |
| Mémoire des contacts perdus | 30 min | 6 h | 6 h |
| Paquets coordonnés (groupes, heure commune, enchaînements, seuils) | non | oui | oui |

Chaque délai de prise en compte est tiré entre la moitié et une fois et demie de la moyenne.
**Valeurs** : voir tableau.
**Réglage** : scénario (`recrue`, `veteran`, `expert`).
**IA** : —
**Journal** : « {0} nouveau(x) contact(s) pris en compte dans la situation (délai de réaction moyen {1} s, niveau {2}). »
**Limites** : la difficulté ne change ni les avions, ni les capteurs, ni les tactiques des équipages.
:::

### 2.7.5 Doctrines et logistique aérienne

À sa première décision, l'IA règle les options de son camp selon sa doctrine. Les deux doctrines actuelles gardent les quatre tactiques aériennes actives et demandent la configuration automatique, la patrouille continue, le ravitaillement en vol et la relève par la base. Comme le moteur laisse inactives par défaut la patrouille continue et la relève par la base, le journal indique au début de la simulation :

- « Doctrine du camp : logistique aérienne « patrouilles continues » activée. »
- « Doctrine du camp : logistique aérienne « relève par les aéronefs de la base » activée. »

Une doctrine qui couperait une tactique l'écrirait : « Doctrine du camp : comportement aérien « {0} » désactivé. »

L'IA réapprovisionne aussi ses bases par avion de transport (2.3.2, fiche Transport).

### 2.7.6 Lire le journal des décisions

La fenêtre **Décisions de l'IA** (menu Fenêtres) ne montre rien en conduite normale : « Les intentions de l'IA ne se voient qu'en mode Ares (menu Affichage), puis au débriefing. » En mode Ares, elle affiche les 80 dernières décisions de tous les camps, horodatées, avec leur niveau (théâtre, opérationnel, tactique) :

- **théâtre** : prise de commandement (« Prise de commandement : {0} unités ; doctrine {1}, profil {2}, difficulté {3}. »), effort principal et ses changements ;
- **opérationnel** : création, fin et réparation des missions, liens, groupes, heures sur l'objectif, ravitailleurs, et les décisions de logistique aérienne (configurations, relèves, ravitaillements) — y compris celles de **vos** escadrons ;
- **opérationnel** encore : le départ de chaque avion de frappe ou de suppression, son retour avec sa cause, et la fin de la mission, accomplie ou échouée (volume 3, 7.8.16) ;
- **tactique** : tactiques aériennes (crank, notch, silence, profils), brouillage d'accompagnement des escortes, là encore pour tous les camps.

:::conseil
Pour comprendre une simulation perdue, ouvrez le débriefing : toutes les décisions y sont, dans l'ordre. Une suite « Mission STRIKE-… : 4 unité(s) » suivie de « Mission … enchaînée après la suppression … » puis « Groupe ia:… : heure sur l'objectif dans 34 min » vous dit exactement quand le raid adverse a été décidé et quand il devait frapper. Le mode Ares en cours de simulation révèle tout : réservez-le à l'apprentissage.
:::

:::attention
Le mode Ares montre la vérité de toutes les unités et les intentions de l'adversaire. En partie sérieuse, lisez plutôt l'état de vos propres avions dans la fiche d'unité (ligne « Logistique aérienne ») et la fenêtre Raisonnement de l'unité.
:::
