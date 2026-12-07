## 4.5 Logistique terrestre

La logistique terrestre de STORM se réduit à ce que chaque véhicule emporte : son carburant et ses munitions. Il n'y a ni ravitaillement au sol, ni réparation, ni évacuation des épaves. Une unité terrestre se bat donc avec ce qu'elle a au début du scénario ; c'est une contrainte de planification à part entière sur les scénarios longs.

### 4.5.1 Le carburant

:::fiche Consommation de carburant d'un véhicule
**Déclenchement** : à chaque seconde, pour un véhicule dont la base donne une table de consommation, tant que son moteur tourne.
**Ce que fait l'unité** : elle consomme selon sa table de consommation (débit en fonction de la vitesse), lue à la **vitesse équivalente sur route** : sa vitesse divisée par le facteur de mobilité du terrain (4.1.1). Arrêtée avec un ordre en cours, moteur au ralenti, elle consomme 20 % du débit de la première ligne de sa table. Arrêtée sans ordre, elle coupe son moteur et ne consomme rien ; de même un véhicule qui attend son tour dans une colonne ou s'arrête pour tirer.
**Valeurs** : table de consommation et capacité du réservoir, données de la base (ou estimations) ; ralenti à 20 % (hypothèse STORM).
**Réglage** : automatique.
**IA** : identique.
**Journal** : aucun ; le carburant restant figure sur la fiche d'unité.
**Limites** : réservoir vide, le véhicule s'arrête définitivement : il garde ses armes et tire encore, mais ne bouge plus. Un véhicule sans table de consommation dans la base ne consomme pas.
:::

Exemple : un char qui roule 10 km à 28 km/h (15 nœuds) en terrain découvert brûle de l'ordre de 15 à 20 kg de gazole selon sa table ; la même distance dans des cultures, où il garde 70 % de sa vitesse sur route, lui coûte plus de 20 % de plus.

:::conseil
Sur un long mouvement, préférez la route : elle est plus rapide **et** moins coûteuse en carburant que le tout-terrain. Gardez le tout-terrain pour la dernière partie de l'approche.
:::

### 4.5.2 Les munitions

Un véhicule de combat emporte, pour chaque arme de tir direct, un nombre de coups **par type** (flèche, charge creuse, perforant, explosif, missiles) ; chaque tir en consomme un. Une arme vide ne tire plus ; quand toutes le sont, le Raisonnement de l'unité l'indique (« Munitions épuisées : ne peut plus tirer. »).

Les autres armes (artillerie, missiles sol-air, lance-roquettes) sont montées sur des **lanceurs** : des coups prêts, une réserve dans l'affût et, le cas échéant, un magasin à bord.

:::fiche Rechargement d'un lanceur
**Déclenchement** : un lanceur a moins de coups prêts que sa capacité, et il reste des coups dans sa réserve ou dans un magasin de la même arme à bord.
**Ce que fait l'unité** : elle monte un coup de la réserve (sinon du magasin) ; il est prêt au bout du temps de rechargement.
**Valeurs** : cadence et temps de rechargement, données de la base (une cadence de 2 s par défaut quand la base n'en donne pas).
**Réglage** : automatique.
**IA** : identique ; l'IA ne compte comme prête qu'une pièce qui a des coups prêts et aucune salve en cours.
**Journal** : aucun.
**Limites** : la réserve emportée est tout ce que l'unité a : il n'y a pas de véhicule de ravitaillement en munitions.
:::

### 4.5.3 Ce qui n'existe pas au sol

:::fiche Ravitaillement et maintenance au sol
**Déclenchement** : sans objet.
**Ce que fait l'unité** : sans objet.
**Valeurs** : sans objet.
**Réglage** : sans objet.
**IA** : l'IA est soumise aux mêmes limites ; elle ne ravitaille pas ses unités terrestres.
**Journal** : aucun.
**Limites** :
- pas de ravitaillement en carburant ni en munitions des unités terrestres, ni par camions, ni par dépôts, ni par voie aérienne : les stocks des bases et le transport aérien ne servent qu'au réarmement des aéronefs ;
- pas de réparation : un véhicule immobilisé, une optique ou un armement hors service le restent jusqu'à la fin de la simulation, et les réparations par l'équipage ne concernent que les navires ;
- pas de dépannage ni d'évacuation des épaves, pas de remplacement des équipages ;
- pas de lignes de communication à protéger ni de consommation d'une formation au repos.
:::
