## 2.6 Logistique aérienne

La logistique aérienne regroupe ce que les escadrons font seuls pour les missions du camp : choisir l'armement au réarmement, tenir une patrouille en permanence en organisant la relève, emprunter un avion à la base pour relever, et ravitailler en vol. Chaque comportement se règle pour le camp et, mission par mission, par-dessus le réglage du camp.

### 2.6.1 Réglages

| Option | Par défaut | Où |
|---|---|---|
| Configuration automatique | actif | Doctrine et ROE › Logistique aérienne (camp) ; Missions › Logistique aérienne (mission) ; scénario `[[air_logistics]] loadout`, clé de mission `auto_loadout` |
| Patrouille continue | inactif | idem ; scénario `relief`, clé de mission `continuous` |
| Ravitaillement en vol | actif | idem ; scénario `aar`, clé de mission `refuel` |
| Relève par la base | inactif | idem ; scénario `relief_pool`, clé de mission `relief_pool` |
| Configuration imposée | libre (choix automatique) | Missions › Logistique aérienne › « Configuration imposée » ; clé de mission `loadout` |
| Configuration ordonnée pour un avion | automatique | fiche de l'avion, ligne « Réarmement » ; menu radial « Réarmer avec… » |

« Ce que les escadrons font seuls pour les missions du camp ; le réglage propre d'une mission (fenêtre Missions) l'emporte sur celui du camp. » Dans la fenêtre Missions, la patrouille continue et la relève par la base ne s'affichent que pour les missions de station (patrouille, guet aérien, ravitailleur).

Les décisions de la logistique aérienne s'écrivent dans la fenêtre Décisions de l'IA (mode Ares) et au débriefing ; en cours de simulation, la fiche d'unité affiche l'état de chaque avion à la ligne « Logistique aérienne » : « rejoint le ravitailleur {0} », « ravitaille sur {0} ({1} kg reçus) », « relevé en station par {0} », « quitte la station sans relève », « relève {0} en station », « en réserve au sol (patrouille continue) ». Pour un ravitailleur, la ligne « Carburant cessible » donne ce qu'il peut encore donner.

### 2.6.2 Armement choisi au réarmement

:::fiche Configuration automatique
**Déclenchement** : un avion au sol à une base (ou sur un pont) dotée d'un stock de munitions, affecté à une mission, dont la plateforme possède des configurations publiées (donnée de la base).
**Ce que fait l'unité** : il prend, parmi les configurations publiées de sa plateforme que le stock permet de constituer (en comptant ce qu'il a déjà à bord), celle qui convient le mieux à la mission, si elle vaut mieux que ce qu'il emporte. Ce qu'il emporte retourne au stock, la nouvelle configuration en sort. Changer de configuration le garde au sol au moins 20 min. Les leurres restent tels quels.
**Valeurs** : ordre de préférence (hypothèses STORM), comparé critère par critère :

| Mission | 1er critère | 2e critère | 3e critère |
|---|---|---|---|
| Patrouille, balayage, escorte | munitions air-air | munitions air-air portant à 50 km ou plus | — |
| Frappe | munitions contre les domaines visés | munitions air-air (autodéfense) | — |
| Suppression des défenses | missiles antiradar | munitions contre surface et sol | munitions air-air |

Durée minimale au sol pour changer de configuration : 20 min (comprise dans une remise en œuvre de 45 min).
**Réglage** : « Configuration automatique » : « Au réarmement, l'avion prend dans le stock de sa base la configuration publiée de sa plateforme qui convient à la mission (air-air pour une patrouille, contre les domaines visés pour une frappe, antiradar pour une suppression). »
**IA** : actif.
**Journal** : « Aéronef {0} : prend la configuration « {1} » pour la mission {2} (mieux adaptée à la mission) : {4} munitions adaptées au lieu de {5}. »
**Limites** : sans configurations publiées pour la plateforme, ou sans stock à la base, rien ne change. Les missions de reconnaissance, de guet, de ravitaillement, de transport et les patrouilles navales ne choisissent pas d'armement.
:::

:::fiche Configuration imposée et nations
**Déclenchement** : vous imposez une configuration publiée aux avions d'une plateforme dans une mission.
**Ce que fait l'unité** : chaque avion de cette plateforme la prend au réarmement si le stock la permet, même si une autre conviendrait mieux. Une configuration réservée à d'autres nations (par exemple un missile que la nation de l'avion n'emploie pas, donnée de la base) est refusée, même imposée : l'avion garde son armement.
**Valeurs** : sans objet.
**Réglage** : fenêtre Missions › Logistique aérienne › « Configuration imposée » : « Configuration publiée imposée aux avions de la mission ; libre : le choix automatique s'applique. » Les configurations d'une autre nation y sont grisées (« autre nation ») ou marquées (« interdite à une partie des avions »).
**IA** : l'IA n'impose pas de configuration.
**Journal** : « Aéronef {0} : prend la configuration « {1} » pour la mission {2} (imposée pour la mission) : {4} munitions adaptées au lieu de {5}. » ; « Aéronef {0} : la configuration « {1} » imposée pour la mission {2} n'est pas dans le stock de sa base ; il garde son armement. » ; « Aéronef {0} : la configuration « {1} » imposée pour la mission {2} est interdite à sa nation ; il garde son armement. »
**Limites** : « Aucun avion de la mission n'a de configuration publiée. » signale qu'il n'y a rien à choisir.
:::

:::fiche Configuration ordonnée pour un avion
**Déclenchement** : vous ordonnez à un de vos avions la configuration qu'il prendra à ses réarmements : une configuration publiée de son type ou un gabarit d'emport (fichier des gabarits, lu au lancement du scénario).
**Ce que fait l'unité** : au sol à sa base (ou sur son pont), une fois par remise en œuvre, il rend au stock ce qu'il emporte et y prend la configuration ordonnée, si le stock (avec ce qu'il a à bord) la permet. L'ordre l'emporte sur la configuration automatique et sur la configuration imposée à la mission ; il tient jusqu'au retour à « Automatique ». Changer de configuration le garde au sol au moins 20 min. Les leurres restent tels quels. Sinon l'ordre est refusé et l'avion garde son armement ; il est retenté au réarmement suivant.
**Valeurs** : refus quand la base n'a pas de stock de munitions, quand tous ses dépôts sont hors d'usage, quand la configuration sert une autre nation, ou quand il manque des munitions (chacune nommée avec le nombre voulu et ce qui est disponible). Un gabarit plus lourd que la charge utile de l'avion, ou dont une munition ne lui convient pas, n'est pas proposé.
**Réglage** : fiche de l'avion, ligne « Réarmement » ; menu radial « Réarmer avec… » (cet avion et ceux du même type de la sélection).
**IA** : l'IA n'ordonne pas de configuration à un avion ; elle n'emploie pas les gabarits d'emport.
**Journal** : « Aéronef {0} : réarmé avec « {1} », comme ordonné. » ; « Aéronef {0} : réarmement avec « {1} » refusé, il manque dans le stock de sa base : {2} … ; il garde son armement. » ; « … sa base n'a pas de stock de munitions … » ; « … les dépôts de munitions de sa base sont hors d'usage … » ; « … cette configuration n'est pas employée par sa nation … ». La raison s'affiche aussi sous la ligne « Réarmement » de la fiche.
**Limites** : sans configuration publiée ni gabarit pour son type, la ligne « Réarmement » n'apparaît pas.
:::

### 2.6.3 Patrouille continue

:::fiche Patrouille continue
**Déclenchement** : mission de patrouille aérienne, de guet aérien ou de ravitailleur, option active, au moins deux avions (ou relève par la base active).
**Ce que fait l'unité** : les avions sont partagés entre la station (la moitié, arrondie au-dessus) et une réserve gardée au sol à la fin de sa remise en œuvre. Pour chaque avion en station, l'escadron estime le temps restant avant son bingo (au débit du moment) et le temps qu'il faudrait au premier avion de réserve pour arriver au bord de la zone (attente de fin de remise en œuvre, 60 s de décollage, transit à 250 m/s). La réserve décolle à temps pour arriver 5 min avant que l'avion relevé ne doive partir. Une station à qui il manque un avion (perdu, rentré) reçoit aussitôt un avion de réserve.
**Valeurs** :

| Grandeur | Valeur |
|---|---|
| Avions en station | la moitié, arrondie au-dessus (3 sur 5, 2 sur 4) |
| Marge de relève | 5 min avant le bingo de l'avion relevé (hypothèse STORM) |
| Bingo pris en compte | 1,05 fois le bingo |

**Réglage** : « Patrouille continue » : « La moitié des avions tient la station, les autres attendent au sol et décollent à temps pour relever chaque avion avant son niveau de retour (patrouille, guet aérien, ravitailleur). »
**IA** : actif (les deux doctrines le demandent) : « Doctrine du camp : logistique aérienne « patrouilles continues » activée. »
**Journal** : « Aéronef {0} : gardé au sol en réserve de la patrouille continue {1} ({2} en station sur {3}). » ; « Aéronef {0} : décolle de la réserve, il manque un avion à la patrouille {1} ({2} en station sur {3}). » ; « Aéronef {0} : décolle pour relever l'aéronef {1} en patrouille {2} (son bingo dans {3} min, relève sur place dans {4} min). » ; « Aéronef {0} : quitte la patrouille {1} sans relève disponible. »
**Limites** : sans réserve disponible, l'avion quitte quand même la station à son bingo ; la station se creuse. Le balayage n'a pas de relève.
:::

Exemple : une patrouille de quatre Rafale à 350 km de leur base. Deux tiennent l'hippodrome, deux attendent au sol. Le transit d'un avion de réserve dure 60 s + 350 000 / 250 ≈ 24 min. Quand un avion en station n'a plus que 29 min avant son bingo (24 min de transit + 5 min de marge), son relevant décolle ; il arrive alors que le premier a encore 5 min, puis celui-ci rentre, se remet en œuvre en 45 min et devient à son tour la réserve.

:::fiche Relève par la base
**Déclenchement** : patrouille continue sans avion de réserve, option active, un avion en station doit être relevé.
**Ce que fait l'unité** : l'escadron emprunte un avion du même type, sans mission, au sol à la même base (dans les 3 km de la base de l'avion relevé), prêt à la fin de sa remise en œuvre ou en alerte dans 15 min au plus : le plus tôt prêt, puis le plus petit numéro. L'avion emprunté rejoint la mission et décolle à temps, comme une réserve. L'avion relevé quitte la mission en rentrant : la mission garde sa taille (échange, non renfort).
**Valeurs** : alerte en 15 min au plus.
**Réglage** : « Relève par la base » : « Une patrouille continue sans aéronef de réserve prélève un aéronef du même type sans mission sur la même base pour relever un aéronef sur le départ ; l'aéronef relevé quitte la mission en rentrant. »
**IA** : actif (les deux doctrines le demandent) : « Doctrine du camp : logistique aérienne « relève par les aéronefs de la base » activée. »
**Journal** : « Aéronef {0} : prélevé sur sa base pour relever l'aéronef {1} en patrouille {2}, plus de réserve (son bingo dans {3} min, relève sur place dans {4} min). » ; « Aéronef {0} : quitte la patrouille {1} en rentrant, l'aéronef {2} prélevé sur la base garde sa place. »
**Limites** : la relève par la base prend des avions que vous destiniez peut-être à autre chose ; elle ne prend que des avions sans mission.
:::

### 2.6.4 Ravitaillement en vol

:::fiche Départ vers le ravitailleur
**Déclenchement** : un avion d'une mission qui autorise le ravitaillement, dont le carburant tombe à ce qu'il lui faut pour rentrer (1,05 fois le bingo) plus ce qu'il lui faut pour rejoindre un ravitailleur en station de son camp.
**Ce que fait l'unité** : au lieu de rentrer, il rejoint le ravitailleur en station le plus proche, à 250 m/s et à l'altitude du ravitailleur.
**Valeurs** :

| Condition | Valeur |
|---|---|
| Ravitailleur cherché jusqu'à | 400 km |
| Carburant que le ravitailleur doit pouvoir donner | au moins 1 000 kg |
| Carburant de l'avion en arrivant au ravitailleur | au moins 10 % de ses réservoirs |
| Ravitailleur « en station » | sur l'hippodrome d'une mission de ravitaillement en cours |

**Réglage** : « Ravitaillement en vol » : « Un avion à court de carburant rejoint le ravitailleur en station le plus proche plutôt que de rentrer, fait le plein puis reprend sa mission. »
**IA** : actif.
**Journal** : « Aéronef {0} : va se ravitailler au ravitailleur {1} au lieu de rentrer (mission {2}, {3} km, carburant {4} kg, bingo {5} kg). »
**Limites** : tant qu'il rejoint le ravitailleur ou se ravitaille, l'avion ne rentre pas à son bingo ; c'est l'abandon du ravitaillement qui le renvoie.
:::

:::fiche Ralliement et contact
**Déclenchement** : avion en route vers son ravitailleur.
**Ce que fait l'unité** : il vole une route d'interception vers le point où sera le ravitailleur quand il y arrivera (le ravitailleur faisant ses allers et retours sur son hippodrome), à 250 m/s ; à moins de 20 km, il rapproche à la vitesse du ravitailleur plus une vitesse de rattrapage proportionnelle à l'écart (entre 30 et 80 m/s). À 3 km, il est **au contact** : le carburant passe. Il tient alors sa place sur le flanc du ravitailleur (nacelle gauche pour le premier receveur, droite pour le second), en volant parallèlement à lui et en réglant sa vitesse sur l'écart. Il garde sa place jusqu'à 15 km, mais le carburant ne passe qu'à moins de 3 km. Un ravitailleur sert **deux receveurs à la fois** ; les autres attendent près de lui. Avec un receveur au contact, le ravitailleur tient son cap au lieu de virer, jusqu'à 40 km au-delà de sa zone.
**Valeurs** :

| Grandeur | Valeur (hypothèses STORM) |
|---|---|
| Débit transféré | 1 000 kg/min par receveur (de l'ordre d'un panier ; une perche est plus rapide) |
| Receveurs simultanés | 2 |
| Distance de contact | 3 km |
| Rupture du contact | 15 km |
| Approche finale | à moins de 20 km, rattrapage de 30 à 80 m/s |
| Plein atteint | 98 % des réservoirs |
| Carburant que le ravitailleur garde | 1,25 fois son propre bingo |

**Réglage** : automatique.
**IA** : identique.
**Journal** : « Aéronef {0} : ravitaillé par le ravitailleur {1} ({2} kg, désormais {3} kg), reprend sa mission. » ; chronologie « {0} ({1}) ravitaille depuis {2} ».
**Limites** : dans le calcul d'interception, chaque virage du ravitailleur au bout de son hippodrome est compté comme un demi-tour de navigation (rayon v²/(g·√(n²−1)), facteur de charge 2,5) pendant lequel il reste au point de virage ; tous les receveurs sont compatibles avec tous les ravitailleurs.
:::

Exemple : un Rafale (4 700 kg internes, donnée de la base) arrive au contact avec 1 500 kg. Le plein à 98 % fait 4 606 kg : il reçoit environ 3 100 kg, soit un peu plus de 3 min de transfert. Un KC-135R emporte 90 718 kg (donnée de la base) ; il garde 1,25 fois son bingo et donne le reste, ce qui suffit à faire le plein d'une vingtaine de chasseurs s'il est proche de sa base.

:::fiche Abandon du ravitaillement
**Déclenchement** : l'avion a quitté sa mission, le ravitailleur est perdu ou rentré, le ravitailleur n'a plus rien à donner, ou le ralliement et le ravitaillement durent plus de 45 min.
**Ce que fait l'unité** : s'il est au bingo, s'il a quitté sa mission ou s'il ravitaillait sur le chemin du retour, il rentre ; sinon il reprend sa mission avec ce qu'il a reçu.
**Valeurs** : 45 min au plus (hypothèse STORM).
**Réglage** : automatique.
**IA** : identique.
**Journal** : « Aéronef {0} : ravitaillement au ravitailleur {1} interrompu, {2} ({3} kg reçus). » avec {2} = « il a quitté sa mission », « le ravitailleur est perdu ou rentré », « le ravitailleur n'a plus de carburant à céder », « rejointe du ravitailleur trop longue ».
**Limites** : aucune.
:::

:::fiche Ravitaillement au retour
**Déclenchement** : un avion qui rentre à sa base voit son carburant tomber sous 95 % de son bingo (il entame sa réserve), et sa mission (ou son camp, s'il n'a pas de mission) autorise le ravitaillement.
**Ce que fait l'unité** : il se déroute vers le ravitailleur en station le plus proche de son camp, s'il l'atteint avec au moins 5 % de ses réservoirs et que le ravitailleur peut donner au moins 1 000 kg ; une fois plein, il reprend sa route vers sa base.
**Valeurs** : seuil 95 % du bingo ; réserve à l'arrivée 5 % ; ravitailleur jusqu'à 400 km.
**Réglage** : option « Ravitaillement en vol ».
**IA** : identique.
**Journal** : « Aéronef {0} : à court de carburant en rentrant, se déroute vers le ravitailleur {1} ({2} km, carburant {3} kg, besoin {4} kg). » ; « Aéronef {0} : ravitaillé par le ravitailleur {1} ({2} kg, maintenant {3} kg), rentre à sa base. »
**Limites** : utile surtout après une longue esquive ou un fort vent de face, qui ont mangé la marge du bingo.
:::

:::conseil
Placez l'hippodrome de vos ravitailleurs sur la route de vos patrouilles, hors de portée des défenses connues, et couvrez-le : un ravitailleur abattu laisse ses receveurs sans solution. La chronologie montre la tenue estimée de chaque ravitailleur et les rendez-vous en cours.
:::

:::attention
Une patrouille continue de ravitailleurs n'a de sens qu'avec au moins deux ravitailleurs : avec un seul, il n'y a pas de réserve, et le ravitailleur quitte la station à son bingo sans relève.
:::
