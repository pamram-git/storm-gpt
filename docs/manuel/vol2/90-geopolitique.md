# Géopolitique et cyber

## 9.0 Géopolitique

La géopolitique encadre la guerre que vous menez : une **échelle d'escalade** fixe ce que votre camp a le droit de faire, une **autorité politique** accorde ou refuse les montées, trois **jauges** mesurent le soutien dont vous disposez, et les actes commis au-delà de ce qui est permis se paient. Ce sont des règles de simulation, volontairement abstraites : STORM ne simule ni diplomatie, ni économie, ni population.

Le module est **facultatif**. Il n'agit que dans les scénarios qui ont une section `[geopolitics]`, et seulement si **Options › Réalisme › Géopolitique et cyber** est actif. Désactivé, rien ne change : pas de niveaux, pas de jauges, pas de cyber (« La géopolitique n'est pas active dans ce scénario (section [geopolitics] absente, ou désactivée dans Options › Réalisme). »). Le panneau **Géopolitique** (menu Fenêtres, « Géopolitique et cyber ») regroupe deux onglets, « Escalade » et « Cyber » (9.1).

### 9.0.1 Les territoires

Chaque camp possède un **territoire** : les terres des pays de ses unités et de son alliance, découpées au cadre du théâtre (frontières de fait), plus les polygones ajoutés par le scénario (zones occupées, par exemple). Les terres des autres pays sont **neutres** ; la mer et l'espace aérien hors des terres n'appartiennent à personne. Un scénario peut aussi placer des unités d'un **camp neutre** : elles ne tirent jamais, aucun tir automatique ne les vise, et un tir que vous leur ordonnez compte comme une frappe sur un pays neutre, où qu'elles soient. La couche « Territoires » de la carte les montre, et le panneau indique « Territoire bleu : {0} · rouge : {1} ».

Le territoire est connu à environ 1 km près (maille de 0,01°). C'est la position **réelle** de la cible au moment du tir qui compte, non celle que croit le tireur.

### 9.0.2 L'échelle d'escalade

Quatre niveaux, du plus bas au plus haut :

| Niveau | Nom | Ce qu'il permet en plus |
|---|---|---|
| 1 | crise | riposter à une unité qui a tiré sur votre camp dans les 10 dernières minutes ; reconnaissance cyber |
| 2 | conflit limité | frapper les forces adverses **hors de leur territoire** (en mer, en l'air, sur votre sol) ; armes spatiales réversibles (éblouissement, brouillage) ; la plupart des opérations cyber |
| 3 | conflit ouvert | frapper les forces adverses **sur leur territoire** ; paralysie cyber d'une base |
| 4 | frappes en profondeur | frapper les **installations fixes** sur le territoire adverse (bases, dépôts, postes de commandement) ; tir antisatellite |

L'arme nucléaire reste hors de la simulation. La défense contre une munition en vol (interception d'un missile, d'une bombe) est toujours permise, à tout niveau. Une frappe sur un **pays neutre** n'est permise à aucun niveau.

:::fiche Niveau qu'exige un tir
**Déclenchement** : chaque tir d'une unité de l'un des deux camps (départ d'une munition ou tir direct), chaque mine posée, chaque emploi d'une arme spatiale, chaque opération cyber attribuée (9.1).
**Ce que fait l'unité** : le moteur détermine le niveau que l'acte exige, dans cet ordre : cible en pays neutre ou unité du camp neutre, hors échelle ; cible qui a tiré sur le camp depuis moins de 10 min, niveau 1 ; cible hors du territoire adverse, niveau 2 ; cible sur le territoire adverse, niveau 3 ; installation fixe sur le territoire adverse, niveau 4.
**Valeurs** : fenêtre de légitime défense 10 min ; armes spatiales réversibles 2, tir antisatellite 4 ; une mine compte comme un acte à son point de pose : 2 hors du territoire adverse, 3 dedans, une seule fois par poseur et par seconde (hypothèses STORM).
**Réglage** : automatique.
**IA** : identique.
**Journal** : aucun pour un acte permis ; voir le dépassement (9.0.5).
**Limites** : un tir sur une unité adverse qui vient de vous tirer dessus n'exige que le niveau 1, même chez elle et même sur une installation.
:::

### 9.0.3 L'autorité politique

:::fiche Demander la montée, descendre
**Déclenchement** : bouton « Demander la montée » ou « Descendre » du panneau Géopolitique.
**Ce que fait l'unité** : une demande porte sur le niveau suivant ; la réponse vient après le **délai politique**. Elle est accordée si la légitimité internationale atteint alors le seuil, refusée sinon. Une seule demande à la fois ; « Retirer la demande » l'annule. Descendre d'un niveau est **immédiat** (ou retire la demande en attente).
**Valeurs** : délai politique 2 h et seuil de légitimité 40 par défaut ; le scénario les fixe (`delay_h`, `legitimacy_min`). Les réponses sont examinées toutes les 10 s.
**Réglage** : panneau Géopolitique, onglet « Escalade » ; niveau de départ par camp dans le scénario (`level`, « crise » par défaut).
**IA** : l'IA demande ses montées selon son profil (9.0.10).
**Journal** : « Passage au niveau « {0} » demandé à l'autorité politique » ; « Passage au niveau « {0} » accordé » ; « Passage au niveau « {0} » refusé : légitimité internationale insuffisante » ; « Désescalade : retour au niveau « {0} » ».
**Limites** : la descente ne fait pas descendre l'adversaire. Le niveau atteint par un dépassement ne se perd pas avec le temps.
:::

### 9.0.4 Le plafonnement des tirs

:::fiche Tir automatique sous le niveau autorisé
**Déclenchement** : tout tir que l'unité déciderait **d'elle-même** : engagement automatique (missiles, artillerie, canons, tir direct), défense de zone, armes libres.
**Ce que fait l'unité** : elle ne tire que si l'acte exige au plus le niveau autorisé de son camp. Sinon elle s'abstient, et cherche une autre cible.
**Valeurs** : sans objet.
**Réglage** : automatique.
**IA** : identique, et l'IA plafonne en plus **tous** ses tirs, y compris ses ordres d'attaque, ses missions offensives et ses salves déjà commandées (une salve dont la cible passe une frontière est interrompue).
**Journal** : aucun.
**Limites** : la défense contre les munitions n'est jamais plafonnée.
:::

Trois sortes de tirs, en revanche, sont des **ordres explicites** de votre part et ne sont pas plafonnés : les tirs des unités affectées à une mission **offensive** (balayage, frappe, suppression des défenses, attaque terrestre), le tir sur un contact désigné par un **ordre d'attaque**, et l'**ordre de tir** d'une salve. Ils partent, et s'ils exigent un niveau supérieur à celui qui est autorisé, ils constituent un dépassement.

:::attention
Une frappe aérienne ou une attaque terrestre que vous lancez sur le territoire adverse alors que vous n'êtes qu'au niveau 2 part bel et bien : c'est un dépassement, avec ses coûts et la réciprocité qu'il accorde à l'adversaire. Vérifiez le niveau autorisé avant de lancer une mission offensive près d'une frontière.
:::

### 9.0.5 Dépassement et réciprocité

:::fiche Dépassement
**Déclenchement** : un acte d'un camp exige un niveau supérieur à son niveau autorisé, ou frappe un pays neutre (vérifié chaque seconde).
**Ce que fait l'unité** : l'acte a lieu ; il est compté. Le camp perd de la légitimité et de la cohésion, d'autant plus que le niveau franchi est haut ; l'adversaire, victime, gagne sur ses trois jauges. Surtout, **l'adversaire est aussitôt autorisé** à monter jusqu'au niveau atteint, sans demande ni délai (ses règles d'engagement ne changent pas pour autant). Une frappe sur un pays neutre coûte ses propres pénalités, sans réciprocité.
**Valeurs** (hypothèses STORM) :

| Événement | Légitimité | Opinion | Cohésion |
|---|---|---|---|
| Dépassement, par niveau franchi | −10 | 0 | −5 |
| Victime d'un dépassement | +5 | +5 | +5 |
| Frappe sur un pays neutre | −15 | −3 | −10 |

Les coûts ne sont comptés qu'**une fois par tranche de 10 min** pour un même niveau (sauf si un niveau plus haut est franchi) ; le compteur, lui, compte chaque acte.
**Réglage** : automatique.
**IA** : l'IA ne commet jamais de dépassement (9.0.4) ; elle profite de la réciprocité.
**Journal** : « Dépassement : acte de niveau « {0} », au-delà du niveau autorisé » ; « Frappe sur un pays neutre » ; chez l'adversaire, « L'adversaire a franchi le niveau « {0} » : vous pouvez y monter sans délai », avec l'arrêt automatique « Dépassement adverse ». Le panneau compte « {0} dépassement(s) » et « {0} frappe(s) sur un pays neutre ».
**Limites** : une salve de plusieurs missiles est un seul coût, mais chaque coup est compté.
:::

Exemple : vous êtes au niveau 2 ; une frappe que vous lancez touche une base aérienne adverse (niveau 4). Vous perdez 20 points de légitimité et 10 de cohésion, l'adversaire gagne 5 sur chaque jauge et peut désormais tirer sur vos propres bases.

### 9.0.6 Les jauges

:::fiche Jauges politiques
**Déclenchement** : examinées toutes les 10 s.
**Ce que fait l'unité** : chaque camp a trois jauges de 0 à 100 : **légitimité internationale**, **opinion nationale**, **cohésion des alliances**. Elles reviennent d'elles-mêmes vers leur valeur de départ, et bougent avec les événements :

| Événement | Légitimité | Opinion | Cohésion |
|---|---|---|---|
| Perte d'un aéronef, d'un navire ou d'un sous-marin | 0 | −2 | 0 |
| Perte d'une unité terrestre | 0 | −0,5 | 0 |
| Objectif atteint | 0 | +5 | +2 |
| Objectif manqué | 0 | −5 | −2 |
| Dépassement, frappe neutre, victime | voir 9.0.5 | | |
| Décisions, opérations cyber attribuées | voir 9.0.7 et 9.1 | | |

**Valeurs** : départ 60, 60, 70 par défaut (le scénario les fixe par camp : `legitimacy`, `opinion`, `cohesion`) ; retour vers le départ de 1 point par heure (hypothèses STORM).
**Réglage** : scénario.
**IA** : identique.
**Journal** : panneau Géopolitique, rubrique « Jauges », avec les repères des seuils ; arrêt automatique « Jauge critique » quand l'opinion passe sous 25 ou la cohésion sous 40.
**Limites** : les jauges ne dépendent pas des pertes civiles ni des dégâts collatéraux, qui ne sont pas simulés.
:::

Le **score politique** d'un camp est la moyenne de ses trois jauges ; il est affiché dans le panneau (« Score politique : bleu {0} · rouge {1} ») et au débriefing.

### 9.0.7 Les décisions

:::fiche Décisions du menu
**Déclenchement** : bouton « Prendre » d'une décision disponible, rubrique « Décisions » du panneau.
**Ce que fait l'unité** : la décision agit sur les jauges, aussitôt ou au bout d'un délai, puis n'est plus disponible pendant son temps de recharge.
**Valeurs** (hypothèses STORM) :

| Décision | Effet | Délai | Recharge |
|---|---|---|---|
| Communiqué | opinion +5 | immédiat | 6 h |
| Démarche diplomatique | légitimité +5, cohésion +5 | 4 h | 12 h |
| Mesure civile | légitimité +3, opinion +3 | immédiat | 12 h |

**Réglage** : panneau Géopolitique, onglet « Escalade ».
**IA** : l'IA prend ces décisions selon ses jauges (9.0.10).
**Journal** : « Décision prise : {0} » ; le panneau affiche « au bout de {0} h » et « disponible dans {0} ».
**Limites** : les effets s'additionnent sans plafond autre que 100 ; le retour vers la valeur de départ efface peu à peu un gain au-dessus du départ.
:::

### 9.0.8 Les seuils

:::fiche Défection des alliés
**Déclenchement** : la cohésion des alliances d'un camp passe sous 30.
**Ce que fait l'unité** : toutes les unités alliées du camp, c'est-à-dire celles d'une autre nation que sa nation principale, passent en **armes tenues**.
**Valeurs** : seuil 30 (hypothèse STORM).
**Réglage** : automatique.
**IA** : identique.
**Journal** : « Cohésion de l'alliance trop basse : les unités alliées passent en armes tenues » ; arrêt automatique « Jauge critique » dès 40.
**Limites** : la défection n'arrive qu'une fois et n'est pas levée si la cohésion remonte : vous pouvez rendre leurs règles d'engagement aux unités alliées une par une. Les unités alliées restent sous vos ordres et peuvent encore être attaquées.
:::

:::fiche Défaite politique
**Déclenchement** : l'opinion nationale d'un camp passe sous 15.
**Ce que fait l'unité** : le scénario prend fin, perdu par ce camp.
**Valeurs** : seuil 15 (hypothèse STORM).
**Réglage** : automatique.
**IA** : identique.
**Journal** : « L'opinion nationale s'est effondrée : défaite politique » ; fin « le camp {0} a perdu le soutien de son opinion nationale ».
**Limites** : aucune.
:::

### 9.0.9 Les événements du scénario

Le scénario peut prévoir des événements politiques, déclenchés chacun une fois quand toutes leurs conditions sont réunies : une heure (`at_h`), une jauge d'un camp au-dessous ou au-dessus d'une valeur (`gauge`, `below`, `above`), un niveau autorisé atteint (`level_at_least`). Leurs effets : un message pour tous (`message`), une variation des jauges d'un camp (`change`), un niveau imposé (`set_level`, qui annule la demande en attente), l'arrivée de renforts tenus hors du monde jusque-là (`reinforce`), un pays neutre qui rejoint un camp et dont le territoire bascule (`join`), une fin de simulation (`end` : victoire d'un camp ou match nul). Un événement porteur d'un message déclenche l'arrêt automatique « Événement du scénario ».

### 9.0.10 Ce que fait l'IA

:::fiche Escalade (IA)
**Déclenchement** : toutes les 3 min, quand la géopolitique est active, que le camp de l'IA est sous le niveau 4, sans demande en attente, avec une légitimité d'au moins 5 points au-dessus du seuil, et qu'un contact ennemi se trouve à moins de 100 km de l'une de ses unités.
**Ce que fait l'unité** : selon son profil, elle demande le niveau suivant à l'autorité politique :

| Profil | Règle de demande |
|---|---|
| Agressif | une demande toutes les 30 min au plus, jusqu'au niveau 4 |
| Méthodique | une demande toutes les 6 h au plus, jusqu'au niveau 3 |
| Opportuniste | dès que l'adversaire est autorisé plus haut qu'elle ; sinon une demande toutes les 6 h au plus si sa légitimité atteint 60 |
| Prudent | jamais (la réciprocité d'un dépassement adverse la fait monter quand même) |

**Valeurs** : celles du tableau ; contact à 100 km (hypothèses STORM).
**Réglage** : profil de l'IA (scénario).
**IA** : c'est le comportement de l'IA.
**Journal** : « Demande à l'autorité politique de passer au niveau {0} ».
**Limites** : l'IA ne descend jamais d'elle-même.
:::

:::fiche Décisions (IA)
**Déclenchement** : toutes les 10 min, pour une IA vétéran ou expert.
**Ce que fait l'unité** : elle prend un **communiqué** si son opinion est à plus de 10 points sous son départ ; une **démarche diplomatique** si sa légitimité est à moins de 15 points du seuil ou sa cohésion sous 45 ; une **mesure civile** si son opinion est sous 35 ; chaque fois que la décision est disponible.
**Valeurs** : celles de la règle (hypothèses STORM).
**Réglage** : difficulté.
**IA** : c'est le comportement de l'IA ; une recrue n'en prend aucune.
**Journal** : « Communiqué pour soutenir l'opinion » ; « Démarche diplomatique pour la légitimité et la cohésion » ; « Mesure civile pour l'opinion ».
**Limites** : aucune anticipation : l'IA réagit à ses jauges, elle ne les prépare pas.
:::

Enfin, l'IA ne commet **jamais de dépassement** : tous ses tirs sont plafonnés (9.0.4), son artillerie épargne les cibles qu'elle ne peut frapper (4.6.6), ses brouilleurs de liaisons satellite restent éteints sous le niveau 2 et ses tirs antisatellites attendent le niveau 4. Ses opérations cyber sont décrites en 9.1.

:::conseil
L'IA ne frappera jamais votre territoire tant que vous ne l'y autorisez pas, ni par l'autorité politique, ni par un dépassement de votre part. Un sanctuaire peut ainsi tenir toute une simulation face à une IA prudente ; face à une IA opportuniste, votre propre montée l'entraîne aussitôt.
:::

### 9.0.11 Ce que vous voyez

Les événements géopolitiques apparaissent au Journal des engagements (filtre « Géopolitique ») et déclenchent quatre arrêts automatiques : « Dépassement adverse », « Intrusion cyber détectée », « Jauge critique », « Événement du scénario ». Le panneau montre l'échelle d'escalade (« niveau autorisé : {0} », le niveau de l'adversaire marqué « adversaire », la demande en cours « demandé, réponse dans {0} »), les jauges, les décisions et les compteurs de dépassements.

### 9.0.12 Limites

- Pas d'arme nucléaire, d'arme chimique ni de seuil nucléaire.
- Pas de négociation, de cessez-le-feu, de sanctions ni d'économie de guerre.
- Pas de population civile, de pertes civiles ni de dommages collatéraux : la frappe d'une ville n'a d'autre coût que celui de son niveau.
- Les pays neutres ne réagissent pas d'eux-mêmes ; ils ne changent de camp que par un événement du scénario. Les unités du camp neutre sont passives : elles ne tirent pas et leurs pertes ne comptent pour aucun camp.
- L'autorité politique ne tient compte que de la légitimité ; elle ne refuse jamais une descente.
