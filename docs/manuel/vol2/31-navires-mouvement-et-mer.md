## 3.1 Navires : mouvement, propulsion et mer

Ce chapitre décrit comment un navire de surface ou un sous-marin accélère, tourne, consomme et ralentit dans la mer formée. Les règles propres à l'immersion des sous-marins (plongée, batterie, schnorchel, fond) sont au chapitre 3.4 ; elles reposent sur le même modèle.

### 3.1.1 Le modèle de propulsion

Chaque type de navire possède une ou plusieurs **installations propulsives**, chacune tirant sur une réserve :

| Installation | Réserve | Exemples |
|---|---|---|
| Diesel, turbine à gaz, vapeur classique | carburant (kg) | frégates, corvettes, pétroliers ; diesels d'un sous-marin classique |
| Propulsion électrique sur batterie | énergie de la batterie | sous-marin classique en plongée, drone sous-marin |
| Propulsion anaérobie | réserve anaérobie | (prévue par le moteur, voir Limites) |
| Réacteur nucléaire | illimitée | porte-avions Charles de Gaulle, sous-marins nucléaires |

Pour chaque installation, une **table** donne, pour quelques vitesses, le débit tiré de la réserve. Entre deux lignes, le débit est interpolé linéairement. En dessous de la vitesse la plus lente de la table, le débit décroît jusqu'à 20 % de cette première ligne à l'arrêt : c'est la **charge hôtelière** (production d'électricité, auxiliaires), qui fait qu'un navire stoppé consomme encore.

**D'où viennent les tables (donnée de la base et estimation).** Pour un navire de surface, la base fournit la puissance installée, la vitesse maximale et la distance franchissable publiée à sa vitesse de référence. STORM en déduit la puissance à chaque vitesse par la loi de l'Amirauté (puissance proportionnelle au cube de la vitesse) et dimensionne la réserve de carburant pour que la distance publiée soit exactement tenue à la vitesse publiée. La table comprend quatre lignes : la moitié de la vitesse de référence, la vitesse de référence, la moyenne entre celle-ci et la vitesse maximale, la vitesse maximale.

:::conseil
**Ordre de grandeur de l'autonomie.** Prenons une frégate dont la base publie 4 500 milles à 16 kt et une vitesse maximale de 28 kt.
- À 16 kt : 4 500 milles, par construction.
- À 8 kt (moitié de la vitesse de référence) : le débit est huit fois plus faible pour une vitesse deux fois plus faible, soit environ 18 000 milles.
- À 28 kt : le débit est environ 5,4 fois celui de 16 kt, soit environ 1 470 milles.

Une poursuite à pleine vitesse coûte donc trois fois plus de carburant par mille qu'un transit économique. Planifiez vos ravitaillements à la mer (3.6) en conséquence.
:::

**Choix de l'installation.** Quand un bâtiment en possède plusieurs, le moteur prend, dans l'ordre : le réacteur, puis le carburant, puis la propulsion anaérobie, puis la batterie — à condition que la réserve ne soit pas vide et, pour un sous-marin, que l'installation fonctionne à l'immersion du moment (les diesels ne tournent qu'en surface ou au schnorchel, voir 3.4). Un navire de surface dont la réserve est vide n'a plus d'installation utilisable : sa vitesse maximale tombe à zéro et il s'arrête.

:::fiche Consommation et panne sèche
**Déclenchement** : automatique, à chaque seconde de mouvement.
**Ce que fait l'unité** : elle tire de sa réserve le débit de sa table à sa vitesse du moment (charge hôtelière à l'arrêt). Réserve vide : elle ne peut plus avancer et s'immobilise.
**Valeurs** :

| Grandeur | Valeur | Origine |
|---|---|---|
| Débit à la vitesse de référence | celui qui tient la distance publiée | donnée de la base |
| Débit aux autres vitesses | loi en cube de la vitesse, interpolée entre 4 points | estimation |
| Débit à l'arrêt | 20 % de la première ligne | hypothèse STORM |
| Seuil d'alerte « carburant au seuil » | 20 % de la réserve | hypothèse STORM |

**Réglage** : aucun réglage propre ; vous agissez par la vitesse ordonnée (fiche d'unité, curseur « Vitesse », ou menu radial « Conduite » : ¼, ½, ¾, max). L'arrêt automatique du temps « carburant au seuil » se règle dans Options (Arrêts automatiques).
**IA** : l'IA envoie au ravitaillement à la mer un navire de surface sous 40 % de carburant (3.6, 3.7).
**Journal** : pas de ligne au journal des engagements. La fenêtre « À traiter » affiche « carburant au seuil · {0} » ; l'arrêt automatique affiche « {0} au seuil carburant ».
**Limites** : aucun retour automatique au port pour un navire (contrairement aux aéronefs) ; aucun ravitaillement au port. Un navire à sec reste sur place jusqu'à ce qu'un pétrolier vienne à lui.
:::

### 3.1.2 Vitesse et accélération

Un navire ne passe pas instantanément d'une vitesse à l'autre. Sa vitesse suit l'ordre avec un retard du premier ordre dont la **constante de temps** grandit avec sa longueur : 30 s pour une coque de 50 m, proportionnelle à la longueur, bornée entre 30 s et 5 min.

| Coque | Longueur | Constante de temps | Temps pour atteindre 95 % de l'écart |
|---|---|---|---|
| Patrouilleur | 30 m | 30 s | ≈ 1 min 30 |
| Frégate | 130 m | 78 s | ≈ 4 min |
| Porte-avions | 260 m | 156 s | ≈ 8 min |

La vitesse maximale disponible est la plus petite des valeurs suivantes : la vitesse maximale de l'installation en service (à l'immersion du moment pour un sous-marin), réduite par l'état de la mer (3.1.4), et la vitesse maximale que les avaries laissent au bâtiment (3.2).

**Arrivée sur un point.** Quand vous envoyez un navire à un point (« Aller ici »), il ralentit sur la fin du parcours : sa vitesse ordonnée est ramenée à la distance restante divisée par sa constante de temps (au moins 0,5 m/s), pour s'arrêter près du point plutôt que de le dépasser. Arrivé, il stoppe et passe « en attente ».

### 3.1.3 Giration

Un navire tourne d'autant plus vite que l'écart de cap est grand (taux proportionnel à l'écart), sans jamais dépasser le taux que permet son **rayon de giration minimal** : 2,5 fois sa longueur (diamètre tactique d'environ cinq longueurs), et au moins 10 m. Le taux maximal vaut donc vitesse ÷ rayon : un navire stoppé ne tourne pas.

:::conseil
**Exemple.** Une frégate de 130 m a un rayon minimal de 325 m. À 18 kt (9,3 m/s), elle vire au plus d'environ 1,6° par seconde : un demi-tour lui demande près de deux minutes. À 6 kt, il lui en faut près de six. Pour esquiver ou changer de route vite, gardez de la vitesse.
:::

### 3.1.4 La mer formée

Les coques courtes perdent de la vitesse dans la mer formée. Une coque de longueur L ne perd rien jusqu'à l'état de mer 3 + L/50 ; au-delà, elle perd 15 % de sa vitesse maximale par degré de l'échelle de Douglas, sans descendre sous 30 %.

| Coque | Seuil sans perte | Vitesse gardée par mer 5 | par mer 6 | par mer 7 |
|---|---|---|---|---|
| 30 m (patrouilleur, vedette) | 3,6 | 79 % | 64 % | 49 % |
| 60 m (corvette, chasseur de mines) | 4,2 | 88 % | 73 % | 58 % |
| 130 m (frégate) | 5,6 | 100 % | 94 % | 79 % |
| 260 m (porte-avions) | 8,2 | 100 % | 100 % | 100 % |

Cette perte s'applique aux navires de surface et aux sous-marins à moins de 20 m d'immersion (surface, périscope, schnorchel). Un sous-marin plus profond n'est pas gêné par la houle.

:::fiche Perte de vitesse par mer formée
**Déclenchement** : automatique, état de la mer à la position de l'unité au-dessus du seuil de sa coque.
**Ce que fait l'unité** : sa vitesse maximale est réduite ; une vitesse ordonnée plus haute est plafonnée sans message.
**Valeurs** : seuil 3 + longueur/50 ; −15 % par degré au-delà ; plancher 30 % (hypothèses STORM). Longueur : donnée de la base (50 m si la base ne la donne pas).
**Réglage** : automatique. La météo du scénario (vent) fixe l'état de la mer, avec la longueur sur laquelle le vent lève la mer (fetch) selon le bassin : 250 km en Baltique, 400 km en mer Noire, 2 000 km en haute mer (hypothèses STORM pour les deux derniers).
**IA** : subie de la même façon ; l'IA ne tient pas compte de la mer dans ses plans.
**Journal** : aucune ligne.
**Limites** : pas d'effet de la mer sur l'emploi des armes, la tenue des capteurs (hors bruit ambiant des sonars) ou la fatigue des équipages ; pas de cap imposé par la houle.
:::

### 3.1.5 Les ordres de mouvement

Tous les navires reçoivent les mêmes ordres que les autres unités : « Aller ici » (clic droit sur la carte ou touche Inser puis clic), « Arrêter », vitesse ordonnée (fiche ou menu radial « Conduite »), cap (boutons −90°, −30°, −10°, +10°, +30°, +90° de la fiche), patrouille ou itinéraire tracés dans l'éditeur, missions (patrouille de surface, patrouille anti-sous-marine, voir 3.6).

:::attention
Un ordre de route (« Aller ici », « Arrêter », patrouille, retour) met fin à ce que l'unité faisait au titre des opérations navales : mouillage de mines en cours, ravitaillement à la mer, station de sonar trempé. L'esquive automatique d'une torpille (3.1.6) est elle aussi un ordre de route et interrompt ces tâches.
:::

### 3.1.6 Esquive d'une torpille

:::fiche Esquive d'une torpille
**Déclenchement** : une torpille ennemie guidée sur l'unité (navire de surface ou sous-marin) se trouve à moins de 6 km. Testé une fois par seconde.
**Ce que fait l'unité** : elle part à pleine vitesse vers un point situé à 10 km à l'opposé de la torpille. Ses leurres acoustiques, s'il en a, sont largués automatiquement par ailleurs. Chaque torpille ne déclenche l'esquive qu'une fois.
**Valeurs** : distance d'alerte 6 km ; course de fuite 10 km (hypothèses STORM).
**Réglage** : réflexes du camp. La fiche d'unité affiche « Réflexes : actifs (esquive des missiles et torpilles, retour sans munitions, fumigènes) » ou « désactivés pour le camp ».
**IA** : mêmes règles pour les unités de l'IA.
**Journal** : le largage d'un leurre apparaît sous la forme « {0} largue un leurre acoustique ». La fuite elle-même n'est pas journalisée.
**Limites** : l'alerte ne dépend pas de la détection de la torpille par les capteurs de l'unité (l'équipage est supposé l'entendre). L'esquive interrompt un mouillage de mines, un ravitaillement ou une station de trempage. Après la course de fuite, l'unité s'arrête ; sa mission, si elle en a une, la reprend.
:::

### 3.1.7 Limites

- Pas d'échouage ni de collision avec la côte ou entre navires ; le tirant d'eau d'un navire de surface n'est utilisé que pour le déclenchement des mines (3.5).
- Les tables de propulsion sont lissées (loi en cube) : elles ne reproduisent ni les paliers d'une propulsion combinée (diesel puis turbine), ni l'arrêt d'une ligne d'arbres.
- Le courant et la dérive due au vent ne sont pas modélisés.
- La propulsion anaérobie existe dans le moteur, mais la base actuelle n'en donne pour aucun sous-marin : les sous-marins anaérobies de la base (Gotland, Type 212A, A26, S-80 Plus, Type 214…) sont simulés comme des diesel-électriques (batterie et schnorchel).
