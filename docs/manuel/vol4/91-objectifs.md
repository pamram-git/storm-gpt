# 10. Objectifs, victoire et score

Les objectifs disent ce que chaque camp doit obtenir. Ils servent trois fois : l'arbitre les juge et en tire le **score** et le **verdict** du débriefing ; un camp IA en tire **tout son plan** (volume 3, 8.3) ; la fin du scénario peut dépendre d'eux. Ce chapitre décrit la table `[[objective]]`, le jugement de chaque type d'objectif, les phases, la table `[end]` et le calcul du verdict.

## 10.1 Principe

L'arbitre examine chaque objectif une fois par seconde, sur l'état réel du monde (et non sur ce que sait un camp). Un objectif est, à chaque instant, **atteint**, **manqué** ou **en attente**. En cours de simulation, « prendre », « détruire » et « durer » comptent dès qu'ils sont atteints, et « protéger » dès qu'il est manqué ; « tenir » et « interdire » restent en attente jusqu'à la fin. À la fin de la simulation, chaque objectif est jugé sur l'état du monde à cet instant, et tout objectif qui n'est pas atteint est manqué.

## 10.2 La table `[[objective]]`

:::fiche [[objective]]
**Rôle** : un objectif d'un camp, avec sa valeur et sa phase.
**Clés obligatoires** : `side`, `name`, `kind` ; selon le type : `zone`, `units`, `until_min`.
**Clés facultatives** : `zone`, `domains`, `allowed`, `platforms`, `units`, `until_min`, `value`, `phase`.
**Défauts** : `value = 1` ; `phase = 1` ; `platforms` vide (toutes plateformes) ; `domains` vide ; `allowed = 0`.
**Contrôles** : camp et type connus, zone présente, milieux, plateformes et unités connus, échéance présente, `allowed` seulement pour « interdire » (10.6).
**Voir aussi** : 2.7 (onglet Objectifs), volume 3 (8.3).
:::

| Clé | Type | Unité | Défaut | Rôle |
|---|---|---|---|---|
| `side` | chaîne | — | obligatoire | camp qui doit atteindre l'objectif |
| `name` | chaîne | — | obligatoire | nom affiché au briefing, dans la fenêtre des objectifs et au débriefing |
| `kind` | chaîne | — | obligatoire | type (10.2.1) |
| `zone` | zone (6.2.3) | — | — | zone de l'objectif : cercle ou polygone |
| `domains` | liste | — | vide | « interdire » : milieux interdits |
| `allowed` | entier | unités | 0 | « interdire » : tolérance, nombre d'unités ennemies admises dans la zone |
| `platforms` | liste de clés ou de noms | — | vide | « détruire », « neutraliser » : plateformes visées |
| `units` | liste de noms d'unités | — | vide | « protéger » : unités à protéger |
| `until_min` | nombre | min | — | « durer » : échéance, en minutes après le début |
| `value` | nombre | points | 1 | poids dans le score et dans le choix de l'effort de l'IA |
| `phase` | entier | — | 1 | phase à laquelle l'objectif appartient |

### 10.2.1 Les sept types

| `kind` (formes admises) | Atteint quand… | Manqué quand… | Clés propres |
|---|---|---|---|
| `tenir` (`hold`) | aucune unité terrestre ennemie dans la zone | à la fin, si une unité terrestre ennemie est dans la zone | `zone` |
| `prendre` (`take`) | des unités terrestres du camp sont dans la zone et aucune unité terrestre ennemie n'y est | à la fin, s'il n'est pas atteint | `zone` |
| `interdire` (`deny`) | au plus `allowed` unités ennemies des milieux choisis dans la zone (aucune par défaut) | à la fin, s'il n'est pas atteint | `zone`, `domains`, `allowed` |
| `detruire` (`détruire`, `destroy`) | plus aucune unité ennemie visée dans la zone | à la fin, s'il n'est pas atteint | `zone`, `platforms` |
| `neutraliser` (`neutralise`, `neutralize`) | aucune unité ennemie visée dans la zone n'est en action : toutes sont détruites ou hors de combat ; jugé à chaque instant | à la fin, s'il n'est pas atteint à ce moment | `zone`, `platforms` |
| `proteger` (`protéger`, `protect`) | toutes les unités citées sont en vie, même hors de combat | l'une d'elles est détruite | `units` |
| `durer` (`endure`) | l'échéance est atteinte | à la fin, si l'échéance n'est pas atteinte | `until_min` |

**Unités terrestres** s'entend des véhicules et systèmes terrestres qui roulent : chars, véhicules de combat, lanceurs, radars mobiles. Les installations fixes n'y comptent pas : une piste ou un poste enterré ne « tient » pas une zone et n'empêche pas de la prendre.

**« Interdire »** juge les milieux de `domains` : `air`, `surface`, `sous-marin` (`subsurface`), `terre` (`land`). Un objectif « interdire » **sans** milieu interdit tous les milieux.

**La tolérance d'« interdire ».** La clé `allowed = N` admet jusqu'à N unités ennemies des milieux choisis dans la zone : l'objectif est atteint tant qu'il n'y en a pas plus de N, et doit le rester une heure sans interruption, comme sans tolérance (10.3) ; l'unité de trop remet le compte à zéro. Sans `allowed`, ou avec `allowed = 0`, aucune unité ennemie n'est admise. La clé est refusée sur un autre type d'objectif. C'est un objectif à donner quand un barrage parfait est hors de portée : quelques drones ou une vedette qui passent ne font pas tout perdre. Le joueur dispose du même réglage (champ **Tolérance**, volume 1, 9.3.2), et STORM Editor le propose dans la fiche de l'objectif (13.3).

```toml
# (extrait)
[[objective]]
side = "blue"
name = "Interdire le golfe de Gdańsk"
kind = "interdire"
domains = ["surface", "sous-marin"]
allowed = 2
zone = { lat = 54.55, lon = 18.95, radius_km = 30 }
value = 10
```

**« Détruire »** vise les unités ennemies présentes dans la zone, de toutes plateformes ou seulement de celles que liste `platforms` (clés de la base, ou noms exacts). L'objectif est atteint quand il n'en reste plus dans la zone : détruites, ou sorties de la zone. Dans l'éditeur, `platforms` se règle par la liste **Matériels visés**.

```toml
# (extrait)
[[objective]]
side = "blue"
name = "Couler les navires de débarquement"
kind = "detruire"
zone = { lat = 44.63, lon = 33.30, radius_km = 25 }
platforms = ["dbs:surface:ropucha"]
value = 10
```

**« Neutraliser »** vise, comme « détruire », les unités ennemies de la zone (toutes, ou celles de `platforms`), mais se contente de les mettre **hors de combat** : un site frappé par des missiles de croisière est plus souvent hors de combat que détruit. Une unité seulement endommagée compte encore comme en action. L'objectif est jugé **à chaque instant**, sans la tenue d'une heure de « tenir » : il est atteint tant que toutes les unités visées sont hors de combat ou détruites, et redevient en cours quand l'une d'elles est remise en état. Tant qu'il est atteint, il compte pour les phases, pour les missions qui lui sont rattachées et pour les événements du scénario ; mais il n'est jamais acquis avant la fin et n'entre pas dans le score courant. À la fin, il est atteint s'il l'est à ce moment-là.

```toml
# (extrait)
[[objective]]
side = "blue"
name = "Neutraliser les batteries S-400"
kind = "neutraliser"
zone = { lat = 54.88, lon = 21.10, radius_km = 15 }
platforms = ["dbs:ground:s-400-tel", "dbs:ground:92n6e"]
value = 20
```

**« Protéger »** cite des unités par leur nom (numéroté pour une unité de `count` supérieur à 1). L'objectif est manqué dès que l'une d'elles est détruite. **Règle du jeu** : seule la destruction compte ; une unité hors de combat mais réparable, une installation hors service par exemple, reste protégée. Dans la fenêtre Missions et objectifs du joueur, l'objectif est servi quand chacune de ses unités vivantes est affectée à une mission en cours ou en attente (volume 1, 9.1.1). Pour un camp IA, il désigne une zone défensive de 20 km autour des unités à protéger encore vivantes (volume 3, 8.3.1).

**« Durer »** n'a ni zone ni unité : il est atteint à l'échéance `until_min`. C'est l'objectif d'un camp qui doit tenir jusqu'à une heure donnée ; l'IA ne le planifie pas.

### 10.2.2 Zones

La zone suit les règles du paragraphe 6.2.3 : un cercle (`lat`, `lon`, `radius_km`) ou un polygone d'au moins trois points (`polygon`). L'arbitre juge l'objectif sur le polygone exact ; l'IA planifie sur le cercle qui le contient. Une zone en mer convient aux objectifs « interdire » et « détruire » ; une zone « tenir » ou « prendre » doit contenir de la terre, puisqu'elle se juge sur des unités terrestres.

### 10.2.3 La valeur

`value` pèse dans le score : un objectif atteint rapporte sa valeur à son camp, un objectif manqué la lui retire. Pour un camp IA, elle multiplie la note du secteur et oriente son effort principal (volume 3, 8.3.2). Donnez des valeurs qui expriment l'importance relative : 10 pour l'objectif principal, 3 à 5 pour les objectifs secondaires, 1 pour les objectifs d'appoint.

## 10.3 Les phases

Un camp commence en phase 1. Il passe à la phase suivante quand **tous** ses objectifs de la phase en cours sont atteints, à condition qu'il ait des objectifs dans une phase ultérieure. Les objectifs d'une phase non encore ouverte sont jugés comme les autres pour le score, mais un camp IA ne poursuit que ceux de sa phase en cours.

Les phases scénarisent une offensive : prendre une tête de pont en phase 1, exploiter au-delà en phase 2 ; ou une défense : tenir trois heures, puis contre-attaquer.

:::attention
Pour le passage de phase, un objectif « tenir » ou « interdire » doit être atteint **sans interruption pendant une heure**, comptée depuis le début de la phase en cours : une zone vide au début ne fait donc pas franchir la phase dès la première seconde. Les autres types comptent dès qu'ils sont atteints. Un ennemi qui entre dans la zone remet le compte à zéro.
:::

Une phase s'écrit par un entier à partir de 1 ; le chargeur refuse une phase 0.

## 10.4 La fin du scénario : `[end]`

:::fiche [end]
**Rôle** : fixe l'heure de fin et des conditions d'arrêt ; la première atteinte termine la simulation.
**Clés obligatoires** : aucune.
**Clés facultatives** : `at`, `hours`, `objectives`, `score_margin`, `attrition_pct`, `attrition_domains`, `quiet_hours`.
**Défauts** : sans `[end]` (ou avec une table vide), la simulation s'arrête au bout de la durée maximale des Options (96 h par défaut).
**Contrôles** : `at` ou `hours`, pas les deux ; valeurs positives et bornées (10.6).
**Voir aussi** : 2.4.5 (onglet Général), 2.9 (chronologie).
:::

| Clé | Type | Unité | Fin quand… |
|---|---|---|---|
| `at` | chaîne, heure UTC | — | cette heure est atteinte (après le début) |
| `hours` | nombre | h | tant d'heures se sont écoulées depuis le début |
| `objectives` | chaîne | — | tous les objectifs du camp désigné sont tranchés : `blue` (`bleu`), `red` (`rouge`), `any` (`un`, `either`) l'un ou l'autre, `both` (`les-deux`) les deux |
| `score_margin` | nombre | points | un camp mène de ce nombre de points au moins |
| `attrition_pct` | nombre | % (0 à 100) | un camp a perdu au moins cette part de ses unités |
| `attrition_domains` | liste | — | milieux comptés pour `attrition_pct` : `air`, `surface`, `sous-marin`, `terre` ; vide : toutes les unités |
| `quiet_hours` | nombre | h | aucun tir depuis tant d'heures, compté à partir du premier tir |

Le moteur examine les conditions une fois par seconde, dans cet ordre : pertes, objectifs tranchés, écart de score, calme, heure. La première vraie arrête la simulation : le temps s'arrête et le débriefing s'ouvre. « Continuer quand même » reprend la simulation ; la fin ne se déclenche pas une seconde fois.

**Objectifs tranchés.** Un objectif est tranché quand il compte déjà en cours de simulation : « prendre », « détruire » ou « durer » atteint à cet instant, « protéger » manqué. Une zone prise puis reperdue redevient en attente. Pour la condition `objectives` seulement : « tenir » et « interdire » comptent comme tranchés une fois atteints sans interruption pendant une heure (la même règle que pour les phases) ; « protéger », tant que ses unités vivent, compte comme tranché dès que tous les autres objectifs du camp le sont. Un camp qui n'a que des objectifs « protéger » ne déclenche la condition qu'en perdant une unité protégée. Le score en cours de simulation n'est pas changé : « tenir », « interdire » et « protéger » vivant ne comptent qu'à la fin.

**Pertes.** `attrition_pct` compte les unités perdues de chaque camp, par rapport à ses unités du départ, de tous milieux ou des seuls milieux de `attrition_domains`. Les installations comptent comme des unités : un gabarit de base aérienne ajoute vingt unités au camp. Pour une fin sur l'usure des forces combattantes, précisez les milieux (`attrition_domains = ["terre"]`).

**Calme.** `quiet_hours` ne compte qu'à partir du premier tir de la simulation : une longue approche sans contact n'arrête jamais un scénario.

```toml
[end]
hours = 24
score_margin = 60
attrition_pct = 60
```

Deux autres fins existent hors de cette table : la **défaite politique** d'un camp dont l'opinion tombe sous 15, et la fin imposée par un **événement** du scénario (`end` de `[[geopolitics.event]]`). Toutes deux demandent la géopolitique active (chapitre 9).

## 10.5 Score et verdict

**Le score** d'un camp est la somme des valeurs de ses objectifs atteints, moins la somme des valeurs de ses objectifs manqués. En cours de simulation, seuls comptent les objectifs qui comptent déjà (10.1) ; à la fin, tout objectif non atteint est manqué. Un camp sans objectif a un score nul.

**Le verdict** du débriefing se calcule ainsi :

| Situation | Vainqueur | Décisif |
|---|---|---|
| défaite politique d'un camp | l'autre camp | oui |
| fin imposée par un événement | le camp désigné, ou nul | non |
| le scénario a des objectifs | le camp qui mène au score ; nul si l'écart est inférieur à 10 % du total des valeurs de tous les objectifs | si l'écart atteint 50 % de ce total |
| le scénario n'a aucun objectif | le camp qui a perdu la plus petite part de ses unités ; nul si les parts diffèrent de moins de 10 points | si elles diffèrent de 40 points ou plus |

Exemple : bleu a deux objectifs de valeur 10 et 5, rouge un objectif de valeur 5 ; le total vaut 20. À la fin, bleu a atteint le premier et manqué le second (score 10 − 5 = 5), rouge a manqué le sien (score −5). L'écart, 10 points, dépasse 10 % du total (2 points) : bleu l'emporte ; il atteint 50 % du total (10 points) : la victoire est décisive.

:::conseil
Équilibrez les valeurs entre les camps. Si un seul camp a des objectifs, l'autre a toujours un score nul : le premier gagne s'il en atteint assez, perd s'il en manque trop, sans que l'adversaire ait rien à gagner. Donnez à chaque camp au moins un objectif atteignable, même modeste.
:::

## 10.6 Messages du chargeur

| Message | Cause |
|---|---|
| `objective …: unknown side "…"` | camp inconnu |
| `objective …: unknown kind "…" (tenir, prendre, interdire, detruire, neutraliser, proteger, durer; hold, take, deny, destroy, neutralise, protect, endure)` | type inconnu |
| `objective …: zone needed` | zone absente pour « tenir », « prendre », « interdire », « détruire » ou « neutraliser » |
| `objective …: zone radius_km … (more than 0; or a polygon of 3 points or more)` | cercle de rayon nul ou négatif |
| `objective …: a polygon zone needs at least 3 points [lat, lon] (… given)` | polygone d'un ou deux points (il était ignoré) |
| `objective …: value … (0 or more)` | valeur négative |
| `objective …: phase 0 (phases count from 1)` | phase 0 |
| `objective …: unknown domain "…" (air, surface, subsurface, land; sous-marin, terre)` | milieu inconnu |
| `objective …: no platform "…" in the base` | plateforme visée inconnue |
| `objective …: no unit named "…"` | unité à protéger inconnue |
| `objective …: until_min needed` | « durer » sans échéance |
| `objective …: allowed is for interdire only` | `allowed` sur un objectif qui n'est pas « interdire » |
| `end: give at or hours, not both` | `at` et `hours` ensemble |
| `end: … is not after the start` | `at` antérieur ou égal au début |
| `end: hours must be positive` | durée nulle ou négative |
| `end: objectives "…" (blue, red, any, both)` | camp inconnu |
| `end: score_margin must be positive` | écart nul ou négatif |
| `end: attrition_pct … (0 to 100)` | part hors bornes (0 exclu) |
| `end attrition_domains: unknown domain "…" (air, surface, subsurface, land; sous-marin, terre)` | milieu inconnu |
| `end: quiet_hours must be positive` | durée nulle ou négative |
| `bad UTC time "…" (expected YYYY-MM-DDTHH:MM:SSZ)` | `at` illisible |

Le chargeur refuse une `value` négative et une `phase` 0.
