## 7.3 Alerte avancée

Les satellites d'alerte avancée guettent la flamme des missiles balistiques au départ. Dans STORM, ils rendent trois services au camp qui les possède : ils le **préviennent** d'un tir, ils donnent à sa **défense antimissile** une piste avant que ses propres radars voient le missile, et ils **localisent le point de lancement**, que l'on peut frapper aussitôt.

Les satellites d'alerte de la base sont, par exemple, SBIRS pour le camp bleu (orbite géostationnaire) et EKS Kupol pour le camp rouge (orbites Tundra, très elliptiques). STORM garde leur couverture réelle, avec ses éventuels trous : au-dessus de la Baltique, les deux camps sont couverts en permanence, mais un théâtre plus au nord ou plus au sud peut ne pas l'être à toute heure.

### 7.3.1 Ce que voit l'alerte avancée

Seuls les **missiles balistiques** sont vus : les armes que la base classe comme telles (Iskander, ATACMS…). Les roquettes, même guidées, l'artillerie, les missiles de croisière et les missiles sol-air n'éveillent pas l'alerte avancée.

:::fiche Détection d'un tir balistique
**Déclenchement** : un missile balistique est tiré, par n'importe quel camp, alors que l'espace est actif.
**Ce que fait l'unité** : **30 s** après le départ du missile, chaque **autre** camp qui possède un satellite d'alerte à plus de **10°** au-dessus du point de lancement à cet instant est prévenu. Le camp qui tire n'est pas prévenu de son propre tir. Un camp qui n'a aucun satellite d'alerte en vue à ce moment-là n'est pas prévenu du tout, même si un satellite arrive peu après.
**Valeurs** : délai de 30 s entre le départ et l'alerte, le temps de voir la flamme, de confirmer le tir et de le transmettre (hypothèse STORM) ; élévation minimale 10°. Contrôle chaque seconde.
**Réglage** : **Temps › Arrêts automatiques › Tir balistique détecté** met la simulation en pause à chaque alerte (activé par défaut).
**IA** : un camp de l'IA prévenu répond par une contre-batterie (7.3.4 et 7.6.7).
**Journal** :
- Journal des engagements, filtre Espace : « Alerte avancée : tir de missile balistique ({0}) détecté par satellite ; point de lancement estimé à {1} km près, contact {2} » ;
- arrêt automatique : « Alerte avancée : tir de missile balistique, contact {0} ».
**Limites** : la détection est certaine dès qu'un satellite est en vue : ni nuages, ni brouillage, ni taille du missile ne jouent. Pas de détection des essais, des lancements spatiaux ni des fausses alertes.
:::

### 7.3.2 Le préavis à la défense antimissile

:::fiche Piste d'alerte avancée
**Déclenchement** : un camp vient d'être prévenu d'un tir balistique (7.3.1).
**Ce que fait l'unité** : le missile devient une **menace vue** par tout le camp prévenu, jusqu'à la fin de son vol. Les unités terrestres et navales de ce camp qui assurent la défense contre les munitions (Patriot, SAMP/T, S-400…) peuvent donc l'engager **avant que leur propre radar le voie**.
Contre tout missile balistique, la défense attend que la cible soit à moins de **40 %** de la portée de son intercepteur : un tir trop lointain, contre une cible qui tombe à plusieurs kilomètres par seconde, manquerait.
**Valeurs** : 40 % de la portée de l'intercepteur (hypothèse STORM) ; deux intercepteurs au plus par munition et par camp, comme pour toute défense contre les munitions.
**Réglage** : automatique ; la défense contre les munitions s'applique quelles que soient vos règles d'engagement.
**IA** : identique pour l'IA.
**Journal** : les tirs et les interceptions paraissent dans le Journal des engagements comme toute défense antimissile.
**Limites** : la piste ne donne pas le point d'impact prévu ; elle ne fait que rendre le missile visible au camp. L'intercepteur doit toujours pouvoir l'atteindre (portée, altitude, secteur).
:::

:::conseil
Placez vos batteries antimissiles **près de ce qu'elles protègent** plutôt qu'en avant : la règle des 40 % réduit beaucoup leur rayon utile contre un missile balistique, et le préavis spatial leur laisse le temps de s'y préparer.
:::

### 7.3.3 Le point de lancement

:::fiche Localisation du point de lancement
**Déclenchement** : un camp vient d'être prévenu d'un tir balistique (7.3.1).
**Ce que fait l'unité** : le point de lancement est estimé autour de la position du lanceur au moment du tir, avec une erreur tirée au hasard. Il devient un **contact terrestre reconnu**, immobile, dans l'image tactique du camp prévenu. Si le lanceur figurait déjà dans cette image, sa piste prend la nouvelle position quand elle est plus précise que l'ancienne, ou quand l'ancienne a plus d'une minute.
**Valeurs** : écart-type de 1 km sur chaque axe, soit un rayon d'erreur d'environ **2 km** (deux écarts-types) (hypothèse STORM).
**Réglage** : automatique. Le contact peut être frappé par un ordre d'attaque ordinaire (contre-batterie) avec toute arme qui porte jusque-là.
**IA** : l'IA frappe ce contact aussitôt si elle le peut (7.3.4).
**Journal** : le numéro du contact figure dans la ligne d'alerte (« contact {2} »).
**Limites** : la position n'est pas mise à jour ensuite : un lanceur qui tire puis se déplace laisse derrière lui un contact périmé. L'erreur de 2 km est grande pour une arme précise contre un lanceur isolé.
:::

:::attention
L'alerte avancée joue aussi contre vous. Si l'adversaire possède des satellites d'alerte, chacun de vos tirs de missile balistique révèle votre lanceur à 2 km près dans les 30 secondes. Tirez puis déplacez-vous.
:::

### 7.3.4 La contre-batterie

Un camp prévenu peut riposter sur le point de lancement :

- **vous** : sélectionnez une unité capable de frapper ce contact (artillerie, lance-roquettes, missiles, aviation) et donnez-lui un ordre d'attaque sur le numéro de contact annoncé ;
- **l'IA** : dans la seconde qui suit l'alerte, elle désigne l'unité terrestre la plus proche du point de lancement qui peut l'attaquer, qui n'a pas déjà un ordre d'attaque et que son réseau peut joindre (7.6.7).

### 7.3.5 Limites

:::fiche Limites de l'alerte avancée
**Déclenchement** : sans objet.
**Ce que fait l'unité** : sans objet.
**Valeurs** : sans objet.
**Réglage** : sans objet.
**IA** : mêmes limites.
**Journal** : aucun.
**Limites** :
- seuls les missiles balistiques sont détectés ;
- pas de suivi de la trajectoire ni de prévision du point d'impact ;
- un satellite d'alerte ne peut être ni ébloui, ni brouillé, ni privé de station sol : ces règles du contre-espace ne visent que les satellites d'imagerie et d'écoute (7.5) ;
- l'alerte est partagée par tout le camp prévenu, sans délai de transmission au-delà des 30 s.
:::
