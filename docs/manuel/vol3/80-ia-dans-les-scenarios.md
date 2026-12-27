# 8. Configurer l'IA d'un scénario

Ce chapitre s'adresse au concepteur de scénarios. Il décrit comment confier un camp à l'IA, ce que l'IA lit dans le fichier du scénario (objectifs, renseignement, missions, interrupteurs), comment ces réglages se combinent avec sa doctrine, et comment équilibrer un scénario contre elle ou la faire jouer contre elle-même. Les exemples sont donnés en TOML, le format des fichiers de scénario ; l'éditeur de scénario (menu Éditeurs) offre les mêmes réglages.

## 8.1 Confier un camp à l'IA : la table `[[ai]]`

Chaque table `[[ai]]` confie un camp à un commandant IA. Un camp sans table `[[ai]]` est joué par vous ; un scénario peut confier les deux camps à l'IA (8.9).

| Clé | Valeurs admises | Défaut | Rôle |
|---|---|---|---|
| `side` | `blue` ou `bleu`, `red` ou `rouge` | obligatoire | camp confié à l'IA |
| `doctrine` | `otan` ou `nato`, `russie` ou `russia` | obligatoire | doctrine (chapitre 6) |
| `profile` | `agressif` (`aggressive`), `prudent` (`cautious`), `methodique` ou `méthodique` (`methodical`), `opportuniste` (`opportunist`) | `prudent` | profil du commandant (chapitre 4) |
| `difficulty` | `recrue` (`recruit`), `veteran` ou `vétéran`, `expert` | `veteran` | qualité des décisions (chapitre 4) |
| `[[ai.intel]]` | sous-tables, voir 8.4 | aucune | renseignement initial sur l'ennemi |

```toml
[[ai]]
side = "red"
doctrine = "russie"
profile = "methodique"
difficulty = "expert"

[[ai.intel]]
lat = 54.15
lon = 23.00
domain = "terre"
count = 8
error_km = 25
```

Toute autre clé est refusée au chargement, de même qu'une valeur inconnue ; le message d'erreur rappelle les valeurs admises (par exemple « ai: unknown profile … (agressif, prudent, methodique, opportuniste) »).

Dans l'éditeur, la section **IA** de chaque camp propose un choix joueur / IA, puis **Doctrine**, **Profil** et **Niveau**. Un camp passé à l'IA dans l'éditeur reçoit par défaut la doctrine russe pour le rouge et OTAN pour le bleu, le profil prudent et le niveau vétéran.

:::attention
Le choix d'un camp joueur ou IA est fixé par le scénario. Il n'existe pas de commande pour passer un camp à l'IA en cours de simulation ; seul l'essai de l'éditeur sait confier temporairement votre camp à l'IA (8.9).
:::

Le briefing du scénario annonce l'adversaire sous la forme « {camp} commandé par l'IA : doctrine {…}, profil {…}, niveau {…} ».

## 8.2 Ce que l'IA prend en main au départ

À la première seconde de la simulation, le commandant IA :

1. écrit sa prise de commandement au journal (nombre d'unités, doctrine, profil, difficulté) ;
2. passe son camp en **armes libres**, sauf avec le profil prudent (le réglage de camp du scénario est alors remplacé) ;
3. envoie les réglages de tactiques et de logistique aérienne où sa doctrine diffère du défaut du moteur (chapitre 6, 6.6 et 6.7) ;
4. fixe ses **garnisons** : toute formation dont le centre est dans un secteur défensif terrestre de la phase en cours, ou à moins de 5 km de son bord, défendra ce secteur pour toute la simulation ; les autres formations manœuvrent ;
5. reçoit son image tactique telle qu'elle est : les contacts que son camp connaît déjà au départ sont pris en compte sans délai de réaction.

Ensuite, à chaque cycle, il ne dispose que des unités **libres** : vivantes, sans mission du scénario. Une unité placée dans une mission du scénario n'est jamais prise par l'IA, même si cette mission ne sert pas son plan.

:::conseil
L'emplacement de départ des formations décide de leur rôle. Placez dans la zone d'un objectif « tenir » celles que vous voulez voir défendre, et hors de toute zone défensive celles que l'IA doit pouvoir lancer à l'attaque ou garder en réserve.
:::

Rappel (chapitre 6, 6.3.2) : au sol, l'IA ne planifie que des **formations**. Une unité terrestre isolée garde ses réflexes et peut tirer en appui d'artillerie, mais ne reçoit ni mission de défense ni mission d'attaque.

## 8.3 Les objectifs, moteur de l'IA

L'IA ne poursuit que les objectifs de son camp **dans la phase en cours** (table `[[objective]]`, clés `phase`, 1 par défaut, et `value`, 1 par défaut). Un camp passe à la phase suivante quand tous les objectifs de sa phase sont atteints. Sans objectif dans la phase, l'IA ne crée aucune mission : ses avions rentrent, ses formations restent sur place ; seuls ses réflexes, son artillerie, ses brouilleurs et ses tâches navales automatiques continuent.

### 8.3.1 Comment l'IA lit chaque type d'objectif

| Type (`kind`) | Secteur pour l'IA | Nature | Domaines retenus | Ce que l'IA en fait |
|---|---|---|---|---|
| `tenir` (`hold`) | la zone | défensif | terre | garnisons ; défense par les formations libres s'il devient l'effort principal ; patrouille de chasse (OTAN) ; reconnaissance |
| `prendre` (`take`) | la zone | offensif | terre | attaque terrestre si le rapport de forces le permet ; frappes sur les cibles terrestres connues ; reconnaissance |
| `interdire` (`deny`), avec ou sans tolérance `allowed` | la zone | défensif | ceux de la clé `domains` | en mer (`surface`, `sous-marin`) : patrouille navale (anti-sous-marine avec `sous-marin`), minage défensif, chasse aux mines ; sur terre : comme « tenir » ; en l'air seul : patrouille de chasse (OTAN) |
| `detruire` (`destroy`) | la zone | offensif | surface si la zone est en mer, terre si elle est à terre (les deux si la carte du camp ne le dit pas) | frappes sur les cibles de ces domaines ; minage offensif si la zone est en mer et l'escalade le permet ; attaque terrestre par les formations libres si elle est à terre |
| `neutraliser` (`neutralise`) | la zone | offensif | comme `detruire` | comme `detruire` : l'IA ne fait pas de différence entre détruire et mettre hors de combat |
| `proteger` (`protect`) | cercle de 20 km autour du barycentre des unités à protéger encore vivantes | défensif | ceux des unités protégées | garnisons (au départ), patrouille de chasse (OTAN), patrouille navale, minage défensif si le centre est en mer, reconnaissance |
| `durer` (`endure`) | aucun | — | — | ignoré par la planification |

:::attention
Un objectif `detruire` est lu d'après le terrain au centre de sa zone : en mer, contre la surface (frappes, lanceurs, minage offensif), à terre, contre le sol (frappes, attaque des formations libres, reconnaissance). Sans carte de l'occupation du sol à cet endroit, il garde les deux domaines.
:::

:::attention
Un objectif `proteger` est lu dans les milieux des unités protégées : des navires donnent une patrouille navale (et, en mer, peuvent attirer un champ de mines défensif), des unités terrestres une défense et une reconnaissance, des avions seulement la patrouille de chasse (OTAN).
:::

### 8.3.2 L'ordre et la valeur des objectifs

L'IA note chaque secteur (valeur de l'objectif, forces estimées, menace) et retient le mieux noté comme effort principal (chapitre 3). Deux réglages du scénario pèsent directement sur ce choix :

- **`value`** multiplie la note : c'est le levier principal pour orienter l'effort de l'IA ;
- **l'ordre des objectifs dans le fichier** : la recrue ne compare que les **deux premiers** objectifs de la phase, le vétéran les **quatre premiers**, l'expert tous. Un objectif placé en cinquième position n'est jamais choisi comme effort principal par une IA vétéran (il reste traité comme secteur secondaire : garnisons, patrouilles, reconnaissance).

:::conseil
Placez en tête de la phase les objectifs que l'IA doit pouvoir choisir comme effort, et donnez-leur une valeur nettement supérieure aux autres. Les phases successives permettent de scénariser une offensive : prendre un pont en phase 1, exploiter en phase 2.
:::

## 8.4 Le renseignement initial

### 8.4.1 La sous-table `[[ai.intel]]`

Le renseignement initial décrit ce que le commandant IA **croit** savoir de l'ennemi avant le premier contact. Chaque sous-table est un groupe ennemi estimé.

| Clé | Valeurs | Défaut | Rôle |
|---|---|---|---|
| `lat`, `lon` | degrés | obligatoire | centre estimé du groupe |
| `domain` | `air`, `surface`, `sous-marin` (`subsurface`), `terre` (`land`) | obligatoire | domaine du groupe |
| `count` | entier | 1 | nombre d'unités estimées, toutes placées au centre |
| `error_km` | km | 10 | incertitude de position |

### 8.4.2 Ce que l'IA en fait

- Chaque unité estimée entre dans la **situation** de l'IA comme un ennemi vu au départ : elle compte dans les forces estimées des secteurs (donc dans le choix de l'effort et dans le rapport de forces d'attaque), dans la menace (portée d'arme supposée selon le domaine) et dans les cibles d'une frappe.
- Dès qu'un contact réel du même domaine est vu à moins de l'incertitude plus 5 km d'une estimation, il la **remplace**.
- Une estimation **vieillit** comme un souvenir : son incertitude croît avec la vitesse qu'on prête au domaine (8 m/s sur terre, 10 m/s en surface, 6 m/s sous l'eau, 250 m/s en l'air) ; elle est oubliée au bout de **6 h** (30 min pour un groupe aérien). Au niveau recrue, elle n'est plus prise en compte après **30 min**.
- L'artillerie de l'IA ne tire jamais sur une estimation : il lui faut un contact vu à l'instant.

:::conseil
Le renseignement initial est l'outil le plus fin pour orienter l'IA sans lui donner d'avantage. Une estimation forte et fausse attire ses frappes et sa prudence ailleurs que là où vous êtes ; une estimation juste et précise lui évite de gaspiller ses premières heures. Une erreur de 25 à 30 km rend une estimation crédible sans la rendre exacte.
:::

### 8.4.3 Les cibles planifiées

La table `[[planned_target]]` (`side`, `units`) donne à un camp la connaissance, dès le départ, d'installations fixes de l'adversaire désignées par leur nom : elles sont des contacts identifiés de ce camp jusqu'à leur destruction. Pour un camp IA, ce sont des contacts réels de son image : ils entrent dans sa situation sans délai de réaction, comptent dans les forces, et peuvent être frappés par ses missions et visés par son artillerie.

## 8.5 Les interrupteurs par camp

Plusieurs tables règlent des automatismes **pour un camp entier ou une unité**, quel que soit le commandement de ce camp. Elles s'appliquent au départ, avant la première décision de l'IA.

### 8.5.1 Tactiques aériennes : `[[air_tactics]]`

| Clé | Rôle |
|---|---|
| `side` | camp (obligatoire) |
| `unit` | nom d'une unité du camp (facultatif : sinon tout le camp) |
| `crank` | tir puis dégagement |
| `notch` | mise en faisceau |
| `emcon` | émissions selon la menace |
| `profile` | profil d'attaque des frappes |
| `radar_battery` | règle de jeu « batteries connues par leur radar » |
| `plan_first` | règle de jeu « plan de vol avant la ligne de largage » |

Chaque clé vaut `true` ou `false` ; une clé absente garde le réglage du camp, ou le défaut (les quatre tactiques actives, les deux règles de jeu inactives). L'IA ne touche pas aux règles de jeu. Le détail est au volume 2 (2.5 et 2.5.9).

### 8.5.2 Logistique aérienne : `[[air_logistics]]`

| Clé | Rôle | Défaut du moteur |
|---|---|---|
| `side` | camp (obligatoire) | — |
| `loadout` | choix de l'armement au réarmement | actif |
| `relief` | patrouilles continues | inactif |
| `aar` | ravitaillement en vol auprès d'un ravitailleur en station | actif |
| `relief_pool` | relève d'une patrouille continue par un avion de la base | inactif |

Les mêmes réglages existent **mission par mission** dans `[[mission]]` : `auto_loadout`, `continuous`, `refuel`, `relief_pool`, plus `loadout` pour imposer une configuration publiée (sa clé ou une partie de son nom). Le réglage d'une mission l'emporte sur celui de son camp. Le détail est au volume 2 (2.6).

### 8.5.3 Immersion automatique des sous-marins : `[[sub_reflex]]`

| Clé | Rôle |
|---|---|
| `side` | camp (obligatoire) |
| `unit` | nom d'un sous-marin du camp (facultatif) |
| `depth` | `true` : réflexe actif ; `false` : désactivé (obligatoire) |

Sans ligne, le réflexe est actif pour tous les camps. Un ordre d'immersion explicite du scénario après le départ le désactive pour le sous-marin concerné ; l'immersion donnée au sous-marin dans sa définition n'est que son immersion de départ et de patrouille. Le détail est au volume 2 (3.4.5).

### 8.5.4 Emploi des armes : `[[weapon_doctrine]]`

| Clé | Rôle |
|---|---|
| `side`, `unit` | camp, et facultativement une unité |
| `domain` | `air`, `surface`, `land` ou `sol`, `subsurface` ou `sous-marin` |
| `rounds` | munitions tirées par cible, de 1 à 8 |
| `range_pct` | distance de tir en pourcentage de la portée, de 30 à 100 |

Ces réglages valent pour les unités de l'IA comme pour les vôtres ; l'IA ne les modifie pas. Il en va de même pour la réserve de feu (`[[fire_reserve]]`, volume 4, 7.8) et l'économie des munitions (`[[ammo_economy]]`, volume 4, 7.9 ; volume 2, 6.4.4) : l'IA ne les règle pas d'elle-même, mais ses unités les appliquent si le scénario les fixe pour elles ou pour son camp.

### 8.5.5 Commandement : `[[command]]`

| Clé | Rôle |
|---|---|
| `side` | camp |
| `post` | nom de l'unité qui sert de poste de commandement |
| `delays` | délais d'ordres du scénario : `none` (défaut), `simplified`, `realistic` |
| `reflexes` | réflexes tactiques des unités du camp (esquive, retour faute de munitions air-air, évitement des torpilles, fumigènes, face à la menace) ; actifs par défaut |

Les ordres de l'IA suivent les mêmes réseaux et les mêmes délais que les vôtres ; un ordre à une unité hors de portée de son réseau est perdu pour l'IA (chapitre 7, 7.5).

### 8.5.6 Qui l'emporte : scénario ou doctrine ?

| Réglage | Ordre d'application | Résultat pour un camp IA |
|---|---|---|
| Tactiques aériennes du camp | scénario au départ ; l'IA ne change pas un réglage de camp du scénario | le scénario l'emporte |
| Choix de l'armement, ravitaillement en vol (camp) | égaux au défaut dans les deux doctrines : aucun ordre de l'IA | le scénario l'emporte |
| Patrouilles continues, relève par la base (camp) | scénario au départ ; l'IA ne change pas un réglage de camp du scénario, et écrit « Réglage du scénario conservé pour le camp : « {0} » » quand sa doctrine le réglerait autrement | le scénario l'emporte |
| Logistique aérienne d'une mission du scénario | réglage de mission, prioritaire sur celui du camp | le scénario l'emporte |
| Immersion automatique | scénario ; l'IA ne donne pas d'ordre d'immersion | le scénario l'emporte |
| Règle d'engagement du camp | scénario au départ, puis armes libres à la prise de commandement (sauf prudent) | l'IA l'emporte, sauf profil prudent |

:::conseil
Pour priver un camp IA de patrouilles continues, réglez `relief = false` (et au besoin `relief_pool = false`) dans `[[air_logistics]]` pour son camp : les missions que l'IA crée suivent ce réglage, et le guet aérien et les hippodromes de ravitaillement n'ont alors qu'un appareil. Les noms des doctrines sont acceptés aussi (`continuous_cap`, `air_refuel`, `auto_loadout`).
:::

## 8.6 Les missions du scénario d'un camp IA

Un scénario peut donner des missions (`[[mission]]`) aux unités d'un camp confié à l'IA : patrouilles permanentes, frappe planifiée à une heure donnée, ravitaillement de bases, défense d'un point. L'IA les respecte et s'appuie sur certaines d'entre elles.

### 8.6.1 Ce que l'IA ne touche pas

- Les unités d'une mission du scénario sont hors de son plan tant que la mission dure : elle ne les affecte à aucune de ses missions, ni à ses tâches navales.
- Une mission **en attente** d'un enchaînement (`after`, `after_on`, `after_delay_min`) garde ses unités : elles sont tenues au sol ou sur place jusqu'au déclenchement, et l'IA ne les prend pas.
- Les liens (`after`, `cancel_with`), groupes de coordination (`coord`, `[[coord_group]]`), patrouilles de frappe (`flight_size`, `min_launch`) et heures sur l'objectif (`tot_min`) d'une mission de scénario sont exécutés par le moteur, sans intervention de l'IA. Le lancement et l'annulation d'une mission enchaînée paraissent au Journal des engagements.
- Une fois terminée, échouée ou annulée, une mission du scénario libère ses unités survivantes : l'IA peut alors les employer.

:::attention
Une mission retardée par `delay_min` n'affecte ses unités qu'à l'heure dite, mais l'IA les tient déjà pour prises : elle ne les engage pas dans ses propres missions (un avion reste tenu au sol à sa base).
:::

### 8.6.2 Ce que l'IA en tire

| Mission de scénario active | Ce que l'IA en fait |
|---|---|
| Patrouille de chasse | peut couvrir un hippodrome de ravitaillement menacé (pas de patrouille de protection supplémentaire) |
| Patrouille navale ou anti-sous-marine | reçoit un pétrolier en station 40 km en arrière ; une patrouille anti-sous-marine reçoit jusqu'à deux hélicoptères à sonar trempé |
| Frappe ou suppression | ses brouilleurs GNSS proches restent éteints tant qu'aucune menace aérienne n'est là ; ses équipes cyber visent les radars ennemis à moins de 150 km de la zone |
| Ravitaillement de bases | l'IA ne lance pas de second ravitaillement vers la même base tant qu'un ravitaillement y est en cours |

### 8.6.3 Transports et escortes

L'escorte automatique des transports (chapitre 6, 6.9) ne concerne que les transports et navires de soutien **sans mission**, en route vers une destination à plus de 5 km. Pour qu'un convoi de scénario soit escorté par l'IA, donnez à ses transports un ordre de route (clé `goto` de l'unité) plutôt qu'une mission ; pour un convoi entièrement scripté, placez transports et escorteurs dans des missions.

### 8.6.4 Infanterie portée, héliportage, largage et débarquement

L'IA met à terre l'infanterie de ses véhicules terrestres et la reprend à bord (5.4.2), mais elle ne fait monter personne à bord au départ et ne planifie aucun transport aérien ni amphibie. Le scénario s'en charge avec trois clés d'unité (volume 4, 5.2.9) :

- `embarked_in` place une unité à bord de son porteur au départ : une section dans son véhicule de transport, des véhicules dans un navire amphibie, une équipe dans un hélicoptère ;
- `disembark_at` fait déposer les unités du porteur en un point de sa route : le porteur s'y arrête, dépose, puis repart ;
- `airdrop_at` fait larguer les unités d'un aéronef au passage d'un point.

Un véhicule terrestre de l'IA qui porte des unités au départ les met à terre de lui-même près de sa destination ou de l'ennemi ; un hélicoptère, un avion ou un navire ne dépose rien sans `disembark_at` ou `airdrop_at`. Donnez au porteur une destination ou une route (`goto`, `route`, `patrol`) qui passe par le point de dépose : l'IA ne l'y conduit pas d'elle-même.

## 8.7 Escalade, espace et cyber

L'IA ne dépasse **jamais** le niveau d'escalade autorisé de son camp : le moteur bride tous ses tirs, et l'IA renonce d'elle-même aux actes qui l'exigeraient.

| Acte | Niveau exigé |
|---|---|
| Minage défensif | 2 (conflit limité) |
| Brouillage des liaisons satellite | 2 |
| Minage offensif | 3 (conflit ouvert), et au moins le niveau qu'exige l'endroit |
| Tir antisatellite | 4 (frappes en profondeur) |
| Tirs d'artillerie, opérations cyber | niveau qu'exige chaque cible ou opération |

Réglages de scénario à connaître :

- **`[geopolitics]`** : niveau de départ de chaque camp (`[[geopolitics.side]]`, `level` de 1 à 4 ou son nom), seuil de légitimité, délai politique, équipes cyber (`cyber = { blue = 2, red = 3 }` ; 2 par camp par défaut, 0 : aucune), événements. Un camp IA demande l'escalade selon son profil (le prudent jamais) ; les décisions politiques et le cyber n'existent qu'aux niveaux vétéran et expert.
- **`[space]`** : la règle d'engagement spatiale (`roe = { red = "tout" }`, valeurs `interdites`, `reversibles`, `tout`) conditionne le tir antisatellite : l'IA ne le tente qu'au niveau expert et avec la règle « tout », qu'elle ne relève jamais d'elle-même. La discrétion lors des passages et les demandes de prises de vue supposent l'espace activé (options et scénario).

## 8.8 Équilibrer un scénario contre l'IA

### 8.8.1 Les leviers

| Levier | Effet sur la simulation | Sens |
|---|---|---|
| Difficulté | rythme de décision, délai de réaction, nombre d'options, coordination des paquets, cyber et politique | recrue → expert : plus vif, mieux coordonné |
| Profil | réserve, rapport d'attaque, inertie, frappes d'opportunité, escalade | agressif : prend des risques, s'expose ; prudent : solide, lent, laisse l'initiative |
| Doctrine | style (chapitre 6) | OTAN : aérien et précis ; Russie : massif, défense sol-air |
| Valeur et ordre des objectifs | où porte l'effort | concentre ou disperse l'IA |
| Phases | enchaînement des buts | scénarise l'offensive |
| Renseignement initial | ce que l'IA croit au départ | trompe ou éclaire l'IA |
| Composition des forces | missions possibles : sans avion de guet, pas de guet ; sans ravitailleur, pas d'hippodrome ; sans chasseur, frappes sans escorte | retire des capacités sans toucher aux règles |
| Formations | seules les formations manœuvrent au sol | une unité isolée reste immobile |
| Postes de commandement et délais | ordres retardés ou perdus hors réseau | pèse autant sur l'IA que sur vous |
| Escalade de départ | actes permis | bride ou libère mines, brouillage, antisatellite |

### 8.8.2 Conseils

:::conseil
**Commencez en vétéran prudent.** C'est le réglage par défaut : l'IA coordonne ses paquets mais ne se découvre pas. Passez en expert pour une IA plus vive (réaction en 20 s environ au lieu d'une minute, cycle opérationnel de 30 s), en recrue pour une IA qui lance ses missions en ordre dispersé.
:::

:::conseil
**Ne compensez pas la difficulté par des moyens.** L'IA n'a aucun avantage de performance ni d'information ; une IA recrue dotée du double de forces n'est pas une IA expert. Pour durcir un scénario, montez la difficulté et resserrez les objectifs ; pour l'adoucir, baissez-la ou dispersez ses objectifs.
:::

:::conseil
**Vérifiez le rapport d'attaque.** Si l'IA doit attaquer, comparez sa puissance engageable à votre puissance estimée et au seuil de sa doctrine corrigé par le profil (chapitre 6, 6.3.1). Une IA russe prudente exige près de 4 contre 1 : faute de forces suffisantes, elle différera indéfiniment son attaque, et le journal le dira (« Attaque de … différée »).
:::

:::conseil
**Donnez-lui les moyens de ses missions.** Une IA sans chasseurs ne peut ni patrouiller ni escorter ; avec un profil prudent ou méthodique et un adversaire aérien connu, elle **retiendra ses frappes** faute d'escorte. Prévoyez au moins la patrouille et l'escorte de sa doctrine (4 chasseurs en plus des avions d'attaque).
:::

:::conseil
**Testez avec plusieurs graines.** Les décisions de l'IA sont déterministes pour une graine donnée (`seed` de l'en-tête `[scenario]`), mais les combats ne le sont pas d'une graine à l'autre. Le bouton **« Tester 10 min »** de l'éditeur joue les dix premières minutes, à part, avec plusieurs graines (5 par défaut) et donne les pertes moyennes, leur dispersion, les tirs, les unités qui ne bougent pas et les trajets sur la carte.
:::

### 8.8.3 Les pièges fréquents

| Symptôme | Cause probable |
|---|---|
| L'IA ne fait rien | aucun objectif dans la phase en cours, ou seulement des objectifs « durer » |
| Ses formations terrestres restent immobiles | elles sont garnisons d'un secteur défensif, en réserve, ou l'attaque est différée faute de rapport de forces |
| Ses unités terrestres isolées n'agissent pas | unités fixes ou d'appui (artillerie, lanceurs, défense aérienne), laissées à l'artillerie et aux frappes |
| Ses avions restent au sol | aucune mission voulue pour leur rôle, ou frappe retenue faute d'escorte (profil prudent ou méthodique) |
| Ses frappes ne partent pas | seuil de départ de la doctrine (4 avions prêts en doctrine russe) |
| Un objectif important n'est jamais l'effort principal | il est au-delà des deux (recrue) ou quatre (vétéran) premiers de la phase |

## 8.9 L'IA contre l'IA

Confier les deux camps à l'IA sert à étudier un scénario, à comparer doctrines et profils, ou à vérifier qu'un scénario « tourne » avant de le jouer.

### 8.9.1 Dans le scénario

Déclarez deux tables `[[ai]]`, une par camp, chacune avec sa doctrine, son profil, sa difficulté et son renseignement initial :

```toml
[[ai]]
side = "red"
doctrine = "russie"
profile = "agressif"
difficulty = "veteran"

[[ai]]
side = "blue"
doctrine = "otan"
profile = "prudent"
difficulty = "veteran"
```

Les deux commandants ne partagent rien : chacun ne voit que ce que voit son camp. Vous assistez à la simulation en spectateur ; passez en mode Ares pour voir les deux camps, les deux journaux de décisions (chaque ligne porte son camp) et les missions de chacun sur la carte et dans le plan des missions. Le débriefing, à la fin, donne le verdict et les intentions des deux commandants.

### 8.9.2 Dans l'éditeur

Le test de l'éditeur (« Tester 10 min ») propose la case **« L'IA joue mon camp »** : pendant l'essai, le camp du joueur (bleu) est commandé par l'IA au niveau vétéran, avec la doctrine et le profil choisis à côté, sauf si le scénario le confie déjà à l'IA. Sans cette case, votre camp ne reçoit aucun ordre pendant l'essai. Le résultat le rappelle : « L'IA a joué les deux camps : le camp du joueur a reçu ses ordres de l'IA, comme un adversaire. »

### 8.9.3 Sans affichage

L'exécutable `storm` joue un scénario sans affichage et en rend compte :

```
storm scenario <base> <scénario.toml> [minutes]
```

Avec la variable d'environnement `STORM_AI_LOG=1`, le compte rendu reprend tout le journal des décisions, ligne à ligne (heure, camp, niveau, texte) ; sans elle, il donne le nombre de décisions, le nombre d'ordres perdus hors réseau et l'état final de chaque mission.

### 8.9.4 Ce qu'on peut en apprendre

| Expérience | Ce qu'on compare |
|---|---|
| Même scénario, profils différents | réserve engagée, attaques différées, frappes d'opportunité |
| Même scénario, doctrines inversées | suppression et patrouilles de zones défendues (OTAN) contre départs groupés et zones de sécurité (Russie) |
| Même scénario, difficultés différentes | délai entre la première vue d'un contact et la réaction (lignes « … nouveau(x) contact(s) pris en compte … »), coordination des paquets |
| Même réglage, graines différentes | dispersion des pertes : un scénario dont l'issue change du tout au tout d'une graine à l'autre est fragile |
| Renseignement initial modifié | orientation des premières frappes et du premier effort |

:::conseil
Pour une comparaison propre, ne changez qu'un réglage à la fois et gardez la même graine : à graine égale, toute différence de décision vient du réglage changé.
:::

## Délégation à l'IA en cours de simulation

Le menu **Commandement > Déléguer à l'IA** confie à un commandant IA des composantes (air, mer, terre) ou des nations alliées de votre camp. Vous choisissez sa **doctrine**, son **profil** et son **niveau** (par défaut OTAN, méthodique, vétéran) ; pour les changer, reprenez la main puis déléguez de nouveau. La délégation et la reprise sont des **ordres du journal** : une relecture les rejoue au même instant. Le commandant délégué ne commande que les unités confiées et ses propres missions ; il compte vos unités gardées comme **amies** (elles couvrent une zone, appuient un secteur, pèsent dans ses rapports de forces) sans jamais leur donner d'ordre.
