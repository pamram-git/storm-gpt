## 7.5 Contre-espace

Le contre-espace regroupe ce qu'un camp peut faire contre les satellites de l'autre : les éblouir, brouiller leurs liaisons, les détruire, ou s'en prendre aux stations sol qui reçoivent leurs produits. STORM le traite **au niveau des règles de simulation** : chaque moyen a un effet simple et prévisible, encadré par une règle d'engagement propre à l'espace.

### 7.5.1 La règle d'engagement « armes spatiales »

Chaque camp a une règle d'engagement « armes spatiales », distincte de ses règles d'engagement ordinaires.

| Niveau | Ce qui est permis |
|---|---|
| **Interdites** (par défaut) | aucune arme spatiale |
| **Réversibles** | laser d'éblouissement (7.5.3), brouillage des satellites d'observation (7.5.4) |
| **Tout** | les moyens réversibles, plus le missile antisatellite (7.5.2) |

:::fiche Règle « armes spatiales »
**Déclenchement** : vous, ou le scénario.
**Ce que fait l'unité** : la règle s'applique aux moyens du camp **qui agit** : un laser ou un brouilleur n'éblouit ou ne brouille un satellite que si la règle de son propre camp est au moins « Réversibles » ; un lanceur antisatellite ne tire que si elle est à « Tout ». Un ordre de tir antisatellite donné sous une règle plus restrictive est gardé en attente jusqu'à ce que la règle le permette.
**Valeurs** : trois niveaux ; « Interdites » par défaut.
**Réglage** : fenêtre Espace, onglet Satellites, section **Contre-espace** : « Armes spatiales : » Interdites, Réversibles ou Tout. Dans le fichier de scénario, bloc `[space]`, clé `roe` (par exemple `roe = { red = "tout" }`, avec les valeurs `interdites`, `reversibles` ou `tout`).
**IA** : l'IA ne change jamais sa règle : elle applique celle que lui donne le scénario (7.6.8). Avec la géopolitique active, elle n'allume pas ses brouilleurs de liaisons satellites tant que le niveau d'escalade autorisé est inférieur à 2, et ne tire pas de missile antisatellite au-dessous du niveau 4.
**Journal** : aucun pour la règle elle-même.
**Limites** : la règle ne concerne pas l'effet d'un brouilleur de liaisons satellites sur les **terminaux** proches (7.4.3) : cet effet joue dès que le brouilleur est allumé, quelle que soit la règle. Elle commande en revanche la neutralisation d'un satellite de télécommunications par ce brouilleur (7.4.3) et la perte des prises de vue (7.5.4).
:::

### 7.5.2 Le missile antisatellite

Le seul missile antisatellite de la base est le Nudol russe, tiré depuis le sol : en pratique, seul le camp rouge en dispose.

:::fiche Tir antisatellite
**Déclenchement** : vous choisissez un satellite adverse pour un lanceur et cliquez **Viser** (fenêtre Espace, onglet Satellites, section Contre-espace).
**Ce que fait l'unité** :
1. L'ordre est refusé si le lanceur est détruit ou n'a plus de missile, s'il a déjà un ordre en cours, si le satellite est déjà détruit, appartient à votre camp ou vous est inconnu.
2. L'ordre attend le **prochain passage à portée**. Toutes les 10 s, le lanceur vérifie où sera le satellite **5 minutes plus tard**, à l'arrivée du missile : s'il sera alors sous le **plafond** du missile et à plus de **10°** au-dessus du lanceur, le missile part. Un ordre en attente peut être annulé.
3. 5 minutes après le tir, le satellite est **détruit** avec une chance de 8 sur 10 ; sinon le missile le manque.
4. Un satellite détruit l'est **pour les deux camps** : plus de position, plus de passages, plus d'images ni d'écoute, plus de couverture de navigation ou de télécommunications (recalculée à la minute suivante).
**Valeurs** : vol de 5 minutes, d'après l'essai public de novembre 2021 ; chance de destruction de 80 % (estimation) ; plafond : donnée de la base (480 km pour le Nudol d'après la base) ; un missile par lanceur.
**Réglage** : section Contre-espace : liste des satellites adverses connus (avec leur altitude), bouton **Viser**, bouton **Annuler** pour un ordre en attente. La règle « Tout » est nécessaire au tir.
**IA** : seulement en difficulté Expert, avec la règle « Tout » donnée par le scénario (7.6.8).
**Journal** :
- états de l'ordre : « Tir antisatellite {0} sur {1} : en attente du prochain passage à portée » ; « missile en vol, interception à … » ; « satellite détruit » ; « manqué » ; « annulé » ; « impossible (lanceur perdu ou satellite déjà détruit) » ;
- Journal des engagements, pour le camp qui tire : « {1} : missile antisatellite tiré sur {0} » ; « {1} : le missile antisatellite a manqué {0} » ;
- pour tous : « Satellite {0} détruit par un missile antisatellite » ; la section Contre-espace affiche « Satellites détruits : {0} ».
**Limites** : pas de débris ni de risque pour les autres satellites ; pas de rechargement du lanceur ; pas d'arme coorbitale ni de missile tiré d'avion ; le missile ne peut pas être intercepté. Avec le plafond du Nudol, les satellites géostationnaires et les orbites hautes sont hors de portée.
:::

:::attention
Un tir antisatellite ne vise que ce que votre camp connaît. Un satellite adverse sans élément public n'apparaît pas dans la liste : vous ne pouvez pas le viser.
:::

### 7.5.3 Le laser d'éblouissement

Le laser d'éblouissement de la base est le Peresvet russe.

:::fiche Laser d'éblouissement
**Déclenchement** : un satellite **optique** d'un autre camp prend une vue dont le centre est à moins de **90 km** du laser, alors que le laser est allumé et que la règle « armes spatiales » de son camp est au moins « Réversibles ».
**Ce que fait l'unité** : si le satellite vole entre **200 km** et le plafond du laser, il est ébloui : la prise de vue ne rapporte rien et la demande repart au passage suivant (7.2.2). Le passage suivant est normal : l'éblouissement n'abîme pas le satellite.
**Valeurs** : rayon de 90 km autour du laser (un complexe couvre une zone d'environ 180 km de diamètre selon les sources ouvertes) ; plancher de 200 km ; plafond : donnée de la base (1 100 km d'après la base).
**Réglage** : le laser est **éteint au début de la simulation** ; le bouton **Brouillage** de la fiche d'unité (onglet Tactique) l'allume ou l'éteint (une ligne par famille quand l'unité porte plusieurs brouilleurs).
**IA** : l'IA allume ses lasers une minute avant le passage d'un satellite d'imagerie ou d'écoute adverse qu'elle connaît, seulement si la règle « armes spatiales » de son camp est au moins « Réversibles », et les éteint après le passage (7.6.5).
**Journal** :
- pour le camp qui demandait la vue : « Prise de vue de {0} perdue : satellite ébloui par un laser (demande {1}) ; nouvelle tentative au prochain passage » ; le produit indique « Ébloui : rien vu » ;
- pour le camp du laser : « {1} : satellite {0} ébloui pendant son passage ».
**Limites** : sans effet sur les satellites radar, d'écoute, de surveillance océanique ou d'alerte avancée. Pas de destruction ni de dommage durable. La distance est mesurée entre le laser et le centre de la scène, sans ligne de vue ni météo.
:::

### 7.5.4 Le brouillage des satellites d'observation

:::fiche Brouillage des satellites d'observation
**Déclenchement** : un satellite d'imagerie (optique ou radar) d'un autre camp prend une vue alors qu'un **brouilleur de liaisons satellites** (Tirada-2S dans la base, par exemple) est allumé à une distance du centre de la scène inférieure au rayon de la scène plus la portée du brouilleur, et que la règle « armes spatiales » du camp du brouilleur est au moins « Réversibles ».
**Ce que fait l'unité** : la prise de vue est perdue ; la demande repart au passage suivant. Pour une vue optique, le laser est examiné d'abord : une vue éblouie n'est pas comptée comme brouillée.
**Valeurs** : rayon de la scène plus portée du brouilleur (donnée de la base, 25 km pour le Tirada-2S d'après la base).
**Réglage** : bouton **Brouillage** de la fiche d'unité.
**IA** : l'IA allume ses brouilleurs de liaisons satellites face à une menace (7.6.5), ce qui protège aussi sa zone des prises de vue si sa règle le permet.
**Journal** :
- pour le camp qui demandait la vue : « Prise de vue de {0} perdue : liaisons du satellite brouillées (demande {1}) ; nouvelle tentative au prochain passage » ; le produit indique « Brouillé : rien reçu » ;
- pour le camp du brouilleur : « {1} : liaisons du satellite {0} brouillées pendant son passage ».
**Limites** : sans effet sur l'écoute électronique, la surveillance océanique et l'alerte avancée.
:::

:::conseil
Un brouilleur de liaisons satellites allumé en permanence à côté d'une position sensible la protège des prises de vue adverses, mais il coupe aussi vos propres terminaux satellites proches (7.4.3) et il peut être entendu. Allumez-le pour les passages, éteignez-le ensuite.
:::

### 7.5.5 Les stations sol

:::fiche Stations sol de satellites
**Déclenchement** : le scénario place pour un camp une ou plusieurs installations « Station sol de satellites ».
**Ce que fait l'unité** : les stations reçoivent les produits du camp (images, écoute électronique, surveillance océanique) :
- toutes en état : aucun effet ;
- une partie détruite ou hors service : les produits arrivent **2 h** plus tard ;
- toutes détruites ou hors service : le camp ne reçoit plus rien. Une prise de vue est perdue (« Pas de station : perdu ») et la demande est close ; l'écoute et la surveillance océanique ne produisent plus rien.
Un camp sans station dans le scénario n'est pas concerné. Indépendamment des stations, une opération cyber adverse réussie contre les produits spatiaux d'un camp les retarde aussi de 2 h.
**Valeurs** : retard de 2 h (hypothèse STORM).
**Réglage** : automatique ; les stations sont des installations que l'on peut frapper.
**IA** : l'IA n'a pas de comportement propre envers les stations sol.
**Journal** : « Prise de vue de {0} perdue : plus aucune station sol pour la recevoir (demande {1}) » ; le produit indique « Plus aucune station sol du camp ne peut recevoir les images : le produit est perdu. »
**Limites** : les stations ne concernent ni l'alerte avancée, ni les télécommunications, ni la navigation. Le retard est le même quel que soit le nombre de stations perdues, tant qu'il en reste une.
:::

### 7.5.6 Limites

:::fiche Limites du contre-espace
**Déclenchement** : sans objet.
**Ce que fait l'unité** : sans objet.
**Valeurs** : sans objet.
**Réglage** : sans objet.
**IA** : mêmes limites.
**Journal** : aucun.
**Limites** :
- pas de débris orbitaux, pas d'effet en chaîne sur les autres satellites ;
- pas de cyberattaque contre les satellites eux-mêmes (seulement contre les produits, voir le chapitre de la géopolitique et du cyber) ;
- pas de brouillage des satellites de navigation dans l'espace : le brouillage GNSS agit sur les récepteurs (7.4) ;
- pas de manœuvre d'évitement des satellites visés ;
:::
