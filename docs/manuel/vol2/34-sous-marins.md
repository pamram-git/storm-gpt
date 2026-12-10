## 3.4 Sous-marins

Un sous-marin de STORM est un navire qui choisit sa profondeur. Cette profondeur décide de tout : de l'installation qui le propulse, de son bruit, de ce qu'il entend, de ce qui l'entend, de sa capacité à recevoir des ordres. Ce chapitre décrit la propulsion par immersion, la batterie et le schnorchel, la limite du fond, l'**immersion automatique** que l'équipage choisit seul, les communications en plongée et les drones sous-marins.

### 3.4.1 Propulsions et immersion

| Type | Installations | Où elles fonctionnent |
|---|---|---|
| Diesel-électrique | diesels + batterie | diesels : de la surface à l'immersion du schnorchel (10 m dans la base) ; batterie : de la surface à l'immersion opérationnelle |
| Anaérobie | installation anaérobie + diesels + batterie | prévue par le moteur ; aucun sous-marin de la base ne l'utilise (voir Limites) |
| Nucléaire | réacteur | à toute immersion, sans réserve |
| Drone sous-marin | batterie lithium-ion seule | de la surface à son immersion opérationnelle |

Le moteur prend la première installation utilisable dans l'ordre réacteur, carburant, anaérobie, batterie. Un sous-marin classique au schnorchel ou en surface avance donc sur ses diesels et **recharge sa batterie** ; dès qu'il descend sous l'immersion du schnorchel, il passe sur batterie.

**Vitesse maximale par immersion.** Chaque installation a sa table de vitesses par tranche d'immersion (données de la base : vitesse maximale en plongée, vitesse au schnorchel, vitesse en surface). Un sous-marin classique au schnorchel est donc limité à sa vitesse de schnorchel tant qu'il y reste.

**Immersion opérationnelle.** C'est l'immersion la plus profonde que le moteur accepte (donnée de la base : immersion opérationnelle, sinon immersion maximale, sinon 240 m ; au moins 50 m).

:::fiche Changement d'immersion
**Déclenchement** : une immersion ordonnée différente de l'immersion actuelle.
**Ce que fait l'unité** : elle monte ou descend vers l'immersion ordonnée, d'autant plus vite que l'écart est grand, dans la limite d'un taux qui dépend de sa vitesse (les barres de plongée ont besoin d'erre). Elle ne dépasse ni la surface, ni son immersion opérationnelle, ni la limite du fond (3.4.4).
**Valeurs** :

| Vitesse du sous-marin | Taux maximal de changement d'immersion |
|---|---|
| à l'arrêt ou très lent | 0,25 m/s |
| 1 m/s (≈ 2 kt) | 0,5 m/s |
| 2 m/s (≈ 4 kt) et plus | 1 m/s |

À l'approche de l'immersion visée, le taux vaut 2 % de l'écart par seconde (approche en douceur). Hypothèses STORM.
**Réglage** : fiche d'unité, ligne « Immersion » : curseur par pas de 5 m et boutons « surface », « périscope » (immersion du schnorchel), 50 m, 100 m, 200 m, « max » ; menu radial « Conduite » : « Immersion surface », « Immersion périscope » (immersion du schnorchel de chaque sous-marin), « Immersion 100 m », « Immersion 200 m » ; vue formation : « Immersion (sous-marins) ». Dans une fiche de groupe, l'ordre ne s'adresse qu'aux sous-marins (« Immersion donnée aux {0} sous-marins du groupe seulement. »).
**IA** : l'immersion des sous-marins de l'IA est choisie par l'immersion automatique (3.4.5), comme les vôtres.
**Journal** : aucune ligne pour un ordre manuel ; voir 3.4.5 pour l'immersion automatique.
**Limites** : pas d'assiette, pas de chasse d'urgence ; pas d'immersion d'écrasement (on ne peut pas descendre sous l'immersion opérationnelle).
:::

:::conseil
**Exemple.** Un sous-marin à 4 kt passe de 50 m à 200 m : environ 100 s à 1 m/s jusqu'à 150 m, puis une approche douce sur les 50 derniers mètres, soit trois à quatre minutes au total. Stoppé, il lui faudrait plus de dix minutes.
:::

:::attention
Le bouton « périscope » donne partout (fiche, menu radial, vue formation) l'immersion du schnorchel de chaque bâtiment (10 m pour les sous-marins de la base), où ses diesels tournent ; un sous-marin sans diesels (nucléaire, batterie seule) va à 18 m.
:::

### 3.4.2 La batterie

L'énergie de la batterie est une **estimation** : STORM la calcule pour que le sous-marin tienne exactement la distance publiée en plongée à sa vitesse de référence publiée. La puissance suit le cube de la vitesse.

**Effet Peukert.** Une batterie au plomb rend moins d'énergie quand on la vide vite. Au-delà du débit le plus lent de la table, chaque joule tiré en coûte (débit / débit le plus lent) puissance 0,2 de plus (exposant de Peukert 1,2). Une batterie lithium-ion est bien moins pénalisée (exposant 1,05).

:::conseil
**Exemple : un Kilo.** Avec 400 milles à 3 kt publiés (soit environ 133 heures), le même sous-marin à 20–21 kt ne parcourt qu'environ 12 à 13 milles, soit une quarantaine de minutes. Une course rapide en plongée vide la batterie en moins d'une heure et oblige à remonter recharger, bruyamment.
:::

**Batterie à plat.** Sans réserve, un sous-marin classique en plongée n'a plus d'installation : sa vitesse tombe à zéro. Il garde son immersion (pesée neutre) et peut encore remonter lentement (0,25 m/s) jusqu'à l'immersion du schnorchel, où les diesels reprennent. Un drone sous-marin, lui, remonte en surface par sa flottabilité positive (3.4.8).

:::fiche Recharge au schnorchel
**Déclenchement** : un sous-marin classique en surface ou à l'immersion du schnorchel, diesels en marche (carburant disponible).
**Ce que fait l'unité** : elle avance sur ses diesels, consomme du carburant, et sa batterie se recharge au rythme d'une charge complète en six heures, quelle que soit sa vitesse.
**Valeurs** : charge complète en 6 h (hypothèse STORM) ; consommation des diesels : table calée sur la distance publiée au schnorchel (donnée de la base ou estimation par analogie avec des sous-marins comparables).
**Réglage** : immersion ordonnée (bouton « périscope » de la fiche) ou immersion automatique.
**IA** : l'immersion automatique déclenche le schnorchel sous 30 % de batterie (3.4.5).
**Journal** : en immersion automatique, « Sous-marin {0} : immersion périscopique {1} m pour recharger au schnorchel (batterie {2} %). »
**Limites** : le schnorchel ne rend pas le sous-marin visible au radar ni à l'œil (3.3.7) ; seul son bruit (diesels, +20 dB) le trahit. Pas de bruit propre du mât, pas de limite d'état de la mer pour le schnorchel.
:::

La fiche d'unité affiche « Batterie {pourcentage} % · {énergie} / {énergie maximale} ». La fenêtre « À traiter » et l'arrêt automatique signalent « batterie au seuil » pour les engins électriques.

### 3.4.3 Bruit et immersion

Le bruit rayonné dépend de l'installation qui tourne (3.3.5) : sur batterie, un sous-marin classique est très silencieux ; au schnorchel, il est vingt décibels plus bruyant ; un nucléaire est entre les deux, selon sa génération (ancienne, intermédiaire, récente). L'immersion agit aussi sur le bruit d'un nucléaire rapide : plus il est profond, plus tard son hélice cavite. Elle agit sur ce qu'il entend et ce qui l'entend par la propagation (couche, zones d'ombre), et sur la houle : au-dessus de 20 m, sa vitesse est limitée par la mer formée comme celle d'un navire (3.1.4).

### 3.4.4 La limite du fond

:::fiche Limite du fond
**Déclenchement** : permanent, pour tout sous-marin ou drone sous-marin, quand le théâtre a des données océaniques.
**Ce que fait l'unité** : son immersion ordonnée est plafonnée par le fond de l'endroit où elle se trouve, moins une **garde**. Si le fond remonte sous elle, elle remonte avec lui.
**Valeurs** : garde = 15 % de la longueur du bâtiment, entre 2 m et 20 m (hypothèse STORM : environ un diamètre et demi de coque).

| Bâtiment | Longueur | Garde | Immersion maximale par 60 m de fond |
|---|---|---|---|
| Suffren | ≈ 99 m | ≈ 15 m | ≈ 45 m |
| Kilo | ≈ 73 m | ≈ 11 m | ≈ 49 m |
| Drone de 1,85 m | 1,85 m | 2 m | 58 m |

**Réglage** : automatique. La fiche d'unité affiche, quand la limite est plus faible que l'immersion opérationnelle, « limitée par le fond : {0} (fond {1}) » ; le bouton « max » donne alors cette limite locale. Une fiche de groupe affiche « limitée par le fond sous {0} : {1} (fond {2}) ».
**IA** : l'immersion automatique tient compte du fond et le signale.
**Journal** : en immersion automatique, « Sous-marin {0} : immersion limitée à {1} m par le fond ({2} m). »
**Limites** : sans données océaniques, aucun fond ne limite les sous-marins. Le fond utilisé est celui de la maille de 0,25° (environ 25 km) : en eau très accidentée, il peut différer de plusieurs dizaines de mètres du fond réel local. Pas de posé sur le fond.
:::

:::conseil
En Baltique, les fonds de 40 à 80 m sont courants : un sous-marin de 240 m d'immersion opérationnelle y est souvent limité à quelques dizaines de mètres. Regardez la ligne « limitée par le fond » avant de compter sur la profondeur pour vous cacher.
:::

### 3.4.5 L'immersion automatique

Sans ordre de votre part, l'**équipage** choisit l'immersion de son sous-marin, sur ce qu'il sait lui-même (le tableau tactique de son camp tel qu'il lui parvient), selon les mêmes règles pour vous et pour l'IA. Ce comportement est actif par défaut pour tous les camps : sans lui, un sous-marin envoyé en profondeur, réseaux de communication actifs, n'entendrait plus jamais d'ordre.

Toutes les 10 secondes, l'équipage passe en revue les raisons suivantes **dans l'ordre** et applique la première qui vaut :

| Rang | Raison | Condition | Immersion choisie |
|---|---|---|---|
| 1 | **Lancement** | mission de frappe active, missiles ou roquettes à longue portée contre la surface ou la terre, munitions restantes | 30 m |
| 2 | **Menace anti-sous-marine** | un contact du tableau, position résolue, porteur d'armes anti-sous-marines, à moins de leur portée + 20 km | 80 % de l'immersion opérationnelle, et 5 kt hors mission |
| 3 | **Schnorchel** | sous-marin classique : batterie < 30 % sans contact de surface à moins de 60 km, ou < 10 % quoi qu'il arrive ; une fois au schnorchel, il y reste jusqu'à 90 % | 15 m, ramené à l'immersion du schnorchel (10 m dans la base) |
| 4 | **Se cacher** | un contact de surface du tableau à moins de 60 km | 30 m sous la couche ; sans données océaniques, couche supposée à 50 m (donc 80 m) ; avec données mais sans couche, la moitié de l'immersion opérationnelle |
| 5 | **Vacation radio** | réseaux du camp actifs et radio à bord, pas de séjour de 10 min au-dessus de 20 m depuis 2 h | 18 m pendant 10 min |
| 6 | **Patrouille** | sinon | immersion de patrouille : celle du scénario ou du dernier ordre si elle est sous 20 m, sinon 50 m |

Toute immersion est ensuite ramenée au-dessus de 80 % de l'immersion opérationnelle et au-dessus de la limite du fond.

**Portée des menaces.** Pour un contact **identifié**, l'équipage connaît la portée réelle des armes anti-sous-marines de son type (la plus longue). Pour un contact non identifié : 10 km pour un navire de surface, 20 km pour un sous-marin ; un aéronef ou une unité terrestre non identifiés ne comptent pas. Les contacts dont la position n'est pas résolue (relèvement seul) ne comptent ni comme menace ni comme contact de surface.

**Course silencieuse.** Sous une menace, hors mission, un sous-marin qui allait plus vite que 5 kt est ramené à 5 kt. Sa vitesse d'avant lui est rendue quand la menace disparaît, si personne ne l'a changée entre-temps.

:::fiche Immersion automatique des sous-marins
**Déclenchement** : toutes les 10 s, pour chaque sous-marin habité dont l'immersion automatique est active.
**Ce que fait l'unité** : elle reçoit l'immersion de la première raison applicable (tableau ci-dessus), et éventuellement la vitesse silencieuse.
**Valeurs** :

| Grandeur | Valeur |
|---|---|
| Immersion de lancement | 30 m |
| Marge sur la portée anti-sous-marine | 20 km |
| Immersion sous menace | 80 % de l'immersion opérationnelle |
| Vitesse silencieuse | 5 kt |
| Seuils de batterie | 30 % (schnorchel), 10 % (schnorchel forcé), 90 % (fin du schnorchel) |
| Immersion du schnorchel | 15 m, au plus l'immersion des diesels |
| Distance d'un contact de surface | 60 km |
| Profondeur sous la couche | 30 m ; couche supposée à 50 m sans données |
| Vacation radio | 18 m, 10 min toutes les 2 h |
| Immersion de patrouille par défaut | 50 m |

Toutes ces valeurs sont des hypothèses STORM.
**Réglage** :
- pour le camp : fenêtre « Doctrine et ROE », section « Immersion des sous-marins », ligne « Immersion automatique » (« défaut (actif) », « actif », « inactif ») ;
- pour un sous-marin : fiche d'unité, même section (« hériter », « actif », « inactif ») ; le réglage de l'unité l'emporte sur celui du camp ;
- scénario : table `[[sub_reflex]]` avec `side` (« blue »/« bleu », « red »/« rouge »), `unit` facultatif (nom d'une unité) et `depth = true` ou `false` ;
- **tout ordre d'immersion explicite** (curseur, boutons, menu radial, vue formation, ordre du scénario en cours de simulation) coupe l'immersion automatique pour ce sous-marin, jusqu'à ce que vous la remettiez sur « actif » ou « hériter ». Elle reprend alors avec, comme immersion de patrouille, la dernière immersion que vous aviez ordonnée (si elle est sous 20 m). L'immersion donnée par le scénario au départ n'est pas un ordre : c'est l'immersion de départ et de patrouille.
**IA** : les commandants de l'IA ne donnent plus d'ordres d'immersion ; leurs sous-marins suivent ce même comportement.
**Journal** (décisions de l'IA, niveau tactique, quand la raison change ou que l'immersion bouge de plus de 10 m) :
- « Sous-marin {0} : immersion {1} m pour lancer ses missiles. »
- « Sous-marin {0} : immersion profonde {1} m et vitesse silencieuse, {2} menace(s) anti-sous-marine(s) connue(s). »
- « Sous-marin {0} : immersion périscopique {1} m pour recharger au schnorchel (batterie {2} %). »
- « Sous-marin {0} : immersion {1} m, sous la couche (thermocline à {2} m), à l'abri des sonars de coque. »
- « Sous-marin {0} : immersion {1} m, sous la couche supposée à {2} m (pas de données océaniques). »
- « Sous-marin {0} : immersion {1} m pour se cacher des navires de surface (pas de couche exploitée). »
- « Sous-marin {0} : immersion {1} m pour prendre la vacation radio (dernière fenêtre il y a {2} h). »
- « Sous-marin {0} : immersion de patrouille {1} m. »
- « Sous-marin {0} : immersion limitée à {1} m par le fond ({2} m). »
- « Sous-marin {0} : immersion {1} m ordonnée, immersion automatique désactivée pour lui jusqu'à sa remise en service. »

{0} est l'unité (son nom dans le journal des engagements, son numéro ailleurs).
**Limites** : les drones sous-marins ne sont pas concernés. Les lignes de vos sous-marins se lisent sans le mode Ares dans le journal des engagements (filtre « automatismes »), avec le nom de l'unité ; la fenêtre « Raisonnement de l'unité » affiche la raison de l'immersion en cours ; un ordre d'immersion qui coupe l'immersion automatique est signalé par un bandeau, et la fiche du sous-marin dit comment la rétablir (« hériter » ou « actif »). Le moteur n'impose aucune immersion pour tirer : l'immersion de lancement est une conduite d'équipage, pas une condition de tir.
:::

:::conseil
**Exemple de journée.** Un Kilo patrouille à 50 m, batterie à 28 %, aucun navire à moins de 60 km : il monte au schnorchel (10 m) et recharge. Il y reste jusqu'à 90 %, soit près de quatre heures (62 % d'une charge de six heures). Une frégate ennemie est détectée et positionnée à 45 km : la règle « se cacher » prime désormais sur un schnorchel non forcé ; le sous-marin plonge à 30 m sous la couche (par exemple à 55 m si la couche est à 25 m), sous réserve du fond. Si la frégate est identifiée et que ses torpilles portent à 10 km, elle devient une menace dès 30 km : le sous-marin descend à 80 % de son immersion opérationnelle (ou au plus profond que permet le fond) et ralentit à 5 kt. Si sa batterie passe sous 10 % alors que la frégate est toujours là mais à plus de 30 km, il remonte quand même au schnorchel.
:::

:::attention
Ordonner une immersion à un sous-marin, même pour un instant, lui retire durablement son immersion automatique. S'il est profond quand vous le faites, il n'entendra plus d'ordre tant que vous ne le ramenez pas au-dessus de 20 m vous-même. Après une manœuvre manuelle, pensez à remettre la ligne « Immersion automatique » sur « hériter ».
:::

### 3.4.6 Communications en plongée

Un sous-marin ne communique sur les réseaux de son camp qu'en surface ou au-dessus de 20 m (mât d'antenne). Plus profond :
- il ne reçoit pas le tableau tactique de son camp : il ne connaît que ce qu'il a détecté lui-même, et ses propres détections restent locales (il s'en souvient 30 s) ;
- les ordres que vous lui donnez sont **retenus** quand le réglage « Délais d'ordres » est actif : la fenêtre « Raisonnement de l'unité » affiche « {0} ordre(s) en attente : unité hors de portée de son réseau, transmis dès que la liaison revient. » Ils lui parviennent quand il remonte. Avec « Délais d'ordres : aucun », les ordres arrivent quelle que soit l'immersion.

La règle de vacation radio de l'immersion automatique (rang 5) garantit qu'un sous-marin sans menace remonte à 18 m au moins dix minutes toutes les deux heures, ce qui laisse passer les ordres retenus et rafraîchit son tableau. Elle ne s'applique que si le camp est relié en réseau et que le sous-marin a une radio.

:::attention
Un ordre retenu est appliqué quand il arrive. Si c'est un ordre d'immersion, il coupe l'immersion automatique à ce moment-là.
:::

**Limites** : pas de transmission très basse fréquence vers les sous-marins profonds, pas de bouée de communication, pas d'antenne filaire remorquée.

### 3.4.7 Les sous-marins vus par le joueur

| Où | Ce qui est affiché |
|---|---|
| Fiche, haut | « Immersion » actuelle, vitesse, cap |
| Fiche, conduite | « Immersion » ordonnée (curseur et boutons), immersion actuelle (« actuelle {0} »), limite du fond |
| Fiche, réserves | carburant (jauge), « Batterie » en pourcentage et en énergie |
| Fiche, doctrine | « Immersion des sous-marins » avec l'état en vigueur (« actif »/« inactif ») et le choix de l'unité |
| Fiche, état | schéma « Compartiments » avec « en plongée · {immersion} » |

La réserve anaérobie n'est pas affichée (aucun sous-marin de la base n'en a).

### 3.4.8 Drones sous-marins

Les drones sous-marins (REMUS, HUGIN et engins comparables) sont des sous-marins sans équipage, sur une seule batterie lithium-ion.

**Leur batterie (estimation).** La puissance tirée à la vitesse v est une charge hôtelière (calculateur, navigation, capteurs) plus la puissance de propulsion, proportionnelle au cube de la vitesse et à la section frontale de la coque (diamètre publié), avec un coefficient de traînée de coque profilée mesuré sur le REMUS (0,27) et des rendements d'hélice et de moteur (0,5 et 0,85, estimations). L'énergie vient de l'endurance publiée à la vitesse publiée (ou de la distance divisée par l'endurance) ; si la base publie aussi l'énergie, la charge hôtelière est ce que la propulsion laisse. Sans énergie publiée, la charge hôtelière est prise égale à la puissance de propulsion à la vitesse de référence. Le modèle retrouve l'énergie annoncée du REMUS 100 (environ 1,1 kWh calculé pour 1 kWh publié, 67 km en 10 heures).

**Vitesse économique.** Parce que la charge hôtelière court même à faible vitesse, il existe une vitesse qui minimise l'énergie par kilomètre : en dessous, l'électronique consomme pour rien ; au-dessus, la traînée l'emporte. STORM l'inclut dans la table du drone (au moins le quart de sa vitesse maximale, pour garder de l'erre aux gouvernes).

:::fiche Drone sous-marin à batterie vide
**Déclenchement** : la batterie d'un drone sous-marin atteint zéro.
**Ce que fait l'unité** : elle s'arrête et remonte en surface par sa flottabilité positive, sans erre, puis dérive sous le vent à 2 % de la vitesse du vent (estimation tirée des mesures de dérive de la garde côtière américaine ; pas de courant dans les données océaniques), jusqu'à toucher terre.
**Valeurs** : vitesse de remontée 0,14 m/s (estimation : flottabilité d'environ 1 % du poids contre la traînée de la coque montant à plat). Depuis 50 m, environ six minutes.
**Réglage** : automatique ; surveillez la ligne « Batterie » de la fiche.
**IA** : identique.
**Journal** : aucune ligne.
**Limites** : le navire porteur doit venir le chercher (voir ci-dessous).
:::

**Navire porteur.** Un drone placé à bord d'un navire de surface (clé `ship` du scénario, « Navire porteur » dans l'éditeur) y attend, invisible, sa batterie rechargée ; l'ordre « Mettre à l'eau » (menu circulaire, « Drone sous-marin ») le pose à l'eau en 15 minutes, et « Récupérer à bord » le fait revenir en surface près du navire, où il est repris en 20 minutes (estimations), navire à 5 nœuds au plus et mer 4 au plus.

Les drones sous-marins ne sont pas soumis à l'immersion automatique : ils restent à l'immersion que vous leur donnez, sous la limite du fond. Ils portent un **sonar latéral** (3.5.6) : celui de leur fiche, sinon un modèle par défaut selon leur taille (haute fréquence, 50 m de chaque bord, pour les engins de moins de 0,5 m de diamètre ; plus basse fréquence, 150 m de chaque bord, pour les plus gros).

### 3.4.9 Limites

- La propulsion anaérobie est prévue par le moteur mais absente de la base : les sous-marins anaérobies y sont des diesel-électriques, ce qui les oblige au schnorchel plus souvent que dans la réalité.
- Pas d'immersion d'écrasement, de chasse rapide, de posé sur le fond, de dérive silencieuse sur la couche.
- Pas de bruit transitoire au lancement d'une arme ou à l'ouverture d'un tube.
- Un sous-marin au périscope n'est pas visible au radar ni à l'œil ; s'il émet (radar, radio), les détecteurs de radar l'entendent. Plus profond que 20 m, il perd l'usage de son détecteur de radar (3.3.7).
- Aucune contrainte d'immersion n'est imposée pour tirer missiles ou torpilles.
- Pas de communications très basse fréquence ni de bouée.
