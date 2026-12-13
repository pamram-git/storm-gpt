## 2.3 Missions aériennes

### 2.3.1 Principe

Une mission est un ordre permanent donné à un groupe d'aéronefs. Vous la **définissez** à l'état-major (sans délai), vous y **affectez** des unités (l'ordre suit le réseau et ses délais), puis le moteur conduit chaque aéronef affecté, seconde après seconde, avec les ordres que vous lui donneriez vous-même : aller sur zone, patrouiller, passer en armes libres, rentrer. Le tir est confié aux règles d'engagement et à l'engagement automatique.

**Création** : menu Commandement › Nouvelle mission… (ou F11), choix du type, de l'altitude (boutons 150, 1 000, 3 000, 6 000 et 9 000 m ; 6 000 m par défaut, 9 000 m proposé pour le guet aérien), puis tracé de la zone sur la carte (« appui au centre, glisser pour le rayon ; Échap pour renoncer »). La sélection peut y être affectée d'emblée. Une escorte se crée en choisissant la mission escortée (« Créer l'escorte »). La fenêtre **Missions** liste vos missions, leurs unités, leurs liens, leur planification, leur plan de vol et leur logistique aérienne. La fenêtre **Plan des missions (chronologie)** montre leur déroulement dans le temps.

:::attention
Pour une **frappe**, le bouton 6 000 m proposé par défaut crée en réalité une frappe à **300 m**. Si vous voulez une frappe à moyenne altitude, choisissez explicitement une autre altitude, ou corrigez l'altitude des branches dans le plan de vol (2.4).
:::

**États d'une mission** : « en cours », « en attente » (de son déclenchement), « accomplie », « échouée », « annulée ». Une mission échoue quand elle a eu des unités et qu'il ne lui en reste plus aucune (toutes perdues ou retirées). Les missions qui se terminent d'elles-mêmes (balayage, frappe, suppression, reconnaissance, escorte, transport unique) sont accomplies quand tous leurs avions sont sur le chemin du retour ; les autres (patrouille, guet aérien, ravitailleur) durent jusqu'à leur annulation ; un soutien électronique s'achève à son heure de fin ou avec ses missions liées.

**Annulation** : « Annuler la mission » renvoie ses avions à leur base (ceux qui attendaient au sol y restent). « Quitter sa mission » fait de même pour un seul aéronef.

**Vitesses employées par les missions** (hypothèses STORM, toujours plafonnées à la vitesse maximale de l'appareil) :

| Phase | Vitesse |
|---|---|
| Transit vers la zone | 250 m/s (486 kt, 900 km/h) |
| Hippodrome de patrouille, de guet aérien, de ravitaillement et de soutien électronique (sans vitesse donnée) | 220 m/s (428 kt, 792 km/h) |

:::fiche Hippodrome des missions de station
**Déclenchement** : patrouille, balayage, guet aérien ou ravitailleur arrivé sur zone.
**Ce que fait l'unité** : il vole un hippodrome à travers la zone, entre deux points placés au nord-ouest et au sud-est du centre, à 60 % du rayon. Un point est atteint à 3 km.
**Valeurs** : pour une zone de 50 km de rayon, branches d'environ 60 km entre les deux virages.
**Réglage** : rayon de la zone ; les points d'hippodrome se déplacent ou s'ajoutent dans le plan de vol (2.4).
**IA** : identique.
**Journal** : tâche « {0} · mission {1} ({2}) » ; Raisonnement de l'unité « Mission {0} ({1}) : en route vers la zone. », « … : sur zone. », « … : retour ou mission achevée. »
**Limites** : l'orientation nord-ouest/sud-est est fixe tant que le plan de vol n'est pas modifié.
:::

### 2.3.2 Les types de mission

:::fiche Patrouille aérienne (CAP)
**Déclenchement** : avions affectés à une mission « patrouille aérienne ».
**Ce que fait l'unité** : il monte à l'altitude de la mission, transite vers la zone à 250 m/s, puis vole l'hippodrome à 220 m/s. Il engage selon ses règles d'engagement (la mission ne les change pas). À son bingo, il rentre ; après sa remise en œuvre, il redécolle et reprend la mission de lui-même. Sans munition air-air, il rentre (réflexe « Winchester », 2.5).
**Valeurs** : voir 2.3.1.
**Réglage** : fenêtre Missions ; clé de scénario `kind = "patrouille-aerienne"`. Pour une présence permanente sur zone, activez la patrouille continue (2.6.3).
**IA** : patrouille au-dessus de son effort principal et, en doctrine OTAN, au-dessus de chaque zone défendue menacée par air (2.7).
**Journal** : arrêt automatique « mission {0} accomplie / échouée » quand elle échoue.
**Limites** : sans patrouille continue, chaque avion tourne pour son compte : la station peut se vider si tous atteignent leur bingo ensemble.
:::

:::fiche Balayage
**Déclenchement** : avions affectés à une mission « balayage ».
**Ce que fait l'unité** : il passe en **armes libres**, gagne la zone et y vole l'hippodrome pendant 20 min, puis rentre.
**Valeurs** : 20 min sur zone (hypothèse STORM).
**Réglage** : fenêtre Missions ; clé `kind = "balayage"`.
**IA** : l'IA ne crée pas de balayage.
**Journal** : aucun propre.
**Limites** : la mission s'achève quand tous ses avions rentrent, même s'ils n'ont rencontré personne.
:::

:::fiche Frappe
**Déclenchement** : avions affectés à une mission « frappe », avec ses domaines visés (surface, sol).
**Ce que fait l'unité** : il monte à l'altitude de la mission, passe en armes libres et vole vers le centre de la zone à 250 m/s. Les avions qui partent ensemble arrivent ensemble (2.3.6). Sur zone, l'engagement automatique tire sur les cibles des domaines visés que connaît l'image du camp. Il rentre quand il n'a plus de munitions pour ces domaines, ou quand il n'a rien tiré pendant 5 min au-dessus de la zone. Faute de tâche sur zone, il fouille la zone à 70 % de sa vitesse maximale. Les profils d'attaque (contournement, basse altitude, ressource) s'appliquent dès son départ vers la zone (2.5).
**Valeurs** : 5 min sans tir sur zone (hypothèse STORM).
**Réglage** : fenêtre Missions (type, domaines, altitude) ; clé `kind = "frappe"`, `domains`.
**IA** : frappe de quatre avions sur son effort principal quand des cibles y sont connues (2.7).
**Journal** : Journal des engagements pour les tirs et leurs effets.
**Limites** : la frappe n'emploie que les cibles connues de l'image du camp ; sans reconnaissance préalable, elle tourne 5 min puis rentre. Elle est jugée « accomplie » dès que tous ses avions rentrent, quelle qu'en soit la raison : une frappe dont tous les avions font demi-tour au bingo ou endommagés avant la cible est donc, elle aussi, « accomplie ».
:::

:::fiche Lanceurs à longue portée d'une frappe
**Déclenchement** : un navire, un sous-marin ou une unité terrestre dont une arme porte à 50 km ou plus contre les domaines visés est affecté à une frappe ou à une suppression.
**Ce que fait l'unité** : il ne se rend pas sur zone : il tire depuis sa position sur les cibles connues de la zone, au moment qui fait arriver ses munitions à l'heure sur l'objectif de la mission ou de son groupe (temps de vol calculé par le modèle de missile, recalculé chaque seconde). Sans heure sur l'objectif, il tire dès qu'une cible est connue et à portée, sauf si des avions de la mission ou du groupe ne sont pas encore partis : il attend alors l'heure qu'ils fixent. Un sous-marin se met à son immersion de lancement.
**Valeurs** : portée minimale 50 km (hypothèse STORM : roquettes d'artillerie guidées et au-delà) ; une mission de lanceurs seuls est accomplie après 5 min sans rien à tirer.
**Réglage** : affecter l'unité à la mission ; fenêtre Missions › Planification, rubrique « Lanceurs (tirent depuis leur position) ».
**IA** : intègre ses lanceurs à ses frappes (2.7).
**Journal** : « Mission {0} : {1} tire {2} munition(s) sur le contact {3}, arrivée à {4} ».
**Limites** : mêmes règles d'engagement qu'un tir ordonné.
:::

:::fiche Suppression des défenses (SEAD)
**Déclenchement** : avions affectés à une mission « suppression des défenses ».
**Ce que fait l'unité** : comme une frappe, contre toutes les cibles de surface et au sol connues de la zone. Au réarmement, la configuration choisie privilégie les missiles antiradar (2.6.1), qui se guident sur les radars en émission.
**Valeurs** : comme la frappe.
**Réglage** : fenêtre Missions ; clé `kind = "suppression"`.
**IA** : en doctrine OTAN, avant chaque frappe sur une zone défendue par une défense sol-air connue ; la frappe part 5 min après la fin de la suppression.
**Journal** : comme la frappe.
**Limites** : la mission elle-même ne donne pas la priorité aux radars sur les autres cibles ; pas de brouillage d'accompagnement ni de leurres d'attaque.
:::

:::fiche Escorte
**Déclenchement** : avions affectés à une mission « escorte » d'une autre mission aérienne.
**Ce que fait l'unité** : il passe en armes libres et suit le premier avion encore en mission de la mission escortée, 1 000 m au-dessus de lui, à 90 % de sa vitesse maximale. Si plus aucun avion escorté n'est en mission, il rentre. L'escorte s'achève quand la mission escortée n'est plus en cours.
**Valeurs** : +1 000 m, 90 % de la vitesse maximale (hypothèses STORM).
**Réglage** : fenêtre Missions › « Mission escortée » › « Créer l'escorte » ; clé `kind = "escorte"`, `lead`.
**IA** : deux chasseurs pour chaque frappe quand l'adversaire a des avions.
**Journal** : aucun propre.
**Limites** : l'escorte suit un seul avion ; son plan de vol n'est pas modifiable (« L'escorte suit sa mission menée : son plan est montré, il ne se modifie pas. »).
:::

:::fiche Reconnaissance
**Déclenchement** : unités affectées à une mission « reconnaissance ».
**Ce que fait l'unité** : un aéronef gagne la zone à 250 m/s et la parcourt à la moitié de sa vitesse maximale. Un avion piloté y reste jusqu'à son niveau de retour (bingo), 2 h au plus ; un drone y reste jusqu'à son niveau de retour, sans limite de durée (2.1.4). Il rentre ensuite à sa base. Un navire ou une unité terrestre gagne la zone à 80 % de sa vitesse maximale, la parcourt 10 min, puis s'arrête. Ses capteurs alimentent l'image du camp ; il garde son radar même sous menace (2.5.6).
**Valeurs** : avion piloté, 2 h sur zone au plus ; drone, jusqu'au bingo ; navire ou unité terrestre, 10 min (hypothèses STORM).
**Réglage** : fenêtre Missions ; clé `kind = "reconnaissance"`.
**IA** : un avion de reconnaissance par secteur terrestre, renouvelé en continu.
**Journal** : aucun propre.
**Limites** : le parcours de la zone n'est pas un balayage méthodique.
:::

:::fiche Guet aérien (AEW)
**Déclenchement** : avions affectés à une mission « guet aérien ».
**Ce que fait l'unité** : il vole l'hippodrome de la zone à l'altitude de la mission. Il est réputé avoir besoin de son radar : la coupure des émissions selon la menace ne l'éteint jamais.
**Valeurs** : 220 m/s sur l'hippodrome.
**Réglage** : fenêtre Missions (9 000 m proposés) ; clé `kind = "guet-aerien"`. Patrouille continue possible (2.6.3).
**IA** : un hippodrome à 150 km en arrière de son effort principal, vers ses bases, à 9 000 m.
**Journal** : voir 2.7.
**Limites** : la mission n'allume pas le radar : il suit la posture d'émission de l'avion. Vérifiez que celle-ci autorise le radar. L'hippodrome est volé à 220 m/s, au-dessus de la vitesse d'attente de la plupart des avions de guet : réglez la station sur le régime « attente » dans le plan de vol pour allonger la tenue.
:::

:::fiche Ravitailleur (AAR)
**Déclenchement** : ravitailleurs affectés à une mission « ravitaillement en vol ».
**Ce que fait l'unité** : il vole l'hippodrome de la zone et donne du carburant aux avions des missions qui le demandent (2.6.3). Tant qu'un receveur est au contact, il tient son cap au lieu de virer en bout d'hippodrome, jusqu'à 40 km au-delà de sa zone.
**Valeurs** : voir 2.6.3.
**Réglage** : fenêtre Missions ; clé `kind = "ravitailleur"`. Seuls les appareils de la catégorie « ravitailleur » de la base donnent du carburant.
**IA** : planifie ses ravitailleurs selon le carburant qui manque à ses missions (2.7).
**Journal** : chronologie « {0} : hippodrome de {1} km à {2} m, {3} t de carburant à donner ».
**Limites** : tous les receveurs sont réputés compatibles avec tous les ravitailleurs (perche ou panier).
:::

:::fiche Soutien électronique (brouillage à distance)
**Déclenchement** : avions affectés à une mission « soutien électronique ».
**Ce que fait l'unité** : il gagne l'hippodrome de la mission, tracé sur une zone (à travers la zone, comme une patrouille) ou sur un axe (de l'une à l'autre de ses extrémités), et le vole à l'altitude et à la vitesse de la mission. Sur l'hippodrome, il met en marche ses brouilleurs radar et communications : à l'heure fixée ; sans heure fixée, quand une mission liée est engagée (une mission de son groupe de coordination, ou liée à son annulation, qui a une unité en route vers son objectif ou sur zone) ; sans heure ni mission liée, dès son arrivée. Il les coupe quand il quitte l'hippodrome (seuil carburant, retour, ravitaillement en vol), quand plus aucune mission liée n'est engagée, et à la fin de la mission. Au seuil carburant, il rentre comme pour les autres missions aériennes ; la patrouille continue (2.6.3) assure la relève.
**Valeurs** : vitesse de patrouille (220 m/s) sauf vitesse donnée ; marge de 5 km au-delà des extrémités de l'axe ; axe de 10 km au moins (hypothèses STORM).
**Réglage** : fenêtre Missions (« Station » : zone ou axe ; vitesse ; mise en marche et fin en minutes à partir de maintenant ; 9 000 m proposés), ou menu radial « Nouvelle mission ici » (zone de 20 km). Le groupe de coordination et l'annulation liée se règlent dans la rubrique des liens de la mission (2.3.3). Clé `kind = "soutien-electronique"` (`ew-support` accepté), avec `zone` ou `axis`, `speed_kt`, `start_min`, `end_min` (volume 4, 6.3.4).
**Fin** : à l'heure de fin, la mission est accomplie : ses avions coupent leurs brouilleurs et rentrent. Sans heure de fin, elle s'achève quand toutes ses missions liées sont terminées, sinon à son annulation.
**IA** : ne crée pas cette mission. Elle ne touche pas aux brouilleurs des avions qui en ont une.
**Journal** : « Aéronef {0} (soutien électronique {1}) : … brouilleurs radar et communications en marche » (sur zone, heure fixée atteinte ou mission engagée), « … brouilleurs coupés », « Soutien électronique {0} : heure de fin atteinte… » ou « … ses missions liées sont terminées… ». Sur la carte, l'hippodrome est tracé en pointillé double, plus marqué pendant le brouillage.
**Limites** : seuls les brouilleurs radar et communications sont commandés (ni GNSS, ni liaisons satellite, ni lasers). Un avion sans brouilleur vole l'hippodrome sans effet. Le brouillage suit les règles du chapitre 8 (8.2, portée et puissance) ; il signale aussi l'avion aux détecteurs adverses.
:::

:::fiche Transport (ravitaillement d'une base)
**Déclenchement** : avion de transport affecté à une mission « ravitaillement » entre deux bases.
**Ce que fait l'unité** : au sol à la base de départ, il charge le manifeste de la mission, dans la limite du stock de cette base et de sa charge utile publiée (chaque munition pesant sa masse au lancement ; 100 kg faute de donnée). Il vole vers la base d'arrivée comme un avion qui rentre, livre au stock, revient, et recommence si la mission est en rotation. Abattu, il perd sa cargaison.
**Valeurs** : rien n'est créé : la cargaison sort du stock de départ.
**Réglage** : fenêtre Missions (bases de départ et d'arrivée, munitions, rotations) ; clé `kind = "ravitaillement"`, `from`, `to`, `load`, `repeat`.
**IA** : toutes les 10 min, toute base dont le stock d'une munition est tombé sous la moitié de son stock initial est réapprovisionnée par la base qui peut le plus en céder, avec un transport sans mission ; un seul transport en route vers une base à la fois.
**Journal** : « {0} charge {1} munitions à {2} », « {0} livre {1} munitions à {2} », « {0} abattu : {1} munitions perdues » ; décision de l'IA « Ravitaillement de {0} depuis {1} : {2} munitions ».
**Limites** : les escales ne sont pas possibles ; le transport ne charge pas de carburant.
:::

### 2.3.3 Paquets et coordination

Un **paquet** réunit des missions qui doivent agir ensemble : une suppression, la frappe qui la suit, son escorte, des lanceurs à longue portée. STORM vous donne quatre outils : l'heure sur l'objectif commune, les groupes de coordination, les liens entre missions et la planification des départs.

:::fiche Arrivée simultanée d'une frappe
**Déclenchement** : plusieurs avions d'une même frappe ou suppression commencent leur transit dans la même seconde.
**Ce que fait l'unité** : ils partagent une heure sur l'objectif au bord de la zone : celle du plus éloigné volant à 250 m/s. Les plus proches volent plus lentement, jusqu'à 60 % de la vitesse de transit, pour que leurs armes atteignent les défenses en même temps.
**Valeurs** : vitesse de transit entre 60 et 100 % de 250 m/s.
**Réglage** : automatique ; sans effet si la mission appartient à un groupe de coordination (c'est le groupe qui coordonne) ou si son plan de vol est modifié (les vitesses du plan sont respectées).
**IA** : identique.
**Journal** : badge « HSO {0} » dans la fenêtre Missions.
**Limites** : un avion qui part plus tard ne rattrape pas les autres.
:::

:::fiche Heure sur l'objectif choisie
**Déclenchement** : une heure sur l'objectif est fixée pour une frappe, une suppression ou un groupe de coordination.
**Ce que fait l'unité** : chaque avion décolle à une heure calculée à rebours depuis sa distance : 60 s de décollage et de montée, puis le transit compté à 90 % de la vitesse de transit ; en route, il ajuste sa vitesse chaque seconde (de 60 à 100 % de la vitesse de transit) pour atteindre le bord de la zone à l'heure. Un avion qui ne peut pas arriver à l'heure même à pleine vitesse part aussitôt, et la mission est signalée en retard. L'heure du groupe prime sur l'heure propre d'une mission.
**Valeurs** :

| Grandeur | Valeur |
|---|---|
| Décollage et montée | 60 s (hypothèse STORM) |
| Transit pour le calcul du départ | 90 % de la vitesse de transit |
| Tolérance avant signalement de retard | 30 s |

**Réglage** : fenêtre Missions › Planification › « Heure sur l'objectif » (« choisie », date et heure, raccourcis +30, +60, +120 min) ; « Heure du groupe {0} » ; clé de scénario `tot_min` (minutes depuis le début). « Les avions décollent à l'heure calculée à rebours depuis leur distance ; les lanceurs tirent pour que leurs munitions arrivent à cette heure. »
**IA** : fixe une heure aux paquets qui comportent des lanceurs : transit de l'avion le plus éloigné, plus une marge de 10 min (OTAN) ou 15 min (Russie).
**Journal** : « Mission {0} : en retard de {1} sur l'heure sur l'objectif » ; badge « ⚠ retard {0} ».
**Limites** : une heure déjà passée est refusée (« L'heure sur l'objectif choisie est déjà passée. ») ; une heure ne s'applique qu'à une frappe ou une suppression.
:::

:::fiche Groupe de coordination
**Déclenchement** : des frappes et suppressions actives d'un même groupe et d'un même camp ont des avions qui partent dans la même seconde.
**Ce que fait l'unité** : ils partagent une heure sur l'objectif, comme les avions d'une même mission ; l'heure du groupe est conservée, et les avions qui partent plus tard la visent tant qu'elle est devant eux.
**Valeurs** : 60 à 100 % de la vitesse de transit.
**Réglage** : fenêtre Missions › Liens › « Groupe de coordination » (« les frappes et SEAD d'un même groupe partagent une heure sur l'objectif ») ; clé `coord`.
**IA** : un groupe par secteur, nommé « ia:<secteur> », qui comprend aussi les escortes.
**Journal** : décision de l'IA « Groupe de coordination {0} : {1} (heure commune sur l'objectif). »
**Limites** : il faut d'abord donner le groupe à une mission pour pouvoir lui fixer une heure.
:::

:::fiche Liens entre missions
**Déclenchement** : une mission porte un enchaînement ou une annulation liée.
**Ce que fait l'unité** :
- **enchaînement** : la mission reste « en attente » jusqu'à ce que la mission désignée soit accomplie, échouée ou terminée (au choix), puis le délai demandé ; ses avions attendent au sol à leur base (ceux qui sont déjà en vol loin de leur base poursuivent ce qu'ils faisaient). Option : reprendre les unités encore vivantes de la mission précédente ;
- **annulation liée** : la mission est annulée si la mission désignée échoue ou est annulée.
**Valeurs** : délai en minutes.
**Réglage** : fenêtre Missions › Liens (« Après la mission », « Condition », « Délai après déclenchement (min) », « Reprendre les unités de la mission précédente », « Annulation liée ») ; clés `after`, `after_on`, `after_delay_min`, `take_units`, `cancel_with`. Une mission déjà en cours avec des unités ne peut plus attendre une autre mission. Les boucles sont refusées.
**IA** : chaîne suppression → frappe (« Mission {0} enchaînée après la suppression {1} : départ {2} min après sa fin, annulée avec elle. ») et escorte → frappe (« Escorte {0} : attend le départ de {1}, annulée avec elle. »).
**Journal** : « Mission {0} lancée ({1} {2}) », « Mission {0} lancée (enchaînement retiré) », « Mission {0} annulée ({1} {2}) » ; arrêt automatique « mission {0} lancée ».
**Limites** : une mission dont le déclencheur ne peut plus partir reste en attente : la fenêtre l'indique (« ne partira pas : {0} ne remplira plus la condition »).
:::

### 2.3.4 Taille de patrouille et seuil de départ

:::fiche Patrouilles et seuil de départ
**Déclenchement** : une mission reçoit une taille de patrouille ou un seuil de départ.
**Ce que fait l'unité** :
- **seuil de départ** : aucun avion de la mission ne décolle tant que le nombre d'avions prêts n'atteint pas le seuil ; les avions affectés attendent au sol ;
- **patrouilles** : les avions sont groupés en patrouilles de la taille demandée ; une patrouille ne part que lorsque tous ses membres sont prêts.
**Valeurs** : 0 = pas de patrouilles (chaque avion part dès qu'il est prêt) ; 0 = pas de seuil.
**Réglage** : fenêtre Missions › Planification (« Avions par patrouille », « Avions prêts avant départ ») ; clés `flight_size`, `min_launch`.
**IA** : patrouilles de deux ; départ quand deux avions (OTAN) ou quatre (Russie) sont prêts ; au niveau recrue, aucun seuil. Si des pertes rendent le seuil inaccessible, l'IA l'abaisse (« Mission {0} : seuil de départ ramené à {1} avions (pertes en attente). »).
**Journal** : « Mission {0} : en attente de {1} avion(s) ({2} prêts sur {3}) », « Mission {0} : seuil de départ atteint, {1} avions partent », « Mission {0} : patrouille {1} en l'air ({2} avions) » ; badges « en attente de {0} avion(s) » et « patrouilles de {0} ».
**Limites** : le seuil ne s'abaisse pas tout seul pour vos missions : surveillez les badges.
:::

### 2.3.5 Attente au sol et chronologie

La fenêtre **Plan des missions (chronologie)** affiche, mission par mission et avion par avion, l'attente au sol, le transit, l'heure sur l'objectif, le retour, les tirs des lanceurs (tir → arrivée), les enchaînements, les retards et les **conflits** (« {0} prévu dans {1} et {2} ({3} → {4}) »). Pour les ravitailleurs, elle montre l'hippodrome, la période de tenue estimée (carburant au-dessus du bingo brûlé à 220 m/s et à l'altitude de l'hippodrome) et les rendez-vous de ravitaillement (« {0} ({1}) rejoint le ravitailleur depuis {2}, contact vers {3} »).

:::conseil
Pour un raid complet : créez la suppression, la frappe (enchaînée « après la suppression, terminée, 5 min »), l'escorte (même enchaînement, annulation liée à la frappe), mettez la suppression et la frappe dans le même groupe de coordination, puis fixez l'heure du groupe. Ouvrez la chronologie : si une barre « en retard » apparaît, reculez l'heure ou rapprochez les avions.
:::
