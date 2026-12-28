## 2.2 Bases aériennes et ponts d'envol

### 2.2.1 La base de rattachement

Chaque aéronef a une **base de rattachement** : une base aérienne fixée par le scénario, ou le pont d'un navire. C'est là qu'il rentre à son bingo, qu'il se ravitaille et se réarme. Tout ce qui sert une base (pistes, réservoirs, abris, hangars, dépôts de munitions, stock) est compté dans un rayon de **3 km** autour de son point de référence.

:::fiche Remise en œuvre
**Déclenchement** : un avion se pose à sa base.
**Ce que fait l'unité** : il reste au sol le temps de sa remise en œuvre (ravitaillement, réarmement, contrôles), puis redécolle avec les pleins pour reprendre sa patrouille, son transit ou sa mission. Un avion d'une base terrestre qui n'a rien à voler (ni mission, ni patrouille, ni transit) reste au sol.
**Valeurs** :

| Grandeur | Valeur |
|---|---|
| Durée de remise en œuvre | 45 min (hypothèse STORM) |
| Décollage | l'avion apparaît 300 m au-dessus de sa base, à sa vitesse d'attente, réservoirs pleins |
| Avion au sol affecté à une mission | prêt dans 10 min au plus (alerte) |

**Réglage** : automatique. L'affectation d'un avion au sol à une mission raccourcit son attente à 10 min au plus. Ordres **Rester au sol** et **Décoller** du menu radial d'un aéronef (volume 1, 6.3).
**IA** : identique ; l'IA retient au sol pendant 2 h les avions qu'elle n'emploie pas plutôt que de les laisser décoller.
**Journal** : tâche « au sol · départ dans {0} min » ; Raisonnement de l'unité : « Au sol, ravitaillement : repart dans {0} min. »
**Limites** : la durée est la même pour tous les types, du chasseur au ravitailleur.
:::

:::attention
Un avion d'une base terrestre qui n'a ni mission, ni patrouille, ni transit reste au sol après sa remise en œuvre. Pour le faire voler sans mission, donnez-lui l'ordre **Décoller** : il part après sa remise en œuvre, si une piste de la base est en service, puis tourne au-dessus de sa base. Un ordre « Aller à » donné à un avion au sol devient son transit, volé après sa remise en œuvre. L'ordre **Rester au sol** retire l'avion de sa mission, abandonne sa patrouille ou son transit et le fait rentrer s'il vole. Les avions embarqués suivent les règles du pont (2.2.5).
:::

### 2.2.2 Pistes, réservoirs et déroutement

Les installations d'une base peuvent être mises **hors service** par des coups au but (une part de leurs points de dégâts perdue) ; elles reviennent en service après un délai de réparation propre à leur type, et ne sont détruites que lorsque tous leurs points sont perdus.

:::fiche Pistes hors service
**Déclenchement** : toutes les pistes d'une base (dans les 3 km) sont hors service ou détruites.
**Ce que fait l'unité** : aucun avion ne décolle de cette base. Un avion qui y rentre se déroute vers la piste en service la plus proche de son camp, qui devient sa nouvelle base. S'il n'en existe aucune, il tourne en attente au-dessus de sa base (à moins de 20 km) jusqu'à la réouverture… ou jusqu'à la panne sèche. Un avion de transport en mission de ravitaillement dérouté attend au sol, cargaison à bord, que la piste de sa destination soit remise en service, puis y repart et reprend sa mission ; chargé à sa base de départ, il n'en décolle pas tant que sa destination est fermée (registre 55.6).
**Valeurs** : rayon de la base 3 km ; zone d'attente 20 km.
**Réglage** : automatique.
**IA** : identique.
**Journal** : Journal des engagements « {0} hors service (remise en service dans {1}) », puis « {0} remis en service ».
**Limites** : une piste n'a pas de longueur : tout avion peut se poser sur toute piste. Le déroutement ne vérifie pas que le carburant suffit pour rejoindre la piste choisie.
:::

:::fiche Réservoirs de carburant hors service
**Déclenchement** : tous les réservoirs de carburant de la base sont hors service.
**Ce que fait l'unité** : la base ne ravitaille plus. Un avion au sol n'en décolle que s'il lui reste au moins la moitié de ses réservoirs ; il part alors avec ce qu'il a.
**Valeurs** : seuil de décollage 50 % des réservoirs.
**Réglage** : automatique.
**IA** : identique.
**Journal** : comme pour les pistes.
**Limites** : une base sans aucun réservoir déclaré ravitaille sans limite.
:::

### 2.2.3 Abris, hangars et parkings

:::fiche Stationnement au sol
**Déclenchement** : à chaque seconde, pour les avions au sol.
**Ce que fait l'unité** : chaque avion prend un abri durci de sa base, puis une place de hangar ; les autres stationnent sur le parking à découvert.
**Valeurs** :

| Emplacement | Capacité | Effet d'une attaque |
|---|---|---|
| Abri durci | 1 avion | abri détruit : avion détruit ; abri hors service : avion endommagé, gardé au sol jusqu'à la réparation de l'abri |
| Hangar | 4 avions (hypothèse STORM) | idem pour tous les avions qu'il abrite |
| Parking | illimité | exposé à chaque explosion proche (souffle et éclats contre une cible légère) : détruit, ou endommagé et gardé au sol 6 h |

**Réglage** : automatique ; le scénario place les abris et les hangars.
**IA** : identique.
**Journal** : « {0} est détruit » pour un avion perdu au sol.
**Limites** : l'attribution des places suit l'ordre des unités ; on ne choisit pas qui va à l'abri.
:::

:::conseil
Une frappe sur une base adverse vise d'abord les pistes (elles clouent tous les avions au sol et forcent ceux qui sont en vol à se dérouter), puis les dépôts (ils empêchent le réarmement), puis les abris. Contre une base sans abris, une seule arme à sous-munitions ou à fort souffle sur le parking peut faire beaucoup de dégâts.
:::

### 2.2.4 Stocks de munitions et réarmement

:::fiche Réarmement au sol
**Déclenchement** : un avion au sol, une fois par remise en œuvre.
**Ce que fait l'unité** : il reprend dans le stock de sa base ce qu'il a tiré, lanceur par lanceur, dans la limite du stock. Si la base possède des dépôts de munitions, il faut qu'au moins l'un d'eux soit en service. Un dépôt détruit emporte sa part du stock (le stock est partagé également entre les dépôts debout).
**Valeurs** : un réarmement par remise en œuvre.
**Réglage** : stock de chaque base dans le scénario (table de la base, munition par munition). Le choix automatique de l'armement est décrit en 2.6.1.
**IA** : identique ; l'IA réapprovisionne ses bases par avion de transport (2.3.10).
**Journal** : aucun pour le réarmement lui-même ; voir 2.6.1 pour un changement de configuration.
**Limites** : les leurres (paillettes, leurres infrarouges) ne sont pas réapprovisionnés par ce mécanisme.
:::

:::attention
Une base pour laquelle le scénario ne déclare **aucun stock** ne réarme pas ses avions : ils repartent avec ce qui leur reste. Vérifiez les stocks dans l'éditeur de scénario avant une campagne longue.
:::

### 2.2.5 Porte-avions et ponts d'envol

Un navire doté d'un pont d'envol sert de base mobile : la base de rattachement de ses aéronefs est la position du navire, à la hauteur du pont (20 m) ; un avion sur le pont se déplace avec lui.

:::fiche Catapultage et décollage du pont
**Déclenchement** : un avion du pont, prêt, reçoit une mission, une patrouille ou un ordre de transit.
**Ce que fait l'unité** : les avions sont lancés un par un ; les autres attendent leur tour sur le pont. L'intervalle entre deux lancements est le plus long de la cadence publiée du navire et du cycle de ses catapultes (60 s partagées entre elles) ; sans catapulte (tremplin ou pont plat), un décollage roulé toutes les 60 s au plus tôt, et l'avion part avec une masse limitée à 90 % de sa masse à vide plus les pleins, la perte prise sur le carburant. Les hélicoptères décollent de leurs spots sans attendre. Un avion revenu d'un transit sans mission reste sur le pont jusqu'à ce que vous lui donniez un ordre.
**Valeurs** : cadence de lancement, nombre de catapultes et capacité, données de la base ; cycle d'une catapulte 60 s, décollage roulé 60 s, masse au décollage sans catapulte 90 % (hypothèses STORM) :

| Navire | Catapultes | Intervalle entre deux lancements | Aéronefs |
|---|---|---|---|
| Charles de Gaulle | 2 | 30 s | 40 |
| Queen Elizabeth | 0 (tremplin) | 60 s | 48 |
| Cavour | 0 (tremplin) | 60 s | 30 |

**Réglage** : donnez un ordre ou une mission à l'avion sur le pont. Le scénario place les avions à bord (embarquement).
**IA** : identique.
**Journal** : aucun ; l'avion apparaît en vol.
**Limites** : l'armement emporté n'est pas pesé au décollage sans catapulte ; les avions électriques ne sont pas limités.
:::

:::fiche Appontage
**Déclenchement** : un avion du pont rentre (bingo, fin de mission, ordre).
**Ce que fait l'unité** : à 10 km du navire, il ralentit à sa vitesse d'attente et tourne dans le circuit. Il est récupéré quand le pont est libre et qu'il est à moins de 3 km : le moins pourvu en carburant d'abord, un appontage à la fois. Les appontages passent avant les lancements, et les deux ne se chevauchent jamais (sur le Charles de Gaulle, les catapultes empiètent sur la piste oblique). Les hélicoptères se posent sur leurs spots.
**Valeurs** :

| Grandeur | Valeur |
|---|---|
| Entrée dans le circuit | 10 km |
| Distance de récupération | 3 km |
| Intervalle entre deux appontages | 45 s (hypothèse STORM, cadence de l'US Navy) |

**Réglage** : automatique.
**IA** : identique.
**Journal** : aucun.
**Limites** : pas d'appontage manqué ni de brin d'arrêt.
:::

:::fiche État de la mer et ponts d'envol
**Déclenchement** : l'état de la mer au navire dépasse la limite.
**Ce que fait l'unité** : ni lancement ni appontage. Les avions qui rentrent tournent au-dessus du navire jusqu'à ce que la mer se calme ou jusqu'à leur déroutement.
**Valeurs** : état de la mer (échelle Douglas) calculé à partir du vent du scénario :

| Aéronefs | État de la mer maximal | Vent correspondant (houle de fetch limité) |
|---|---|---|
| Avions | 6 | environ 24 m/s (47 kt) |
| Hélicoptères | 5 | environ 16 m/s (31 kt) |

**Réglage** : météo du scénario.
**IA** : identique.
**Journal** : aucun.
**Limites** : la hauteur des vagues est déduite du vent et du fetch du bassin (250 km en Baltique, 400 km en mer Noire, 2 000 km en haute mer) ; le tableau ci-dessus est calculé pour la Baltique, et en haute mer le même état de la mer est atteint avec moins de vent. Le roulis et le tangage du navire ne sont pas simulés.
:::

:::fiche Pont hors service
**Déclenchement** : navire coulé, mis hors service, ou ayant perdu la moitié de ses points de dégâts.
**Ce que fait l'unité** : rien ne décolle. Les avions en vol rejoignent un autre pont de leur camp qui a de la place, sinon se déroutent vers la piste terrestre en service la plus proche, sinon tournent au-dessus du navire jusqu'à la panne sèche. Les avions sur le pont d'un navire qui coule sont perdus avec lui. Un avion posé sur une piste terrestre appartient désormais à cette base.
**Valeurs** : 50 % des points de dégâts (hypothèse STORM).
**Réglage** : automatique.
**IA** : identique.
**Journal** : « {0} coule », puis « {0} est détruit » pour les avions à bord.
**Limites** : aucune.
:::

:::fiche Soute à munitions du navire
**Déclenchement** : un aéronef sur le pont, à chaque remise en œuvre.
**Ce que fait l'unité** : il se réarme dans la soute du navire, qui se déplace avec lui, comme sur une base terrestre. Le choix automatique de configuration (2.6.1) s'y applique aussi.
**Valeurs** : stock donné par le scénario au navire.
**Réglage** : éditeur de scénario.
**IA** : identique.
**Journal** : aucun.
**Limites** : sans stock déclaré, pas de réarmement.
:::

:::conseil
Les appontages ont priorité et bloquent les catapultes : si votre patrouille rentre au moment où vous voulez lancer une frappe, les lancements attendent. Avec un appontage toutes les 45 s, récupérer douze avions prend neuf minutes ; échelonnez les retours ou planifiez vos départs avec une heure sur l'objectif (2.3.3).
:::
