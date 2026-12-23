## 2.4 Plan de vol

### 2.4.1 Principe

Chaque mission aérienne (patrouille, balayage, frappe, suppression, escorte, reconnaissance, guet aérien, ravitailleur) possède un **plan de vol** : départ, branches de transit, point initial, objectif ou points d'hippodrome, branches de dégagement, retour. Chaque point porte l'altitude et la vitesse de la branche **qui part de lui** ; le départ porte celles de la première branche ; le retour n'en porte aucune.

Le plan s'affiche dans la fenêtre **Missions**, rubrique **Plan de vol**, avec la mention « généré » ou « modifié », et sur la carte.

Les types de points, tels qu'ils apparaissent dans le tableau :

| Point | Rôle | Déplaçable |
|---|---|---|
| départ | base du premier avion de la mission | non |
| point initial | début de la branche d'attaque d'une frappe | oui |
| transit | point de passage à l'aller | oui |
| objectif | centre de la zone d'une frappe, d'une suppression, d'une reconnaissance | non |
| hippodrome | point de la boucle d'une mission de station | oui |
| dégagement | point de passage au retour | oui |
| ravitaillement | rendez-vous avec un ravitailleur d'une mission de ravitaillement en vol (2.4.6) | oui |
| retour | base de chaque avion | non |

### 2.4.2 Le plan généré

:::fiche Plan généré par le moteur
**Déclenchement** : toute mission aérienne sans plan modifié.
**Ce que fait l'unité** : le plan affiché est exactement celui que le moteur fait voler :
- frappe ou suppression : de la base vers le centre de la zone, à 250 m/s et à l'altitude de la mission, par un point initial placé 40 km avant le bord de la zone sur la route d'arrivée (ce point est indicatif : il est sur la ligne droite), attaque, puis retour ;
- patrouille, balayage, guet aérien, ravitailleur : transit vers l'hippodrome, puis la boucle de ses deux points à 220 m/s ;
- reconnaissance : vers le centre de la zone, sans altitude imposée ;
- escorte : la route de la mission escortée, décalée de 5 km à droite et 1 000 m plus haut (montré, non modifiable ; 2.4.6).
**Valeurs** : point initial à 40 km avant le bord de la zone, créé seulement si la base est à plus du rayon + 60 km du centre (hypothèses STORM).
**Réglage** : automatique.
**IA** : l'IA vole toujours le plan généré.
**Journal** : « Durée prévue du départ au retour : {0} (hors temps sur l'objectif ou en station). »
**Limites** : l'origine affichée est la base du premier avion de la mission ; chaque avion part en réalité de là où il est et rentre à sa propre base.
:::

### 2.4.3 Modifier le plan

:::fiche Modification sur la carte
**Déclenchement** : bouton « Modifier sur la carte » de la rubrique Plan de vol.
**Ce que fait l'unité** : la carte passe en édition du plan : « Plan de vol : faites glisser un point pour le déplacer, cliquez sur une branche pour insérer un point, clic droit sur un point pour le supprimer ; Échap pour terminer. » Le type d'un point inséré dépend de sa place : entre deux points d'hippodrome, c'est un point d'hippodrome ; après l'objectif ou l'hippodrome, un dégagement ; avant, un transit. Il reprend l'altitude et la vitesse de la branche où il est inséré. La première modification prend le plan généré du moment comme base.
**Valeurs** : 30 points au plus entre le départ et le retour.
**Réglage** : fenêtre Missions › Plan de vol ; « Revenir au plan généré » annule toutes les modifications. Clé de scénario `waypoints` (latitude, longitude, `kind` = transit, pi, hippodrome, degagement, `alt_m`, `speed_kt`) ; des points d'hippodrome donnés par le scénario remplacent l'hippodrome généré.
**IA** : sans objet.
**Journal** : « Plan de vol de {0} modifié. »
**Limites** : le départ, l'objectif et le retour restent en place ; une mission de station garde au moins un point d'hippodrome ; le plan doit garder sa forme (transits, puis objectif ou hippodrome, puis dégagements). Sinon : « {0} : modification refusée (le départ, l'objectif et le retour restent en place ; une mission de station garde au moins un point d'hippodrome ; 30 points au plus). »
:::

:::fiche Modification dans le tableau
**Déclenchement** : saisie dans le tableau du plan de vol.
**Ce que fait l'unité** : pour chaque branche, vous fixez l'altitude (vide = « inchangée » : l'avion garde son altitude), la vitesse en nœuds, ou un **régime** qui donne la vitesse correspondante à l'altitude de la branche. La colonne « Branche » affiche la longueur et la durée de chaque branche.
**Valeurs** :

| Grandeur | Bornes appliquées par le moteur |
|---|---|
| Altitude d'une branche | 30 à 25 000 m |
| Vitesse d'une branche | 40 à 1 200 m/s (78 à 2 330 kt) |
| Régimes proposés | attente, croisière, plein gaz sec, postcombustion (vitesses des tables de la base à l'altitude de la branche) |

**Réglage** : fenêtre Missions › Plan de vol, colonnes « Alt. (m) », « Vitesse (nd) », « Régime ». La vitesse reste plafonnée à la vitesse maximale de chaque avion.
**IA** : sans objet.
**Journal** : « Plan de vol de {0} modifié. »
**Limites** : une modification s'applique à tous les avions de la mission ; on ne règle pas un avion à part.
:::

### 2.4.4 Comment les avions volent un plan modifié

:::fiche Vol d'un plan modifié
**Déclenchement** : mission dotée d'un plan modifié.
**Ce que fait l'unité** :
- à l'aller, il passe les points de transit dans l'ordre : depuis le premier s'il est à moins de 30 km de sa base, sinon depuis le point qui donne le chemin le plus court vers l'objectif ;
- frappe et suppression : en armes libres dès le premier point ; à l'objectif, l'attaque normale de la mission prend le relais ;
- mission de station : il parcourt les points d'hippodrome en boucle (un balayage rentre après 20 min) ;
- au retour (munitions épuisées, mission achevée, fin du balayage), il passe les points de dégagement dans l'ordre, puis rentre ;
- au bingo, il rentre **directement**, sans passer par les dégagements.
Après toute modification, les avions recherchent leur prochain point.
**Valeurs** : départ par le premier point dans les 30 km de la base (hypothèse STORM) ; un point est atteint à 3 km.
**Réglage** : plan de vol de la mission.
**IA** : sans objet.
**Journal** : aucun.
**Limites** : avec un plan modifié, les vitesses du plan sont respectées : l'arrivée simultanée et l'ajustement de vitesse en vol sur une heure sur l'objectif ne s'appliquent plus. L'heure est tenue autrement : les vitesses sont recalculées quand vous déplacez un point, et le départ suit la durée du plan (2.4.6).
:::

### 2.4.6 Heure sur l'objectif, ravitaillement et escorte

:::fiche Heure sur l'objectif tenue par les vitesses
**Déclenchement** : déplacement, ajout ou suppression d'un point d'un plan modifié.
**Ce que fait l'unité** : la première modification mémorise la durée du plan du départ à l'objectif (ou au premier point d'hippodrome). À chaque déplacement, ajout ou suppression de point, le moteur recalcule les vitesses des branches jusqu'à l'objectif, toutes du même facteur, pour que le plan garde cette durée. Les vitesses restent dans les performances des avions de la mission : au-dessus de la vitesse d'attente la plus haute, sous la vitesse maximale la plus basse, à l'altitude de chaque branche. Si ces limites ne le permettent pas, les vitesses restent à la limite et la rubrique Plan de vol affiche : « Heure sur l'objectif décalée de {0} : les vitesses sont aux limites des avions (prévu {1}, à tenir {2}). » Une vitesse que vous saisissez vous-même fixe la nouvelle durée. Avec une heure sur l'objectif choisie, les vitesses ne sont pas touchées : chaque avion décolle à l'heure que donne la durée de son plan.
**Valeurs** : sans avion encore affecté, les branches ne vont pas plus vite que 250 m/s (hypothèse STORM).
**Réglage** : rubrique Plan de vol ; « Revenir au plan généré » efface la durée mémorisée.
**IA** : sans objet (l'IA vole le plan généré).
**Journal** : « Heure sur l'objectif tenue : {0} du départ à l'objectif. »
**Limites** : un seul facteur pour toutes les branches ; le vent n'est pas compté.
:::

:::fiche Point de ravitaillement
**Déclenchement** : bouton « Ajouter un point de ravitaillement » de la rubrique Plan de vol, avec une mission de ravitaillement en vol de votre camp (active ou en attente).
**Ce que fait l'unité** : le point est placé au centre de la zone du ravitailleur, avant le point initial (ou avant l'objectif) ; vous pouvez le déplacer sur la carte. Un avion qui l'atteint rejoint le ravitailleur de cette mission le plus proche sur son hippodrome (ralliement et transfert de 2.6), puis repart vers le point suivant. S'il n'y a pas de ravitailleur en station, ou si l'avion a ses réservoirs pleins, il passe le point sans s'arrêter. Placé après l'objectif, il sert au retour. La chronologie montre le ravitaillement prévu (carré en pointillé) sur la mission et sur le ravitailleur, avec l'heure estimée.
**Valeurs** : 10 min comptées dans la durée du plan pour le ralliement et le transfert (hypothèse STORM).
**Réglage** : rubrique Plan de vol, liste des missions de ravitaillement.
**IA** : sans objet.
**Journal** : « Aéronef {0} : point de ravitaillement de son plan de vol, rejoint le ravitailleur {1} (mission {2}, {3} km, carburant {4} kg). »
**Limites** : l'heure estimée suppose que l'avion vole son plan aux vitesses prévues.
:::

:::fiche Plan de l'escorte et brouillage d'accompagnement
**Déclenchement** : mission d'escorte ; case « Brouillage d'accompagnement » de sa rubrique Plan de vol.
**Ce que fait l'unité** : le plan d'une escorte est la route de la mission escortée, décalée de 5 km à droite et 1 000 m plus haut. Si la mission escortée a un plan modifié, l'escorte vole ce plan décalé pendant le transit (points dans l'ordre, vitesses du plan, un point de ravitaillement simplement survolé), jusqu'au point cible ou jusqu'à ce qu'aucun avion escorté ne soit plus en transit ; elle vole ensuite avec les avions escortés. Derrière un plan généré, elle vole avec eux dès le départ. Ses armes restent libres : elle engage les menaces rencontrées comme avant. Avec le brouillage d'accompagnement, chaque avion de l'escorte qui porte un brouilleur radar l'allume dès qu'un avion en vol de la mission escortée entre dans une défense aérienne connue de votre image (portée du type identifié, ou portée supposée, plus 20 km), et l'éteint quand aucun n'y est plus. Une batterie dont seul le radar (ou le poste de commandement) est identifié, et aucun lanceur, compte comme défense connue : sa bulle est centrée sur ce radar, avec la portée des lanceurs de la batterie. Quand les avions escortés ont tiré, le brouillage dure jusqu'à l'arrivée de la dernière munition qu'ils ont lancée contre la surface ou le sol, même après leur demi-tour et même si la mission d'escorte vient de s'achever ; il s'éteint quand l'avion de l'escorte rentre à sa base. Le brouilleur en dehors du lobe principal gêne les radars par leurs lobes secondaires (8.2.2).
**Valeurs** : décalage 5 km, 1 000 m ; marge de menace 20 km (hypothèses STORM).
**Réglage** : fenêtre Missions › Plan de vol de l'escorte.
**IA** : l'IA ne coupe pas un brouilleur commandé par son escorte.
**Journal** : fenêtre Décisions de l'IA : « Aéronef {0} (escorte {1}) : brouilleur radar allumé, le dispositif escorté entre dans une défense aérienne connue (piste {2}). », puis « Aéronef {0} (escorte {1}) : brouilleur radar éteint, le dispositif escorté n'est plus dans une défense aérienne connue. », qui nomme la mission d'escorte même quand elle est terminée.
**Limites** : un brouilleur qui émet signale l'avion aux détecteurs de radar ennemis.
:::

### 2.4.5 Effets des choix de plan

Le plan de vol est l'outil le plus direct pour peser sur la consommation, la détection et la survie de vos avions.

| Choix | Effet dans le modèle |
|---|---|
| Altitude élevée en transit | traînée et consommation fortement réduites (densité de 0,47 kg/m³ à 9 000 m, 38 % de celle du niveau de la mer) ; horizon radar plus lointain : vous voyez plus loin… et êtes vu de plus loin |
| Basse altitude | masquage par le relief sous 3 000 m (le relief entre deux unités est vérifié tous les 3 km) ; horizon radar réduit ; consommation deux à trois fois plus forte pour un avion à réaction ; radars sans traitement Doppler gênés par l'écho de mer sous 100 m |
| Régime « attente » sur l'hippodrome | tenue maximale : c'est la vitesse de moindre traînée des tables |
| Régime « postcombustion » | débit plusieurs fois supérieur ; signature infrarouge arrière multipliée (portée de détection × 2,85) |
| Points de transit en détour | contourner une défense connue ; rallonge le trajet et donc la consommation (le bingo en tient compte) |
| Points de dégagement | rentrer par un couloir sûr ; ignorés au bingo |

Exemple : un E-3 en guet aérien vole par défaut son hippodrome à 220 m/s (428 kt), bien au-dessus de sa croisière publiée (161 m/s, donnée de la base). En passant la branche d'hippodrome au régime « attente », vous le ramenez à sa vitesse de moindre traînée et allongez nettement sa tenue sur zone.

:::conseil
Pour une frappe à basse altitude, laissez le profil d'attaque automatique faire la descente près des défenses (2.5.9) et gardez une altitude de transit élevée : vous économisez le carburant de l'aller. Ne fixez une altitude basse dans le plan que pour les branches proches de l'objectif.
:::

:::attention
La durée prévue affichée exclut le temps sur l'objectif ou en station et ne tient pas compte du vent. Comparez-la à l'autonomie de vos avions avant de valider un long détour : le bingo, lui, ramènera l'avion quoi qu'il arrive.
:::
