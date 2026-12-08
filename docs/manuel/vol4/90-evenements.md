# 9. Événements et déclencheurs

Un scénario vit aussi par ce qui arrive en cours de simulation : un ultimatum à heure fixe, une seconde vague engagée au bout de trois heures, un pays neutre qui rejoint un camp quand le conflit s'étend, une médiation qui met fin à la crise si un camp perd toute légitimité. STORM écrit ces faits comme des **événements du scénario** : un déclencheur (une heure, une jauge politique, un niveau d'escalade) et des effets (un message, des jauges modifiées, un niveau imposé, des renforts, un pays qui change de camp, une fin).

Les événements appartiennent au module de **géopolitique** : ils s'écrivent dans `[[geopolitics.event]]` et n'agissent que si la géopolitique est active, c'est-à-dire si le scénario a une section `[geopolitics]` (qui ne la désactive pas par `enabled = false`) **et** si le joueur a activé la géopolitique dans ses Options. Le chapitre 11 (11.4) décrit le reste de la section ; ce chapitre décrit les événements, puis les autres moyens de scripter une simulation (9.5).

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
| `reinforce` | liste de noms | — | **effet** : unités ou formations tenues hors du monde jusque-là, qui entrent en jeu |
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

# À 3 h, la seconde compagnie bleue, tenue hors du monde jusque-là, entre en jeu.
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

Dans le scénario complet, « Effort est 2 » est une `[[formation]]` du camp bleu, avec sa position, sa destination et son délai : elle entre en jeu à 3 h et part aussitôt vers sa destination si son délai est écoulé.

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

Ces erreurs n'apparaissent qu'avec la géopolitique active : la vérification de l'éditeur ne les voit pas, le test de dix minutes et le lancement de la simulation si (2.11).

## 9.5 Scripter sans événements

Beaucoup d'enchaînements s'écrivent sans géopolitique, et valent donc pour tous les joueurs :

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

Seuls les renforts tenus hors du monde, les jauges politiques, l'escalade et les pays qui changent de camp demandent la géopolitique.
