## 6.1 Réglages de doctrine

La doctrine dit à vos unités ce qu'elles ont le droit de faire **d'elles-mêmes** : sur quoi ouvrir le feu, combien de munitions tirer et à quelle distance, quelles émissions garder, quels automatismes appliquer. Elle ne limite pas ce que vous leur ordonnez : un ordre d'attaque passe outre les règles d'engagement (6.1.4).

Ces réglages se posent à quatre niveaux, du plus large au plus proche de l'unité : le **camp**, la **mission**, la **formation**, l'**unité**. Chaque unité applique le réglage du niveau le plus proche qui en fixe un. Ce sous-chapitre décrit la fenêtre « Doctrine et ROE », les règles d'engagement et leur héritage, la différence entre tir automatique et ordre, puis l'alerte donnée quand une unité attaquée ne peut pas riposter.

### 6.1.1 La fenêtre « Doctrine et ROE »

:::fiche Fenêtre « Doctrine et ROE »
**Déclenchement** : menu Fenêtres › « Doctrine et ROE », ou menu Commandement › « Doctrine et ROE du camp… ». Raccourci : Ctrl+F9 (ou Ctrl+Maj+F9) avec les touches « Wargame » (par défaut), F11 avec les touches « STORM d'origine » (annexe A du volume 1).
**Ce que fait l'interface** : elle affiche, de haut en bas, les réglages du camp, puis ceux de chaque mission en cours et de chaque formation. L'en-tête indique « {0} unité(s) à réglage propre » : le nombre de vos unités qui ont leurs propres règles d'engagement et n'héritent donc pas de leur niveau. Un réglage propre à un niveau (et non hérité) est mis en valeur.

| Rubrique | Contenu |
|---|---|
| Case « Appliquer à toutes les unités concernées (écraser les réglages unité par unité) » | voir 6.1.3 |
| « Camp » › « Toutes les unités du camp » | règles d'engagement générales du camp, règles par milieu de contact, émissions |
| « Emploi des armes » | coups par cible et distance de tir, par domaine de la cible (6.1.5) |
| « Économie des munitions » | règle facultative, pour le camp puis par unité (6.4.4) |
| « Tactiques aériennes » | crank, notch, silence par menace, profil d'attaque (2.5), puis les deux règles de jeu aériennes (2.5.9) |
| « Immersion des sous-marins » | immersion automatique (3.4.5) |
| « Artillerie » | tirer et partir (4.4) |
| « Logistique aérienne » | configuration automatique, patrouille continue, ravitaillement en vol, relève par la base (2.6.1) |
| « Missions en cours » | une ligne par mission : nom, « {0} unité(s) », règles d'engagement, règles par milieu, émissions ; « Aucune mission ; tracez-en une ci-dessus » s'il n'y en a pas |
| « Formations » | une ligne par formation, mêmes réglages ; « Aucune formation » s'il n'y en a pas |

**Valeurs** : voir les tableaux ci-dessous.
**Réglage** : chaque bouton ou liste agit aussitôt sur le niveau concerné.
**IA** : un camp commandé par l'IA a la même doctrine ; à sa prise de commandement, le commandant IA passe son camp en armes libres, sauf avec le profil prudent (volume 3, 1.1.4).
**Journal** : aucun propre.
**Limites** : la fenêtre ne règle que votre camp. Le réglage d'une unité isolée se fait dans sa fiche (6.1.2).
:::

Chaque ligne (camp, mission ou formation) porte trois groupes de réglages :

| Réglage | Valeurs (libellés de l'interface) | Remarque |
|---|---|---|
| Règles d'engagement générales | « hériter », « Libres », « Restreintes », « Tenues » | pas de « hériter » sur la ligne du camp, qui a toujours une règle |
| Règles par milieu de contact : « aérien », « surface », « sous-marin », « terrestre » | « hériter », « Libres », « Restreintes », « Tenues » | « hériter » : la règle générale de la même ligne s'applique |
| « Émissions » | « hériter », « Silence », « Nav. », « Radars », « Tout actif » | pas de « hériter » sur la ligne du camp ; voir 5.5 |

Les trois niveaux de règles d'engagement (« armes libres », « armes restreintes », « armes tenues ») décident du tir **automatique** :

| Règle | Tir automatique sur un contact |
|---|---|
| « armes libres » | tout contact confirmé de l'image tactique du camp, à portée, dans les limites de la doctrine d'emploi des armes (6.2.3) |
| « armes restreintes » | seulement un contact **identifié**, ou un contact aérien jugé **hostile par l'IFF** (5.1.8) ; une cible planifiée du scénario n'est pas tirée d'office : elle l'est par les frappes planifiées, à leur heure |
| « armes tenues » | aucun |

Quelle que soit la règle, un navire ou une unité terrestre se défend contre les munitions qui l'attaquent, même en armes tenues (6.4) ; un avion en vol prend de même à partie les munitions lentes et basses (2.8.4). Les munitions gardées en **réserve de feu** (volume 1, 6.2.4 ; volume 4, 7.8) ne partent pas en tir automatique : seulement sur votre ordre d'attaque. Un contact neutre n'est jamais engagé d'office, même en armes libres : seulement sur ordre d'attaque.

Sans réglage, un camp est en « armes restreintes ».

:::conseil
Réglez « Tenues » pour le camp et « Libres » sur la seule mission de patrouille chargée d'intercepter : le reste de vos forces ne tirera pas sans votre ordre.
:::

### 6.1.2 Le réglage d'une unité

La fiche d'unité porte la rubrique « Règles », avec trois boutons « Libres », « Restreintes », « Tenues ». À côté du libellé, l'origine de la règle en vigueur :

| Origine affichée | Sens |
|---|---|
| « réglage propre » | l'unité a sa propre règle |
| « formation {0} » | règle héritée de sa formation |
| « mission {0} » | règle héritée de sa mission |
| « camp » | règle du camp |

Quand l'unité a un réglage propre, un bouton « hériter » apparaît (« Abandonner son réglage propre et reprendre celui de sa formation, de sa mission ou du camp »). Sous les boutons, une liste par milieu de contact (« aérien », « surface », « sous-marin », « terrestre ») montre la règle qui s'applique contre ce milieu et permet de la fixer pour l'unité seule (« hériter », « Libres », « Restreintes », « Tenues »).

D'autres chemins donnent une règle propre à une ou plusieurs unités :

- la fiche d'une sélection de plusieurs unités, rubrique « Règles », règle toutes les unités sélectionnées ;
- la palette de commandes (Ctrl+K) propose « Règles : Libres », « Règles : Restreintes », « Règles : Tenues » ;
- menu Commandement › « Armes tenues / héritées (sélection) » (touche A avec les touches « Wargame ») : met les unités sélectionnées en armes tenues, ou, si la première l'est déjà, leur rend les règles héritées ; message « Armes tenues pour {0} unité(s) » ou « Règles héritées pour {0} unité(s) » ;
- « Armes tenues / héritées (toutes unités) » (Ctrl+A) fait de même pour toutes vos unités.

Les fiches des unités adverses affichent leur règle sans permettre de la changer.

### 6.1.3 L'héritage des réglages

:::fiche Règle d'engagement en vigueur pour une unité
**Déclenchement** : chaque fois qu'une unité envisage un tir automatique, ou qu'un tir direct lui est ordonné.
**Ce que fait l'unité** : elle prend la règle la plus proche. Pour un contact d'un milieu donné, l'ordre de recherche est le suivant ; la première valeur trouvée l'emporte :

| Rang | Réglage |
|---|---|
| 1 | règle propre de l'unité pour ce milieu |
| 2 | règle propre générale de l'unité |
| 3 | règle de la zone d'engagement du camp où se trouve le contact (6.1.8) |
| 4 | règle de sa formation pour ce milieu, sinon de sa mission pour ce milieu |
| 5 | règle générale de sa formation, sinon de sa mission |
| 6 | règle du camp pour ce milieu |
| 7 | règle générale du camp |

Une unité qui appartient à la fois à une formation et à une mission prend donc le réglage de la formation. La règle d'une mission ne vaut que pour ses unités et tant que la mission est en cours ; une unité qui la rejoint en hérite, une unité qui la quitte la perd.
**Valeurs** : règle du camp par défaut : « armes restreintes ».
**Réglage** : fenêtre « Doctrine et ROE » (camp, missions, formations) ; fiche d'unité (unité).
**IA** : identique.
**Journal** : la fiche d'unité indique l'origine de la règle générale (6.1.2).
**Limites** : l'origine affichée dans la fiche est celle de la règle générale ; une règle par milieu fixée à un niveau plus large peut encore s'appliquer contre ce milieu, comme le montre la liste par milieu de la fiche.
:::

**Écraser ou non.** Régler un niveau sans cocher « Appliquer à toutes les unités concernées (écraser les réglages unité par unité) » laisse en place les règles propres des unités : elles gardent leur réglage. Cochée, la case efface la règle générale propre de chaque unité du niveau, qui hérite alors du nouveau réglage. Sur la ligne du camp, elle efface aussi les règles des missions et des formations du camp : tout le camp suit la même règle. L'écrasement ne touche pas les règles par milieu de contact.

Le rappel de la fenêtre résume : « Chaque unité prend la règle la plus proche : la sienne, puis celle de sa formation, de sa mission, enfin du camp. Sans écrasement, les unités réglées une par une gardent leur réglage. Sous chaque ligne, une règle par milieu de contact (air, surface, sous-marin, terre) l'emporte sur la règle générale de ce niveau. »

**« hériter » sur une mission ou une formation** retire le réglage de ce niveau : ses unités reprennent celui du niveau suivant.

**Émissions.** La posture d'émission d'un niveau ne s'hérite pas de la même façon : elle est appliquée aussitôt à toutes les unités du niveau, et à une unité qui rejoint plus tard une mission dotée d'une posture (5.5). Le niveau le plus proche l'emporte : formation, puis mission, puis camp.

**Autres automatismes.** Les tactiques aériennes, l'immersion automatique et « Tirer et partir » se règlent pour le camp dans cette fenêtre et pour une unité dans sa fiche, le réglage de l'unité l'emportant. La logistique aérienne se règle pour le camp ici et pour une mission dans la fenêtre Missions, le réglage de la mission l'emportant. Les valeurs proposées sont « défaut (actif) » ou « défaut (inactif) » selon l'automatisme, « actif » et « inactif ».

| Automatisme | Défaut |
|---|---|
| Crank, Notch, Silence par menace, Profil d'attaque | actif |
| Immersion automatique | actif |
| Tirer et partir | inactif |
| Configuration automatique, Ravitaillement en vol | actif |
| Patrouille continue, Relève par la base | inactif |

### 6.1.4 Comportement automatique et ordre du joueur

Les règles d'engagement bornent ce que l'unité fait seule. Vos ordres suivent d'autres règles :

| Chemin | Effet des règles d'engagement |
|---|---|
| Tir automatique (l'unité choisit sa cible) | appliquées, par milieu de contact (6.1.3) |
| Ordre d'attaque (menu du contact, « Attaquer avec la sélection ({0}) », « Attaquer le contact sous le curseur ») | **sans effet** : l'unité engage ce contact quelles que soient ses règles, même en armes tenues, et le sert avant tout autre |
| Tir direct (fenêtre « Tirer », menu « Attaquer avec… (arme et salve) ») | appliquées, selon la règle générale de l'unité : refusé en armes tenues ; en armes restreintes, seulement sur un contact identifié ou jugé hostile par l'IFF |
| Défense contre les munitions | sans effet : toujours permise (6.4) |

:::fiche Ordre d'attaque
**Déclenchement** : vous ordonnez à une ou plusieurs unités d'attaquer un contact.
**Ce que fait l'unité** : hors de portée, elle se dirige vers le contact ; à portée, un navire ou un véhicule s'arrête, un aéronef poursuit son vol. Elle tire sur ce contact en premier, quelle que soit sa règle d'engagement ; avec une règle qui le permet, elle engage ensuite les autres contacts. Un contact neutre n'est engagé que de cette façon.
**Valeurs** : distance de tir et coups par cible de la doctrine d'emploi des armes (6.2.3, 6.1.5).
**Réglage** : l'ordre se donne depuis le contact ; il s'annule par Commandement › « Annuler l'attaque (sélection) » (touche E) ou « Annuler les attaques (toutes unités) » (Ctrl+E) ou prend fin avec le contact, ou quand plus rien ne l'atteint.
**IA** : identique.
**Journal** : la fiche d'unité indique « Attaque en cours » ; fenêtre Raisonnement de l'unité (6.2.4).
**Limites** : l'ordre ne dispense pas des limites de portée : l'unité tire quand le contact entre dans sa limite de tir.
:::

:::fiche Tir direct refusé
**Déclenchement** : vous ordonnez un tir direct à une unité dont la règle générale l'interdit.
**Ce que fait l'unité** : elle ne tire pas.
**Valeurs** : sans objet.
**Réglage** : changer la règle de l'unité, ou donner un ordre d'attaque.
**IA** : identique.
**Journal** : Journal des engagements : « {0} : tir sur {1} refusé par les règles d'engagement ». La fenêtre « Tirer » le rappelle : « Le tir obéit aux règles d'engagement : en « restreintes », seul un contact identifié peut être visé. »
**Limites** : le tir direct suit la règle générale de l'unité, pas sa règle par milieu de contact.
:::

:::attention
En armes tenues, une unité ne riposte pas d'elle-même, même attaquée, sauf contre les munitions. Pour qu'elle engage un contact précis sans lever ses restrictions sur les autres, donnez-lui un ordre d'attaque.
:::

### 6.1.5 L'emploi des armes

La rubrique « Emploi des armes » fixe, pour le camp et par domaine de la cible (« aérien », « surface », « terrestre », « sous-marin »), deux valeurs :

| Liste | Valeurs |
|---|---|
| « Coups par cible » | « défaut ({0}) », puis « 1 coup(s) » à « 8 coup(s) » |
| « Distance de tir (part de la portée) » | « défaut ({0} %) », puis 100 %, 90 %, 80 %, 70 %, 60 %, 50 %, 40 %, 30 % |

Les valeurs par défaut (hypothèses STORM, doctrine prudente depuis le 9 décembre 2026) : 1 coup par cible dans tous les domaines (2 sur un contact dont la position n'est pas mesurée) ; 60 % de la portée contre un aéronef ou un navire, 90 % contre une cible terrestre ou un sous-marin ; un avion qui tire sur un avion prend 45 % de la portée face à lui et 25 % en poursuite (2.8.1). Leur effet sur la distance d'ouverture du feu est décrit en 6.2.3.

Le réglage d'une unité l'emporte sur celui du camp ; il ne se fixe que dans le fichier de scénario (6.1.7). Il n'y a pas de niveau mission ni formation pour l'emploi des armes.

### 6.1.6 Unité attaquée sans pouvoir riposter

:::fiche Alerte « attaquée sans pouvoir riposter »
**Déclenchement** : une de vos unités a été touchée, dans la dernière minute, par une munition ou un tir direct d'une unité adverse, et sa règle contre le milieu de l'attaquant l'empêche de répondre : armes tenues, ou armes restreintes contre un attaquant que votre camp n'a pas identifié.
**Ce que fait l'interface** : elle arrête le temps et affiche « {0} est attaqué mais ne peut pas riposter : règles d'engagement « {1} » », en centrant l'alerte sur l'unité. Si cet arrêt automatique est désactivé, le même texte s'affiche en simple message, sans arrêter le temps.
**Valeurs** : contrôle toutes les 3 s environ ; une seule alerte par unité et par minute.
**Réglage** : type d'arrêt « unité attaquée sans pouvoir riposter (règles d'engagement) », actif par défaut, dans Temps › « Arrêts automatiques… » ou Options › « Arrêts automatiques ». « Arrêt automatique sur événement » désactivé coupe tous les arrêts.
**IA** : sans objet (aide au joueur).
**Journal** : l'alerte elle-même ; les coups reçus figurent au Journal des engagements.
**Limites** : l'alerte ne change aucun réglage : à vous de lever les restrictions de l'unité ou de lui ordonner d'attaquer. Elle ne tient pas compte de l'IFF : en armes restreintes, un attaquant aérien non identifié déclenche l'alerte même si l'unité peut le tirer comme hostile par l'IFF.
:::

### 6.1.7 Les réglages dans le fichier de scénario

Un scénario ne fixe au départ que certains de ces réglages (volume 4) :

| Réglage | Clé du scénario | Volume 4 |
|---|---|---|
| Règles d'engagement propres d'une unité | `roe` de `[[unit]]` : `libres`, `restreintes`, `tenues` (ou `free`, `tight`, `hold`) | 5.2.5 |
| Règles d'engagement des véhicules d'une formation | `roe` de `[[formation]]` ; chaque véhicule la reçoit comme règle propre | 5.3 |
| Émissions au départ | `emcon` de `[[unit]]` ou de `[[formation]]` | 5.2.5, 5.3 |
| Emploi des armes | `[[weapon_doctrine]]` : `side`, `unit` facultative, `domain`, `rounds`, `range_pct` | 7.1 |
| Tactiques aériennes | `[[air_tactics]]` | 7.2 |
| Logistique aérienne | `[[air_logistics]]`, et clés de la mission | 7.3, 6.8 |
| Immersion automatique | `[[sub_reflex]]` | 7.4 |
| Zones d'engagement | `[[roe_zone]]` : `side`, `roe`, `zone`, `name` facultatif | 7.7 |

Les règles d'engagement du camp (« armes restreintes » au départ), celles des missions et des formations en tant que niveaux, et les règles par milieu de contact n'ont pas de clé : elles se règlent dans la fenêtre « Doctrine et ROE » une fois le scénario lancé. Dans l'éditeur de scénarios, le champ « ROE » d'une unité ou d'une formation propose « par défaut », « Libres », « Restreintes », « Tenues ».

### 6.1.8 Les zones d'engagement

Une zone d'engagement associe à une portion de la carte une règle (« Libres », « Restreintes », « Tenues ») valable pour les contacts qui s'y trouvent. Elle sert par exemple à interdire le tir au-dessus d'une ville, ou à libérer le feu dans un couloir de transit adverse sans lever les restrictions ailleurs.

**Créer une zone.** Dans la rubrique « Zones d'engagement » de la fenêtre « Doctrine et ROE », choisissez la règle, puis « Tracer un cercle » (appuyez au centre et faites glisser jusqu'au rayon) ou « Tracer un polygone » (un clic par sommet, double-clic ou Entrée pour fermer, Retour arrière pour retirer le dernier point, Échap pour annuler). La zone apparaît dans la liste : les boutons de règle la modifient, ◎ centre la carte sur elle, ✕ la supprime. Un scénario peut aussi en fournir dès le départ (volume 4, 7.7).

**Priorité.** La règle de la zone s'applique au contact qui s'y trouve, selon sa position estimée par votre camp. Elle l'emporte sur les règles du camp, des missions et des formations, mais jamais sur le réglage propre d'une unité (tableau de 6.1.3, rang 3). Là où plusieurs zones de votre camp se chevauchent, la plus restrictive s'applique : « Tenues », puis « Restreintes », puis « Libres ». Les zones valent pour le tir automatique et pour le tir direct ; un ordre d'attaque n'en tient pas compte.

**Carte.** Les zones de votre camp sont tracées en tirets, en vert (« Libres »), ambre (« Restreintes ») ou rouge (« Tenues »), avec leur nom et leur règle. La couche s'active ou se masque par Affichage › « Zones d'engagement ».

### 6.1.9 La posture par contact

La posture est votre jugement sur un contact précis. Elle remplace sa classification dans la décision d'une unité d'ouvrir le feu d'elle-même :

| Posture | Tir automatique |
|---|---|
| « Selon la classification » | règle d'engagement appliquée normalement (6.1.4) |
| « Hostile » | engagé comme un contact identifié hostile : en armes libres ou restreintes, pas en armes tenues |
| « Neutre », « Ami supposé », « À ignorer » | jamais engagé de lui-même |

La posture se fixe dans la colonne « Posture » de la fenêtre Contacts, dans la fiche d'un contact identifié, ou par l'entrée « Posture » du menu du contact sur la carte. Elle apparaît sur le symbole : son cadre prend l'identité choisie (hostile, neutre, ami supposé) et l'étiquette porte une marque courte (HOS, NEU, AMI?, IGN). Elle vaut pour tout votre camp et s'efface d'elle-même quand le contact est perdu. Un ordre d'attaque engage le contact quelle que soit sa posture ; une unité neutre réelle n'est jamais engagée d'elle-même, même posée « Hostile ».
