## 4.2 Formations, ordres et missions

Les forces terrestres de STORM se commandent à trois niveaux : le **véhicule**, la **formation** (une unité constituée de l'ordre de bataille : section, compagnie, bataillon), et la **mission**, qui confie une tâche (attaquer, défendre, freiner, reconnaître) à un ensemble d'unités et les conduit d'elle-même.

### 4.2.1 Les formations

Une formation est une unité réelle de l'ordre de bataille, tirée de la base : ses véhicules, sous-unités comprises, sont créés ensemble par le scénario et prennent leurs ordres ensemble. Le premier véhicule est la tête de la formation.

Au début du scénario, les véhicules sont disposés derrière la tête, **par rangs de quatre**, 100 m d'intervalle dans le rang et 200 m entre les rangs, face à la direction donnée par le scénario. Chaque véhicule est orienté dans cette direction.

| Clé de scénario (`[[formation]]`) | Rôle |
|---|---|
| `name` | nom affiché ; les véhicules s'appellent « {nom} 01 {matériel} », « {nom} 02 … » |
| `formation` | formation de la base (clé ou nom exact, avec `nation`) |
| `side`, `lat`, `lon`, `heading` | camp, position de la tête, direction de face (degrés) |
| `goto`, `speed_kt`, `delay_min` | destination de départ, vitesse, délai avant le départ |
| `roe`, `emcon` | règles d'engagement et posture d'émission de départ |
| `replace` | véhicules à remplacer par un autre modèle (par exemple un autre char) |

Une formation se sélectionne d'un clic sur l'un de ses véhicules (menu contextuel « Sélectionner sa formation ») ; la palette « Formations » et le panneau **Vue formation** la présentent en tableau. Sélectionnée, elle s'envoie d'un clic sur la carte (« formation : {0} — cliquer sur la carte pour l'y envoyer »).

### 4.2.2 Les ordres à une formation

:::fiche Envoyer une formation en un point
**Déclenchement** : ordre « aller » donné à la formation (clic sur la carte, scénario, mission).
**Ce que fait l'unité** : la formation calcule **un seul itinéraire** depuis sa tête, pour le véhicule le plus contraignant : la plus faible vitesse sur route de ses membres, la plus forte masse (pour les ponts), et un train chenillé seulement si tous ses véhicules le sont.
- S'il existe un itinéraire routier plus rapide que la ligne droite, les véhicules le suivent **en colonne** : le plus proche de la route démarre le premier, chacun des suivants démarre le temps de parcourir 50 m après le précédent, tous à la vitesse du plus lent.
- Sinon, la formation avance **en ligne** en tout-terrain : chaque véhicule reçoit son propre point d'arrivée, à 100 m de son voisin, sur une ligne perpendiculaire à la direction de l'objectif et centrée sur lui.
**Valeurs** : intervalle de colonne 50 m, intervalle de ligne 100 m (hypothèses STORM) ; vitesse du membre le plus lent, plafonnée par la vitesse demandée.
**Réglage** : ordre de formation ; choix « routes » / « tout-terrain » de la formation (un seul véhicule réglé « tout-terrain » fait passer toute la formation en ligne).
**IA** : identique ; les missions terrestres de l'IA déplacent ses formations par ce même ordre.
**Journal** : fiche d'unité de chaque véhicule, « sur route · {classe} » ou « en route · hors route ».
**Limites** : la colonne n'est pas maintenue en route : chaque véhicule suit l'itinéraire à son propre rythme, et un véhicule ralenti (par exemple immobilisé ou arrêté pour tirer) n'arrête pas les autres. La ligne n'est pas non plus tenue pendant la marche : seuls les points d'arrivée sont alignés. Les points d'arrivée tombant dans l'eau sont reportés sur la rive.
:::

Les autres ordres de formation s'appliquent à chacun de ses véhicules :

| Ordre | Effet |
|---|---|
| Arrêter | chaque véhicule s'arrête et abandonne son itinéraire |
| Attaquer un contact | chaque véhicule reçoit l'ordre d'attaque (4.2.4) sur ce contact ; leurs coups sont comptés ensemble, pour ne pas tirer deux fois les munitions nécessaires |
| Routes / tout-terrain | le choix d'itinéraire de chaque véhicule |
| Règles d'engagement | celles de chaque véhicule |
| Fumigènes | chaque véhicule qui en a encore tire une salve (4.3.6) |

Un ordre de route ou d'arrêt donné à une formation met fin aux ordres d'attaque de ses véhicules.

:::fiche Délai d'ordre par échelon
**Déclenchement** : un ordre donné à une formation ou à un véhicule terrestre, avec les délais d'ordres « réalistes ».
**Ce que fait l'unité** : l'ordre attend, en plus de sa transmission, le temps d'exécution de l'échelon, compté d'après le nombre de véhicules de la formation.
**Valeurs** : véhicule isolé 1 min ; formation de 1 à 5 véhicules 2 min ; de 6 à 20, 5 min ; au-delà de 20, 15 min (hypothèses STORM).
**Réglage** : Options › Réalisme › Délais d'ordres.
**IA** : identique ; l'IA subit les mêmes délais, et un brouillage cyber du commandement les allonge de 5 min (9.1).
**Journal** : Raisonnement de l'unité, « {0} ordre(s) en attente : unité hors de portée de son réseau, transmis dès que la liaison revient. » quand la liaison manque.
**Limites** : l'échelon est déduit de l'effectif, non de l'organisation réelle : une formation de six véhicules compte comme une compagnie.
:::

### 4.2.3 Règles d'engagement et postures par niveau

Les règles d'engagement (armes libres, armes restreintes, armes tenues) et la posture d'émission peuvent être fixées au niveau de la formation dans la fenêtre **Doctrine et ROE** : « Chaque unité prend la règle la plus proche : la sienne, puis celle de sa formation, de sa mission, enfin du camp. » Une règle par milieu de contact (air, surface, sous-marin, terre) l'emporte sur la règle générale du même niveau ; pour le tir direct, c'est la règle contre la **terre** qui compte (4.3.3).

### 4.2.4 L'ordre d'attaque

:::fiche Attaquer un contact
**Déclenchement** : ordre « Attaquer » sur un contact de l'image tactique de votre camp, donné à un véhicule ou à une formation.
**Ce que fait l'unité** : toutes les 5 s, elle compare la distance du contact à la portée de ses armes qui peuvent l'atteindre. Au-delà de 80 % de cette portée, elle se dirige vers lui ; à portée, elle s'arrête et tire dès qu'une arme est prête. Le contact attaqué passe avant tous les autres, **quelles que soient les règles d'engagement**.
**Valeurs** : rapprochement jusqu'à 80 % de la portée, réexamen toutes les 5 s.
**Réglage** : menu radial ou contextuel « Attaquer » ; « Annuler l'attaque ».
**IA** : l'IA donne le même ordre, en particulier à son artillerie (4.6).
**Journal** : Raisonnement de l'unité, « Attaque C{0} : à portée ({1} km), tire dès qu'une arme est prête. » ou « Attaque C{0} : hors de portée ({1} km pour {2} km), s'en rapproche. » ; fiche d'unité « Attaque en cours ».
**Limites** : l'ordre prend fin quand le contact est perdu, quand plus aucune arme ne l'atteint, ou quand vous donnez un ordre de route ou d'arrêt. Le rapprochement va droit vers la position connue du contact, sans chercher de position abritée.
:::

:::attention
Un ordre d'attaque passe outre les règles d'engagement et, si la géopolitique est active, le niveau d'escalade autorisé : un tir ainsi ordonné peut constituer un **dépassement** (9.0).
:::

### 4.2.5 Les missions terrestres

Une mission terrestre se définit dans la fenêtre des missions, comme une mission aérienne : un type, une zone (cercle ou polygone), puis les unités affectées. Si les unités affectées sont exactement les véhicules vivants d'une même formation, la mission les déplace par l'ordre de formation (colonne ou ligne) ; sinon, chaque véhicule reçoit son propre ordre. La vitesse est celle de l'unité la plus lente. En entrant dans une mission d'attaque, de défense ou de freinage, chaque unité passe en **armes libres**.

:::fiche Mission d'attaque
**Déclenchement** : unités affectées à une mission d'attaque (code ATK).
**Ce que fait l'unité** : elles vont au centre de la zone, armes libres. Si elles sont toutes arrêtées avant d'y être arrivées, l'ordre est renouvelé une fois par minute. La mission est terminée quand toutes les unités sont dans la zone.
**Valeurs** : arrivée comptée dans le rayon de la zone, au moins 500 m.
**Réglage** : fenêtre des missions.
**IA** : l'IA lance ses attaques par ce type de mission, avec son artillerie en préparation (4.6).
**Journal** : fiche d'unité, mission « attaque ».
**Limites** : « prendre » la zone, c'est y être : la mission ne vérifie pas que l'ennemi en a été chassé. Les unités n'adoptent pas de dispositif d'assaut ; elles se battent par le tir direct automatique en avançant.
:::

:::fiche Mission de défense
**Déclenchement** : unités affectées à une mission de défense (code DEF).
**Ce que fait l'unité** : elles vont au centre de la zone, armes libres, et y restent. Arrêtées sans ordre, elles tournent leur caisse vers l'ennemi (4.3.7) et tirent sur ce qui entre à portée.
**Valeurs** : sans objet.
**Réglage** : fenêtre des missions.
**IA** : les garnisons de l'IA tiennent leurs zones par ce type de mission.
**Journal** : fiche d'unité, mission « défense ».
**Limites** : la mission ne se termine jamais d'elle-même. Les véhicules se rassemblent vers le centre de la zone sans s'y répartir ni rechercher de positions de tir.
:::

:::fiche Mission de freinage
**Déclenchement** : unités affectées à une mission de freinage (code DELAY), avec une zone avancée et un point de repli.
**Ce que fait l'unité** : elles vont dans la zone avancée, armes libres. Dès que votre image tactique montre un contact terrestre confirmé à moins de 3 km de l'une d'elles, toutes se replient vers le point de repli, et y restent.
**Valeurs** : déclenchement du repli à 3 km (hypothèse STORM).
**Réglage** : fenêtre des missions.
**IA** : la doctrine russe pousse un freinage à 10 km en avant de ses défenses (4.6).
**Journal** : fiche d'unité, mission « freinage ».
**Limites** : un seul bond : pas de repli par échelons successifs ni de nouvelle position de freinage. Le repli est déclenché par ce que voit le camp, pas par le feu reçu.
:::

:::fiche Mission de reconnaissance terrestre
**Déclenchement** : unités terrestres affectées à une mission de reconnaissance (code RECCE).
**Ce que fait l'unité** : elles vont dans la zone à la vitesse de la plus lente, y restent 10 min une fois toutes arrivées, puis la mission est terminée.
**Valeurs** : 10 min sur zone.
**Réglage** : fenêtre des missions.
**IA** : l'IA confie ses reconnaissances à des aéronefs.
**Journal** : fiche d'unité, mission « reconnaissance ».
**Limites** : les véhicules ne parcourent pas la zone : ils voient ce que leurs capteurs voient de là où ils s'arrêtent.
:::

Une mission dont toutes les unités ont été détruites est **échouée**.

### 4.2.6 Limites

- **Pas de cohésion des unités terrestres** : une formation ne se désorganise pas sous le feu, n'a pas de moral et ne se rend pas ; elle n'a pas non plus besoin de rester groupée pour combattre. Chaque véhicule voit, tire et encaisse pour lui-même.
- Pas de dispositifs de combat (en coin, en échelon, en losange) : seuls existent la colonne sur route et la ligne en tout-terrain, au départ du mouvement.
- Pas de liaison entre formations voisines ni de limites de zone d'action.
- Pas de débarquement d'infanterie à l'objectif.
