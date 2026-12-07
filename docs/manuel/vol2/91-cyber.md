## 9.1 Opérations cyber

Les opérations cyber de STORM sont des **règles de simulation abstraites** : une équipe prépare une opération contre une unité ennemie que votre camp connaît, l'opération réussit ou échoue, son effet dure un temps donné, et l'adversaire peut la détecter puis vous l'attribuer. Aucune intrusion n'est simulée techniquement ; seuls comptent la préparation, la chance de réussite, l'effet, sa durée et ses conséquences politiques.

Le cyber fait partie de la géopolitique : il n'existe que lorsque celle-ci est active (9.0). Il se commande depuis l'onglet **Cyber** du panneau Géopolitique et par le menu radial ou contextuel d'un contact, « Opération cyber » (« Clic droit sur un contact › Opération cyber. »).

### 9.1.1 Les équipes

Chaque camp dispose d'**équipes cyber** : 2 par défaut, nombre fixé par le scénario (clé `cyber`, par exemple `{ blue = 2, red = 3 }` ; 0 : aucune). Une équipe prépare **une** opération à la fois ; elle est libérée à la fin de la préparation, que l'opération réussisse ou non. La posture défensive maximale mobilise une équipe (9.1.5). Le panneau affiche « équipes libres : {0} sur {1} ».

### 9.1.2 Lancer une opération

:::fiche Préparer une opération cyber
**Déclenchement** : ordre « Opération cyber » sur un contact de votre image tactique, avec une équipe libre.
**Ce que fait l'unité** : l'équipe vérifie que l'unité derrière le contact convient à l'opération choisie (9.1.3), puis la prépare. À la fin de la préparation, si la cible existe encore, un tirage décide de la réussite : réussie, l'opération produit son effet pour sa durée ; échouée, elle ne produit rien. Une cible détruite avant la fin de la préparation rend l'opération caduque.
**Valeurs** : réussite **60 %**, moins **20 points** pour chaque opération antérieure de votre camp contre la même cible dans les 24 h (l'adversaire corrige ses failles), moins 15 ou 30 points selon la posture défensive de l'adversaire (estimation et hypothèses STORM).
**Réglage** : panneau Géopolitique, onglet Cyber (« Nos opérations », chance affichée « chance {0} % », bouton « Annuler » pendant la préparation).
**IA** : l'IA lance ses propres opérations (9.1.6).
**Journal** : « Opération cyber « {0} » en préparation contre {1} » ; « … contre {1} : réussite » ; « … contre {1} : échec » ; « … contre {1} : fin de l'effet » ; « … contre {1} annulée » ; « Opération cyber « {0} » : cible {1} perdue ».
**Limites** : le lancement d'une opération n'est **pas** plafonné par le niveau d'escalade : seule son attribution compte pour l'escalade (9.1.4). Le contact suffit : il n'est pas besoin de voir la cible pendant la préparation.
:::

### 9.1.3 Les six opérations

| Opération | Cible exigée | Préparation | Durée de l'effet | Niveau |
|---|---|---|---|---|
| Reconnaissance | toute unité ennemie | 1 h | 2 h | 1 |
| Coupure de réseau | une unité dotée d'une radio, d'une liaison de données ou d'une liaison satellite | 2 h | 30 min | 2 |
| Brouillage du commandement | le poste de commandement du camp adverse, ou une installation de commandement | 2 h | 1 h | 2 |
| Neutralisation d'un radar | une unité portant un radar | 3 h | 20 min | 2 |
| Paralysie d'une base | une piste, un abri, un hangar, un réservoir ou un dépôt d'une base | 4 h | 2 h | 3 |
| Produits spatiaux | une station sol spatiale du camp adverse | 3 h | 2 h | 2 |

Ces durées et niveaux sont des hypothèses STORM.

:::fiche Reconnaissance
**Déclenchement** : réussite d'une opération de reconnaissance.
**Ce que fait l'unité** : pendant 2 h, la cible figure dans votre image tactique **à sa position réelle**, mise à jour chaque seconde, avec une erreur d'au plus 100 m, et au moins classifiée.
**Valeurs** : 2 h, 100 m.
**Réglage** : ordre d'opération cyber.
**IA** : l'IA la lance sur les ennemis qu'elle n'a pas vus depuis plus d'une heure.
**Journal** : comme 9.1.2.
**Limites** : la reconnaissance ne donne pas l'identification complète si votre camp ne l'avait pas.
:::

:::fiche Coupure de réseau
**Déclenchement** : réussite d'une coupure de réseau.
**Ce que fait l'unité** : pendant 30 min, la famille de réseau la plus capable de la cible (celle de sa meilleure radio ou liaison) ne transmet plus rien, **pour tout le camp adverse** : les unités qui en dépendent cessent de partager leur image et de relayer les ordres par ce moyen.
**Valeurs** : 30 min.
**Réglage** : ordre d'opération cyber.
**IA** : l'IA la lance sur un ennemi à moins de 100 km de ses unités.
**Journal** : comme 9.1.2.
**Limites** : les autres moyens de transmission des unités touchées restent utilisables.
:::

:::fiche Brouillage du commandement
**Déclenchement** : réussite d'un brouillage du commandement.
**Ce que fait l'unité** : pendant 1 h, tous les ordres du camp adverse subissent **5 min** de délai supplémentaire.
**Valeurs** : 1 h, +5 min.
**Réglage** : ordre d'opération cyber.
**IA** : l'IA la lance dès qu'elle connaît un poste de commandement adverse.
**Journal** : comme 9.1.2.
**Limites** : le délai s'ajoute à celui du réseau quand les délais d'ordres sont actifs (Options › Réalisme) ; sans délais d'ordres, ou pour une unité sans moyen de transmission, il s'applique seul.
:::

:::fiche Neutralisation d'un radar
**Déclenchement** : réussite d'une neutralisation de radar.
**Ce que fait l'unité** : pendant 20 min, tous les capteurs de la cible sont éteints, et ne peuvent être rallumés ; à la fin, ils reviennent dans l'état où ils étaient.
**Valeurs** : 20 min.
**Réglage** : ordre d'opération cyber.
**IA** : l'IA la lance sur les défenses aériennes à moins de 150 km de ses zones de frappe ou de suppression.
**Journal** : comme 9.1.2.
**Limites** : 20 min de fenêtre pour une préparation de 3 h : coordonnez la frappe avec la fin de la préparation.
:::

:::fiche Paralysie d'une base
**Déclenchement** : réussite d'une paralysie de base.
**Ce que fait l'unité** : pendant 2 h, les aéronefs du camp adverse au sol dans un rayon de 3 km de l'installation visée voient le temps restant de leur remise en œuvre **doublé** (une fois par aéronef).
**Valeurs** : 2 h, 3 km, ×2.
**Réglage** : ordre d'opération cyber.
**IA** : l'IA la lance sur une installation d'une base aérienne adverse (piste, abri, hangar, dépôt de carburant ou de munitions) tant qu'elle connaît des aéronefs adverses, si son niveau autorisé atteint 3.
**Journal** : comme 9.1.2.
**Limites** : sans effet sur les pistes, les stocks et les aéronefs en vol.
:::

:::fiche Produits spatiaux
**Déclenchement** : réussite d'une opération contre une station sol spatiale.
**Ce que fait l'unité** : pendant 2 h, le camp adverse reçoit ses produits d'imagerie et d'écoute satellitaires **2 h plus tard**.
**Valeurs** : 2 h, +2 h.
**Réglage** : ordre d'opération cyber.
**IA** : l'IA la lance sur une station sol adverse qu'elle connaît.
**Journal** : comme 9.1.2.
**Limites** : il faut que l'espace soit actif et que le camp adverse ait une station sol connue.
:::

### 9.1.4 Détection et attribution

:::fiche Détection et attribution
**Déclenchement** : la fin de la préparation d'une opération (réussie ou non).
**Ce que fait l'unité** : la victime **détecte** l'opération avec une probabilité qui dépend de son résultat et de sa posture. Une opération détectée est **attribuée** à son auteur 4 h plus tard, ou ne l'est jamais. Seule une opération attribuée a des conséquences politiques : l'auteur perd de la légitimité (d'autant plus que le niveau de l'opération est haut) et de la cohésion, la victime gagne de la légitimité, et l'opération compte comme un **acte de son niveau** pour l'escalade : au-delà du niveau autorisé de l'auteur, c'est un dépassement (9.0.5), avec la réciprocité.
**Valeurs** (estimation et hypothèses STORM) :

| Grandeur | Valeur |
|---|---|
| Détection d'une opération réussie | 50 %, +15 ou +30 points selon la posture de la victime |
| Détection d'une opération échouée | 70 %, idem |
| Attribution d'une opération détectée | 60 %, 4 h après |
| Coût pour l'auteur | légitimité −5 par niveau de l'opération, cohésion −3 |
| Gain pour la victime | légitimité +3 |

**Réglage** : automatique.
**IA** : identique.
**Journal** : chez l'auteur, « Notre opération cyber « {0} » contre {1} a été détectée », « … nous a été attribuée » ; chez la victime, « Intrusion détectée : « {0} » sur {1} » (avec l'arrêt automatique « Intrusion cyber détectée ») puis « Intrusion « {0} » sur {1} attribuée à l'adversaire ». L'onglet Cyber liste les « Intrusions détectées ».
**Limites** : une opération non détectée reste inexpliquée pour la victime : un radar qui s'éteint, des ordres qui tardent sans cause affichée.
:::

Exemple : une paralysie de base (niveau 3) lancée alors que vous êtes au niveau 2, détectée puis attribuée, vous coûte 15 points de légitimité et 3 de cohésion au titre de l'attribution, puis 10 de légitimité et 5 de cohésion au titre du dépassement ; l'adversaire est aussitôt autorisé au niveau 3. Le coût du dépassement suit la règle de la tranche de 10 min (9.0.5) : si un dépassement du même niveau a déjà été compté dans les 10 min, seul le coût de l'attribution s'applique.

### 9.1.5 La posture défensive

:::fiche Posture défensive cyber
**Déclenchement** : choix de la posture dans l'onglet Cyber (« Posture défensive : »).
**Ce que fait l'unité** : la posture rend les opérations adverses moins sûres et plus visibles, au prix de vos propres délais d'ordres.
**Valeurs** (hypothèses STORM) :

| Posture | Réussite adverse | Détection | Vos ordres | Équipes |
|---|---|---|---|---|
| Normale | — | — | — | — |
| Renforcée | −15 points | +15 points | +1 min | — |
| Maximale | −30 points | +30 points | +3 min | une équipe mobilisée |

**Réglage** : onglet Cyber.
**IA** : l'IA règle sa posture d'après les intrusions qu'elle détecte (9.1.6).
**Journal** : aucun pour vous ; chez l'IA, « Posture cyber : {0} ».
**Limites** : le délai d'ordres supplémentaire s'applique aussi sans délais d'ordres, comme le brouillage du commandement.
:::

### 9.1.6 Ce que fait l'IA

:::fiche Opérations cyber (IA)
**Déclenchement** : toutes les 5 min, pour une IA vétéran (une opération en préparation au plus) ou expert (toutes ses équipes libres).
**Ce que fait l'unité** : elle choisit ses cibles dans cet ordre, en écartant toute cible déjà visée dans les 24 h et toute opération dont le niveau dépasse son niveau autorisé : neutralisation des radars des défenses aériennes à moins de 150 km de ses zones de frappe ou de suppression ; brouillage du commandement ; paralysie d'une base aérienne tant qu'elle connaît des aéronefs adverses ; produits spatiaux sur une station sol adverse ; coupure de réseau d'un ennemi à moins de 100 km de ses unités ; reconnaissance des ennemis qu'elle n'a pas vus depuis plus d'une heure.
**Valeurs** : celles de la règle (hypothèses STORM).
**Réglage** : difficulté.
**IA** : c'est le comportement de l'IA ; une recrue ne lance aucune opération.
**Journal** : « Opération cyber « {0} » contre le contact {1} ».
**Limites** : l'IA ne vise que les cibles de sa situation (contacts de son image tactique).
:::

:::fiche Posture cyber (IA)
**Déclenchement** : toutes les 5 min, quelle que soit la difficulté.
**Ce que fait l'unité** : elle passe en posture **renforcée** après au moins une intrusion détectée dans les 6 h, **maximale** (expert seulement) après deux, et revient à la normale après 12 h sans intrusion.
**Valeurs** : 6 h, 12 h (hypothèses STORM).
**Réglage** : difficulté.
**IA** : c'est le comportement de l'IA.
**Journal** : « Posture cyber : {0} » (« Normale », « Renforcée », « Maximale »).
**Limites** : l'IA ne réagit qu'aux intrusions qu'elle a détectées.
:::

:::conseil
L'IA ne lance jamais d'opération au-dessus de son niveau autorisé, mais une opération permise peut encore lui être attribuée et lui coûter de la légitimité. À l'inverse, vos propres opérations ne sont pas plafonnées : ce sont des ordres explicites, comme un ordre de tir (9.0.4). Le sous-menu **Opération cyber** indique le niveau de chaque opération et marque « dépassement » celles qui dépassent votre niveau autorisé ; le message de confirmation le rappelle. Une paralysie de base au niveau 2 est tentante, mais si elle est attribuée, elle ouvre le niveau 3 à l'adversaire.
:::

### 9.1.7 Limites

- Aucune simulation technique : pas de vulnérabilités, de réseaux informatiques ni de logiciels malveillants ; seulement des préparations, des chances et des effets.
- Pas d'opérations défensives actives (traque, contre-intrusion) autres que la posture.
- Pas d'effet cyber sur les armes elles-mêmes, les missiles en vol ou les véhicules (hors capteurs neutralisés).
- Pas d'opérations d'influence ni de guerre de l'information : la communication passe par les décisions du menu (9.0.7).
