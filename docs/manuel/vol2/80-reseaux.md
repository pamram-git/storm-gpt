# Réseaux, délais d'ordres et guerre électronique

## 8.0 Les réseaux de commandement

Ce chapitre décrit comment l'information circule dans votre camp : comment vos unités sont reliées entre elles (8.0), combien de temps mettent vos ordres à leur parvenir (8.1), comment l'adversaire peut brouiller vos radars et vos liaisons (8.2), et ce qui arrive quand la navigation par satellite est brouillée ou leurrée (8.3).

Tout cela est **facultatif** : un scénario dont les camps n'ont aucun moyen de communication, ou une partie lancée avec « Réseaux de commandement : désactivés », partage parfaitement l'image tactique et transmet les ordres sans délai. Les règles qui suivent s'appliquent dès qu'un camp a au moins un moyen de communication.

### 8.0.1 Principes

**Le réseau du camp.** Toutes les 5 secondes, STORM recalcule pour chaque camp le **graphe de ses liaisons** : deux unités sont reliées quand elles possèdent un moyen d'une même famille et que la liaison tient (portée, horizon, relief, brouillage). Le **réseau du camp** est le plus grand groupe d'unités reliées entre elles. Il a une **racine** : le poste de commandement du camp tant qu'il vit et émet, sinon le membre le mieux équipé.

**Ce qui passe par le réseau.** Deux choses :
- les **détections** de vos unités, qui n'arrivent à l'image du camp qu'avec le délai du chemin vers la racine (8.0.8) ;
- vos **ordres**, quand les délais d'ordres sont activés, avec le délai du chemin de la racine vers l'unité (8.1).

**La même règle pour l'IA.** Les unités de l'IA sont reliées selon les mêmes lois ; ses ordres voyagent par son réseau avec les mêmes délais.

### 8.0.2 Les moyens de communication

Chaque plateforme porte les moyens que la base lui attribue. Le moteur les range par famille ; seuls les moyens d'une même famille se parlent.

| Famille | Exemples | Portée | Mode de liaison |
|---|---|---|---|
| Radio phonie | postes VHF et UHF des navires, avions et véhicules | donnée de la base | vue directe (horizon, relief) |
| Radio de combat à onde de sol | postes VHF basse des unités terrestres dont la portée publiée dépasse l'horizon | donnée de la base | portée seule, sans horizon ni relief, quand les deux extrémités en ont un |
| Radio HF | postes HF au-delà de l'horizon | sans limite | par un nœud central du camp |
| Liaison de données tactique | une famille par type de liaison (Link 16 avec Link 16, etc.) | donnée de la base | vue directe |
| Terminal satellite militaire | | sans limite | par un nœud central, sous couverture d'un satellite du camp (8.0.4) |
| Terminal satellite commercial (Starlink) | | sans limite | par un nœud central (8.0.4) |
| Liaison de l'opérateur d'un drone | drones sans moyen propre | 300 km | vue directe vers toute unité du camp dotée d'un moyen de réseau |
| Radio de commande d'un drone FPV | | 10 km | vue directe vers l'opérateur ; 1 W, non chiffrée |
| Fibre optique d'un drone | | longueur de la fibre (donnée de la base, sinon 10 km) | sans vue directe, ni brouillage, ni interception |
| Liaison satellite de l'opérateur d'un drone | drones pilotés par satellite (Starlink ou satellite militaire) | sans limite | par la station sol du camp |

Chaque moyen porte aussi une **qualité** et une **latence** (données de la base) :

| Qualité | Ce qui passe | Libellé de la fiche |
|---|---|---|
| 1 | une position générale (compte rendu à la voix) | « position générale » |
| 2 | une image tactique | « image tactique » |
| 3 | une défense aérienne déportée (conduite de tir coopérative) | « défense aérienne déportée » |
| 4 | une défense antimissile | « défense antimissile » |
| 5 | une vidéo | « vidéo » |

| Latence | Délai d'un bond |
|---|---|
| lente | 300 s |
| normale (compte rendu à la voix), ou non renseignée | 60 s |
| rapide (cycle de type Link 11) | 12 s |
| quasi instantanée (Link 16, conduite de tir coopérative, liaisons de drones) | 4 s |
| défense antimissile | 1 s |

### 8.0.3 La liaison entre deux unités

:::fiche Liaison en vue directe
**Déclenchement** : à chaque recalcul du réseau (toutes les 5 s), pour chaque paire d'unités d'un camp qui ont un moyen de la même famille.
**Ce que fait l'unité** : la liaison tient si les trois conditions sont réunies : distance inférieure à la **plus courte** des deux portées ; les deux unités sont dans l'**horizon radio** l'une de l'autre ; entre deux unités au sol, le **relief** et la couverture (bois au-delà de 100 m, bâtiments) ne coupent pas la ligne de vue. La liaison prend la **qualité la plus basse** et la **latence la plus longue** des deux extrémités ; de plusieurs familles communes, la meilleure est retenue.
**Valeurs** : horizon 4 120 × (√h₁ + √h₂) m ; hauteur d'antenne : 3 m pour une unité au sol, l'altitude pour un aéronef (au moins 10 m), 15 m au-dessus de l'eau pour un navire.
**Réglage** : par le placement de vos unités et de vos relais. Un avion en altitude (guet aérien, ravitailleur, drone) relie des unités que le relief sépare.
**IA** : identique.
**Journal** : aucun ; calque « Réseaux de communication » de la carte (« Liaison de données », « Liaison phonie seule »).
**Limites** : pas d'affaiblissement progressif avec la distance (la liaison tient ou ne tient pas) ; le relief n'est testé qu'entre deux unités au sol ; pas de saturation du réseau ni de nombre maximal de participants.
:::

| Configuration | Horizon radio |
|---|---|
| Deux véhicules | ≈ 14 km (en terrain plat ; le relief décide souvent avant) |
| Deux navires | ≈ 32 km |
| Véhicule et avion à 3 000 m | ≈ 233 km |
| Navire et avion à 9 000 m | ≈ 407 km |

**Batteries sol-air.** Les radars, lanceurs et poste de commandement d'une même batterie sont toujours reliés entre eux à moins de 40 km (câble ou radio de conduite de tir), avec la qualité « défense aérienne déportée » et un délai de 4 s.

**Liaisons des drones.** Un drone sans moyen propre parle à son opérateur, dont le terminal sol est réputé se trouver avec les forces amies : il est relié à toute unité de son camp qui porte un moyen de réseau, en vue directe et à 300 km au plus (qualité « image tactique », 4 s). La radio d'un drone FPV et sa fibre optique le relient de même à son opérateur, jamais à un autre drone.

### 8.0.4 Au-delà de l'horizon : HF, satellites et sous-marins

**HF et satellites.** Les postes HF et les terminaux satellite ne relient pas les unités deux à deux : chaque unité qui en porte un est reliée à un **nœud central** de sa famille, sans limite de distance. Le délai d'un bond est partagé de part et d'autre du nœud. Une unité HF à l'autre bout du théâtre est donc dans le réseau, au prix d'un délai de 60 s par bond pour un poste à latence normale.

| Moyen | Condition |
|---|---|
| Poste HF | toujours, sauf brouillage (8.2) |
| Terminal satellite militaire | domaine spatial activé : un satellite de communications du camp (ou d'un allié) à plus de 10° au-dessus de l'horizon, non neutralisé par un brouilleur, et pas de brouilleur de liaisons satellite à proximité (8.2.4). Domaine spatial désactivé, ou aucun satellite de communications dans le scénario : toujours |
| Terminal Starlink | toujours ; avec l'option Starlink du scénario, seuls les terminaux du camp bleu fonctionnent, et ils deviennent brouillables |
| Liaison satellite d'un drone | comme le terminal correspondant ; relié à la station sol du camp (la première unité terrestre dotée d'un moyen de réseau) |

La couverture satellite est calculée chaque minute sur une grille de cellules de 2° autour du théâtre. La fiche d'unité indique « Liaison satellite : établie » ou « coupée (hors couverture ou brouillée) ».

**Sous-marins.** Un sous-marin ne communique qu'en surface ou à moins de 20 m d'immersion (mât d'antenne). Plus profond, il est hors réseau : voir 3.4.6 pour les ordres retenus et la vacation radio.

### 8.0.5 Racine, chemins et qualité

Une fois le graphe construit :

1. le **plus grand groupe** d'unités reliées est le réseau du camp (à taille égale, celui qui contient l'identifiant le plus bas) ;
2. sa **racine** est le poste de commandement du camp (désigné par le scénario) s'il vit et n'est pas en silence radio ; sinon le membre qui porte le moyen de meilleure qualité, puis un relais, puis l'identifiant le plus bas ;
3. chaque membre reçoit la **meilleure qualité** d'un chemin vers la racine (la qualité d'un chemin est celle de son plus mauvais bond), puis, à cette qualité, le **plus court délai** (somme des délais des bonds).

**Les autres groupes.** Un groupe d'au moins deux unités hors du réseau principal (une compagnie sur son réseau phonie, une patrouille d'avions sur sa liaison de données) n'est pas perdu : ses comptes rendus remontent par les échelons supérieurs, avec un bond de **30 s** de plus. Une unité seule, sans liaison avec personne, est **isolée**.

**Un poste de commandement sans moyen propre** (un bunker de commandement, par exemple) est réputé porter tous les moyens de son camp et relaie pour tous.

**Unité hors service.** Une installation mise hors d'action (un poste de commandement touché) sort du réseau jusqu'à sa remise en état.

La fiche d'unité affiche la ligne « Réseau » :

| Affichage | Signification |
|---|---|
| « relié · racine du réseau » | l'unité est la racine |
| « relié · {qualité} · {délai} s » et « par {unité} » | qualité et délai du chemin, et l'unité suivante vers la racine |
| « isolé » | hors de tout réseau : ses détections ne remontent pas, ses ordres attendent |
| « silence radio » | voir 8.0.6 |
| « partage parfait » | réseaux désactivés, ou camp sans moyen |

La section « Communications » de la fiche détaille les moyens : portée (« sans limite » pour la HF et les satellites), délai (« {n} s par relais »), « résiste au brouillage », « relais ».

### 8.0.6 Silence radio

Une unité en **silence radio** (bouton « Silence radio » de la fiche, « Émettre » pour le lever) :

- **reçoit** : elle garde sa place dans le réseau, reçoit les ordres et peut tirer sur les contacts qu'on lui transmet ;
- **ne transmet pas** : ses détections restent dans sa mémoire locale (30 s) et n'arrivent pas à l'image du camp ;
- **ne relaie pas** : les unités qui passaient par elle doivent trouver un autre chemin, ou deviennent isolées ;
- **n'est pas entendue** par les détecteurs capables d'écouter les communications (5.2.2).

Une racine en silence radio cède sa place : le poste de commandement n'est racine que s'il émet.

:::conseil
**Qui relaie s'expose.** Toute unité qui transmet une détection ou relaie pour une autre est audible pendant 10 s par les écoutes ennemies. Mettez en silence radio les unités qui doivent rester cachées (embuscade, reconnaissance avancée) et dont les détections peuvent attendre, mais vérifiez d'abord sur le calque « Réseaux de communication » qu'elles ne relaient personne.
:::

### 8.0.7 Réglages de réalisme

Le réglage « Réseaux de commandement » (Options › Réalisme, fixé au lancement de la simulation et enregistré avec elle) a trois valeurs :

| Valeur | Effet |
|---|---|
| **complets** (par défaut) | toutes les règles de ce chapitre : relief entre unités au sol, écoute des communications, recalcul toutes les 5 s |
| **simplifiés** | portée et horizon seulement (pas de relief), pas d'écoute des communications, recalcul toutes les 30 s ; liaisons d'armes et conduite de tir coopérative conservées |
| **désactivés** | image partagée parfaitement dans chaque camp, ordres sans délai, comme si aucun camp n'avait de moyen |

Le texte de la fenêtre le résume : « Complets : relief entre unités au sol, écoute des communications. Simplifiés : portée et horizon seulement, recalcul toutes les 30 s. Désactivés : image partagée parfaitement, ordres sans délai. »

Le réglage « Délais d'ordres » est décrit en 8.1.

### 8.0.8 Le partage de l'image

**Remontée d'une détection.** Une détection faite par un membre du réseau arrive à l'image du camp après le **délai de son chemin** vers la racine (immédiatement s'il est inférieur à 1 s). Pendant ce temps, l'objet a pu bouger : l'erreur de la mesure est élargie de la moitié de la distance qu'il a pu parcourir.

| Milieu de l'objet | Vitesse retenue pour élargir l'erreur |
|---|---|
| Air | 250 m/s |
| Terre | 10 m/s |
| Surface et sous-marin | 8 m/s |

Exemple : un chasseur vu par un navire relié à la racine par un chemin de 60 s arrive dans l'image avec 7,5 km d'erreur supplémentaire. Une liaison de données à 4 s n'ajoute que 500 m.

**Compte rendu à la voix.** Un chemin de qualité « position générale » ne transmet qu'une position approchée : l'erreur d'une position est portée à **1 km au moins**, et celle d'un relèvement est doublée.

**Unités hors réseau.** Une unité isolée, en silence radio ou sans aucun moyen de communication dans un camp qui en a ne transmet rien : ses détections ne servent qu'à elle-même, pendant 30 s.

**Tirer sur un contact transmis.** Une unité reliée tire d'elle-même :
- sur ce qu'elle a vu elle-même dans les 30 dernières secondes ;
- sur un contact de l'image si elle est reliée par un chemin de qualité « image tactique » au moins ;
- avec un missile qui exige un canal de conduite de tir, sur un contact distant seulement par un chemin de qualité « défense aérienne déportée », sinon sur une cible tenue par sa propre batterie.

Un ordre d'attaque porte le contact avec lui : il passe outre ces conditions.

**Liaison d'arme.** Un missile doté d'une liaison de données de guidage n'est recalé en vol que tant que son lanceur vit et le tient en portée et sous son horizon ; un missile connu pour n'en avoir aucune vole vers le point visé au départ et y cherche sa cible.

:::fiche Remontée des détections
**Déclenchement** : chaque détection d'une unité d'un camp relié.
**Ce que fait l'unité** : elle transmet sa détection par son chemin vers la racine (et devient audible 10 s), sauf si elle est isolée ou en silence radio ; elle la garde 30 s en mémoire locale dans tous les cas.
**Valeurs** : délai du chemin ; élargissement de l'erreur selon le tableau ; 1 km minimum à la voix (valeurs de jeu).
**Réglage** : « Réseaux de commandement » ; silence radio.
**IA** : identique.
**Journal** : aucun.
**Limites** : vous voyez l'image complète du camp, y compris ce qu'une unité isolée ne reçoit pas ; une unité sans aucun moyen de communication dans un camp relié reçoit ses ordres sans délai et transmet ses détections sans délai, comme hors réseau (lot M30a) ; pas de saturation des liaisons ni de priorités de messages.
:::

### 8.0.9 Brouillage et opérations cyber

Le brouillage des communications dégrade ou coupe les liaisons (8.2.3). Une opération cyber de type « coupure de réseau » empêche une famille de moyens du camp visé de transmettre pendant sa durée ; une opération « brouillage du commandement » ajoute 5 minutes à ses ordres (8.1).

### 8.0.10 Limites

- Pas de propagation ionosphérique fine : la HF relie tout le théâtre sans condition.
- Pas de saturation ni de débit : un réseau transmet tout, quel que soit le nombre de participants.
- Pas de transmission très basse fréquence vers les sous-marins profonds, pas de bouée de communication.
- Les groupes hors du réseau principal sont reliés par un bond forfaitaire de 30 s, sans moyen réel.
- La liaison tient ou ne tient pas : pas de dégradation progressive avec la distance, seulement sous le brouillage.
