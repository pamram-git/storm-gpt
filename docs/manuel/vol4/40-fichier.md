# 4. Le fichier de scénario

Ce chapitre ouvre la partie de référence du volume. Il présente le format TOML tel que STORM le lit, la liste des tables d'un scénario, les règles communes à toutes, puis l'en-tête. Les chapitres 5 à 11 décrivent les tables une à une ; l'annexe A les reprend toutes par ordre alphabétique.

## 4.1 Le format TOML en bref

TOML est un format de configuration lisible, fait de paires `clé = valeur` regroupées en tables. Ce qu'il faut en savoir pour écrire un scénario tient en quelques règles.

### 4.1.1 Tables et tableaux de tables

Une **table** s'ouvre par son nom entre crochets simples ; elle n'apparaît qu'une fois :

```toml
[scenario]
name = "Raid sur Sébastopol"
start = "2027-03-10T00:30:00Z"
```

Un **tableau de tables** s'ouvre par son nom entre crochets doubles ; chaque occurrence ajoute un élément. C'est la forme des unités, des bases, des missions, des objectifs :

```toml
# (extrait)
[[base]]
name = "Saky"
lat = 45.093
lon = 33.596

[[base]]
name = "Belbek"
lat = 44.688
lon = 33.576
```

Une **sous-table** se rattache au dernier élément de la table parente par un nom pointé : `[[ai.intel]]` ajoute un renseignement au dernier `[[ai]]` écrit au-dessus, `[[weather.zone.step]]` une étape à la dernière zone météo, `[objective.zone]` la zone du dernier objectif.

```toml
[[ai]]
side = "red"
doctrine = "russie"

[[ai.intel]]
lat = 44.60
lon = 32.40
domain = "surface"
count = 4
```

Une table courte s'écrit aussi **en ligne**, entre accolades, sur une seule ligne : c'est l'usage pour les zones et les emports.

```toml
# (extrait)
zone = { lat = 54.70, lon = 19.60, radius_km = 25 }
stores = [{ weapon = "dbs:munition:r-77-1", count = 4 }, { weapon = "dbs:munition:r-73", count = 2 }]
```

Les deux écritures sont équivalentes : `zone = { lat = 54.7, lon = 19.6, radius_km = 25 }` sous un `[[objective]]` vaut une sous-table `[objective.zone]` avec les mêmes clés.

### 4.1.2 Valeurs

| Type | Écriture | Exemple |
|---|---|---|
| Chaîne | entre guillemets droits | `name = "Sokol"` |
| Entier | sans point décimal | `count = 4`, `seed = 20270310` |
| Nombre décimal | avec ou sans point | `lat = 54.766`, `speed_kt = 14` |
| Booléen | `true` ou `false`, sans guillemets | `repeat = true` |
| Liste | entre crochets, éléments séparés par des virgules | `units = ["Fencer 1", "Fencer 2"]` |
| Couple de coordonnées | liste de deux nombres | `goto = [55.5, 18.0]` |
| Liste de points | liste de couples | `points = [[55.3, 19.6], [55.6, 20.4]]` |

Une clé qui attend un nombre décimal accepte un entier (`wind_kt = 10`). L'inverse est faux : une clé entière refuse `2.0`. Les clés entières sont `seed`, `count`, `phase`, `flight_size`, `min_launch`, `rounds`, `range_pct`, `ship_count` et les nombres d'équipes de `cyber` ; les six dernières n'acceptent que des valeurs de 0 à 255.

### 4.1.3 Commentaires et encodage

Tout ce qui suit `#` sur une ligne est un commentaire. Le fichier est en UTF-8 : accents, cyrillique transcrit et lettres polonaises (« Jastrząb », « Łask ») s'écrivent tels quels dans les chaînes.

## 4.2 Les tables d'un scénario

Un scénario compte au plus vingt-sept tables de premier niveau. Six sont des tables simples, les autres des tableaux de tables :

| Table | Forme | Rôle | Chapitre |
|---|---|---|---|
| `[scenario]` | simple, **obligatoire** | en-tête | 4.4 |
| `[briefing]` | simple, avec `[briefing.blue]` et `[briefing.red]` | briefing de chaque camp, en français et en anglais | 4.4.1 |
| `[end]` | simple | fin du scénario | 10.4 |
| `[weather]` | simple, avec `[[weather.zone]]` et `[[weather.front]]` | météo | 11.1 |
| `[[base]]` | tableau | bases aériennes et leurs stocks | 5.5 |
| `[[route]]` | tableau | itinéraires nommés | 5.6 |
| `[[unit]]` | tableau | unités | 5.2 |
| `[[formation]]` | tableau | formations de la base de matériels | 5.3 |
| `[[battery]]` | tableau | batteries de défense aérienne | 5.7 |
| `[[command]]` | tableau | postes de commandement, délais d'ordres, réflexes | 5.8 |
| `[[ai]]` | tableau, avec `[[ai.intel]]` | camps confiés à l'IA | 8.1 |
| `[[objective]]` | tableau | objectifs | 10.2 |
| `[[mission]]` | tableau, avec `[[mission.waypoints]]` | missions du scénario | 6 |
| `[[coord_group]]` | tableau | heures sur l'objectif des groupes de coordination | 6.7 |
| `[[planned_target]]` | tableau | cibles planifiées | 5.9 |
| `[[minefield]]` | tableau | champs de mines | 7.5 |
| `[[mine_channel]]` | tableau | chenaux à travers les champs | 7.6 |
| `[space]` | simple, avec ses sous-tables | espace, brouillage, armes spatiales | 11.2 |
| `[geopolitics]` | simple, avec ses sous-tables | escalade, territoires, événements, cyber | 9, 11.4 |
| `[[weapon_doctrine]]` | tableau | emploi des armes | 7.1 |
| `[[air_tactics]]` | tableau | tactiques aériennes | 7.2 |
| `[[air_logistics]]` | tableau | logistique aérienne des camps | 7.3 |
| `[[sub_reflex]]` | tableau | immersion automatique des sous-marins | 7.4 |
| `[[roe_zone]]` | tableau | zones d'engagement | 7.7 |
| `[[fire_reserve]]` | tableau | réserve de feu | 7.8 |
| `[[ammo_economy]]` | tableau | économie des munitions | 7.9 |
| `[[event]]` | tableau | événements du scénario | 9.5 |

L'ordre des tables dans le fichier est libre, à deux exceptions près, qui tiennent à l'ordre de lecture :

- un aéronef embarqué (`ship` dans `[[unit]]`) doit citer un navire **écrit avant lui** dans le fichier ;
- une escorte (`lead` dans `[[mission]]`) doit citer une mission **écrite avant elle**.

Pour la lisibilité, les scénarios intégrés suivent l'ordre : en-tête, fin, espace, météo, bases, itinéraires, commandement, IA, objectifs, unités et formations par camp, batteries, cibles planifiées, missions, champs de mines, géopolitique.

## 4.3 Règles communes

### 4.3.1 Toute clé inconnue est refusée

Le chargeur refuse toute clé qu'il ne connaît pas, dans toutes les tables. Une faute de frappe (`lattitude`, `speed_kts`, `radius`) ne passe donc jamais inaperçue : le chargement échoue avec un message qui commence par `scenario:` et nomme la clé inconnue avec la liste des clés attendues. C'est une protection : un réglage mal orthographié ne serait sinon jamais appliqué.

### 4.3.2 Les clés obligatoires

Une clé obligatoire absente fait échouer la lecture du fichier, avec un message `scenario:` qui nomme la clé manquante. Chaque fiche des chapitres suivants les liste. Au minimum : `name` et `start` de l'en-tête ; `name`, `platform` et `side` d'une unité ; `side`, `name` et `kind` d'une mission ou d'un objectif.

### 4.3.3 Les camps

Les deux camps s'appellent `blue` et `red`. **Toutes** les clés de camp (`side` de chaque table, `known_by`, `[end] objectives`, les noms de camp de `[space] roe` et de `[geopolitics] cyber`) acceptent aussi `bleu` et `rouge`.

Écrivez de préférence `blue` et `red` : c'est ce qu'écrit l'éditeur.

Point 26.33 : le `side` d'une table `[[unit]]` ou `[[formation]]` peut aussi valoir `neutral` (forme préférée) ou `neutre` : un camp neutre et passif (voir le volume 1, 7.4 bis). Partout ailleurs (IA, missions, objectifs, doctrine…), un camp neutre est refusé avec un message explicite, et une unité placée dans une mission d'un autre camp aussi.

### 4.3.4 Les références par nom

Une table en cite souvent une autre par son nom : une unité cite sa base (`base`) et son itinéraire (`patrol`, `route`) ; une mission cite ses unités (`units`), une autre mission (`lead`, `after`, `cancel_with`) et des bases (`from`, `to`) ; une batterie cite ses membres ; un poste de commandement, une cible planifiée, un objectif « protéger », un réglage par unité citent des unités. Les références sont exactes, à la lettre près. Une unité de `count` supérieur à 1 se cite par ses noms numérotés : « Sokol 1 », « Sokol 2 ».

Une référence introuvable fait échouer le chargement, avec un message qui nomme l'élément fautif et le nom cherché : `mission Frappe PC: no unit named "Fencer 3"`.

Les noms sont uniques : deux lignes `[[unit]]`, une unité et une formation, ou deux missions du même nom sont refusées, de même qu'un nom d'unité qui reprend celui d'un membre de groupe (« Sokol 2 » à côté d'un groupe « Sokol » de deux) ou d'un véhicule de formation.

### 4.3.5 Les clés de la base de matériels

Plateformes, armes, formations et systèmes de satellites se citent par leur **clé** dans la base de matériels :

| Famille | Forme de la clé | Exemple |
|---|---|---|
| Aéronef | `dbs:aircraft:…` | `dbs:aircraft:su-35s` |
| Navire de surface | `dbs:surface:…` | `dbs:surface:admiral-grigorovich` |
| Sous-marin | `dbs:subsurface:…` | `dbs:subsurface:suffren` |
| Véhicule et système terrestre | `dbs:ground:…` | `dbs:ground:s-400-tel` |
| Installation | `dbs:facility:…` | `dbs:facility:command-bunker` |
| Munition | `dbs:munition:…` | `dbs:munition:aim-120c` |
| Formation | `dbs:formation:…` | `dbs:formation:pl-leopard-2pl-company` |
| Système de satellites | `dbs:satellite:…` | `dbs:satellite:cso` |

Le catalogue et les champs de recherche de l'éditeur affichent la clé de chaque matériel ; la fenêtre de fiche de la base (recherche plein texte) la donne aussi. Une plateforme peut aussi se citer par son nom exact dans la base, mais la clé est plus sûre : elle ne change pas quand un nom est corrigé.

### 4.3.6 Orthographes admises et formes préférées

Quelques clés ont deux orthographes ; le chargeur lit les deux, sans jamais changer le sens d'un fichier existant.

| Sujet | Forme préférée | Aussi admis |
|---|---|---|
| Camps | `blue`, `red` | `bleu`, `rouge` |
| Milieux (`domains`, `domain`, `attrition_domains`) | `air`, `surface`, `subsurface`, `land` | `sous-marin`, `terre`, `sol` |
| Altitude d'une mission | `alt_m` (comme partout ailleurs) | `alt` (ce qu'écrit l'éditeur) ; pas les deux à la fois |
| Cadre de la géopolitique | `bounds = { south, west, north, east }` | `area = [ouest, sud, est, nord]` ; pas les deux à la fois |
| Territoires ajoutés à un camp | `territory = [[[lat, lon], …]]` | `polygon = [[[lon, lat], …]]` (ordre inverse, conservé tel quel) |

**Ordre des coordonnées.** Tout point du fichier s'écrit [latitude, longitude], sauf les deux clés anciennes de la géopolitique : `polygon` ([longitude, latitude]) et `area` ([ouest, sud, est, nord]). Elles gardent leur sens ; leurs remplaçantes `territory` et `bounds` suivent la règle commune. Un point hors du globe (latitude au-delà de 90°) est refusé avec un message qui rappelle l'ordre attendu.

## 4.4 L'en-tête : `[scenario]`

:::fiche [scenario]
**Rôle** : nom, description, heure de début et graine du scénario.
**Clés obligatoires** : `name`, `start`.
**Clés facultatives** : `seed`, `description`.
**Défauts** : `seed = 0` ; `description` vide.
**Contrôles** : `start` doit être une heure UTC lisible, sinon `bad UTC time "…" (expected YYYY-MM-DDTHH:MM:SSZ)`.
**Voir aussi** : 2.4.1 (onglet Général), 10.4 (fin), 1.5 (traduction du nom et de la description).
:::

| Clé | Type | Rôle |
|---|---|---|
| `name` | chaîne | nom affiché à l'accueil, au briefing et dans le bandeau |
| `start` | chaîne, heure UTC | début de l'horloge simulée |
| `seed` | entier positif | graine des tirages aléatoires |
| `description` | chaîne | situation en deux ou trois phrases |

**L'heure de début** s'écrit `AAAA-MM-JJTHH:MM:SSZ`, en temps universel : `start = "2027-09-15T05:00:00Z"`. Les secondes sont facultatives (`2027-09-15T05:00Z` est lu), le `Z` final aussi, mais le `T` entre la date et l'heure est obligatoire. Tout le scénario se date à partir de cette heure : délais en minutes, heures sur l'objectif, étapes météo, événements en heures, fin en heures.

**La graine** fixe tous les tirages du moteur : détections, coups au but, dispersion des mines, positions des satellites sans élément orbital public. Deux simulations de même graine, menées avec les mêmes ordres, se déroulent à l'identique ; c'est ce qui permet de comparer deux réglages à graine égale. Les scénarios intégrés prennent souvent la date comme graine (`seed = 20270310`). L'éditeur met 1 quand le champ est vide, l'assistant tire une graine au hasard. La clé `seed` n'est qu'une valeur par défaut : le joueur peut la remplacer au lancement (champ **Graine** de l'écran d'accueil) ou en ligne de commande (`storm scenario <base> <scénario> --seed <n>`), et la graine effective s'affiche dans le briefing et le débriefing.

```toml
[scenario]
name = "Crise sur la Baltique"
description = "Septembre 2027 : crise à la frontière de Kaliningrad ; échelle d'escalade, jauges politiques et cyber face à une IA russe opportuniste"
start = "2027-09-15T05:00:00Z"
seed = 20270916
```

### 4.4.1 Les briefings des camps : `[briefing]`

La description de l'en-tête résume le scénario dans la liste de l'accueil. Le **briefing** donne à chaque camp ses ordres, dans les deux langues de STORM : une sous-table par camp (`[briefing.blue]`, `[briefing.red]` ; `bleu` et `rouge` acceptés), avec une clé par langue.

| Clé | Type | Rôle |
|---|---|---|
| `fr` | chaîne | briefing du camp en français |
| `en` | chaîne | briefing du camp en anglais |

STORM affiche le briefing de votre camp, sous la rubrique **Ordres** de la fenêtre Briefing, dans la langue de l'interface, ou dans l'autre langue s'il n'est écrit que dans celle-là. Quand le camp bleu est confié à l'IA (vous regardez la simulation), les deux briefings s'affichent, chacun sous le nom de son camp. Sans briefing, seule la description s'affiche. Une chaîne entre triples guillemets garde ses retours à la ligne. Un passage encadré de deux astérisques doubles (`**Ne tirez pas**`) s'affiche en gras.

```toml
[briefing.blue]
fr = """
Tenez la ligne Gotland–Öland jusqu'à l'arrivée du groupe aéronaval.
Ne franchissez pas la limite des eaux territoriales russes."""
en = """
Hold the Gotland–Öland line until the carrier group arrives.
Do not cross into Russian territorial waters."""

[briefing.red]
fr = "Interdisez le passage au groupe aéronaval."
```

## 4.5 Les tutoriels : fichiers `tuto-…` et fiche illustrée

Un tutoriel est un scénario ordinaire, guidé par des événements (chapitre 9) qui affichent des consignes et arrêtent la simulation aux moments utiles. Deux conventions le font reconnaître par STORM :

- **Le nom du fichier** commence par `tuto-` : `tuto-ta-02-escorte.toml`. Placé dans le dossier `Documents\STORM\scenarios`, il apparaît sur l'écran d'accueil sous l'onglet **Tutoriels**, et non sous **Les vôtres**, rangé avec les autres tutoriels dans l'ordre alphabétique des noms de fichiers. Numérotez donc vos tutoriels dans le nom (`tuto-ta-01…`, `tuto-ta-02…`) pour fixer leur ordre.
- **La fiche illustrée** est une page HTML qui porte le même nom que le scénario, avec l'extension `.html`, dans le même dossier : `tuto-ta-02-escorte.html`. Le briefing montre alors un bouton **Fiche illustrée** qui l'ouvre dans le navigateur du joueur. La page est autonome : mettez-y les images en ligne (données `data:`) ou dans des fichiers à côté d'elle, avec des liens relatifs. Le bouton n'existe que pour un scénario du dossier du joueur.

Livrez toujours le `.toml` et le `.html` ensemble. Les tutoriels livrés avec STORM sont recopiés à chaque démarrage dans `Documents\STORM\scenarios` ; pour en tirer le vôtre, partez d'une copie sous un autre nom : un tutoriel livré que vous modifiez sur place n'est plus mis à jour par STORM (volume 1, § 1.5.6). La fiche illustrée n'est pas lue par l'éditeur et n'est pas modifiée quand il réécrit le scénario.

## 4.6 Ce que l'éditeur réécrit

Quand l'éditeur enregistre un fichier, il le relit, puis le réécrit entièrement :

- une ligne de commentaire en tête rappelle que le fichier vient de l'éditeur ; **tous les autres commentaires disparaissent** ;
- les tables sont écrites dans un ordre fixe : en-tête, météo, bases, itinéraires, unités, formations, batteries, commandement, IA, objectifs, missions, groupes de coordination, cibles planifiées, fin, champs de mines, chenaux, espace, géopolitique, emploi des armes, tactiques aériennes, économie des munitions, réserve de feu, logistique aérienne, immersion, zones d'engagement, événements, briefings ;
- les nombres décimaux sont écrits avec leur partie décimale (`12.0`) ;
- les tables en ligne deviennent des sous-tables (`[objective.zone]`, `[[base.stock]]`) ;
- les listes vides et les clés facultatives absentes ne sont pas écrites ; quelques clés le sont toujours avec leur valeur par défaut : `count` et `delay_min` d'une unité, `heading` et `delay_min` d'une formation, `value` et `phase` d'un objectif, `seed` et `description` de l'en-tête, `elevation_m` d'une base, `lat`, `lon` et `radius_km` d'une zone de mission ou d'objectif (même quand c'est un polygone) ;
- les valeurs sont gardées telles quelles : un type de mission écrit `cap` reste `cap` tant qu'on ne le change pas dans l'éditeur, qui l'affiche sous son nom français.

Le fichier réécrit est équivalent à l'original : il se charge de la même façon. Seule la présentation change.
