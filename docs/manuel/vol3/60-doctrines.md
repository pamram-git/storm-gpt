# 6. Les doctrines OTAN et Russie

## 6.1 Ce qu'est une doctrine dans STORM

Une doctrine dit **comment** un camp commandé par l'IA exécute une tâche : quelle part de ses formations il garde en réserve, à partir de quel rapport de forces il attaque, s'il supprime les défenses aériennes avant de frapper, combien d'avions il met dans une patrouille, combien de temps son artillerie prépare une attaque, combien d'escorteurs il donne à un transport. Elle ne dit pas **quoi** faire : ce sont les objectifs du scénario qui fixent le but (chapitre 3), et le profil et la difficulté qui modulent la façon de décider (chapitre 4).

STORM livre deux doctrines, **OTAN** et **Russie**. Chacune est un jeu de réglages nommés, présentés clé par clé dans ce chapitre. Les valeurs sont des **hypothèses STORM** : elles traduisent en paramètres des principes tirés de sources ouvertes (doctrine interalliée des opérations aériennes et terrestres pour l'OTAN ; échelonnement, réserves fortes, feux massifs et défense des bastions pour la Russie), sans prétendre reproduire un règlement réel.

### 6.1.1 Comment la doctrine s'applique

| Moment | Ce que la doctrine fait |
|---|---|
| Prise de commandement (première seconde) | Elle règle les **tactiques aériennes** et la **logistique aérienne** du camp lorsqu'elles diffèrent du réglage par défaut du moteur ; chaque changement est écrit dans le journal (« Doctrine du camp : … ») |
| Chaque cycle de théâtre | La réserve et le rapport de forces d'attaque, corrigés par le profil, entrent dans le choix de l'effort et la décision d'attaquer |
| Chaque cycle opérationnel | Tailles, altitudes et enchaînements des missions aériennes ; guet aérien et ravitailleurs ; freinage en avant d'une zone défendue |
| Chaque minute (cycle naval) | Minage, chasse aux mines, ravitaillement à la mer, sonar trempé, escorte des transports |
| Chaque seconde | Appui d'artillerie, contre-batterie, préparation des attaques |

La doctrine est la même quelle que soit la difficulté. La difficulté change la **qualité** de la décision (nombre d'options comparées, rythme, délai de réaction, coordination des paquets) ; elle ne touche à aucune valeur de ce chapitre, à une exception près : au niveau recrue, les enchaînements, groupes de coordination et seuils de départ prévus par la doctrine ne sont pas appliqués (6.5 et chapitre 4).

:::attention
Un scénario choisit la doctrine d'un camp (`otan` ou `russie`), il ne peut pas en modifier les valeurs une à une. Il peut en revanche régler, pour un camp ou une unité, les tactiques aériennes, la logistique aérienne et l'immersion automatique des sous-marins (chapitre 8). Voyez en 8.5 l'ordre dans lequel ces réglages et ceux de la doctrine s'appliquent.
:::

### 6.1.2 Comment lire les tableaux

Chaque tableau donne, pour une famille de réglages :

- le **réglage**, sous un nom lisible, suivi de sa clé entre `code` ;
- son **effet en simulation**, tel que le moteur l'applique ;
- la valeur **OTAN** et la valeur **Russie**.

Les distances sont en kilomètres, les altitudes en mètres, les durées en minutes. « oui » et « non » désignent un comportement activé ou désactivé. Une valeur en *italique* est celle que le moteur prend parce que la doctrine ne la précise pas.

## 6.2 Deux styles de commandement

### 6.2.1 L'OTAN : la supériorité aérienne d'abord, la défense sur la ligne

La doctrine OTAN mise sur l'arme aérienne et sur la précision. Avant de frapper une zone défendue par des missiles sol-air, elle envoie une mission de **suppression des défenses** et fait partir la frappe cinq minutes après la fin de celle-ci ; elle **couvre par une patrouille de chasse** chacune de ses zones défendues dès qu'une menace aérienne existe ; elle lance ses frappes **par paires**, dès que deux avions sont prêts, pour entretenir un flux continu.

Au sol, elle accepte d'attaquer à **2 contre 1** et garde **20 %** de ses formations libres en réserve. Elle défend **sur la ligne** : la garnison tient la zone elle-même, sans action retardatrice en avant. Son artillerie appuie les unités **déjà au contact** (ennemi à moins de 3 km d'une unité amie) et ne prépare une attaque que **10 minutes**, l'essentiel des feux étant fourni à la demande et par l'aviation.

En mer, chaque transport reçoit **un** escorteur.

### 6.2.2 La Russie : la masse, l'échelonnement et les feux

La doctrine russe mise sur la masse et sur les feux à distance. Elle **ne prévoit pas de suppression dédiée** : ses frappes comptent sur le nombre et sur les armes tirées à distance de sécurité (missiles de croisière navals et terrestres, qu'elle intègre au paquet comme l'OTAN). Elle ne fait partir une frappe qu'**une fois quatre avions prêts**, pour arriver groupée plutôt qu'au compte-gouttes, et laisse une marge de planification plus longue (15 minutes au lieu de 10) avant l'heure sur l'objectif, reflet d'un commandement plus centralisé.

Elle ne place **pas de patrouille de chasse** au-dessus de ses zones défendues : leur défense aérienne repose d'abord sur les systèmes sol-air, l'aviation de chasse couvrant l'effort principal.

Au sol, elle n'attaque qu'à **3 contre 1**, le rapport classique au point d'effort, et garde **30 %** de ses formations libres en réserve (second échelon). Elle installe une **zone de sécurité** : la première garnison d'un secteur menacé mène une action retardatrice jusqu'à **10 km** en avant de la défense principale. Son artillerie engage l'ennemi qui **s'approche**, dès 5 km d'une unité amie (destruction par le feu avant le contact), et prépare une attaque pendant **30 minutes**.

En mer, chaque transport reçoit **deux** escorteurs (escorte rapprochée des lignes de ravitaillement du bastion). La guerre des mines y tient la même place qu'à l'OTAN : champs défensifs avec chenal, minage offensif dès que le niveau d'escalade le permet.

### 6.2.3 Ce que les deux doctrines partagent

Les deux doctrines emploient de la même façon le guet aérien (hippodrome à 150 km en arrière de l'effort, à 9 000 m), les ravitailleurs (planifiés selon le besoin réel, protégés par la chasse), la logistique aérienne (choix de l'armement, patrouilles continues, ravitaillement en vol, relève par les avions de la base), les lanceurs à longue portée dans les frappes, la chasse aux mines, le ravitaillement à la mer, le sonar trempé et la contre-batterie. Elles laissent actives les quatre tactiques aériennes des équipages.

### 6.2.4 Synthèse

| Trait | OTAN | Russie |
|---|---|---|
| Réserve terrestre | 20 % | 30 % |
| Rapport de forces pour attaquer | 2 contre 1 | 3 contre 1 |
| Action retardatrice en avant | aucune | jusqu'à 10 km |
| Suppression avant la frappe | oui | non |
| Patrouilles sur les zones défendues | oui | non |
| Altitude des patrouilles / des frappes | 9 000 / 6 000 m | 8 000 / 5 000 m |
| Départ d'une frappe | dès 2 avions prêts | dès 4 avions prêts |
| Marge de l'heure sur l'objectif | 10 min | 15 min |
| Appui d'artillerie | ennemi à 3 km d'une unité amie | ennemi à 5 km |
| Préparation d'artillerie | 10 min | 30 min |
| Escorteurs par transport | 1 | 2 |

:::conseil
Contre l'OTAN, attendez-vous à voir arriver la suppression des défenses **avant** la frappe : la mission de suppression trahit la cible. Contre la Russie, l'absence de suppression et le départ groupé de quatre avions donnent des raids moins nombreux mais plus denses ; l'absence de patrouille au-dessus de ses zones défendues laisse leur espace aérien à la seule défense sol-air.
:::

## 6.3 Théâtre et forces terrestres

| Réglage | Effet en simulation | OTAN | Russie |
|---|---|---|---|
| Réserve `reserve` | Part des formations terrestres libres (hors garnisons) gardée en réserve au lieu d'être engagée sur l'effort principal. Le nombre de formations en réserve est arrondi ; avec au moins deux formations libres et une part d'au moins 0,2, il y en a au moins une. Une formation en réserve ne reçoit pas de mission | 0,2 | 0,3 |
| Rapport de forces d'attaque `attack_ratio` | Rapport minimal entre la puissance amie (déjà dans le secteur, plus les formations qu'on engagerait) et la puissance ennemie estimée (au moins 0,5) pour lancer une attaque sur un objectif offensif. En dessous, l'attaque est différée et le journal le dit une fois | 2,0 | 3,0 |
| Action retardatrice en avant `delay_ahead_km` | Distance à laquelle la première garnison d'un secteur défensif menacé va freiner l'ennemi, vers l'unité terrestre ennemie connue la plus proche. Le point de freinage n'est jamais au-delà de la moitié de la distance à cet ennemi ; la mission se replie sur le centre du secteur. Ne joue que si le secteur compte au moins deux garnisons. 0 : la garnison tient la zone elle-même | 0 | 10 |

### 6.3.1 Réserve et rapport de forces selon le profil

Le profil du commandant corrige la réserve et le rapport d'attaque de la doctrine (le détail des profils est au chapitre 4). La réserve ne dépasse jamais 0,6.

| Profil | Réserve | Rapport d'attaque | Réserve OTAN | Rapport OTAN | Réserve Russie | Rapport Russie |
|---|---|---|---|---|---|---|
| Agressif | × 0,4 | × 0,7 | 0,08 | 1,4 | 0,12 | 2,1 |
| Prudent | × 1,5 | × 1,3 | 0,3 | 2,6 | 0,45 | 3,9 |
| Méthodique | inchangée | inchangé | 0,2 | 2,0 | 0,3 | 3,0 |
| Opportuniste | inchangée | inchangé | 0,2 | 2,0 | 0,3 | 3,0 |

:::attention
Avec un profil agressif, la part de réserve tombe sous 0,2 : la règle « au moins une formation en réserve » ne s'applique plus, et un commandant agressif peut tout engager. Un commandant prudent de doctrine russe n'attaque qu'à près de 4 contre 1.
:::

### 6.3.2 Ce que la doctrine ne règle pas au sol

Les garnisons sont fixées une fois pour toutes à la prise de commandement : toute formation dont le centre se trouve dans un secteur défensif terrestre (ou à moins de 5 km de son bord) le défend, dans un rayon de 3 km au plus autour de son centre. Les autres formations manœuvrent vers l'effort principal ou restent en réserve. Ces règles, communes aux deux doctrines, sont décrites au volume 2 (4.6).

L'IA planifie au sol par **formations**. Une unité terrestre isolée, rattachée à aucune formation du scénario, est traitée comme une formation à elle seule (garnison, effort ou réserve, nommée « #numéro » au journal), sauf une unité fixe ou d'appui (artillerie, lanceurs à longue portée, défense aérienne), laissée à l'artillerie et aux frappes.

## 6.4 Missions aériennes

| Réglage | Effet en simulation | OTAN | Russie |
|---|---|---|---|
| Suppression d'abord `sead_first` | Une suppression des défenses aériennes est ajoutée à la frappe de l'effort principal lorsqu'une défense sol-air connue ou présumée couvre le centre du secteur | oui | non |
| Escorter les frappes `escort_strikes` | Une escorte de chasse accompagne la frappe dès qu'un avion ennemi est connu (n'importe où sur le théâtre). Avec un profil prudent ou méthodique, la frappe attend d'avoir assez de chasseurs libres pour la patrouille **et** l'escorte | oui | oui |
| Patrouilles sur les zones défendues `cap_defended` | Une patrouille de chasse au-dessus de chaque secteur défensif autre que l'effort principal, dès qu'un avion ennemi, ou une unité ennemie armée contre les navires, est connu à moins de 300 km du secteur | oui | non |
| Avions par patrouille `cap_size` | Taille des patrouilles de chasse (effort principal et zones défendues) ; entre aussi dans le calcul des chasseurs nécessaires avant une frappe escortée | 2 | 2 |
| Avions par frappe `strike_size` | Taille de la frappe de l'effort principal (un avion de plus si la zone est en plein brouillage GNSS et que la frappe emporte des armes guidées par satellite) | 4 | 4 |
| Avions par escorte `escort_size` | Taille de l'escorte ; entre aussi dans le calcul des chasseurs nécessaires | 2 | 2 |
| Avions par suppression `sead_size` | Taille de la mission de suppression | 2 | 2 (jamais employé) |
| Altitude des patrouilles `cap_alt` | Altitude des patrouilles de chasse, y compris celle qui protège un hippodrome de ravitaillement | 9 000 | 8 000 |
| Altitude des frappes `strike_alt` | Altitude des frappes, des suppressions, des frappes d'opportunité et des missions de lanceurs | 6 000 | 5 000 |
| Appui mutuel `mutual_support`, `mutual_support_km` | Une patrouille en cours, en infériorité face aux avions ennemis vus sur sa zone (et 50 km autour), reçoit à chaque cycle opérationnel un avion en vol de la patrouille la plus proche à moins de 150 km qui n'est pas menacée et en garde au moins un ; le journal le dit | non | non |

### 6.4.1 Valeurs communes, non réglables par la doctrine

| Élément | Valeur |
|---|---|
| Zone de la patrouille de l'effort principal | zone du secteur, au moins 30 km de rayon |
| Zone de frappe et de suppression | zone du secteur agrandie de 20 km |
| Frappe d'appui (appui aérien rapproché) | taille d'une frappe (`strike_size`), sans escorte, sur chaque secteur terrestre où l'ennemi au sol est localisé (zone agrandie de 20 km) et qui n'a pas déjà sa frappe |
| Reconnaissance | 1 avion, zone agrandie de 15 km, renouvelée sans cesse, au-dessus des secteurs terrestres de l'effort principal et de l'effort secondaire, et des autres secteurs terrestres que les capteurs du camp ne couvrent pas |
| Patrouille navale d'une zone à interdire en mer | 2 navires |
| Frappe d'opportunité (profils agressif et opportuniste) | 2 avions sur tout navire ennemi vu à moins de 400 km d'un avion d'attaque libre |
| Lanceurs à longue portée dans une frappe | 4 au plus |
| Avions sans emploi | renvoyés à leur base, puis maintenus au sol 2 h |

## 6.5 Paquets de frappe

| Réglage | Effet en simulation | OTAN | Russie |
|---|---|---|---|
| Délai frappe après suppression `strike_after_sead_min` | La frappe attend la fin de la suppression du même secteur, puis ce délai ; elle est annulée si la suppression échoue ou est annulée. N'a d'effet que lorsqu'une suppression est prévue | 5 | 3 (jamais employé) |
| Avions par patrouille de frappe `strike_flight_size` | Les avions d'une frappe ou d'une suppression partent par patrouilles de cette taille (appliqué dès que la mission compte au moins deux avions) | 2 | 2 |
| Seuil de départ `strike_min_launch` | Nombre d'avions prêts avant que la première patrouille ne décolle, jamais plus que les avions de la mission. Abaissé automatiquement si des avions sont perdus en attendant | 2 | 4 |
| Lanceurs dans les frappes `launcher_strikes` | Les navires, sous-marins et unités terrestres libres dont les armes à longue portée atteignent le secteur rejoignent la frappe et tirent depuis leur position ; ils suivent l'enchaînement de la frappe | oui | oui |
| Marge de l'heure sur l'objectif `package_tot_margin_min` | Un paquet qui comprend des lanceurs et n'attend aucune autre mission reçoit une heure commune sur l'objectif : temps de vol de l'avion le plus éloigné (décollage compris), plus cette marge. 0 : pas d'heure choisie | 10 | 15 |

:::attention
Le niveau **recrue** n'applique aucune de ces coordinations : la frappe part en même temps que sa suppression au lieu de l'attendre, l'escorte ne patiente pas avec sa frappe, les missions d'un secteur ne forment pas de groupe de coordination et ne reçoivent pas d'heure commune, et le seuil de départ est nul (les avions partent dès qu'ils sont prêts). Le journal le dit à chaque fois (« … (niveau recrue) »). La taille des patrouilles de frappe, elle, reste appliquée.
:::

:::conseil
En doctrine OTAN, une frappe enchaînée à sa suppression ne reçoit **pas** d'heure commune sur l'objectif, même si des lanceurs l'accompagnent : l'enchaînement tient lieu de synchronisation. L'heure commune s'observe surtout en doctrine russe, ou à l'OTAN quand la zone n'a pas de défense aérienne connue.
:::

Le fonctionnement des patrouilles, du seuil de départ, des groupes de coordination et des heures sur l'objectif est décrit au volume 2 (2.3.3 et 2.3.4).

## 6.6 Tactiques aériennes des équipages

Ces quatre réglages commandent des comportements automatiques des équipages, décrits au volume 2 (2.5). Ils sont actifs par défaut pour tous les camps. Les deux doctrines livrées les écrivent, tous à `true`, pour qu'on les voie ; une doctrine ne peut que les **désactiver** pour son camp.

| Réglage | Effet en simulation | OTAN | Russie |
|---|---|---|---|
| Tir puis dégagement `crank` | Après un tir, l'avion vire pour garder sa cible au bord du champ de son radar tant que le missile en a besoin | *oui* | *oui* |
| Mise en faisceau `notch` | L'avion se place par le travers du radar qui guide un missile sur lui | *oui* | *oui* |
| Émissions selon la menace `emcon_threat` | Radars coupés dans une menace connue quand ils ne servent pas, rallumés pour tirer | *oui* | *oui* |
| Profil d'attaque `attack_profile` | Pénétration à basse altitude, contournement des défenses connues et ressource finale des frappes | *oui* | *oui* |

Si une doctrine désactivait l'un d'eux, l'IA l'écrirait au journal à sa prise de commandement : « Doctrine du camp : comportement aérien « {0} » désactivé. »

Les deux **règles de jeu aériennes** (« batteries connues par leur radar » et « plan de vol avant la ligne de largage », volume 2, 2.5.9) ne figurent pas dans les doctrines : inactives par défaut, elles ne s'activent que par le scénario (clés `radar_battery` et `plan_first` de `[[air_tactics]]`, 8.5.1) ou par le joueur pour son camp.

:::attention
Dans un scénario, les mêmes réglages s'appellent `crank`, `notch`, `emcon` et `profile` (table `[[air_tactics]]`, chapitre 8). Les deux noms sont acceptés des deux côtés : `emcon` et `profile` dans une doctrine, `emcon_threat` et `attack_profile` dans un scénario.
:::

## 6.7 Logistique aérienne

Ces réglages commandent les automatismes des escadrons décrits au volume 2 (2.6). Le moteur a ses propres valeurs par défaut (choix de l'armement : oui ; patrouilles continues : non ; ravitaillement en vol : oui ; relève par la base : non). À sa prise de commandement, l'IA envoie l'ordre correspondant pour chaque réglage où sa doctrine diffère de ce défaut, et l'écrit au journal.

| Réglage | Effet en simulation | OTAN | Russie |
|---|---|---|---|
| Choix de l'armement `auto_loadout` | Chaque avion qui se réarme pour une mission prend la configuration publiée qui lui convient. Identique au défaut : aucun ordre n'est envoyé | oui | oui |
| Patrouilles continues `continuous_cap` | Patrouilles, guet aérien et hippodromes de ravitaillement tenus en continu : la moitié des avions en station, les autres au sol prêts à les relever avant leur niveau de retour. Diffère du défaut : ordre envoyé au départ (« logistique aérienne « patrouilles continues » activée »). Double aussi la taille des missions de guet aérien (2 avions au lieu de 1) et le nombre de ravitailleurs d'un hippodrome qui sert une patrouille | oui | oui |
| Ravitaillement en vol `air_refuel` | Un avion à court de carburant se ravitaille auprès d'un ravitailleur en station plutôt que de rentrer. Identique au défaut pour l'ordre ; sans lui, l'IA ne planifie **aucun** hippodrome de ravitaillement | oui | oui |
| Relève par la base `relief_pool` | Une patrouille continue qui n'a plus de réserve emprunte un avion du même type, sans mission, sur la même base. Diffère du défaut : ordre envoyé au départ (« logistique aérienne « relève par les aéronefs de la base » activée ») | oui | oui |

:::attention
Les deux doctrines activent les patrouilles continues et la relève par la base. Un réglage de départ du scénario pour le camp (`[[air_logistics]]`, `[[air_tactics]]`) l'emporte sur la doctrine : l'IA ne le change pas, et l'écrit au journal quand sa doctrine le réglerait autrement (« Réglage du scénario conservé pour le camp : « {0} » »). Le nombre d'avions du guet aérien et des hippodromes suit alors le réglage du camp. Les noms des tables du scénario sont aussi acceptés dans une doctrine : `loadout` pour `auto_loadout`, `relief` ou `continuous` pour `continuous_cap`, `aar` ou `refuel` pour `air_refuel`.
:::

## 6.8 Guet aérien et ravitailleurs

| Réglage | Effet en simulation | OTAN | Russie |
|---|---|---|---|
| Guet aérien `aew` | Si le camp a des avions de guet et un effort principal, une mission de guet aérien vole un hippodrome en arrière de l'effort, vers les bases | oui | oui |
| Recul du guet aérien `aew_standoff_km` | Distance de l'hippodrome au bord de la zone de l'effort, vers le barycentre des bases ; jamais plus des huit dixièmes de la distance entre le centre de l'effort et les bases | 150 | 150 |
| Altitude du guet aérien `aew_alt` | Altitude de l'hippodrome de guet | 9 000 | 9 000 |
| Seuil de ravitaillement simple `aar_far_km` | Ancienne règle de placement des ravitailleurs : un hippodrome pour chaque patrouille à plus de cette distance des bases. Ne sert que si la planification des ravitailleurs est désactivée, ce qu'aucune doctrine livrée ne fait | 300 (sans effet) | 300 (sans effet) |
| Altitude des ravitailleurs `tanker_alt` | Altitude des hippodromes de ravitaillement | 8 000 | 8 000 |
| Planification des ravitailleurs `tanker_planning` | L'IA calcule le carburant qui manque à ses patrouilles, frappes, suppressions et escortes sur toute leur mission, regroupe les points de ravitaillement proches (150 km), dimensionne chaque hippodrome (ravitailleurs en station et relève) et le recule hors de portée des défenses sol-air connues. Une mission de ravitailleurs en cours suit son besoin : des ravitailleurs libres la rejoignent quand elle en manque (ravitailleur perdu, besoin accru), ceux qui dépassent son besoin la quittent (receveurs partis), ceux au sol d'abord | oui | oui |
| Protection des ravitailleurs `tanker_protect` | Un hippodrome menacé (avion ennemi connu à moins de 250 km) est couvert par une patrouille existante dont la zone passe à moins de 100 km de lui ; à défaut, une patrouille est demandée au-dessus | oui | oui |
| Taille de la protection `tanker_escort_size` | Avions de la patrouille demandée au-dessus d'un hippodrome menacé (zone de 30 km, altitude des patrouilles) | 2 | 2 |

Les règles de calcul du besoin en carburant (une heure en station pour une patrouille, un quart d'heure de combat pour une frappe, réserve de 10 % des réservoirs) sont communes aux deux doctrines et décrites au volume 2 (2.7.3).

## 6.9 Missions navales

| Réglage | Effet en simulation | OTAN | Russie |
|---|---|---|---|
| Minage défensif `defensive_mining` | Chaque zone maritime à interdire de la phase reçoit un champ (20 mines au plus, rayon égal à la moitié de celui de la zone, entre 500 m et 5 km), mouillé par l'unité libre la plus proche dont les mines conviennent à la profondeur. Un chenal de 600 m est laissé dans l'axe de la route des navires du camp. Avec la géopolitique, demande le niveau d'escalade 2 | oui | oui |
| Minage offensif `offensive_mining` | Chaque secteur offensif en mer (objectif détruire comportant des navires) reçoit un champ, sans chenal, seulement au niveau d'escalade 3 et au niveau qu'exige l'endroit ; sinon le minage est différé et le journal le dit une fois | oui | oui |
| Chasse aux mines `mine_hunting` | Les chasseurs de mines libres vont neutraliser les mines connues à moins de 20 km des navires ou des zones maritimes du camp, et fouiller les lieux où un navire du camp a sauté sur une mine dans les 6 dernières heures | oui | oui |
| Ravitaillement à la mer `replenish_at_sea` | Un navire de surface sous 40 % de son combustible se ravitaille auprès du pétrolier ami le plus proche (300 km au plus) au lieu de rentrer ; un pétrolier se tient 40 km en arrière de chaque patrouille navale active | oui | oui |
| Sonar trempé `dipping_sonar` | Jusqu'à deux hélicoptères libres trempent leur sonar sur un cercle de 15 km autour des navires de chaque patrouille anti-sous-marine active (6 stations de 10 min) ; ils rentrent sous 30 % de carburant. Tant que le camp a un secteur sous-marin, ces hélicoptères ne sont pas renvoyés à leur base | oui | oui |
| Escorteurs par transport `convoy_escorts` | Nombre d'escorteurs donnés à chaque transport ou navire de soutien en route (navires armés libres à moins de 150 km, anti-sous-marins d'abord si des sous-marins ennemis sont connus), tenus 3 km devant lui. 0 : aucun | 1 | 2 |

Le détail de ces comportements est au volume 2 (3.7). Les unités prises pour une tâche navale sont retirées des autres missions de l'IA tant que la tâche dure ; les unités des missions du scénario ne sont jamais prises.

:::conseil
La doctrine russe double les escorteurs de chaque transport : contre elle, un transport isolé attire deux bâtiments armés. C'est une occasion de fixer une partie de sa flotte de surface loin de vos zones.
:::

## 6.10 Artillerie

| Réglage | Effet en simulation | OTAN | Russie |
|---|---|---|---|
| Appui des unités au contact `artillery_support` | Un contact terrestre ennemi visible à la distance d'appui d'une unité terrestre amie est pris à partie par la batterie prête la plus proche qui l'atteint | oui | oui |
| Distance d'appui `artillery_support_km` | Distance entre l'ennemi et l'unité amie à partir de laquelle l'appui se déclenche | 3 | 5 |
| Préparation des attaques `artillery_preparation` | Pendant la durée de préparation qui suit le déclenchement d'une attaque terrestre de l'IA, les contacts ennemis dans la zone attaquée (agrandie de 2 km) sont pris à partie, chacun par la batterie prête la plus proche | oui | oui |
| Durée de préparation `artillery_prep_min` | Fenêtre de préparation après le début de l'attaque | 10 | 30 |
| Contre-batterie `artillery_counter_battery` | Un contact ennemi identifié comme porteur d'artillerie ou de lance-roquettes est pris à partie par la batterie prête la plus proche | oui | oui |

Sans précision de la doctrine, le moteur prendrait une distance d'appui de *4 km* et une préparation de *15 min* ; les deux doctrines livrées fixent leurs propres valeurs.

### 6.10.1 Règles communes de l'artillerie

| Règle | Valeur |
|---|---|
| Ordre de priorité dans une même seconde | appui, puis contre-batterie, puis préparation |
| Portée employée | trois quarts de la portée de la batterie |
| Tir trop près des amis | aucun tir sur un contact à moins de 400 m d'une unité amie |
| Précision exigée | aucun tir sur un contact localisé à plus de 500 m près |
| Cibles admises | contacts vus à l'instant (ni souvenirs ni renseignement initial) |
| Une batterie par contact | un contact déjà visé par un ordre d'attaque du camp n'en reçoit pas d'autre |
| Escalade | un tir qui exigerait un niveau d'escalade supérieur au niveau autorisé est retenu ; en préparation, le journal le signale une fois par cycle opérationnel |

Il n'y a pas de radar de localisation d'artillerie : une batterie ennemie n'est contre-battue que si les capteurs du camp la voient et l'identifient. Le volume 2 (4.6.6) détaille l'artillerie de l'IA.

## 6.11 Ce que la doctrine ne règle pas

Plusieurs comportements de l'IA ne dépendent d'aucune clé de doctrine. Ils sont identiques en doctrine OTAN et russe, et ne varient qu'avec le profil, la difficulté ou les options du scénario.

| Domaine | Ce qui le règle | Renvoi |
|---|---|---|
| Armes libres à la prise de commandement | profil (sauf prudent) | chapitre 4 |
| Choix de l'effort principal, inertie, poids de l'offensive | profil et difficulté | chapitres 3 et 4 |
| Plans complets (attendre l'escorte) et frappes d'opportunité | profil | chapitre 4 |
| Délai de réaction, rythme des cycles, mémoire de l'ennemi, coordination des paquets | difficulté | chapitre 4 |
| Immersion des sous-marins | réflexe d'équipage du moteur, pour tous les camps ; interrupteur `[[sub_reflex]]` du scénario | volume 2, 3.4.5 ; chapitre 8 |
| Brouilleurs GNSS et de liaisons satellite | règle commune : allumés si un ennemi est connu à moins d'une fois et demie leur rayon, éteints si les drones ou frappes amis en souffriraient sans menace aérienne | volume 2, 8.2.4 et 8.3 |
| Contre-batterie sur alerte de lancement de missile balistique | règle commune : l'unité terrestre libre la plus proche qui l'atteint tire sur le point de lancement | volume 2, 7.3 |
| Discrétion lors des passages de satellites adverses | difficulté (expert : chaque passage ; vétéran : un sur deux ; recrue : jamais) | volume 2, 7.6 |
| Demandes de prises de vue, tir antisatellite | difficulté et règle d'engagement spatiale du scénario | volume 2, 7.6 |
| Demandes d'escalade | profil | volume 2, 9.0 ; chapitre 4 |
| Décisions politiques, opérations cyber, posture cyber | difficulté (vétéran et expert) | volume 2, 9.0 et 9.1 |
| Ravitaillement des bases par avion de transport | règle commune du moteur | volume 2, 2.3.2 |

:::conseil
Comme ni l'espace, ni la géopolitique, ni le cyber n'ont de clé de doctrine, un camp russe et un camp OTAN de même profil et de même difficulté s'y comportent exactement de la même façon. Ce qui les distingue dans ces domaines tient au scénario : satellites disponibles, niveau d'escalade de départ, équipes cyber.
:::

## 6.12 Réglages sans effet, trompeurs ou mal nommés

Tous les réglages des deux doctrines sont lus par l'IA, mais plusieurs n'ont, avec les valeurs livrées, aucun effet visible en simulation. Les connaître évite de chercher en partie un comportement qui ne se produira pas.

| Réglage | Situation | Conséquence |
|---|---|---|
| `aar_far_km` | ne sert que sans planification des ravitailleurs (`tanker_planning = false`) ; les deux doctrines la gardent active, et le commentaire du fichier le dit | sans effet |
| `strike_after_sead_min`, `sead_size` (Russie) | ne servent qu'avec une suppression ; la doctrine russe n'en prévoit pas (commentaire du fichier) | sans effet en doctrine russe |
| `auto_loadout`, `air_refuel` | égaux au réglage par défaut du moteur : aucun ordre n'est envoyé au départ | `air_refuel` garde un effet : sans lui, pas d'hippodrome planifié ; `auto_loadout` n'agirait que s'il était désactivé |
| `continuous_cap` | une seule option du moteur (`relief`) pour les patrouilles, le guet aérien et les hippodromes de ravitaillement ; double la taille des missions de guet | effet plus large que le nom, dit par le commentaire du fichier |

Règles de lecture : un fichier qui contient la clé `name` est refusé ; les quatre tactiques aériennes sont écrites dans les deux fichiers ; les noms des scénarios sont acceptés dans les doctrines et inversement ; `cap_defended` ne réagit qu'aux avions et navires ennemis à moins de 300 km de la zone ; les réglages de départ du scénario pour le camp ne sont pas remplacés par la doctrine.
