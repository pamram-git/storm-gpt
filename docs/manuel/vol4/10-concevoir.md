# 1. Concevoir un scénario

Ce volume s'adresse à celui qui écrit des scénarios : pour lui-même, pour préparer une étude, ou pour faire jouer à d'autres une situation qu'il a imaginée. Il décrit l'éditeur de scénario intégré à STORM et STORM Editor, l'éditeur dédié installé avec lui (chapitre 13), puis le fichier qu'ils produisent, table par table et clé par clé. Les volumes précédents expliquent ce que font les unités (volume 2) et comment pense l'IA adverse (volume 3) ; celui-ci explique comment mettre tout cela en scène.

Le volume se lit de deux façons. Le concepteur pressé ouvre l'éditeur, suit le tutoriel du chapitre 3 et revient au chapitre 2 quand un onglet lui résiste. Le concepteur méthodique lit ce chapitre, puis le chapitre 4 et les suivants, qui décrivent le fichier lui-même : tout ce que l'éditeur sait faire s'y retrouve, et beaucoup de réglages n'existent que là.

| Chapitre | Contenu |
|---|---|
| 1. Concevoir un scénario | ce qu'est un scénario, démarche de conception, conventions |
| 2. L'éditeur de scénario | référence écran par écran |
| 3. Tutoriel | un scénario complet, de la page blanche à la simulation |
| 4. Le fichier de scénario | structure générale, en-tête, règles de lecture |
| 5. Camps, unités, formations, bases | les forces et leur placement |
| 6. Missions | ordres permanents, plans de vol, ravitaillement, enchaînements |
| 7. Tables de comportement | tactiques et logistique aériennes, emploi des armes, immersion, mines et chenaux |
| 8. IA et doctrines | confier un camp à l'IA |
| 9. Événements et déclencheurs | les événements scriptés du scénario |
| 10. Objectifs, victoire et score | ce qui décide de l'issue |
| 11. Environnement | météo, espace, GNSS, géopolitique et cyber |
| 12. Contrôles et messages d'erreur | ce que dit le chargeur, bonnes pratiques |
| 13. STORM Editor | l'éditeur dédié : cadre, forces, missions et routes, événements, à la souris |
| Annexes | référence alphabétique des clés, scénario complet commenté, recettes |

## 1.1 Ce qu'est un scénario STORM

### 1.1.1 Un fichier texte

Un scénario STORM est un **fichier texte au format TOML** (extension `.toml`). Il décrit l'état du théâtre au début de la simulation et les ordres permanents de chaque camp : qui est où, avec quoi, sous quels ordres, contre quels objectifs, par quel temps, et quand la simulation s'arrête. Il ne contient aucune performance de matériel : un scénario cite les plateformes de la base de matériels par leur clé (`dbs:aircraft:su-35s`, `dbs:surface:orkan`…) et le moteur y lit vitesses, capteurs, armes et signatures.

Le même fichier est lu par l'éditeur, par l'écran d'accueil (qui en tire le résumé affiché à droite de la liste) et par le moteur au lancement de la simulation. L'éditeur l'enregistre ; vous pouvez aussi l'écrire ou le retoucher dans n'importe quel éditeur de texte, puis le rouvrir dans l'éditeur de STORM.

Un scénario contient, dans l'ordre où le moteur le construit :

1. un **en-tête** : nom, description, date et heure de début (UTC), graine du hasard ;
2. une **fin** facultative : heure de fin et conditions d'arrêt ;
3. la **météo** de fond du théâtre, ses zones et ses fronts ;
4. les **bases aériennes**, avec leurs stocks de munitions ;
5. les **itinéraires** nommés, que suivent patrouilles et convois ;
6. les **unités** et les **formations** des deux camps ;
7. les **batteries** de défense aérienne, les **champs de mines** et leurs **chenaux**, les magasins des porte-avions ;
8. les **postes de commandement** et les délais d'ordres ;
9. les **objectifs** de chaque camp et les **missions** données par le scénario ;
10. les **réglages par camp** : emploi des armes, tactiques et logistique aériennes, immersion des sous-marins ;
11. les **cibles planifiées** connues dès le départ ;
12. les camps confiés à l'**IA**, avec leur renseignement initial ;
13. l'**espace** (satellites, brouillage GNSS et satellitaire, règle des armes spatiales) ;
14. la **géopolitique** : échelle d'escalade, territoires, jauges, événements, équipes cyber.

Seul l'en-tête est obligatoire. Un fichier qui ne contient que `[scenario]` se charge : il donne un théâtre vide, sans unité ni objectif.

### 1.1.2 Ce que le scénario ne fixe pas

Plusieurs choses relèvent du joueur ou du logiciel, non du scénario :

| Réglage | Où il se décide | Effet sur le scénario |
|---|---|---|
| Performances des matériels | base de matériels | le scénario choisit les plateformes et leurs emports, jamais leurs performances |
| Doctrines OTAN et Russie | intégrées au logiciel (volume 3, chapitre 6) | le scénario choisit une doctrine, il ne la modifie pas |
| Domaine spatial | Options du joueur | le scénario peut l'éteindre (`[space] enabled = false`), pas l'imposer à un joueur qui l'a désactivé |
| Géopolitique | Options du joueur | la section `[geopolitics]` n'agit que si l'option est active |
| Délais d'ordres | scénario, puis Options du joueur | le joueur peut remplacer le réglage du scénario |
| Durée maximale | Options du joueur | ne s'applique qu'à un scénario sans aucune fin |

:::attention
Un scénario qui repose sur la géopolitique (renforts déclenchés par un événement, fin sur une jauge) se déroule autrement si le joueur a désactivé l'option : la section `[geopolitics]` est alors ignorée tout entière, renforts compris, qui sont présents dès le début. Dites-le dans la description du scénario.
:::

### 1.1.3 Le camp du joueur

Le joueur commande toujours le camp **bleu**. Le camp rouge est soit **scripté** (il exécute les ordres écrits dans le scénario : destinations, itinéraires, départs différés, missions ; sans ordre, une unité rouge reste sur place et se défend par ses réflexes), soit commandé par l'**IA**. On peut aussi confier le camp bleu à l'IA : la simulation se regarde alors en spectateur (volume 3, 8.9).

Un scénario de duel classique a donc la forme : bleu au joueur, rouge à l'IA. Un scénario d'entraînement peut garder un rouge scripté, plus prévisible. Un scénario d'étude confie les deux camps à l'IA.

## 1.2 La démarche de conception

Un bon scénario naît rarement d'une liste de matériels. Il naît d'une **question** : « une patrouille de F-16 peut-elle tenir le golfe de Gdańsk face à deux Su-35S venus de Kaliningrad ? », « que vaut un raid de drones de surface contre une flotte au mouillage, de nuit ? ». La démarche qui suit part de cette question et la conduit jusqu'à l'essai.

### 1.2.1 L'intention

Écrivez en deux ou trois phrases ce que le joueur doit vivre et décider. Ces phrases deviennent la **description** du scénario (affichée à l'accueil et au briefing) ; elles guident aussi chaque choix ultérieur. Une intention claire répond à trois questions :

- **Qui** le joueur commande-t-il, et contre qui ?
- **Que** doit-il obtenir, et qu'est-ce qui l'en empêche ?
- **Quel dilemme** doit-il trancher (risquer ses avions pour protéger un navire, engager tôt ou attendre des renforts, frapper un objectif défendu ou le contourner) ?

Un scénario sans dilemme se résume à une démonstration ; c'est parfois le but, mais il faut le savoir.

### 1.2.2 Le théâtre, la date et l'heure

Le théâtre fixe la géographie : distances, côtes, fonds marins, relief. La **date** et l'**heure** fixent la lumière (soleil et lune), la saison, la température de la mer et l'allure des sols. Une même situation se déroule très différemment à midi en juin et à 2 heures du matin en novembre : les capteurs optiques et infrarouges, la visibilité et l'emploi des hélicoptères en dépendent.

Quelques repères :

- l'heure du scénario est en **UTC** : sur la Baltique, ajoutez 1 h en hiver et 2 h en été pour l'heure locale de Pologne, 2 h toute l'année pour Kaliningrad ;
- une attaque à l'aube (environ une heure avant le lever du soleil) met les deux camps à égalité de lumière au moment du contact ;
- les distances commandent le rythme : un chasseur parcourt 100 km en 7 à 8 minutes, un navire en 3 à 4 heures, une colonne blindée en 2 à 3 heures sur route.

Les relevés de relief, routes et fonds marins dépendent des paquets géographiques installés ; sans eux, la carte n'a qu'un trait de côte grossier et les fonds sont estimés.

### 1.2.3 Les forces

Choisissez ensuite les forces de chaque camp, **en partant des missions** et non du catalogue : de quoi le camp a-t-il besoin pour remplir ses objectifs, et de quoi l'adversaire a-t-il besoin pour l'en empêcher ? Une force cohérente comprend ses appuis : des avions sans base n'ont nulle part où se poser ; une patrouille aérienne sans avion de guet voit tard ; une frappe sans escorte face à des chasseurs ennemis est retenue par une IA prudente (volume 3, 8.8).

Trois grands moyens de placer des forces existent :

| Moyen | Pour | Avantage |
|---|---|---|
| **Unité** (`[[unit]]`) | un avion, un navire, un véhicule, ou plusieurs identiques (`count`) | contrôle complet : emports, émissions, règles d'engagement, ordres |
| **Formation** (`[[formation]]`) | une compagnie, une batterie, un escadron, un groupe naval de la base | organisation réelle d'un coup, véhicules rangés derrière la tête |
| **Modèle de groupe** (éditeur) | un groupe que vous réutilisez d'un scénario à l'autre | se pose d'un clic dans tous vos scénarios |

Au sol, l'IA ne manœuvre que des **formations** : une unité terrestre isolée garde ses réflexes mais ne reçoit pas de mission terrestre de l'IA (volume 3, 8.2). Placez donc les forces terrestres d'un camp IA en formations.

### 1.2.4 Les objectifs

Les objectifs disent ce que chaque camp doit obtenir ; ils décident du score et du vainqueur (chapitre 10) et, pour un camp IA, de **tout son plan** : sans objectif dans la phase en cours, l'IA ne crée aucune mission. Sept types existent : tenir, prendre, interdire, détruire, neutraliser, protéger, durer. Donnez-en à chaque camp, avec des **valeurs** qui disent leur importance relative, et pensez aux **phases** si le scénario doit s'enchaîner (prendre un pont, puis exploiter au-delà).

Un objectif se juge sur l'état réel du monde : il doit donc être **atteignable** et **vérifiable**. « Tenir » une zone vide d'ennemis est acquis d'avance ; « détruire » des navires hors de portée de vos armes est perdu d'avance. L'essai de dix minutes et quelques simulations complètes le montrent vite.

### 1.2.5 Le commandement et l'IA

Décidez qui commande chaque camp, puis, pour un camp IA, sa **doctrine** (OTAN ou Russie), son **profil** (prudent, agressif, méthodique, opportuniste) et sa **difficulté** (recrue, vétéran, expert). Le volume 3 décrit l'effet de chaque réglage ; retenez ici que la difficulté règle la qualité des décisions, jamais les performances des unités, et que le profil prudent est le réglage par défaut.

Le **renseignement initial** (`[[ai.intel]]`) dit ce que l'IA croit savoir de l'ennemi avant le premier contact ; c'est le levier le plus fin pour orienter ses premières heures sans lui donner d'avantage.

### 1.2.6 L'équilibre

Un scénario équilibré n'est pas un scénario symétrique. L'équilibre naît de l'asymétrie : le camp le plus faible a le terrain, l'initiative, la surprise ou des objectifs plus modestes. Les leviers, du plus doux au plus brutal :

1. la valeur et l'ordre des objectifs (où porte l'effort de chacun) ;
2. la date et l'heure (la nuit avantage celui qui voit dans le noir) ;
3. le renseignement initial de l'IA ;
4. les règles d'engagement et le niveau d'escalade de départ ;
5. les délais d'ordres et les postes de commandement ;
6. le profil et la difficulté de l'IA ;
7. la composition des forces.

Ne compensez pas une difficulté basse par des moyens supplémentaires : une IA recrue dotée du double de forces ne joue pas comme une IA expert (volume 3, 8.8.2).

### 1.2.7 L'essai

Aucun scénario n'est juste du premier coup. L'éditeur offre trois niveaux d'essai, du plus rapide au plus complet :

1. les **contrôles en direct**, qui relisent le scénario à chaque modification et signalent les incohérences (2.12) ;
2. le **test de 10 minutes**, qui joue à part les premières minutes avec plusieurs graines et montre pertes, tirs, unités immobiles et trajets (2.14) ;
3. la **simulation complète**, lancée depuis l'onglet Fichier, de préférence plusieurs fois avec des graines différentes.

Une issue qui change du tout au tout d'une graine à l'autre signale un scénario fragile : un seul tir heureux décide de tout. Renforcez alors la redondance (deux patrouilles plutôt qu'une) ou étalez les objectifs.

## 1.3 Éditeur ou fichier ?

L'éditeur couvre l'essentiel : en-tête, météo et fronts, espace, fin, unités et formations, bases et stocks, itinéraires, champs de mines, zones de brouillage, objectifs, missions et leurs liens, groupes de coordination, commandement des camps, délais d'ordres, logistique aérienne des camps. Il vérifie, mesure et teste.

D'autres réglages ne s'écrivent que dans le fichier. L'éditeur les **conserve** quand il ouvre puis réenregistre un fichier (il ne perd que les commentaires) :

| Réglage | Table ou clé | Chapitre |
|---|---|---|
| Renseignement initial de l'IA | `[[ai.intel]]` | 8 |
| Batteries de défense aérienne | `[[battery]]` | 5 |
| Poste de commandement, réflexes d'un camp | `[[command]]` : `post`, `reflexes` | 5 |
| Cibles planifiées | `[[planned_target]]` | 5 |
| Plateformes visées par un objectif « détruire » | `[[objective]]` : `platforms` | 10 |
| Points de route d'une mission aérienne | `[[mission.waypoints]]` | 6 |
| Relève par la base, mission par mission | `[[mission]]` : `relief_pool` | 6 |
| Aéronef embarqué, magasin d'un porte-avions | `[[unit]]` : `ship`, `stock` | 5 |
| Orientation d'une unité, nation d'une unité unique | `[[unit]]` : `heading`, `nation` | 5 |
| Remplacement de véhicules, nation, émissions d'une formation | `[[formation]]` : `replace`, `nation`, `emcon` | 5 |
| Options d'un champ de mines, chenaux | `ship_count`, `moored_depth_m`, `own_risk`, `[[mine_channel]]` | 7 |
| Emploi des armes, tactiques aériennes, immersion | `[[weapon_doctrine]]`, `[[air_tactics]]`, `[[sub_reflex]]` | 7 |
| Économie des munitions, règles de jeu aériennes | `[[ammo_economy]]`, `[[air_tactics]]` : `radar_battery`, `plan_first` | 7 |
| Zones d'engagement | `[[roe_zone]]` | 7 |
| Évolution de la météo dans le temps | étapes au-delà de la première, `cloud_top_m`, `cell_km` | 11 |
| Satellites ajoutés ou retirés, point de référence, armes spatiales | `[space]` : `side`, `area`, `roe` | 11 |
| Géopolitique, événements, cyber | `[geopolitics]` | 9, 11 |
| Événements du scénario : déclencheur, conditions, actions | `[[event]]` | 9 |

La méthode la plus sûre combine les deux : construisez le scénario dans l'éditeur, enregistrez, ajoutez dans le fichier ce que l'éditeur ne règle pas, puis rouvrez-le dans l'éditeur pour vérifier et tester.

:::attention
L'éditeur réécrit le fichier entier à chaque enregistrement : **les commentaires** (lignes commençant par `#`) écrits à la main **sont perdus**, et l'ordre des tables est celui de l'éditeur. Gardez une copie commentée de vos fichiers écrits à la main, ou n'y touchez plus qu'au texte.
:::

## 1.4 Conventions de ce volume

### 1.4.1 Unités du fichier

Le fichier parle la langue d'un ordre d'opérations, et le chargeur convertit tout en unités SI pour le moteur :

| Grandeur | Unité dans le fichier | Exemple de clé |
|---|---|---|
| Position | degrés décimaux, latitude puis longitude | `lat = 54.53`, `goto = [54.65, 19.17]` |
| Direction | degrés, de 0 à 360, comptés depuis le nord vers l'est | `heading`, `wind_from`, `drift_to` |
| Altitude, immersion, hauteur | mètres | `alt_m`, `depth_m`, `cloud_base_m`, `elevation_m` ; `alt` dans une mission |
| Distance, rayon | kilomètres | `radius_km`, `visibility_km`, `error_km` |
| Largeur d'un chenal | mètres | `width_m` |
| Vitesse | nœuds | `speed_kt`, `wind_kt`, `drift_kt` |
| Délai, heure relative | minutes depuis le début | `delay_min`, `until_min`, `tot_min`, `at_min` |
| Durée longue | heures | `hours`, `quiet_hours`, `at_h`, `delay_h` |
| Heure absolue | UTC, `AAAA-MM-JJTHH:MM:SSZ` | `start`, `at` |
| Température | degrés Celsius | `temperature_c` |
| Précipitations | millimètres par heure | `precip_mm_h` |
| Fraction | 0 à 1 | `cloud_cover`, `showers` |
| Pourcentage | 0 à 100 | `attrition_pct`, `range_pct` |

Dans les tableaux de référence, la colonne « Unité » donne l'unité du fichier.

:::attention
Deux exceptions à l'ordre latitude puis longitude : les polygones de territoire de la géopolitique (`[[geopolitics.side]] polygon`) s'écrivent **[longitude, latitude]**, et la boîte `[geopolitics] area` s'écrit **[ouest, sud, est, nord]**. Toutes les autres positions du fichier sont des couples [latitude, longitude].
:::

### 1.4.2 Valeurs en français ou en anglais

Les valeurs des listes fermées (types d'objectif et de mission, doctrine, profil, camp…) s'écrivent le plus souvent indifféremment en français ou en anglais : `kind = "tenir"` ou `kind = "hold"`, `doctrine = "russie"` ou `"russia"`. L'éditeur écrit les valeurs françaises. Les tableaux de ce volume donnent toutes les formes admises ; quand une forme manque (par exemple `rouge` pour le camp d'une unité), c'est que le chargeur ne l'accepte pas.

### 1.4.3 Noms

Les noms (unités, bases, itinéraires, missions, objectifs) sont libres et servent de **références** : une mission cite ses unités par leur nom, une unité cite sa base et son itinéraire par leur nom. Les références sont **exactes**, majuscules, accents et espaces compris. Une unité de `count = 3` nommée « Sokol » donne trois unités « Sokol 1 », « Sokol 2 », « Sokol 3 » : c'est sous ces noms qu'on les cite ailleurs.

### 1.4.4 Les fiches

Chaque table du fichier est résumée par une fiche :

:::fiche Exemple de fiche
**Rôle** : ce que fait la table.
**Clés obligatoires** : celles sans lesquelles le chargeur refuse la table.
**Clés facultatives** : les autres.
**Défauts** : les valeurs prises quand une clé facultative manque.
**Contrôles** : ce que le chargeur vérifie, avec ses messages.
**Voir aussi** : les chapitres liés.
:::

Les messages du chargeur sont cités tels qu'il les écrit, en anglais. Ceux de l'éditeur sont cités dans la langue de l'interface.

## 1.5 Où vivent les scénarios

L'éditeur enregistre les scénarios dans le **dossier des scénarios**, `Documents\STORM\scenarios` sous Windows (la variable d'environnement `STORM_SCENARIOS` en désigne un autre). L'onglet Fichier de l'éditeur rappelle son chemin. L'accueil liste ces fichiers sous les scénarios intégrés ; l'éditeur ne sait ouvrir un fichier que s'il se trouve dans ce dossier.

Les **scénarios intégrés** sont fournis avec STORM ; ils ne se modifient pas. « Modifier une copie », à l'accueil, ou « Partir d'un scénario… », dans l'éditeur, en ouvre une copie (un fichier dont le nom se termine par `-copie.toml`), que vous enregistrez dans votre dossier. Les scénarios intégrés sont commentés et montrent la plupart des possibilités : l'annexe B en commente un en détail.

**Traduction.** Un scénario peut être accompagné d'un fichier de traductions de même nom, placé dans un sous-dossier `i18n` du dossier des scénarios (`scenarios\i18n\mon-scenario.toml`). Chaque section porte le code d'une langue ; chaque ligne associe un texte du scénario (nom, description, nom d'unité, de mission ou d'objectif) à sa traduction :

```
[en]
"Tutoriel — Golfe de Gdańsk" = "Tutorial — Gulf of Gdańsk"
"Protéger l'Orkan" = "Protect the Orkan"
```

Les textes absents du fichier s'affichent tels qu'ils sont écrits dans le scénario.
