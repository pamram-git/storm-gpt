# 16. Le débriefing

Le débriefing est la fenêtre qui fait le bilan de la simulation : le verdict, les objectifs de chaque camp, les pertes, la chronologie des coups au but et les décisions du commandant adverse. On l'associe d'habitude à la fin de la simulation, mais il est consultable à tout moment : en cours de route, il donne l'état de la situation à l'instant présent.

Ce chapitre décrit la fenêtre, onglet par onglet, puis la fenêtre **Bilan des pertes**, qui suit les pertes en cours de simulation, le rejeu de la simulation sur la carte et la graine qui permet de la refaire à l'identique. Les conditions de fin et l'encart de fin sont décrits au chapitre 4 (4.4) ; la façon dont les coups au but sont évalués relève du volume 2, chapitre 6.

## 16.1 Ouvrir le débriefing

Le débriefing s'ouvre de trois façons :

| Geste | Quand |
|---|---|
| menu **STORM › Débriefing** | à tout moment, simulation en cours ou terminée |
| bouton **Débriefing** de l'encart de fin | quand la simulation vient de se terminer (4.4.2) |
| ouverture automatique | au moment même de la fin, en même temps que l'arrêt de l'horloge |

Le débriefing est une fenêtre comme les autres (chapitre 3) : vous pouvez la déplacer, la laisser ouverte pendant que le temps s'écoule et la refermer quand vous le voulez. Son contenu se met à jour de lui-même toutes les cinq secondes environ.

Le titre de la fenêtre rappelle le nom du scénario et le temps simulé écoulé depuis le début, par exemple « Raid sur la Baltique · 43 min écoulées ».

Sous le titre, quatre boutons choisissent l'onglet affiché :

| Onglet | Contenu |
|---|---|
| **Résultat** | fin prévue ou atteinte, verdict, score ou pertes de chaque camp, objectifs |
| **Pertes et munitions** | vos pertes, les coups que vous avez portés, les munitions tirées |
| **Chronologie** | les coups au but, avaries et pertes des deux camps, dans l'ordre du temps |
| **Intentions de l'IA** | les décisions du ou des commandants confiés à l'IA |

Une ligne au bas de la fenêtre rappelle ce que montre le débriefing : « Le débriefing montre la vérité de l'arbitre, les deux camps compris : pertes, objectifs et décisions de l'IA. » Cette règle connaît une exception, l'onglet **Pertes et munitions**, qui montre votre propre vision des coups portés à l'ennemi (16.3).

:::attention
En cours de simulation et hors mode Ares, le débriefing ne montre que ce que sait votre camp : vos objectifs, votre score, vos unités, la chronologie telle que votre camp la voit. Le score et les objectifs de l'adversaire, ses unités, le verdict provisoire, les scores politiques et l'onglet « Intentions de l'IA » restent cachés (« Révélé à la fin de la simulation (ou en mode Ares). ») ; le pied de la fenêtre le rappelle : « Simulation en cours : le débriefing ne montre que ce que sait ton camp […]. Les intentions de l'IA et la vérité sur l'adversaire sont révélées à la fin. » À la fin de la simulation, ou en mode Ares, il montre toute la vérité de l'arbitre comme décrit ci-dessous.
:::

## 16.2 L'onglet « Résultat »

![L'onglet Résultat en cours de simulation (Raid sur la Baltique) : la fin prévue, le score de chaque camp, les objectifs bleus en cours ; ceux du camp rouge seront révélés à la fin](img/debrief.webp)

C'est l'onglet affiché à l'ouverture. De haut en bas, il présente la fin, les deux camps, le verdict et les objectifs.

### 16.2.1 La fin

La première ligne dépend de l'état de la simulation.

**Avant la fin**, une ligne discrète donne l'heure de fin prévue et les autres conditions de fin du scénario, par exemple : « Fin prévue à 13:00:00 (après 3 h 00 min) · Autres fins : écart de score de 50 points ; 60 % des unités d'un camp perdues ». Le détail des formulations possibles figure au chapitre 4 (4.4.1).

**Après la fin**, un encadré la remplace. Il indique **Fin de la simulation**, l'heure de la fin et sa raison, et donne sur une seconde ligne le verdict : « Victoire du camp bleu », « Victoire décisive du camp rouge » ou « Match nul ». La liste des raisons possibles figure au chapitre 4 (4.4.2).

Si vous avez choisi **Continuer quand même**, l'encadré reste celui du moment de la fin : le verdict n'est pas recalculé.

### 16.2.2 Les deux camps

Deux cadres côte à côte résument chaque camp : le camp bleu à gauche, liseré bleu ; le camp rouge à droite, liseré rouge. Leur contenu dépend de la présence d'objectifs dans le scénario.

**Si le scénario a des objectifs**, chaque cadre affiche le **score aux objectifs** du camp, en grands chiffres, et en dessous le nombre d'unités encore en vie, par exemple « 12 unités sur 15 en vie ». Le score d'un camp est la somme des valeurs de ses objectifs atteints, moins la somme des valeurs de ses objectifs manqués. Les objectifs encore en cours ne comptent pas.

**Si le scénario n'a pas d'objectif**, chaque cadre affiche la part d'**unités perdues** du camp, en pourcentage, et le même décompte des unités en vie. Une phrase rappelle alors la règle : « Aucun objectif : le verdict compare la part d'unités perdues par chaque camp (égalité à moins de 10 points d'écart, victoire décisive à partir de 40). »

Les décomptes d'unités sont ceux de l'arbitre : ils comprennent toutes les unités des deux camps, y compris celles que vous n'avez jamais détectées.

### 16.2.3 Le verdict

Après la fin, le verdict figure dans l'encadré de fin (16.2.1). Avant la fin, une phrase donne la tendance du moment quand le scénario a des objectifs : « Avantage bleu à cet instant, au regard des objectifs. », « Avantage rouge à cet instant, au regard des objectifs. » ou « Égalité à cet instant, au regard des objectifs. ». Sans objectif, la phrase est : « Pas d'objectif dans ce scénario : jugez sur les pertes. »

Le verdict s'établit ainsi :

| Situation | Match nul | Victoire | Victoire décisive |
|---|---|---|---|
| scénario avec objectifs | écart de score inférieur à 10 % de la valeur totale des objectifs | écart d'au moins 10 % | écart d'au moins 50 % de la valeur totale |
| scénario sans objectif | écart de moins de 10 points entre les parts d'unités perdues | écart d'au moins 10 points | écart d'au moins 40 points |

Le camp vainqueur est celui qui a le meilleur score ou, sans objectif, celui qui a perdu la plus petite part de ses unités.

Deux fins font exception et désignent le vainqueur d'elles-mêmes :

- quand un camp a perdu le soutien de son opinion nationale, l'autre camp remporte une victoire décisive ;
- quand un événement du scénario met fin à la simulation, c'est le scénario qui désigne le vainqueur, ou aucun ; la victoire n'est alors jamais décisive.

Quand la géopolitique est activée (chapitre 15), une ligne supplémentaire donne le score politique de chaque camp, moyenne de ses jauges : « Score politique (moyenne des jauges) : bleu … · rouge … ».

### 16.2.4 Les objectifs

Deux listes terminent l'onglet : « Objectifs bleu », puis « Objectifs rouge ». Chaque ligne donne :

- le **nom** de l'objectif ;
- sa **nature** et sa **valeur**, par exemple « protéger · valeur 30 » ; les natures possibles sont *tenir*, *prendre*, *interdire*, *détruire*, *neutraliser*, *protéger* et *durer* ;
- son **état** : *en cours*, *atteint* ou *manqué*.

Pendant la simulation, seuls les objectifs tranchés pour de bon changent d'état : un objectif *prendre*, *détruire* ou *durer* peut être atteint avant la fin, un objectif *protéger* peut être manqué avant la fin, par la destruction d'une unité protégée (une unité seulement hors de combat ne le fait pas manquer). Les objectifs *tenir* et *interdire*, et un objectif *protéger* qui n'a pas encore été manqué, restent *en cours* jusqu'à la fin de la simulation, où l'arbitre les juge.

Si un camp n'a pas d'objectif, sa liste l'indique. La fenêtre **Objectifs et phases** (chapitre 9) donne le détail des objectifs de votre camp en cours de simulation ; la façon de les définir dans un scénario est décrite dans le volume 4.

## 16.3 L'onglet « Pertes et munitions »

Cet onglet reprend le contenu de la fenêtre **Bilan des pertes** (16.6), d'un seul tenant.

En tête, deux cadres :

- **Reçues** : le nombre de vos unités détruites, puis le détail « … détruit(s) · … endommagé(s) » ;
- **Infligées** : le nombre d'unités adverses détruites par vos tirs, puis le même détail.

Viennent ensuite trois listes :

| Liste | Une ligne par… | Colonnes |
|---|---|---|
| **Reçues** | unité de votre camp détruite ou endommagée | nom, type de matériel, état (*détruit* ou *endommagé*), heure de la destruction |
| **Infligées** | contact adverse touché par vos tirs | nom du contact, état (*touché*, *endommagé* ou *détruit*), heure |
| **Munitions** | arme que votre camp a tirée | nom de l'arme, nombre de coups |

Vos unités détruites apparaissent en premier dans la liste **Reçues**, des plus récentes aux plus anciennes, suivies des unités endommagées.

Contrairement au reste du débriefing, cet onglet montre ce que **votre camp** sait. Les coups portés à l'ennemi y figurent tels que vos capteurs et vos tirs les ont constatés : un contact y porte son numéro de piste, suivi du type de matériel s'il a été identifié, par exemple « C14 · … ». Un contact que vous avez perdu de vue garde le nom sous lequel vous le connaissiez ; s'il n'en avait pas, la ligne indique « contact perdu de vue ». Pour la vérité des deux camps, consultez la **Chronologie**.

La liste **Munitions** compte les missiles, bombes et torpilles tirés, et les rafales des canons comptées comme des coups.

## 16.4 L'onglet « Chronologie »

La chronologie donne, dans l'ordre du temps, les événements du journal des engagements qui ont produit un effet : les coups au but, les avaries et les pertes, pour les deux camps. Chaque ligne commence par l'heure de la simulation, suivie du texte de l'événement, sous la même forme que dans le journal des engagements (chapitre 8).

![La chronologie du débriefing : chaque ligne donne l'heure et l'événement, ici des munitions abattues par la défense d'une force navale (Chronology)](img/debrief-chrono.webp)

Les unités perdues hors combat, par exemple un avion à court de carburant ou qui s'est écrasé, apparaissent à la fin de la liste sous la forme « … perdu hors combat (carburant épuisé, écrasement) ». Leur heure n'est pas connue : elle est remplacée par un tiret.

Pour un scénario très long, la chronologie ne garde que les 400 événements les plus récents. Tant qu'aucun coup n'a porté, l'onglet indique « Aucun coup au but, avarie ni perte pour l'instant. »

La signification des différents résultats d'un tir relève du volume 2, chapitre 6.

## 16.5 L'onglet « Intentions de l'IA »

Cet onglet liste les décisions des commandants confiés à l'IA, des plus anciennes aux plus récentes. Chaque ligne donne l'heure, le camp qui a décidé, puis la décision en clair.

Une barre de quatre boutons filtre la liste par niveau de décision : **Toutes**, **Théâtre**, **Opératif**, **Tactique**. Si aucune décision n'a été prise, ou si aucun camp n'est confié à l'IA, l'onglet indique « Aucune décision de l'IA enregistrée. »

En cours de simulation, la fenêtre **Décisions de l'IA** (chapitre 10) montre les mêmes décisions au fil de l'eau. Les trois niveaux, et la façon de lire ces décisions, sont expliqués dans le volume 3.

:::conseil
Après une simulation perdue, filtrez l'onglet sur **Théâtre**, puis lisez la chronologie à côté : vous verrez à quel moment le commandant adverse a choisi son effort principal, et ce que cela vous a coûté. C'est la façon la plus rapide de comprendre ce qui s'est passé.
:::

## 16.6 La fenêtre « Bilan des pertes »

La fenêtre **Bilan des pertes** suit les pertes pendant la simulation, sans ouvrir le débriefing. Elle s'ouvre par le menu **Fenêtres › Bilan des pertes** ou par la touche **F12**, et se met à jour toutes les quelques secondes.

![La fenêtre Bilan des pertes, onglet des munitions tirées (Losses summary, Rounds)](img/losses-rounds.webp)

En tête, les deux mêmes cadres que dans le débriefing : **Reçues** (vos unités détruites, puis « … détruit(s) · … endommagé(s) ») et **Infligées** (les unités adverses détruites, puis « … détruit(s) · … endommagé(s) · … touché(s) »). Le cadre **Infligées** de cette fenêtre compte en plus les contacts simplement touchés.

Trois boutons choisissent la liste affichée : **Reçues**, **Infligées** et **Munitions**. Leurs colonnes sont celles décrites en 16.3. Une liste vide l'indique : « Aucune perte », « Aucun coup au but observé » ou « Aucun tir ».

Un clic sur une ligne des listes **Reçues** et **Infligées** vous mène à l'événement :

- pour une de vos unités, il la sélectionne et centre la carte sur elle ;
- pour un contact adverse, il centre la carte sur la position où il a été touché.

La ligne du bas rappelle la règle qui vaut pour toute la fenêtre : « Les pertes infligées sont celles que vos capteurs et vos tirs ont constatées, pas la vérité du terrain. » Un coup au but que vous n'avez pas observé n'y figure pas ; un contact que vous croyez détruit peut ne pas l'être. La façon dont votre camp évalue les coups portés relève du volume 2, chapitre 6.

:::conseil
Gardez la fenêtre **Bilan des pertes** ouverte dans un coin de l'écran pendant les phases de combat. Vous voyez en un coup d'œil ce que vous avez perdu et ce que vous avez tiré, sans avoir à parcourir le journal des engagements.
:::

## 16.7 Le rejeu

Le rejeu fait revivre la simulation sur la carte, depuis son début jusqu'à l'instant où vous l'ouvrez : les déplacements des unités, les contacts, les munitions en vol et les coups au but repassent tels qu'ils se sont produits. Il sert à comprendre après coup ce qui s'est passé, par exemple pour revoir une attaque sous les yeux de l'adversaire.

Le rejeu s'ouvre de deux façons :

| Geste | Quand |
|---|---|
| bouton **Rejeu** du débriefing, à côté des onglets | à tout moment, simulation en cours ou terminée |
| menu **STORM › Rejeu** | à tout moment |

À l'ouverture, la simulation se met en pause et une barre de rejeu apparaît au bas de la carte. Tant que le rejeu reste ouvert, la carte montre le rejeu et non la simulation en cours, et aucun ordre n'est transmis à vos unités : un ordre donné sur la carte est refusé avec le message « Rejeu ouvert : fermez-le pour donner des ordres à la simulation. ». Le rejeu ne modifie en rien la simulation en cours : quand vous le fermez, vous la retrouvez exactement où vous l'aviez laissée, toujours en pause.

### 16.7.1 La barre de rejeu

De gauche à droite :

| Élément | Rôle |
|---|---|
| **⏮** | revient au début de la simulation |
| **▶ / ❚❚** | lance ou met en pause la lecture ; la touche Espace et le bouton de lecture de la barre du temps font de même |
| vitesse | temps simulé par seconde réelle, de ×1 (temps réel) à ×10 min/s ; les boutons **+** et **−** de la barre du temps la changent aussi |
| curseur de temps | position de la lecture entre le début et la fin du rejeu ; faites-le glisser pour sauter à un instant |
| heure | heure simulée affichée, suivie de l'heure de fin du rejeu |
| regard | **Ares (vérité)**, **Vue du camp bleu** ou **Vue du camp rouge** |
| **✕** | ferme le rejeu et rend la carte à la simulation |

Pendant le rejeu, la barre du temps du haut de l'écran affiche « rejeu » et la vitesse choisie à la place de la compression.

Un saut en arrière est presque immédiat. Un saut loin en avant demande de recalculer la simulation jusqu'à l'instant choisi : la barre l'indique (« calcul jusqu'à … ») et la carte suit le calcul jusqu'à l'instant demandé. Arrivée à la fin, la lecture s'arrête ; un nouvel appui sur **▶** reprend depuis le début.

### 16.7.2 Les regards

- **Ares (vérité)** montre toutes les unités des deux camps et toutes les munitions, comme le mode Ares (chapitre 10).
- **Vue du camp bleu** et **Vue du camp rouge** montrent ce que ce camp voyait à cet instant : ses propres unités, ses contacts tels que ses capteurs les tenaient, ses munitions et celles qu'il détectait.

Comparer la vue de l'adversaire à la vérité est la meilleure façon de savoir quand vous avez été détecté, et ce que l'adversaire ignorait.

### 16.7.3 Rejeu et sauvegardes

Une sauvegarde garde ce qu'il faut pour rejouer la simulation depuis son début : vous pouvez charger une sauvegarde, puis ouvrir le rejeu. Une sauvegarde faite avec une version plus ancienne de STORM se rejoue seulement à partir de l'instant où elle a été faite ; la barre l'indique (« depuis la sauvegarde chargée (format ancien) »).

Le rejeu s'arrête à l'instant où il a été ouvert. Pour revoir la suite d'une simulation qui a continué, fermez-le et ouvrez-le de nouveau.

## 16.8 La graine de la simulation

Tout ce qui relève du hasard dans STORM dépend d'un nombre, la **graine** de la simulation. Le moteur n'a pas d'autre source de hasard : chaque tirage au sort (une détection, un coup au but et ses effets, une réaction de l'IA, la dispersion d'une mine, l'efficacité d'un brouillage…) est calculé à partir de cette graine.

**Même graine, même simulation.** Avec la même graine, le même scénario, la même base de matériels, les mêmes options de réalisme et les mêmes ordres donnés aux mêmes instants, la simulation se déroule exactement de la même façon, à chaque fois et sur tout ordinateur.

**Autre graine, autre déroulement.** Avec une autre graine, les tirages au sort changent : un radar détecte un peu plus tôt ou plus tard, un missile atteint ou manque sa cible, l'IA choisit une autre réaction. Ces écarts s'additionnent, et le déroulement comme le résultat divergent.

Le nombre lui-même n'a aucun sens : il n'y a ni bonne ni mauvaise graine, seulement des suites de tirages différentes.

**À quoi elle sert :**

- rejouer un scénario autrement, en changeant de graine, pour voir ce que donnent d'autres tirages ;
- reproduire une simulation à l'identique, pour comprendre ce qui s'est passé ou pour signaler un défaut (indiquez alors la graine, le scénario et la version de STORM) ;
- éprouver un plan : un plan qui ne réussit qu'avec une graine dépend de la chance. Dans l'éditeur, **Tester 10 min** joue le début du scénario avec plusieurs graines (volume 4, 2.14).

**Où la lire, où la saisir.** La graine figure dans le briefing et dans la barre d'outils du débriefing (« Graine : … »), et l'info-bulle de la barre de rejeu la rappelle. Pour en choisir une, saisissez-la dans le champ **Graine** de la fiche du scénario, à l'écran d'accueil, avant de cliquer sur le bouton de lancement. Le champ accepte un nombre décimal, ou hexadécimal précédé de `0x`. Laissé vide, il garde la graine prévue par le scénario, indiquée en grisé dans le champ. En mode sans affichage, l'option `--seed <n>` du programme `storm` (sous-commandes `scenario`, `run`, `demo` et `bench`) remplace de même la graine prévue.
