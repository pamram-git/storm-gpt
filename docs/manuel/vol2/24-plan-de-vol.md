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
| retour | base de chaque avion | non |

### 2.4.2 Le plan généré

:::fiche Plan généré par le moteur
**Déclenchement** : toute mission aérienne sans plan modifié.
**Ce que fait l'unité** : le plan affiché est exactement celui que le moteur fait voler :
- frappe ou suppression : de la base vers le centre de la zone, à 250 m/s et à l'altitude de la mission, par un point initial placé 40 km avant le bord de la zone sur la route d'arrivée (ce point est indicatif : il est sur la ligne droite), attaque, puis retour ;
- patrouille, balayage, guet aérien, ravitailleur : transit vers l'hippodrome, puis la boucle de ses deux points à 220 m/s ;
- reconnaissance : vers le centre de la zone, sans altitude imposée ;
- escorte : la zone de la mission menée (montré, non modifiable).
**Valeurs** : point initial à 40 km avant le bord de la zone, créé seulement si la base est à plus du rayon + 60 km du centre (valeurs de jeu).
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
**Valeurs** : départ par le premier point dans les 30 km de la base (valeur de jeu) ; un point est atteint à 3 km.
**Réglage** : plan de vol de la mission.
**IA** : sans objet.
**Journal** : aucun.
**Limites** : avec un plan modifié, les vitesses que vous avez fixées sont respectées : l'arrivée simultanée et l'ajustement de vitesse sur une heure sur l'objectif ne s'appliquent plus. C'est à vous de régler les vitesses pour arriver à l'heure.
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
