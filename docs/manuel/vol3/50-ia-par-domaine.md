# 5. L'IA par domaine

Ce chapitre fait le tour de ce que l'IA fait dans chaque milieu, en le rattachant aux mécanismes des chapitres précédents. Il ne remplace pas le volume 2, qui décrit chaque comportement par une fiche complète : chaque section y renvoie. Il se termine par des conseils pour jouer contre l'IA, tirés de son fonctionnement réel.

| Domaine | Ce que décide le commandant | Ce qui relève des réflexes du moteur | Volume 2 |
|---|---|---|---|
| Air | missions, tailles, enchaînements, ravitailleurs, guet aérien, opportunités, réapprovisionnement des bases | vol, esquive, tactiques, relèves, ravitaillement en vol | 2.7 |
| Mer | patrouilles navales, lanceurs, minage, chasse aux mines, ravitaillement à la mer, sonar trempé, escortes | navigation, engagement, avaries | 3.7 |
| Sous-marin | emploi dans les patrouilles et les frappes | immersion, schnorchel, vacations radio | 3.4.5, 3.7.8 |
| Terre | garnisons, freinage, effort, réserve, attaque, artillerie, mise à terre de l'infanterie | tir direct, fumigènes, conduite des missions | 4.6, 4.7.7 |
| Espace et brouillage | discrétion, prises de vue, brouilleurs, contre-batterie sur alerte, tir antisatellite | trajectoires, passages, produits | 7.6 |
| Géopolitique et cyber | escalade, décisions, opérations cyber, posture | plafonnement des tirs, jauges | 9.0.10, 9.1.6 |

## 5.1 L'air

L'aviation est le domaine où le commandant de l'IA a le plus de décisions à prendre. Tout part de l'**effort principal** (chapitre 3, 3.2) :

- **au-dessus de l'effort**, une patrouille aérienne permanente, et, si des cibles de surface ou au sol y sont connues, un paquet : suppression des défenses (doctrine OTAN, quand une défense aérienne ennemie, sol-air ou navale, y atteint un avion), frappe, lanceurs à longue portée, escorte si l'adversaire a des avions ;
- **au-dessus de chaque secteur terrestre** où des forces terrestres ennemies sont localisées, une frappe d'appui sans escorte (appui aérien rapproché), si le secteur n'a pas déjà sa frappe ; ses hélicoptères d'attaque y combattent avec leur trousse de tir direct ;
- **au-dessus des autres zones défendues** (doctrine OTAN), une patrouille dès que l'adversaire a des avions connus ou une arme antinavire à moins de 300 km ;
- **en arrière de l'effort**, un hippodrome de guet aérien à 150 km vers ses bases ;
- **sur la route**, des hippodromes de ravitailleurs dimensionnés par le carburant qui manque à ses missions, reculés hors des défenses sol-air connues, protégés par une patrouille si un avion ennemi approche ;
- **au-dessus des secteurs terrestres de l'effort principal et de l'effort secondaire**, et des autres que ses capteurs ne couvrent pas, un avion de reconnaissance renouvelé en continu ;
- **partout**, avec un profil agressif ou opportuniste, des frappes de deux avions sur les navires ennemis vus à portée.

Les avions sont choisis par rôle et par proximité, sauf ceux qui sont à leur bingo et les drones dont la liaison par satellite est coupée ; ceux qui n'ont rien à faire rentrent et restent au sol 2 h. La doctrine fixe les tailles, les altitudes, l'enchaînement de la frappe après la suppression, les patrouilles de deux avions et le seuil de départ ; la difficulté décide si le paquet est coordonné (chapitre 4, 4.3.6) ; le profil décide si la frappe attend son escorte (chapitre 3, 3.3.6).

Une fois lancées, les missions sont conduites par le moteur, comme les vôtres : plan de vol, esquive, tir puis dégagement, mise en faisceau, émissions selon la menace, profils d'attaque, patrouille continue, relève par la base, ravitaillement en vol. Toutes les bases de l'IA sont réapprovisionnées par ses avions de transport quand un stock tombe sous la moitié de sa dotation.

**Voir** volume 2 : 2.7 (missions de l'IA, ravitailleurs, guet aérien, coordination), 2.5 (réflexes et tactiques), 2.6 (logistique aérienne), 2.3.2 (transport).

## 5.2 La mer

En mer, le commandant agit à deux niveaux :

- **le plan** : chaque secteur défensif maritime (zone à interdire, unités à protéger) reçoit une patrouille de deux navires, de surface ou anti-sous-marine selon l'objectif ; ses navires et sous-marins armés de missiles à longue portée rejoignent les frappes de l'effort principal comme lanceurs (quatre au plus, tirant depuis leur position) ; les navires ennemis vus attirent des frappes d'opportunité chez un commandant agressif ou opportuniste ;
- **les tâches navales**, revues chaque minute avant le plan : minage défensif des zones à interdire avec un chenal pour ses propres navires, minage offensif des eaux ennemies quand l'escalade le permet, chasse aux mines connues ou suspectes sur ses routes, ravitaillement à la mer des navires sous 40 % de combustible, pétroliers en station derrière les patrouilles, hélicoptères à sonar trempé autour des patrouilles anti-sous-marines, escorte des transports en route (une escorte OTAN, deux russes).

Les tâches navales dépendent de la seule doctrine : ni le profil ni la difficulté ne les modifient. Les navires de transport et les pétroliers ne sont jamais mis en patrouille ; les unités des missions du scénario ne sont jamais réquisitionnées.

**Voir** volume 2 : 3.7 (minage, chasse aux mines, ravitaillement à la mer, sonar trempé, escortes), 3.5 (guerre des mines), 3.6 (soutien naval).

## 5.3 Sous la mer

Pour le commandant, un sous-marin armé est un navire comme un autre : il peut être pris dans une patrouille navale ou comme lanceur de missiles de croisière dans une frappe. Il ne lui commande **pas** son immersion. Celle-ci relève de l'**immersion automatique** des équipages, commune à tous les camps : immersion de lancement en frappe, plongée profonde et vitesse silencieuse sous menace anti-sous-marine, schnorchel quand la batterie baisse, plongée sous la couche près des navires de surface, remontée périodique pour les vacations radio, immersion de patrouille sinon. Ces décisions sont écrites au journal des décisions au niveau tactique, pour vos sous-marins comme pour les siens.

L'immersion automatique ne lit que l'image du camp : un sous-marin de l'IA ne plonge pas pour échapper à une frégate que son camp ne connaît pas.

**Voir** volume 2 : 3.4.5 (immersion automatique), 3.4.6 (communications en plongée), 3.7.8 (sous-marins de l'IA).

## 5.4 La terre et l'artillerie

Au sol, le commandant pense en **formations** :

- les formations qui se trouvaient, à la prise de commandement, dans un secteur défensif terrestre en deviennent la **garnison** : elles le défendent (dans un rayon de 3 km au plus) et ne le quittent jamais ; avec la doctrine russe, la première garnison d'un secteur qui en compte plusieurs mène un **freinage** à 10 km en avant quand l'ennemi approche ;
- les autres formations **manœuvrent** : les plus proches de l'effort principal y sont engagées (défense s'il est défensif, attaque s'il est offensif et que le rapport de forces estimé atteint celui qu'exigent sa doctrine et son profil), les plus éloignées restent en **réserve** ;
- une attaque que le rapport de forces ne permet pas est **différée**, et le journal le dit une fois avec le rapport estimé.

### 5.4.1 La manœuvre opérationnelle

Chaque comportement ci-dessous se règle dans la doctrine (`data/doctrines`) ; les deux doctrines livrées les activent tous. Chaque décision est écrite au journal des décisions, au niveau opérationnel, avec sa raison.

- **Fixer et déborder.** Une offensive terrestre est partagée en deux : le groupe de fixation (les formations les plus proches de l'objectif, la moitié arrondie en dessous, au moins une) attaque aussitôt ; l'effort principal (les autres, celles qui se trouvent le plus du côté choisi) passe d'abord par un point de débordement, à 5 km (OTAN) ou 8 km (Russie) au-delà du bord de la zone de l'objectif, puis converge sur l'objectif ; ce point est posé sur la route la plus proche s'il en existe une à moins de 2 km. Le flanc choisi est celui où la situation du camp montre l'ennemi le plus faible ; à égalité, celui où le terrain est le plus praticable (occupation du sol le long du trajet, et routes de la carte à moins de 500 m du trajet), et la droite si le terrain est semblable lui aussi : le journal dit lequel et pourquoi. Quand les formations arrivent déjà de directions écartées de plus de 90° (tenaille), l'axe principal (celui qui compte le plus de formations à moins de 45° les unes des autres) déborde quand même, et les formations des autres axes fixent depuis leur direction ; si chaque axe n'a qu'une formation, ou si l'axe principal est déjà sur l'objectif, personne ne déborde.
- **Phases.** Une opération a ses phases : 1 assaut ; 2 exploitation quand l'objectif est pris (le groupe de fixation le consolide, l'effort principal et la réserve vont à l'objectif offensif suivant le plus proche) ; 3 pause opérationnelle quand l'attaque a perdu 30 % (OTAN) ou 50 % (Russie) de sa puissance, ou a duré 120 min (OTAN) ou 90 min (Russie) : chaque formation tient là où elle est, puis l'opération repart (nouveau partage) au bout du même temps. La pause dure au plus le quart du temps qui reste jusqu'à la fin du scénario (jamais moins de 15 min) ; les formations qui rejoignent l'opération pendant la pause se regroupent sur celles qui tiennent, et la pause prend fin dès qu'elles apportent au moins la moitié de la puissance qui reste à l'attaque, toutes à moins de 8 km du point de regroupement (après 15 min de pause au moins). Après 2 pauses (OTAN) ou 3 (Russie) sur le même objectif sans le prendre, l'attaque a atteint son **point culminant** : elle ne repart plus, et ses formations tiennent sur place jusqu'à la fin de l'opération (changement d'effort principal ou de phase du scénario, attaque annulée).
- **Réserve.** La part de réserve de la doctrine, ajustée par le profil, est tenue à 5 km en arrière du bord de la zone. Elle est engagée pour **colmater une brèche** d'une zone défendue (pénétration ennemie récente, ennemi plus fort aux abords, garnison réduite de moitié ou repliée) ou pour **exploiter** un succès. Une fois engagée, une **nouvelle réserve** est constituée : avec les formations nouvelles dans l'opération, sinon avec la formation de fixation la plus en arrière (deux formations restent toujours à la fixation) ; une zone déjà colmatée ne reçoit pas une seconde réserve.
- **Réserve sans opération terrestre.** Quand l'effort principal n'est pas terrestre, ou que l'attaque est différée ou annulée, le commandant garde quand même une réserve parmi ses formations libres, sur place, et l'engage pour colmater une brèche ; les formations ainsi envoyées restent dans la zone qu'elles tiennent.
- **Repli.** Une formation dont le rapport de forces local (5 km) tombe sous le seuil de la doctrine (1 contre 2 OTAN, 1 contre 4 Russie) se replie de 8 km (OTAN) ou 5 km (Russie) et y défend ; elle reprend sa place au moins 20 min plus tard, le rapport revenu au double du seuil. Le seuil suit le **profil** (prudent × 1,4, agressif × 0,6, opportuniste × 0,8) et est multiplié par 0,7 pour une formation dans une zone défendue (le défenseur tient à un rapport plus défavorable) ; le journal donne le calcul.

Valeurs marquées H (hypothèses à valider) : facteurs de profil et de défenseur, deux formations gardées à la fixation, praticabilité comparée à 5 % près, axes à 45°, routes à 500 m et 2 km, nombre de pauses avant le point culminant, pause de 15 min au moins, renfort de la moitié de la puissance restante, regroupement à 8 km.


L'**artillerie** de campagne et les lance-roquettes (jusqu'à 100 km de portée ; au-delà, les missiles de théâtre vont aux frappes) sont conduits chaque seconde par des ordres d'attaque, dans cet ordre de priorité :

1. **appui** des unités au contact : un ennemi terrestre vu à moins de 3 km (OTAN) ou 5 km (Russie) d'une unité amie reçoit le tir de la batterie disponible la plus proche ;
2. **contre-batterie** sur l'artillerie ennemie **identifiée** ;
3. **préparation** des attaques : pendant 10 min (OTAN) ou 30 min (Russie) après le début d'une attaque, les ennemis de sa zone sont pris à partie.

Une batterie ne tire qu'à moins des trois quarts de sa portée, jamais à moins de 400 m d'une unité amie, jamais sur un contact connu à plus de 500 m près, une seule batterie par contact à la fois, et jamais au-dessus du niveau d'escalade autorisé. Le point de lancement d'un missile balistique signalé par alerte avancée est pris à partie par l'unité terrestre la plus proche qui peut l'atteindre.

### 5.4.2 L'infanterie portée

Les véhicules terrestres de l'IA qui ont de l'infanterie à bord la mettent à terre d'eux-mêmes, et la reprennent ensuite :

- **mise à terre** : quand la destination du véhicule est à moins de 1,5 km, ou qu'un contact confirmé de la situation du camp est à moins de 2 km, le véhicule reçoit l'ordre de débarquer ; ses unités descendent dès qu'il est à l'arrêt, après le délai de débarquement (1 min) ;
- **réembarquement** : quand ce véhicule est de nouveau à l'arrêt sans contact confirmé à moins de 2 km, les unités qu'il a déposées et qui attendent sans ordre, à 500 m au plus, remontent à bord.

C'est un réflexe du moteur pour le compte du commandant, examiné une fois par seconde ; il n'est pas écrit au journal des décisions, mais chaque embarquement et chaque débarquement paraît au Journal des engagements. Les distances sont des hypothèses STORM ; ni la doctrine ni le profil ne les modifient.

L'IA ne fait **ni assaut héliporté, ni largage, ni débarquement amphibie**, et ne fait jamais embarquer une unité qu'elle n'a pas déposée elle-même. Pour lui donner de l'infanterie portée, un transport aérien ou un débarquement, le scénario place les unités à bord et fixe le point de dépose (chapitre 8, 8.6.4).

**Voir** volume 2 : 4.6 (garnisons, freinage, réserve, attaque, artillerie, discrétion), 4.7 (transport et infanterie), 4.2.5 (missions terrestres), 4.4 (appui indirect).

## 5.5 L'espace et le brouillage

Quand l'espace est actif, le commandant :

- **se cache** : au passage d'un satellite d'observation ou d'écoute adverse connu, ses unités terrestres sans mission, sans ordre d'attaque et sans contact à moins de 15 km s'arrêtent, coupent leurs radars et gardent le silence radio, puis reprennent leur route et leurs émissions (à chaque passage en expert, un sur deux en vétéran, jamais en recrue) ;
- **demande des images** : sur ses objectifs au début, puis sur les ennemis dont il n'a plus de nouvelles depuis près de six heures, quatre demandes en attente au plus ;
- **lit les produits** livrés et les verse à sa carte de situation (chapitre 2, 2.5) ;
- **commande ses brouilleurs** : brouilleurs de positionnement et de liaisons satellite allumés tant qu'un contact ennemi est connu à moins de 1,5 fois leur rayon, éteints quand ses propres drones ou frappes en auraient besoin (sauf menace aérienne), jamais au-dessus du niveau d'escalade permis pour les liaisons satellite ;
- **adapte ses missions au brouillage** connu : drones écartés des zones de plein brouillage, un avion de plus aux frappes armées de munitions guidées par satellite ;
- **riposte aux alertes avancées** par la contre-batterie ;
- **tire sur un satellite**, en expert seulement, si le scénario l'autorise et au niveau d'escalade 4 : sur le satellite d'observation adverse qui passe le plus souvent au-dessus du théâtre.

**Voir** volume 2 : 7.6 (l'IA et l'espace), 8.2 (guerre électronique), 8.3 (navigation par satellite).

## 5.6 La géopolitique et le cyber

Quand la géopolitique est active :

- **escalade** : toutes les 3 min, si son camp est au contact (un ennemi à moins de 100 km d'une de ses unités), sous le niveau 4, sans demande en attente et avec une légitimité suffisante, le commandant demande ou non le niveau suivant selon son profil (chapitre 4, 4.2.1) ; il ne désescalade jamais de lui-même ;
- **jamais de dépassement** : le moteur plafonne tous ses tirs, ses ordres d'attaque et ses missions offensives au niveau autorisé ; son artillerie épargne les cibles trop « chères » ; ses minages offensifs attendent le niveau qui les permet ;
- **décisions** (vétéran et expert), toutes les 10 min : communiqué quand l'opinion baisse, démarche diplomatique quand la légitimité approche du seuil ou que la cohésion faiblit, mesure civile quand l'opinion est basse ;
- **opérations cyber** (vétéran : une à la fois ; expert : toutes ses équipes), toutes les 5 min, au plus au niveau autorisé et jamais deux fois sur la même cible en 24 h : neutralisation des radars des défenses aériennes près de ses zones de frappe, brouillage du commandement, paralysie d'une base aérienne (niveau 3) tant qu'elle connaît des aéronefs adverses, produits spatiaux sur une station sol adverse, coupure de réseau d'un ennemi au contact, reconnaissance d'un ennemi perdu depuis une heure ;
- **posture cyber**, toutes les 5 min : renforcée après une intrusion détectée, maximale (expert) après deux, normale après 12 h sans intrusion.

**Voir** volume 2 : 9.0.10 (escalade et décisions), 9.1.6 (cyber), 8.1.5 (délais dus au cyber).

## 5.7 Comment jouer contre l'IA

Les conseils qui suivent ne reposent sur aucune supposition : chacun découle d'un mécanisme décrit dans ce volume. Ils sont regroupés selon ce qu'ils exploitent.

### 5.7.1 Ce qu'elle voit

**Restez non identifié, ou faites-vous identifier à dessein.** Un contact seulement détecté reçoit une portée d'armes standard (2.6) : un navire non identifié est supposé frapper les navires à 150 km et pèse 3,5 dans les forces. Un bâtiment faiblement armé gagne à le rester ; un bâtiment très bien armé gagne à ne pas être identifié, car l'IA sous-estimera sa portée.

**Maîtrisez vos émissions.** L'IA ne compte que les contacts confirmés et localisés. Un relèvement seul n'entre pas dans sa situation : un navire qui n'est entendu que par un sonar passif ne pèse rien dans ses estimations tant qu'il n'est pas localisé.

**Disparaître est plus efficace contre une recrue.** Elle n'utilise rien de plus vieux que 30 min. Un vétéran ou un expert garde vos forces en mémoire pendant 6 h, de plus en plus floues ; vos avions sont oubliés de tous au bout de 30 min.

**Un souvenir attire les coups.** Un ennemi remémoré dans la zone d'un secteur suffit à justifier une frappe sur ce secteur. Une position quittée après avoir été vue peut recevoir une frappe qui ne trouvera rien : autant d'avions adverses qui ne seront pas ailleurs.

**Chaque contact nouveau lui coûte du temps.** Le délai de réaction (90, 30 ou 5 s en moyenne) s'ajoute à l'attente de son cycle (180, 60 ou 30 s). Une action rapide et brève, menée à partir d'une position non détectée, peut être achevée avant que son état-major ait décidé quoi que ce soit ; ses équipages, eux, se défendront dès la première seconde.

### 5.7.2 Ce qu'elle décide

**Jouez sur les seuils de surprise.** Le plan est rouvert quand les forces ennemies estimées d'un secteur gagnent au moins 1 et au moins 50 %. Renforcer un secteur par petites touches, sous ces seuils, laisse le plan adverse en place jusqu'au prochain cycle de théâtre (jusqu'à 60 min contre une recrue). À l'inverse, une apparition massive et soudaine déclenche une réorientation, que vous pouvez provoquer à dessein.

**Attirez son effort sur un secteur défensif.** La note d'un secteur défensif croît avec les forces ennemies qui le menacent. Montrer des forces devant une zone qu'il doit tenir y attire son effort principal, donc ses formations de manœuvre, sa patrouille aérienne et ses frappes, au détriment de ses autres secteurs. Le profil prudent y est le plus sensible, l'agressif le moins ; l'inertie (10 % méthodique, 50 % prudent) dit combien il faut en montrer pour le faire changer d'avis.

**Montrez-vous pour dissuader, cachez-vous pour attirer.** Une attaque terrestre n'est lancée que si le rapport de forces estimé atteint son seuil (de 1,4 à 3,9 contre 1 selon la doctrine et le profil). Des forces visibles dans le secteur la font différer ; des forces bien cachées la font partir trop tôt, contre une défense qu'elle n'a pas comptée.

**Exploitez l'ordre de ses objectifs.** Une recrue ne compare que ses deux premiers objectifs, un vétéran ses quatre premiers. Les suivants ne recevront jamais son effort principal, seulement leurs garnisons et leurs patrouilles.

**Sa réserve viendra une fois.** Elle s'engage sur la première zone défendue menacée (ennemi plus fort que ses forces à moins de 5 km du bord), percée ou dont la garnison flanche, ou pour exploiter un succès ; ensuite elle n'est plus disponible. Montrer de la force devant une zone secondaire peut donc l'y attirer avant votre véritable effort. Ses garnisons ne quittent jamais leur secteur.

**Ses attaques sont frontales.** Ses formations vont au centre de la zone de l'objectif. Préparez votre défense autour de ce centre, et attendez une préparation d'artillerie avant l'assaut (10 min OTAN, 30 min Russie).

### 5.7.3 Ses paquets aériens

**Abattez la suppression, la frappe tombe avec elle.** En vétéran et en expert, la frappe est enchaînée à la suppression et annulée avec elle ; l'escorte suit sa frappe. Détruire ou faire échouer la mission de suppression fait annuler tout le paquet : le journal écrira « annulation liée ».

**Lisez l'heure sur l'objectif.** Quand le paquet comprend des lanceurs à longue portée, missiles et avions sont calés sur une même heure : celle du transit de l'avion le plus éloigné plus 10 min (OTAN) ou 15 min (Russie). Un raid détecté au départ vous laisse ce temps pour vous préparer à une arrivée groupée.

**Une recrue attaque en ordre dispersé.** Sa frappe part avec sa suppression au lieu de la suivre, son escorte ne l'attend pas, ses avions décollent un par un : vous pouvez les battre séparément.

**Le seuil de départ retient ses avions.** Une frappe russe attend quatre avions prêts : tant que sa base ne peut pas les préparer, rien ne part. Frapper la base ou ses dépôts retarde le paquet entier.

**Un commandant agressif ou opportuniste mord à l'appât.** Tout navire ennemi vu à moins de 400 km d'un de ses avions d'attaque libres reçoit une frappe de deux avions. Un navire bien défendu, montré à dessein, peut user ses avions d'attaque ; un prudent ou un méthodique n'y réagira pas.

**Ses avions désœuvrés restent au sol.** Les avions sans mission rentrent et restent au sol 2 h : ses bases sont pleines d'avions en attente, que vous pouvez frapper au parking.

### 5.7.4 Ses points faibles logistiques et spatiaux

**Ses ravitailleurs ne fuient que ce qu'elle connaît.** Un hippodrome recule hors de portée des défenses sol-air **connues** plus 30 km, et n'est protégé que si un avion ennemi est connu à moins de 250 km. Une défense non détectée ou une patrouille arrivée hors de ses capteurs peut surprendre des ravitailleurs sans escorte.

**Son guet aérien ne tient pas compte de vos défenses.** L'hippodrome est placé à 150 km en arrière de l'effort, vers ses bases, sans regarder vos systèmes sol-air ni vos patrouilles.

**Sa discrétion a des trous.** Une recrue ne se cache jamais des satellites, un vétéran une fois sur deux ; et même un expert ne cache que ses unités terrestres libres : les unités en mission, en attaque ou au contact continuent comme si de rien n'était.

**Son artillerie a des règles fixes.** Elle ne tire pas à moins de 400 m de ses propres unités : coller à ses positions vous met à l'abri de ses canons. Elle ne tire pas sur un contact mal localisé (plus de 500 m d'erreur) : la discrétion de vos unités protège aussi contre les feux. Sa contre-batterie ne vise que l'artillerie **identifiée** : tirer puis déménager avant d'être identifié vous épargne.

**Ses liaisons sont une cible.** Un ordre de l'IA vers une unité hors de portée de son réseau est perdu. Brouiller ses communications, couper son commandement par une opération cyber ou détruire ses relais l'empêche d'affecter des unités à ses missions.

### 5.7.5 L'escalade

**Elle ne franchira jamais la ligne la première.** Tant que vous ne l'y autorisez pas, par l'autorité politique ou par un dépassement de votre part, l'IA ne frappe ni votre territoire, ni vos bases, ni vos satellites au-delà de ce que son niveau permet. Un commandant prudent ne demande jamais à monter ; un opportuniste vous suit dès que vous montez ; un agressif monte de lui-même dès qu'il est au contact.

**Une recrue néglige ses jauges.** Elle ne prend aucune décision politique et ne lance aucune opération cyber : sa légitimité et son opinion dérivent sans correction.

### 5.7.6 Apprendre d'elle

**Rejouez.** L'IA est déterministe : à ordres identiques, réactions identiques. Rejouer un passage en changeant un seul de vos ordres isole l'effet de ce changement.

**Lisez le débriefing.** Le journal des décisions donne, pour chaque choix de l'adversaire, les forces qu'il croyait voir, le rapport de forces qu'il exigeait, la mission créée et son heure. C'est le meilleur moyen de comprendre ce qu'il savait de vous, et donc ce que vos capteurs, vos émissions et vos mouvements lui ont appris.

## 5.8 Ce que l'IA ne sait pas faire

En résumé, voici les limites actuelles de l'IA, toutes décrites plus haut ou dans le volume 2 :

| Domaine | Limite |
|---|---|
| Général | pas de feinte ni de leurre délibéré ; pas d'anticipation de votre manœuvre ; seulement la phase en cours ; pas d'apprentissage d'une simulation à l'autre |
| Situation | estimations par milieu, sans distinguer les types au sein d'un milieu ; un ennemi redétecté sous un nouveau numéro peut compter deux fois ; aucune recherche délibérée d'un ennemi perdu en dehors des prises de vue ; la couverture des capteurs n'oriente aucune décision |
| Théâtre | l'effort secondaire n'oriente aucune mission ; une surprise qui ne change pas l'effort n'est pas écrite au journal |
| Air | ni balayage, ni plan de vol modifié, ni configuration d'armement imposée ; guet aérien placé sans regarder vos défenses ; ravitailleurs protégés seulement contre les avions connus |
| Mer | pas de minage par aéronef ; un seul champ par objectif ; minage offensif seulement sur les secteurs offensifs en mer |
| Sous-marin | aucune décision d'immersion propre (réflexe commun) |
| Terre | pas de débordement ni d'enveloppement ; réserve engagée une seule fois ; garnisons immobiles ; pas de choix de positions sur le terrain ; contre-batterie seulement sur l'artillerie identifiée |
| Transport | seulement la mise à terre et le réembarquement de l'infanterie de ses véhicules terrestres ; ni assaut héliporté, ni largage, ni débarquement amphibie, laissés au scénario |
| Espace | discrétion limitée aux unités terrestres libres ; tir antisatellite réservé à l'expert |
| Géopolitique | jamais de désescalade d'elle-même ; décisions en réaction aux jauges, sans anticipation ; ni paralysie de base ni opération contre les produits spatiaux en cyber |
