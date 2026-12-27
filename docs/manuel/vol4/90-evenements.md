# 9. Événements et déclencheurs

Un scénario vit aussi par ce qui arrive en cours de simulation : un ultimatum à heure fixe, une seconde vague engagée au bout de trois heures, un pays neutre qui rejoint un camp quand le conflit s'étend, une médiation qui met fin à la crise si un camp perd toute légitimité. STORM écrit ces faits comme des **événements du scénario** : un déclencheur (une heure, une jauge politique, un niveau d'escalade) et des effets (un message, des jauges modifiées, un niveau imposé, des renforts, un pays qui change de camp, une fin).

STORM connaît deux sortes d'événements. Les **événements du scénario** `[[event]]` (9.5) valent pour tous les joueurs : ils se déclenchent sur une heure, des pertes, une zone atteinte ou un objectif tranché, et envoient un message, activent ou annulent des missions, font entrer des renforts, changent les règles d'engagement d'un camp ou terminent la simulation. Les **événements de la géopolitique** (9.1 à 9.4) agissent sur les jauges politiques, l'escalade et les pays.

Les événements de la géopolitique appartiennent à ce module : ils s'écrivent dans `[[geopolitics.event]]` et n'agissent que si la géopolitique est active, c'est-à-dire si le scénario a une section `[geopolitics]` (qui ne la désactive pas par `enabled = false`) **et** si le joueur a activé la géopolitique dans ses Options. Le chapitre 11 (11.4) décrit le reste de la section ; ce chapitre décrit les événements, puis les événements du scénario (9.5) et les autres moyens de scripter une simulation (9.6).

## 9.1 La table `[[geopolitics.event]]`

:::fiche [[geopolitics.event]]
**Rôle** : un événement du scénario, déclenché une seule fois quand toutes ses conditions sont réunies.
**Clés obligatoires** : `name` ; et au moins un déclencheur : `at_h`, une jauge (`gauge` avec `below` ou `above`) ou `level_at_least`.
**Clés facultatives** : `at_h`, `side`, `gauge`, `below`, `above`, `level_at_least`, `message`, `change`, `set_level`, `reinforce`, `join`, `end`.
**Défauts** : aucun message, aucun effet.
**Contrôles** : un déclencheur au moins, `side` dès qu'une condition ou un effet en dépend, jauges, niveaux, pays et noms connus (9.4).
**Voir aussi** : 11.4 (géopolitique), volume 2 (9.0, géopolitique).
:::

| Clé | Type | Unité | Rôle |
|---|---|---|---|
| `name` | chaîne | — | nom de l'événement, repris au journal |
| `at_h` | nombre | h | **déclencheur** : à partir de tant d'heures après le début |
| `side` | chaîne | — | camp que regardent la jauge et le niveau, et auquel s'appliquent `change`, `set_level` et `join` |
| `gauge` | chaîne | — | **déclencheur** : jauge du camp, `legitimite` (`légitimité`, `legitimacy`), `opinion`, `cohesion` (`cohésion`) |
| `below` | nombre | 0 à 100 | la jauge passe sous cette valeur |
| `above` | nombre | 0 à 100 | la jauge passe au-dessus de cette valeur |
| `level_at_least` | entier ou chaîne | 1 à 4 | **déclencheur** : le niveau d'escalade autorisé du camp atteint au moins ce niveau |
| `message` | chaîne | — | **effet** : message écrit au journal, pour les deux camps |
| `change` | table de jauges | points | **effet** : variation des jauges du camp, par exemple `{ opinion = -10 }` |
| `set_level` | entier ou chaîne | 1 à 4 | **effet** : impose au camp ce niveau d'escalade autorisé |
| `reinforce` | liste de noms | — | **effet** : unités ou formations tenues hors du monde jusque-là, qui entrent dans la simulation |
| `join` | chaîne | code ISO | **effet** : un pays neutre rejoint le territoire du camp |
| `end` | chaîne | — | **effet** : fin du scénario, `blue` (`bleu`), `red` (`rouge`) vainqueur, ou `draw` (`nul`) |

## 9.2 Les déclencheurs

Un événement porte un, deux ou trois déclencheurs ; il part dès que **tous** ceux qu'il porte sont vrais, et ne part **qu'une fois**. Le moteur examine les événements toutes les dix secondes simulées, dans l'ordre du fichier.

| Déclencheur | Écriture | Vrai quand… |
|---|---|---|
| Heure | `at_h = 1.5` | il s'est écoulé au moins 1 h 30 depuis le début |
| Jauge sous un seuil | `side = "blue"`, `gauge = "legitimite"`, `below = 20` | la légitimité du camp bleu est strictement inférieure à 20 |
| Jauge au-dessus d'un seuil | `side = "red"`, `gauge = "opinion"`, `above = 80` | l'opinion du camp rouge est strictement supérieure à 80 |
| Niveau d'escalade | `side = "blue"`, `level_at_least = 3` | le niveau autorisé du camp bleu est au moins « conflit ouvert » |

Une jauge prend **exactement un** de `below` ou `above`. Les niveaux s'écrivent par leur numéro ou par leur nom :

| Niveau | Nombre | Noms admis |
|---|---|---|
| Crise | `1` | `crise`, `crisis` |
| Conflit limité | `2` | `conflit limité`, `conflit limite`, `limited`, `limited conflict` |
| Conflit ouvert | `3` | `conflit ouvert`, `open`, `open conflict` |
| Frappes en profondeur | `4` | `frappes en profondeur`, `deep`, `deep strikes` |

Les noms ne tiennent pas compte des majuscules ; le numéro peut aussi s'écrire en chaîne (`"3"`).

Combiner une heure et une jauge donne un événement **conditionnel à partir d'une heure** : « si, après 6 h, l'opinion rouge est passée sous 30 ». Pour un événement à une heure fixe qui ne dépend de rien d'autre, `at_h` suffit.

## 9.3 Les effets

**Le message** est écrit au journal pour tous les joueurs. C'est le moyen de raconter la crise : ultimatum, déclaration, communiqué. Un événement sans message agit en silence.

**Les jauges** (`change`) varient du nombre de points indiqué, en plus ou en moins : légitimité, opinion et cohésion du camp désigné par `side`. Elles valent 60, 60 et 70 au départ, sauf si `[[geopolitics.side]]` en donne d'autres (11.4.2). Deux seuils de jauge ont des conséquences propres, indépendantes des événements : un camp dont l'**opinion** tombe sous 15 subit une **défaite politique** (fin de la simulation, victoire décisive de l'autre camp) ; un camp dont la **cohésion** tombe sous 30 voit ses alliés (unités d'autres nations que sa nation principale) passer en armes tenues (volume 2, 9.0.8).

**Le niveau** (`set_level`) impose au camp un niveau d'escalade autorisé, de 1 à 4, et annule sa demande d'escalade en attente.

**Les renforts** (`reinforce`) nomment des lignes `[[unit]]` (par leur `name`, sans numéro : toutes les unités de la ligne) ou des `[[formation]]` (par leur `name` : tous leurs véhicules). Ces unités sont retirées du monde au chargement et y entrent, à leur position et avec leurs ordres, quand l'événement part. Une unité citée par plusieurs événements n'est tenue que par le premier.

**Le pays** (`join`) donné par son code ISO à deux lettres passe du territoire neutre au territoire du camp. Les tirs sur son sol cessent d'être des dépassements contre un neutre (volume 2, 9.0.5). Le pays doit être neutre à ce moment-là ; s'il appartient déjà à un camp, l'effet est sans objet.

**La fin** (`end`) termine le scénario : le camp nommé l'emporte, ou la simulation se conclut par un match nul. Le verdict n'est alors pas décisif (10.5). L'arrêt suit les mêmes règles que les autres fins : le temps s'arrête et le débriefing s'ouvre.

:::attention
Les renforts dépendent de la géopolitique. Si le joueur l'a désactivée dans ses Options, la section `[geopolitics]` est ignorée, et les unités citées par `reinforce` sont **présentes dès le début**. Un scénario qui repose sur des renforts doit le dire dans sa description, ou écrire ses secondes vagues autrement (9.5).
:::

## 9.4 Exemples

Les quatre événements de « Crise sur la Baltique », un scénario intégré :

```toml
[geopolitics]
delay_h = 1
cyber = { blue = 2, red = 3 }

[[geopolitics.side]]
side = "blue"
level = "crise"

[[geopolitics.side]]
side = "red"
level = "crise"

# À 1 h 30, l'OTAN pose un ultimatum : la légitimité rouge baisse de 5 points.
[[geopolitics.event]]
name = "Ultimatum"
at_h = 1.5
side = "red"
change = { legitimite = -5 }
message = "Le Conseil de l'Atlantique Nord exige le retrait des forces russes de la frontière de Kaliningrad"

# À 3 h, la seconde compagnie bleue, tenue hors du monde jusque-là, entre dans la simulation.
[[geopolitics.event]]
name = "Seconde compagnie"
at_h = 3
reinforce = ["Effort est 2"]
message = "La seconde compagnie blindée polonaise est engagée près de la frontière"

# Dès que le bleu est autorisé au conflit ouvert, la Suède rejoint son camp.
[[geopolitics.event]]
name = "La Suède s'engage"
side = "blue"
level_at_least = 3
join = "SE"
message = "La Suède ouvre son territoire et son espace aérien aux forces de l'OTAN"

# Si la légitimité bleue tombe sous 20, la simulation s'arrête sur une victoire rouge.
[[geopolitics.event]]
name = "Médiation"
side = "blue"
gauge = "legitimite"
below = 20
end = "red"
message = "Isolée diplomatiquement, la Pologne accepte une médiation défavorable"
```

Dans le scénario complet, « Effort est 2 » est une `[[formation]]` du camp bleu, avec sa position, sa destination et son délai : elle entre dans la simulation à 3 h et part aussitôt vers sa destination si son délai est écoulé.

D'autres combinaisons utiles :

```toml
# (extrait)
# Escalade imposée : à 4 h, l'autorité politique rouge autorise le conflit limité.
[[geopolitics.event]]
name = "Feu vert de Moscou"
at_h = 4
side = "red"
set_level = "conflit limité"
message = "Le commandement russe autorise des frappes limitées contre les forces engagées"

# Retournement d'opinion : après 6 h, si l'opinion bleue dépasse 75, sa cohésion remonte.
[[geopolitics.event]]
name = "Union sacrée"
at_h = 6
side = "blue"
gauge = "opinion"
above = 75
change = { cohesion = 10, legitimite = 5 }

# Cessez-le-feu : à 18 h, la simulation s'arrête sur un nul.
[[geopolitics.event]]
name = "Cessez-le-feu"
at_h = 18
end = "draw"
message = "Les deux parties acceptent un cessez-le-feu sous l'égide de l'ONU"
```

| Message | Cause |
|---|---|
| `geopolitics: event …: unknown side "…"` | camp inconnu |
| `geopolitics: event …: a gauge needs exactly one of below or above` | jauge sans seuil, avec deux seuils, ou seuil sans jauge |
| `geopolitics: event …: unknown gauge "…" (legitimite, opinion, cohesion)` | jauge inconnue, dans `gauge` ou dans `change` |
| `geopolitics: event …: level … (1 to 4, crise, conflit limité, conflit ouvert, frappes en profondeur)` | niveau inconnu |
| `geopolitics: event …: give the side` | jauge, niveau, `change`, `set_level` ou `join` sans `side` |
| `geopolitics: event …: needs at_h, a gauge or level_at_least` | aucun déclencheur |
| `geopolitics: event …: no unit or formation named "…"` | renfort inconnu |
| `geopolitics: event …: no country "…"` | code de pays inconnu |
| `geopolitics: event …: end "…" (blue, red or draw)` | fin inconnue |

Ces erreurs n'apparaissent qu'avec la géopolitique active : la vérification de l'éditeur et le test de dix minutes l'activent toujours ; au lancement, il faut que l'option soit active chez le joueur (2.11).

## 9.5 Les événements du scénario : `[[event]]`

La table `[[event]]` écrit des événements qui valent **pour tous les joueurs**, géopolitique active ou non : un déclencheur, des conditions facultatives et des actions, sans langage de programmation. Un événement se déclenche **une seule fois**, à la première seconde où son déclencheur et toutes ses conditions sont réunis.

:::fiche [[event]]
**Rôle** : un événement du scénario : déclencheur → conditions → actions.
**Clés obligatoires** : `name`, `trigger` (avec son `type`) et au moins une action.
**Clés facultatives** : `condition` (une ou plusieurs), `message`, `cancel`, `activate`, `reinforce`, `roe`, `end`.
**Défauts** : aucune condition ; aucune action non écrite.
**Contrôles** : noms d'événements uniques, types et valeurs connus, unités, formations, missions et objectifs existants, une mission activée par un seul événement, une unité amenée en renfort par un seul événement (9.5.4).
**Voir aussi** : 9.1 (événements de la géopolitique), 6.7 (enchaînement des missions), 10.4 (fin).
:::

| Clé | Type | Rôle |
|---|---|---|
| `name` | chaîne | nom de l'événement, repris au journal ; unique dans le fichier |
| `trigger` | table | **déclencheur** (9.5.1) |
| `[[event.condition]]` | tableau de tables | **conditions** supplémentaires, de la même forme que le déclencheur, toutes nécessaires |
| `message` | table `{ en, fr }` | **action** : message au joueur, en anglais et en français ; une seule langue donnée sert pour les deux |
| `cancel` | liste de noms | **action** : missions annulées |
| `activate` | liste de noms | **action** : missions activées (9.5.2) |
| `reinforce` | liste de noms | **action** : renforts qui entrent dans la simulation (9.5.2) |
| `roe` | table `{ side, level }` | **action** : règles d'engagement d'un camp, `libres`, `restreintes` ou `tenues` (`free`, `tight`, `hold`) |
| `end` | chaîne | **action** : fin de la simulation, `blue` (`bleu`), `red` (`rouge`) ou `draw` (`nul`) |

### 9.5.1 Déclencheurs et conditions

Le déclencheur et chaque condition ont la même forme : une clé `type` et les clés de ce type.

| `type` | Clés | Vrai quand |
|---|---|---|
| `time` (`heure`) | `at` (heure UTC) ou `after_min` (minutes après le début) ; `jitter_min` (facultatif) | l'heure est atteinte |
| `units_lost` (`unites_perdues`) | `units` (noms de lignes d'unités, de formations ou d'unités), `count` | au moins `count` des unités citées sont perdues ; toutes par défaut |
| `side_losses` (`pertes`) | `side`, `count` (1 par défaut), `domains` | le camp a perdu au moins `count` unités des domaines cités (tous par défaut) |
| `zone_entered` (`zone`) | `side`, `zone`, `count` (1 par défaut), `domains` | au moins `count` unités vivantes du camp, des domaines cités, sont dans la zone |
| `objective` (`objectif`) | `objective`, `outcome`, `side` | l'objectif nommé est tranché comme demandé |

- La zone s'écrit comme partout ailleurs : un cercle `{ lat, lon, radius_km }` ou un polygone `{ polygon = [[lat, lon], …] }` de trois points ou plus (6.2.3). Le déclencheur regarde la position des unités chaque seconde : une unité déjà dans la zone au début le déclenche dès la première seconde.
- Les domaines sont ceux des objectifs : `air`, `surface`, `subsurface` (`sous-marin`), `land` (`terre`).
- `outcome` vaut `achieved` (`atteint`), `failed` (`echoue`) ou `decided` (`tranche`, par défaut : l'un ou l'autre). L'objectif est jugé comme pendant la simulation (10.4) : un objectif « prendre », « détruire » ou « durer » est tranché quand il est atteint, un objectif « protéger » quand il est perdu ; un objectif « tenir » ou « interdire » compte comme atteint après une heure tenue sans interruption, la même règle que pour les missions rattachées à un objectif et la fin sur objectifs tranchés. Si deux camps ont un objectif du même nom, `side` dit lequel.
- Une unité tenue en renfort n'est pas perdue tant qu'elle n'est pas entrée dans la simulation.
- **Heure aléatoire.** `jitter_min = N` décale l'heure d'un déclencheur ou d'une condition `time` d'un nombre de minutes tiré au sort entre −N et +N (N ≥ 0). Le tirage se fait une fois, au chargement, à partir de la graine de la simulation : la même graine donne la même heure, une autre graine une autre heure (volume 1, 16.8). L'heure décalée ne tombe jamais avant le début. Le joueur qui rejoue le scénario ne sait donc pas à la minute près quand arrive la vague ou le renfort.

```toml
# (extrait) Une vague rouge entre 45 et 75 minutes après le début.
[[event]]
name = "Vague"
trigger = { type = "time", after_min = 60, jitter_min = 15 }
reinforce = ["Deuxième vague"]
message = { fr = "Une deuxième vague approche.", en = "A second wave is approaching." }
```

### 9.5.2 Les actions

Les actions d'un événement s'exécutent dans l'ordre du tableau : message, annulations, activations, renforts, règles d'engagement, fin.

- **Message** : il s'inscrit au journal des combats, dans la langue de l'interface, pour le joueur quel que soit son camp ; l'arrêt automatique « Événement du scénario » met la simulation en pause et l'affiche. Un événement sans message s'inscrit aussi au journal (« Événement … déclenché »).
- **Missions activées** : une mission citée dans `activate` attend dès le début ; ses unités sont retenues (aéronefs au sol à leur base, navires et unités terrestres arrêtés) jusqu'à l'événement, qui la lance. Une mission qui a aussi un `after` (6.7.1) part au premier des deux.
- **Missions annulées** : la mission s'arrête comme si le joueur l'annulait ; ses unités sont libérées (les aéronefs rentrent).
- **Renforts** : les unités citées (une ligne `[[unit]]`, une formation ou une unité par son nom) sont tenues **hors du monde** depuis le début : elles ne bougent pas, ne voient pas et ne sont pas vues. À l'événement, elles entrent là où le scénario les a placées, avec les ordres qu'il leur donne (itinéraire, destination, mission, délai), ceux dont l'heure est passée étant exécutés aussitôt.
- **Règles d'engagement** : le camp prend le niveau donné, et ses unités perdent les règles qui leur étaient propres (`roe` d'une unité, ordres du joueur) ; l'autre camp ne change pas.
- **Fin** : la simulation se termine sur la victoire du camp donné, ou sur un nul ; une fin déjà atteinte n'est pas remplacée.

Les événements sont évalués une fois par seconde simulée, dans l'ordre du fichier : un événement déclenché peut rendre vrai le suivant dans la même seconde. Leur état (événements déjà déclenchés, renforts encore tenus) est enregistré dans la sauvegarde.

### 9.5.3 Exemple

```toml
# Sans sa frégate, le bleu reçoit une escadrille de renfort et ses missions changent.
[[event]]
name = "Frégate perdue"
trigger = { type = "units_lost", units = ["Frégate Gdańsk"] }
message = { fr = "La frégate est perdue : l'escadrille de réserve décolle.", en = "The frigate is lost: the reserve squadron takes off." }
reinforce = ["Escadrille de réserve"]
activate = ["Patrouille de remplacement"]
cancel = ["Escorte de la frégate"]

# Si deux blindés rouges entrent dans la zone de Suwałki après la première heure, le bleu passe en armes libres.
[[event]]
name = "Percée"
trigger = { type = "zone_entered", side = "red", count = 2, domains = ["land"], zone = { polygon = [[54.0, 22.8], [54.3, 22.8], [54.3, 23.3], [54.0, 23.3]] } }
roe = { side = "blue", level = "libres" }
message = { fr = "Percée rouge à Suwałki : armes libres.", en = "Red breakthrough at Suwałki: weapons free." }

[[event.condition]]
type = "time"
after_min = 60

# L'objectif bleu « Protéger le pont » échoué met fin à la simulation.
[[event]]
name = "Pont perdu"
trigger = { type = "objective", objective = "Protéger le pont", outcome = "failed" }
end = "red"
```

Dans l'éditeur, les événements se construisent dans l'onglet Chronologie, section **Événements du scénario** (2.9) ; l'heure aléatoire (`jitter_min`) se règle dans l'onglet Fichier, **Sections avancées**, entrée « Événements du scénario [[event]] ». Les contrôles en direct vérifient le résultat. Dans STORM Editor, c'est l'étape Events (13.6).

### 9.5.4 Messages d'erreur

| Message | Cause |
|---|---|
| `event …: name given to another event` | deux événements du même nom |
| `event …: trigger: unknown type "…"` | type de déclencheur ou de condition inconnu |
| `event …: trigger: give at or after_min, not both` / `a time needs at or after_min` | heure mal donnée |
| `event …: trigger: … is before the start` | heure `at` antérieure au début |
| `event …: trigger: jitter_min … (0 or more)` | `jitter_min` négatif |
| `event …: trigger: no unit line, formation or unit named "…"` | unité inconnue |
| `event …: trigger: count … above the … units listed` | `count` plus grand que la liste |
| `event …: trigger: side needed` | `side_losses` ou `zone_entered` sans camp |
| `event …: trigger: zone needed` | `zone_entered` sans zone, ou zone invalide (6.2.3) |
| `event …: trigger: no objective named "…"` / `names several objectives: give the side` | objectif inconnu ou ambigu |
| `event …: no mission named "…"` | mission inconnue dans `cancel` ou `activate` |
| `event …: mission "…" is activated by another event` | mission activée par deux événements |
| `event …: unit "…" is brought in by another event` | renfort cité par deux événements |
| `event …: unit "…" is already held out of the world (geopolitics)` | renfort déjà tenu par un événement de la géopolitique |
| `event …: unknown roe "…"` | niveau de règles d'engagement inconnu |
| `event …: end "…" (blue, red or draw; bleu, rouge, nul)` | fin inconnue |
| `event …: no action (…)` | événement sans action |

Le mot `trigger` devient `condition` quand l'erreur porte sur une condition.

## 9.6 Scripter sans géopolitique

Outre les événements du scénario (9.5), beaucoup d'enchaînements s'écrivent sans géopolitique, et valent donc pour tous les joueurs :

| Effet voulu | Moyen | Voir |
|---|---|---|
| une unité qui part plus tard | `delay_min` de l'unité, avec un ordre de départ | 5.2.4 |
| une formation qui s'ébranle plus tard | `delay_min` et `goto` de la formation | 5.3 |
| une mission donnée plus tard | `delay_min` de la mission | 6.2.2 |
| une mission qui suit une autre | `after`, `after_on`, `after_delay_min`, `take_units` | 6.7.1 |
| une mission qui tombe avec une autre | `cancel_with` | 6.7.1 |
| des frappes simultanées à une heure donnée | `tot_min`, `coord`, `[[coord_group]]` | 6.7.2 |
| des avions qui attendent au sol | aéronef à sa base avec un ordre et un délai ; escadron garé | 5.2.4, 5.3.2 |
| une météo qui change | étapes `[[weather.zone.step]]`, `[[weather.front.step]]` | 11.1.3 |
| un objectif qui ne compte qu'ensuite | phases des objectifs | 10.3 |
| une fin sur un résultat | `[end]` : objectifs tranchés, écart de score, pertes, calme | 10.4 |
| des renforts, un message, des missions, des règles d'engagement ou une fin sur un fait de la simulation | `[[event]]` | 9.5 |

Seules les jauges politiques, l'escalade et les pays qui changent de camp demandent la géopolitique.
