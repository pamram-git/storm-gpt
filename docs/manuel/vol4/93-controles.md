# 12. Contrôles, messages d'erreur et bonnes pratiques

Un scénario passe par plusieurs contrôles avant d'être joué : la lecture du fichier, la construction du monde par le chargeur, les contrôles en direct de l'éditeur et le test de dix minutes. Ce chapitre explique ce que chacun vérifie, comment lire les messages, ce qui n'est vérifié par personne, et rassemble les bonnes pratiques de conception.

## 12.1 Les étapes du contrôle

| Étape | Quand | Ce qu'elle vérifie | Où lire le résultat |
|---|---|---|---|
| Lecture | ouverture dans l'éditeur, résumé de l'accueil, lancement | syntaxe TOML, clés connues, clés obligatoires, types | message `scenario: …` |
| Construction | Vérifier, contrôle en direct, test, lancement | références, valeurs admises, bornes, cohérence avec la base de matériels | message du chargeur |
| Contrôles de l'éditeur | à chaque modification | incohérences et oublis (unité sans plateforme, mission sans unité…) | pastille et liste de l'en-tête (2.12) |
| Test de dix minutes | à la demande | comportement réel : pertes, tirs, unités immobiles, écrasements | cadre du test (2.14) |

La construction s'arrête à la **première erreur** : corrigez-la, puis relancez la vérification pour voir la suivante. L'ordre de construction est celui du paragraphe 1.1.1 : en-tête et fin, météo, itinéraires, formations, unités, batteries, bases et stocks, champs de mines, chenaux, magasins, commandement, objectifs, missions et leurs liens, groupes de coordination, réglages par camp, cibles planifiées, IA, espace, géopolitique.

:::attention
La vérification de l'éditeur et ses contrôles en direct construisent le scénario **avec l'espace et la géopolitique**, quelles que soient vos options : les erreurs de `[space]` et de `[geopolitics]` s'y affichent. Une section coupée par `enabled = false` n'est pas lue. Le test de dix minutes active la géopolitique, et l'espace seulement si `[space] enabled = true`. Le joueur qui a coupé l'espace ou la géopolitique dans ses options joue le scénario sans ces sections.
:::

## 12.2 Lire un message du chargeur

Les messages du chargeur sont en anglais. Ils suivent presque tous la même forme : **l'élément en cause, son nom, deux-points, le problème**, et souvent, entre parenthèses, les valeurs admises.

```
mission Escorte frappe: lead must name an earlier mission
unit Sokol: no base "Chkalovks"
weapon_doctrine: range_pct 20 (30 to 100)
ai: unknown profile "agresif" (agressif, prudent, methodique, opportuniste)
```

Le nom cité est celui de la ligne du fichier (`unit Sokol`), non le nom numéroté d'une unité de groupe. Les valeurs fautives sont entre guillemets droits, ce qui révèle les espaces parasites (`"Sokol "`).

### 12.2.1 Les erreurs de lecture

Les erreurs de lecture commencent par `scenario:` ; le texte qui suit vient du lecteur TOML et indique la ligne et la colonne en cause. Les plus fréquentes :

| Erreur | Cause habituelle |
|---|---|
| clé inconnue (*unknown field*), suivie des clés attendues | faute de frappe dans un nom de clé, ou clé placée dans la mauvaise table (une clé de `[[unit]]` écrite après un `[[base]]`) |
| clé manquante (*missing field*) | clé obligatoire oubliée : `start` de l'en-tête, `side` d'une mission, `step` d'une zone météo |
| type inattendu (*invalid type*) | guillemets autour d'un nombre (`count = "2"`), nombre décimal pour une clé entière (`count = 2.0`), nombre sans crochets pour une position (`goto = 55.5`) |
| table définie deux fois | deux `[scenario]`, deux `[end]` ou deux `[weather]` |
| syntaxe | guillemet non fermé, virgule manquante dans une liste, accolade d'une table en ligne coupée sur deux lignes |

:::conseil
Une table en ligne (`zone = { … }`) doit tenir sur **une seule ligne**. Pour une zone en polygone longue, préférez la sous-table `[objective.zone]` ou `[mission.zone]`, où la liste `polygon` peut s'étaler sur plusieurs lignes.
:::

### 12.2.2 Où trouver chaque message

Chaque fiche des chapitres 5 à 11 se termine par la liste de ses messages :

| Famille de messages | Commence par | Section |
|---|---|---|
| Heure illisible | `bad UTC time` | 4.4, 10.6 |
| Unités | `unit …:` ou le nom de la plateforme | 5.2.8 |
| Formations | `formation …:` | 5.3.5 |
| Bases et itinéraires | `base …:`, `route …:` | 5.5, 5.6 |
| Batteries, commandement, cibles planifiées | `battery …:`, `command:`, `planned_target:` | 5.7 à 5.9 |
| Missions, points de route | `mission …:` | 6.9 |
| Groupes de coordination | `coord_group …:` | 6.7.2 |
| Emploi des armes, tactiques, immersion, logistique | `weapon_doctrine:`, `air_tactics:`, `sub_reflex:`, `air_logistics:` | 7.1 à 7.4 |
| Champs de mines, chenaux | `minefield … (…):`, `mine_channel … (…):` | 7.5, 7.6 |
| Zones d'engagement, réserve de feu, économie des munitions | `roe_zone:`, `roe_zone …:`, `fire_reserve:`, `ammo_economy:` | 7.7 à 7.9 |
| IA | `ai:`, `ai intel:` | 8.1, 8.2 |
| Événements de la géopolitique | `geopolitics: event …:` | 9.4 |
| Événements du scénario | `event …:` | 9.5.4 |
| Objectifs, fin | `objective …:`, `end:` | 10.6 |
| Météo | `precip`, `weather zone …:`, `weather front …:` | 11.1 |
| Espace, brouillage | `space:` | 11.2.5 |
| Géopolitique | `geopolitics:` | 11.4.4 |

## 12.3 Les avertissements

Certaines incohérences ne font pas échouer le chargement : le chargeur corrige et prévient. L'éditeur les affiche sous Vérifier ; en simulation, elles vont au journal de diagnostic.

| Avertissement | Correction appliquée |
|---|---|
| « Formation {nom} : le pays {pays} n'emploie pas {plateforme} (pays : {liste}) ; ses exemplaires prennent le pays le plus représenté du camp. » | les véhicules concernés prennent la nation la plus représentée du camp (5.3.4) |

L'éditeur ajoute, sous Vérifier, la liste des aéronefs sans base de rattachement : « Aéronefs sans base de rattachement, qui ne pourront pas rentrer faute de carburant : {liste}. Donnez-leur une base. » Ce n'est pas une erreur (un drone ou un avion qui ne doit pas rentrer peut s'en passer), mais c'est presque toujours un oubli.

## 12.4 Ce que personne ne vérifie

Le chargeur refuse beaucoup d'erreurs, mais en laisse passer d'autres, qui donnent un scénario valide mais faux. Les voici, avec le moyen de les repérer.

| Situation | Effet | Comment la repérer |
|---|---|---|
| `delay_min` négatif | compté comme 0 | — |
| groupe de coordination sans mission | aucun effet | contrôles de l'éditeur |

Le chargeur **refuse** : zone de rayon nul ou polygone de moins de trois points ; objectif de valeur négative ou de phase 0 ; `drift_to` sans `drift_kt` (ou l'inverse) ; `loadout` avec `stores` ; `patrol` avec `goto` ; points de route ou logistique aérienne sur un ravitaillement, logistique aérienne sur une mission navale ou terrestre ; deux unités, formations ou missions de même nom ; deux `[[ai]]` pour un camp ; plusieurs `delays` ou deux postes de commandement pour un camp ; deux lignes `[[weapon_doctrine]]`, `[[air_tactics]]`, `[[sub_reflex]]`, `[[air_logistics]]` ou `[[ammo_economy]]` de même clé ; code de pays inconnu dans `remove` ; plus de 10 équipes `cyber`. Il **signale** au chargement, sans refuser : un `delay_min` d'unité sans ordre de départ, un `min_launch` supérieur au nombre d'avions affectés, des renforts de géopolitique quand l'option est coupée. Un objectif « interdire » sans `domains` interdit tous les milieux ; « tenir » et « interdire » comptent pour les phases et pour la fin sur objectifs tranchés après une heure tenue (10.3, 10.4).

## 12.5 Bonnes pratiques

### 12.5.1 Construire

- **Partez d'un modèle.** Un scénario intégré proche de votre idée, ouvert en copie, montre une structure qui fonctionne. Videz-le, gardez la charpente.
- **Commencez petit.** Une dizaine d'unités, un objectif par camp, une fin. Testez, puis étoffez. Un scénario qui ne fonctionne pas avec dix unités ne fonctionnera pas avec mille.
- **Bases d'abord.** Écrivez les bases, les itinéraires et les missions de ravitaillement avant les unités qui les citent, et les navires porteurs avant leurs aéronefs.
- **Formations pour le sol.** Les forces terrestres d'un camp IA en formations, placées selon leur rôle : dans la zone d'un objectif « tenir » pour défendre, à l'écart pour attaquer (volume 3, 8.2).
- **Clés plutôt que noms.** Citez les plateformes, armes et formations par leur clé `dbs:` : elle ne change pas quand un nom est corrigé dans la base.

### 12.5.2 Nommer

- Donnez des **noms parlants et uniques** : indicatif pour les avions (« Sokol », « Jastrząb »), nom de baptême pour les navires, désignation pour les sites (« PC de la flotte », « Batterie S-400 »).
- Évitez de terminer un nom par un nombre (« Patrouille 2 ») si l'unité a `count` supérieur à 1 : ses membres s'appelleraient « Patrouille 2 1 », « Patrouille 2 2 ».
- Nommez les missions et les objectifs comme on les lirait au briefing : « Frappe PC », « Protéger les navires de débarquement ».

### 12.5.3 Écrire le fichier à la main

- Gardez un **fichier source commenté** pour vos scénarios écrits à la main, et une copie avant chaque passage dans l'éditeur, qui efface les commentaires.
- Groupez le fichier par camp, puis par milieu, avec une ligne de commentaire en tête de chaque bloc, comme les scénarios intégrés.
- Écrivez `blue` et `red`, jamais `bleu` et `rouge` : c'est accepté partout.
- Après une modification à la main, **rouvrez** le scénario dans l'éditeur : il vérifie et dessine tout.

### 12.5.4 Tester

- Lancez le **test de dix minutes** après chaque étape importante, avec cinq tirages au moins. Une unité « qui n'a pas bougé » signale une destination inaccessible (un navire envoyé à terre, un véhicule envoyé en mer).
- Cochez **L'IA joue mon camp** pour voir comment se comporte votre camp sans vous, et si l'adversaire a de quoi faire.
- Jouez ensuite **la simulation complète** au moins deux fois avec des graines différentes. Une issue qui change du tout au tout d'une graine à l'autre signale un scénario fragile.
- Si le scénario contient `[space]` ou `[geopolitics]`, lancez-le avec les options correspondantes actives.

### 12.5.5 Décrire

- La **description** (deux ou trois phrases) dit la situation, l'enjeu et l'adversaire. Elle s'affiche à l'accueil et au briefing.
- Dites ce que le scénario suppose : options nécessaires (espace, géopolitique), durée, difficulté.
- Si vous partagez le scénario avec des joueurs d'une autre langue, ajoutez un fichier de traductions dans `scenarios\i18n` (1.5).

## 12.6 Dépannage

| Symptôme | Cause probable | Remède |
|---|---|---|
| À l'accueil, le scénario n'affiche qu'un message d'erreur | erreur de lecture : le résumé ne se construit pas | lire le message `scenario:` affiché, corriger le fichier |
| Le scénario n'apparaît pas à l'accueil | fichier hors du dossier des scénarios, ou sans extension `.toml` | le déplacer dans le dossier des scénarios (1.5) |
| Les avions commencent en vol au lieu de partir de leur base | ils ont une position (`lat`, `lon`) en plus de leur base | retirer `lat` et `lon` (3.8) |
| Les avions ne décollent pas | ni ordre ni mission ; mission en attente d'un enchaînement ; seuil de départ inaccessible | donner une patrouille, une destination ou une mission ; vérifier les liens et `min_launch` |
| Un navire reste immobile | destination à terre, ou derrière une côte ; aucun ordre | test de dix minutes ; déplacer la destination |
| L'IA ne fait rien | aucun objectif dans sa phase en cours | donner des objectifs (volume 3, 8.3) |
| Une seconde vague part dès le début | délai mis sur une unité sans ordre ; renfort de géopolitique avec l'option désactivée | ajouter un ordre de départ ; mission différée ou renfort par `[[event]]` (9.5, 9.6) |
| La simulation ne finit jamais avant la limite des Options | aucune fin, ou fin sur objectifs avec des objectifs « tenir » ou « interdire » | ajouter `hours` ou `at` |
| Le verdict est toujours nul | objectifs absents ou de valeurs trop faibles d'un côté | équilibrer les valeurs (10.5) |
| Un champ de mines compte moins de mines que demandé | peu d'eau au bon fond dans le cercle | agrandir le rayon, déplacer le centre |
| Une erreur apparaît au lancement mais pas sous Vérifier | erreur dans `[space]` ou `[geopolitics]` | test de dix minutes, ou relire ces sections (11.2.5, 11.4.4) |
