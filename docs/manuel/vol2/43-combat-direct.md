## 4.3 Combat direct et protection

Le combat entre véhicules suit la chaîne physique du tir direct : **voir** la cible, la **toucher** (dispersion de l'arme, erreur de télémétrie, correction de visée sur une cible mobile, silhouette présentée), **perforer** le blindage de la face touchée sous son obliquité, après le blindage réactif et la protection active, puis produire un **effet** derrière le blindage. Chaque étape est tirée au sort par un tirage propre au coup : le résultat ne dépend pas de l'ordre dans lequel le moteur examine les véhicules.

Le tir direct concerne les **véhicules de combat** dotés d'une trousse terrestre dans la base : chars, véhicules de combat d'infanterie, transports de troupes, véhicules légers, systèmes antiaériens et pièces d'artillerie (comme cibles). Ses armes sont le canon de char, le canon automatique, le missile antichar, la mitrailleuse et les roquettes non guidées. Les autres armes d'un véhicule (missiles sol-air, artillerie) relèvent du modèle général des munitions (4.4).

### 4.3.1 Voir avant de tirer

:::fiche Viseurs d'un véhicule
**Déclenchement** : permanent ; les viseurs observent comme tout capteur optique.
**Ce que fait l'unité** : chaque équipage voit à l'œil nu ; un véhicule armé d'un canon ou d'un missile a en plus un viseur de jour ; s'il a une caméra thermique, il voit aussi de nuit. Le grossissement allonge les portées de référence de la cible comme sa racine carrée.
**Valeurs** :

| Viseur | Grossissement (détection / identification) | Portée maximale |
|---|---|---|
| Œil nu | ×1 / ×1 | 6 km |
| Viseur de jour | ×8 / ×12 | 8 km |
| Caméra thermique, 1re génération | ×6 / ×10 | 10 km |
| Caméra thermique, 2e génération | ×8 / ×14 | 10 km |
| Caméra thermique, 3e génération | ×10 / ×18 | 10 km |

La génération de la caméra et la présence d'un télémètre laser sont des données de la base ; les grossissements par génération sont des hypothèses STORM.
**Réglage** : automatique.
**IA** : identique.
**Journal** : fiche d'unité, rubrique « Tir direct » (« caméra thermique », « télémètre laser »…).
**Limites** : pas de jumelles de vision nocturne à intensification de lumière distinctes : un véhicule sans caméra thermique est soumis à la lumière ambiante.
:::

La **signature** d'un véhicule au sol se déduit de sa classe de taille : il est vu à l'œil nu, de jour et par temps clair, à 600 m par classe de taille (un char, de taille 4, à 2,4 km ; environ 6,8 km dans un viseur de jour ×8), et identifié à 30 % de cette distance ; la signature infrarouge vaut 1,3 fois la signature visuelle (hypothèses STORM). Cette signature varie :

| Situation de la cible | Facteur |
|---|---|
| En mouvement (plus de 1 m/s) | ×1,5 |
| Arrêtée sous les arbres ou dans une zone bâtie | ×0,6 |
| A tiré dans les 10 dernières secondes | ×2 (en plus du facteur précédent) |

La lumière ne compte que pour la vision : pleine au-dessus de 10 000 lux, environ un tiers au coucher du soleil, un sixième sous la pleine lune, un vingtième par nuit noire ; une caméra thermique ne dépend pas de la lumière. La visibilité météo borne les portées ; une caméra thermique voit une fois et demie plus loin dans la brume, mais pas mieux sous la pluie ou la neige.

:::fiche Ligne de vue entre unités au sol
**Déclenchement** : toute détection et tout tir entre deux unités terrestres.
**Ce que fait l'unité** : la ligne part des viseurs du tireur, à 2,5 m au-dessus de son sol, et vise le sommet de la cible (hauteur de caisse plus tourelle, 2,2 m par défaut). Elle est suivie tous les 30 m, sur le relief augmenté de la hauteur de ce qui le couvre (4.1.2), avec la courbure de la Terre. Le relief et les bâtiments l'arrêtent. Un bois la laisse passer sur **100 m** de profondeur cumulée ; au-delà, elle est coupée. Les 40 premiers et derniers mètres ne comptent pas : un véhicule à la lisière d'un bois voit hors du bois et y est vu. Un nuage de fumigènes la coupe.
**Valeurs** : œil à 2,5 m, pas de 30 m, lisières de 40 m, 100 m de bois traversables (hypothèses STORM).
**Réglage** : automatique.
**IA** : identique.
**Journal** : aucun ; un tir refusé faute de vue ne part pas.
**Limites** : la hauteur des obstacles est une moyenne par classe (forêt 15 m, bâti 10 m) : pas de clairières, de haies ni de bâtiments isolés plus petits que la maille.
:::

:::fiche Défilement de caisse
**Déclenchement** : la ligne de vue atteint la tourelle de la cible mais pas les 80 % inférieurs de sa caisse.
**Ce que fait l'unité** : la cible est **en défilement de caisse** : seule sa tourelle est présentée au tireur, qui doit viser une silhouette plus basse, et tout coup au but frappe la tourelle.
**Valeurs** : caisse masquée sur 80 % de sa hauteur.
**Réglage** : automatique (selon le terrain).
**IA** : identique.
**Journal** : aucun propre.
**Limites** : le véhicule ne cherche pas de lui-même une position en défilement ; il en profite quand le relief la lui donne. Un véhicule sans tourelle ne peut pas être en défilement.
:::

### 4.3.2 La probabilité de toucher

:::fiche Probabilité de toucher d'un coup de canon
**Déclenchement** : chaque coup de canon, de canon automatique, de mitrailleuse ou de roquette.
**Ce que fait l'unité** : la probabilité est celle qu'un tir dispersé selon une loi normale tombe dans la silhouette présentée. Les erreurs s'additionnent :
- **dispersion** de l'arme : 0,2 mrad (6 mrad pour une roquette non guidée) ;
- **erreur de visée** de la conduite de tir : de 0 (conduite parfaite) à 0,9 mrad (aucune), selon la qualité de la conduite de tir (donnée de la base) ; une optique hors service la ramène à « aucune » ;
- **tireur en mouvement** : +0,3 mrad avec un canon stabilisé, +2 mrad sinon ;
- **erreur fixe** de 0,57 m au but (point visé, saut du canon, lot de munitions) ;
- **erreur de distance**, traduite en erreur en hauteur par la courbure de la trajectoire : 5 m avec un télémètre laser, 10 % de la distance avec un télémètre optique, 20 % avec une hausse simple, 25 % sans télémètre ;
- **correction de visée** sur une cible qui se déplace en travers : l'erreur vaut entre 5 % et 20 % (selon la conduite de tir) du déplacement de la cible pendant le temps de vol.

La silhouette présentée dépend de l'angle sous lequel la cible est vue (largeur de face ou longueur de flanc) et de sa hauteur (tourelle seule en défilement).
**Valeurs** : vitesses moyennes des projectiles (hypothèses STORM) :

| Projectile | Vitesse moyenne |
|---|---|
| Obus-flèche de char | 1 650 m/s |
| Obus à charge creuse de char | 950 m/s |
| Autre obus de char | 850 m/s |
| Canon automatique, perforant / explosif | 1 100 / 1 000 m/s |
| Mitrailleuse | 800 m/s |
| Roquette | 600 m/s |
| Missile antichar | 200 m/s |

Une rafale de canon automatique compte 3 coups, une rafale de mitrailleuse 5, chacun avec cette probabilité. Le modèle est calé pour qu'un char moderne (télémètre laser, bonne conduite de tir, canon stabilisé) touche un char arrêté vu de face 9 fois sur 10 à 1 km, 7 à 2 km, 5 à 3 km (hypothèses STORM).
**Réglage** : automatique.
**IA** : identique.
**Journal** : « {0} tire {1} ({2}) sur {3} — {4} % de toucher ».
**Limites** : la nuit, la fumée de combat et la poussière n'altèrent pas la précision d'un coup une fois la cible vue. Pas de tir en mouvement à grande vitesse différencié : un tireur qui roule à 5 km/h ou à 50 km/h subit la même pénalité.
:::

Le projectile vole pendant son temps de vol (1,2 s pour un obus-flèche à 2 km) ; le coup est résolu à l'arrivée.

### 4.3.3 L'engagement automatique

:::fiche Tir direct automatique
**Déclenchement** : une fois par seconde, pour chaque véhicule armé dont les armes ne sont pas hors service, selon sa règle d'engagement contre les contacts **terrestres** : armes libres, tout contact ennemi ; armes restreintes, les contacts **identifiés** ; armes tenues, aucun, sauf le contact d'un ordre d'attaque.
**Ce que fait l'unité** :
1. elle retient les véhicules ennemis de l'image tactique qu'elle a vus elle-même ou reçus par la liaison de son camp, à portée de ses armes ;
2. elle passe d’abord au contact d’un ordre d’attaque. Sinon, elle donne la priorité aux chars, puis aux véhicules de combat ou de transport, puis aux véhicules légers. À menace égale, elle retient le plus proche ;
3. elle passe à la cible suivante si un missile ami de tir direct vise déjà cette cible ou si deux tireurs amis ont des projectiles en vol vers elle. Un ordre d’attaque reste prioritaire ;
4. elle tire **une arme principale** (canon, missile ou roquettes) par seconde, plus ses canons automatiques et mitrailleuses, chacune sur une cible qu’elle peut voir, atteindre et blesser ;
5. elle essaie les types de munitions dans l’ordre ci-dessous. Elle retient le premier disponible qui atteint au moins 60 % du blindage présenté pour un canon, un missile ou des roquettes, ou 80 % pour un canon automatique ou une mitrailleuse. La probabilité de toucher doit atteindre **15 %**.
**Valeurs** :

| Cible | Ordre de choix des munitions d'un canon |
|---|---|
| Char | flèche, charge creuse, perforant, explosif |
| Autre blindé (30 mm ou plus de face) | perforant, flèche, charge creuse, explosif |
| Véhicule non blindé | explosif, charge creuse, perforant, flèche |

Un missile n'est jamais tiré sur un véhicule léger, ni sur une cible que le canon principal peut traiter (portée et perforation) : il est gardé pour ce que le canon ne peut pas faire. La base donne la cadence et la dotation. Une arme automatique de tir direct au sol attend au moins 15 s après chaque rafale automatique (hypothèse de jeu P47, quatre rafales par minute et par arme au maximum).
**Réglage** : règles d'engagement (fiche d'unité, formation, mission, camp, fenêtre Doctrine et ROE) ; ordre d'attaque.
**IA** : identique ; l'IA passe son camp en armes libres en prenant le commandement, sauf avec le profil prudent.
**Journal** : « {0} tire {1} ({2}) sur {3} — {4} % de toucher », puis « {0} de {1} → {2} : {3} ».
**Limites** : le tir direct ne vise que des véhicules terrestres ; un hélicoptère n'en est pas la cible. Un véhicule vu comme deux contacts ne compte qu'une fois.
:::

:::attention
« Armes restreintes » autorise le tir automatique sur les contacts **identifiés**, pour le tir direct comme pour les missiles, l'artillerie et les autres armes du modèle général (qui tirent aussi sur un contact aérien jugé hostile par l'IFF). Une formation blindée en armes restreintes ouvre donc le feu d'elle-même sur un char ennemi identifié, et une batterie sol-air sur un avion hostile.
:::

:::fiche Arrêt pour tirer (canon non stabilisé)
**Déclenchement** : un véhicule dont le canon n'est pas stabilisé a une cible à engager.
**Ce que fait l'unité** : elle s'arrête (freinage à 4 m/s²) pour 10 s, renouvelées tant qu'elle engage ; elle ne tire pas tant qu'elle roule à plus de 1 m/s.
**Valeurs** : arrêt de 10 s (hypothèse STORM).
**Réglage** : automatique.
**IA** : identique.
**Journal** : aucun.
**Limites** : le véhicule reprend son mouvement dès la fin de l'arrêt, sans chercher d'abri.
:::

La **portée pratique** d'une arme, affichée sur la fiche d'unité, est la plus grande distance à laquelle l'équipage, arrêté, ouvrirait le feu de lui-même sur un char arrêté vu de face (probabilité de toucher d'au moins 15 %), ou sa portée maximale si elle est plus courte.

### 4.3.4 Les missiles antichars

:::fiche Missile antichar
**Déclenchement** : tir d'un missile antichar par l'engagement automatique ou un ordre d'attaque.
**Ce que fait l'unité** : le missile vole à 200 m/s. Sa probabilité de toucher ne dépend pas de la distance : c'est celle de son guidage. Un missile **guidé par le tireur jusqu'à l'impact** (fil, commande radio, faisceau laser) exige que le tireur reste en vie et garde la cible en vue (relief, bois, fumigènes) jusqu'à l'arrivée ; sinon il est perdu. Un tireur ne peut guider qu’un missile de tir direct à la fois. Il attend la fin du vol avant d’en lancer un autre, même si son arme est prête. Un missile « tire et oublie » se guide seul. Un missile à **attaque par le toit** frappe le toit.
**Valeurs** :

| Situation | Probabilité de toucher |
|---|---|
| Tireur arrêté, ou missile « tire et oublie » | 0,9 |
| Missile guidé par le tireur, tireur en mouvement avec stabilisation | 0,5 |
| Missile guidé par le tireur, tireur en mouvement sans stabilisation | pas de tir |

Sont « tire et oublie » : Javelin, Spike, MMP, Akeron, NLAW, Brimstone ; les autres missiles antichars sont guidés par le tireur (hypothèses STORM).
**Réglage** : automatique.
**IA** : identique.
**Journal** : « guidage perdu » dans la ligne de résultat quand le tireur perd la cible ou est tué.
**Limites** : un missile à 4 km vole 20 s : la cible a le temps de passer derrière une crête. Pas de brouillage des missiles à commande optique ni de leurre laser, hors protection active.
:::

### 4.3.5 Perforation et blindage par face

:::fiche Face touchée et obliquité
**Déclenchement** : chaque coup au but.
**Ce que fait l'unité** : la face touchée dépend de l'angle entre l'axe de la cible et la direction du tireur : **avant** jusqu'à 45° de l'axe, **flanc** de 45° à 135°, **arrière** au-delà. Le coup frappe la tourelle (si la cible en a une) avec une probabilité égale à la part de la tourelle dans la hauteur du véhicule, et toujours en défilement de caisse. Dans la face, l'obliquité est l'écart à la perpendiculaire : le blindage rencontré est celui de la face divisé par le cosinus de cet écart, au plus doublé.
**Valeurs** : sept faces, chacune avec deux valeurs de blindage (données de la base) : contre les projectiles cinétiques (et l'explosif) et contre les charges creuses :

| Face | Abréviation du journal |
|---|---|
| Caisse avant, flanc, arrière | caisse av., caisse fl., caisse ar. |
| Tourelle avant, flanc, arrière | tour. av., tour. fl., tour. ar. |
| Toit | toit |

**Réglage** : automatique.
**IA** : identique.
**Journal** : « {0} ({1} : {2} mm contre {3} mm) », avec {0} l'effet, {1} la face, {2} la perforation et {3} le blindage rencontré.
**Limites** : pas de zones faibles (mantelet, anneau de tourelle, plancher) ni de dispersion du point d'impact dans la face ; pas de ricochet.
:::

Exemple : un tireur placé à 30° de l'axe d'un char le touche sur la face avant sous 30° d'obliquité ; un blindage de 600 mm y vaut 600 / cos 30° ≈ 690 mm. À 60° de l'axe, c'est le flanc qui est touché, sous 30° aussi.

:::fiche Perforation selon la munition et la distance
**Déclenchement** : chaque coup au but.
**Ce que fait l'unité** : la perforation est comparée au blindage de la face, cinétique ou charge creuse selon la munition.
**Valeurs** :

| Munition | Perforation |
|---|---|
| Obus-flèche | perforation publiée à sa distance de référence, décroissant de 4 % par km au-delà |
| Perforant de canon automatique | perforation publiée, décroissant de 8 % par km |
| Perforant plein calibre d'un canon de char | 60 % de celle de l'obus-flèche |
| Charge creuse, missile, roquette à charge creuse | perforation publiée, constante avec la distance |
| Explosif, balle de mitrailleuse | équivalent de perforation de l'arme (donnée de la base), contre le blindage cinétique |

Les décroissances sont des hypothèses STORM.
**Réglage** : automatique.
**IA** : identique.
**Journal** : la perforation est le troisième nombre de la ligne de résultat.
**Limites** : pas de chute de précision ni de perforation pour une munition ancienne ou défectueuse.
:::

### 4.3.6 Protections : réactif, protection active, fumigènes

:::fiche Blindage réactif
**Déclenchement** : un obus-flèche, une charge creuse ou un missile frappe une face qui porte des briques réactives.
**Ce que fait l'unité** : la brique est là avec une probabilité égale à la couverture restante de la face ; elle est alors consommée et ajoute son effet au blindage. Une munition **anti-réactif** n'en subit que la moitié contre le cinétique ; une **charge tandem** l'annule contre la charge creuse. Quand la valeur de blindage de la base inclut déjà le réactif, un coup qui tombe hors des briques rencontre ce blindage diminué de l'effet du réactif (jamais moins de 30 %).
**Valeurs** : effet ajouté (mm RHA), données publiées par famille :

| Famille | Contre obus-flèche | Contre charge creuse |
|---|---|---|
| Léger (Kontakt-1) | 0 | 240 |
| Lourd (Kontakt-5) | 200 | 600 |
| Relikt | 250 | 600 |

**Réglage** : automatique.
**IA** : identique.
**Journal** : « {0}, brique réactive » à la place de la face, quand une brique a fonctionné.
**Limites** : l'obus perforant plein calibre et l'obus explosif ne déclenchent pas de brique. Une face qui a perdu ses briques reste dégarnie jusqu'à la fin de la simulation.
:::

:::fiche Protection active
**Déclenchement** : un missile arrive sur un véhicule qui porte une protection active et a encore des coups.
**Ce que fait l'unité** : un système **destructif** (Trophy, Arena…) tente d'abattre tout missile ; un système de **brouillage** ne trompe que les missiles guidés par le tireur. Chaque tentative consomme un coup.
**Valeurs** :

| Système | Contre missile direct | Contre attaque par le toit | Contre missile guidé par le tireur |
|---|---|---|---|
| Destructif | 0,8 | 0,5 | 0,8 |
| Brouillage | 0 | 0 | 0,5 |

Hypothèses STORM ; le nombre de coups est une donnée de la base.
**Réglage** : automatique.
**IA** : identique.
**Journal** : « détruit par la protection active ».
**Limites** : la protection active n'agit ni sur les obus de canon ni sur les roquettes non guidées.
:::

:::fiche Fumigènes
**Déclenchement** : ordre « Fumigènes » (véhicule ou formation), ou réflexe : un missile guidé suivi en vol, qui se dirige vers le véhicule, arrive à moins de 3 km.
**Ce que fait l'unité** : elle tire une salve de ses lance-pots : un nuage de 60 m de rayon se forme 50 m devant elle et dérive avec le vent pendant 2 min. Tant qu'il dure, il coupe la ligne de vue entre unités au sol qui le traverse, pour la détection, le tir et le guidage d'un missile par son tireur.
**Valeurs** : rayon 60 m, à 50 m devant, durée 120 s (hypothèses STORM) ; nombre de salves : donnée de la base.
**Réglage** : bouton « Fumigènes » de la fiche d'unité ou de la formation ; réflexe : Options › Réalisme › Réflexes de mes unités.
**IA** : identique.
**Journal** : aucun propre ; fiche d'unité « Fumigènes » (salves restantes).
**Limites** : le nuage est posé devant le véhicule, quelle que soit la direction de la menace. Le réflexe réagit aux missiles du modèle général (missiles air-sol, munitions guidées) comme aux **missiles antichars tirés en tir direct** : la fumée part quand le missile arrive à moins de 3 km, ou dès son départ s'il est tiré de plus près ; un missile guidé par son tireur perd alors son guidage. La fumée ne coupe pas la vue d'un aéronef.
:::

### 4.3.7 Faire face à la menace

:::fiche Faire face à la menace
**Déclenchement** : une fois par seconde, un véhicule arrêté et sans ordre, quand l'image tactique de son camp montre une piste terrestre ennemie localisée à moins de 6 km.
**Ce que fait l'unité** : elle tourne sa caisse vers la piste la plus proche, pour lui présenter sa face avant, la mieux blindée.
**Valeurs** : 6 km, au-delà de la portée pratique des canons de char et de la plupart des missiles antichars ; rotation de 20°/s pour un chenillé (pivot), 10°/s pour un véhicule à roues (hypothèses STORM).
**Réglage** : Options › Réalisme › Réflexes de mes unités.
**IA** : identique.
**Journal** : aucun.
**Limites** : face à deux ennemis venant de directions différentes, le véhicule ne fait face qu'au plus proche. Une installation fixe (sans vitesse sur route) ne tourne pas.
:::

### 4.3.8 Les effets derrière le blindage

:::fiche Effet d'un coup au but
**Déclenchement** : un coup qui touche, après protection active et réactif.
**Ce que fait l'unité** : l'effet est tiré d'après la **marge**, rapport de la perforation au blindage rencontré :
- marge inférieure à 0,8 : pas de perforation ; 5 % de chances de mettre l'optique hors service ;
- de 0,8 à 1 : perforation limite ; 30 % de chances d'un dégât, également réparti entre immobilisation, armement hors service, optique hors service et perte d'un membre d'équipage ;
- 1 ou plus : perforation. Un char à carrousel (famille T-64, T-72, T-80, T-90) percé au flanc de caisse explose dans 70 % des cas. Sinon, le véhicule est détruit avec la probabilité de sa classe ; s'il survit, il peut être immobilisé (30 %), perdre son armement (30 %), son optique (20 %), et perd un membre d'équipage (deux si la marge dépasse 1,5). Sans équipage, il est détruit.
**Valeurs** : probabilité de destruction après perforation (hypothèses STORM), qui croît avec la marge jusqu'à une marge de 2 :

| Classe | Destruction |
|---|---|
| Char | 0,4 à 0,7 |
| Véhicule de combat ou de transport | 0,6 à 0,9 |
| Véhicule léger | 0,9 |

**Réglage** : automatique.
**IA** : identique.
**Journal** : « sans pénétration », « endommagé », « détruit », « détruit, explosion des munitions » ; fiche d'unité « immobilisé », « armement hors service », « optique hors service ».
**Limites** : un véhicule immobilisé garde sa tourelle et tire encore ; un véhicule dont l'optique est hors service tire comme sans conduite de tir. Aucun dégât ne se répare (4.5). Pas d'incendie progressif ni d'évacuation de l'équipage.
:::

### 4.3.9 Limites

- Pas d'infanterie antichar à pied, de lance-roquettes portatifs ni de mines antichars.
- Pas de tir indirect au canon de char, ni de tir de destruction sur des bâtiments en tir direct.
- La décision de tir est prise par véhicule, sans tir de section ni désignation d'objectifs par le chef.
- La nuit et la fumée de combat n'agissent que sur la détection et la ligne de vue, pas sur la dispersion.
