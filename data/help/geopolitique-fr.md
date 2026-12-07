# Géopolitique et cyber

Avec la géopolitique, chaque camp agit sous une **autorité politique** : une échelle d'escalade fixe ce qu'il peut faire sans payer, trois jauges mesurent son crédit, et des équipes cyber mènent des opérations discrètes. Tout cela est une règle de simulation : aucune méthode réelle d'attaque informatique n'est représentée.

## Activer la géopolitique

- La géopolitique ne concerne que les scénarios qui ont une section `[geopolitics]` (voir le guide de création de scénario).
- Scénario intégré pour la découvrir : **« Crise sur la Baltique »** (les deux camps en crise, IA rouge opportuniste, ultimatum, renfort, entrée de la Suède au niveau 3, médiation).
- L'IA ne dépasse jamais son niveau autorisé ; elle demande la montée selon son profil et, en Vétéran et Expert, prend les décisions du menu et mène des opérations cyber.
- **Options › Options… › Réalisme › Géopolitique et cyber** : activée par défaut. Le réglage s'applique à la **prochaine** simulation. Désactivée, le scénario se déroule sans géopolitique.

## L'échelle d'escalade

Menu **Fenêtres › Géopolitique et cyber**, onglet **Escalade**.

| Niveau | Ce qui est permis sans dépassement |
|---|---|
| 1 Crise | l'autodéfense seulement : contre les munitions, et riposte contre une unité qui a tiré sur le camp depuis moins de 10 min |
| 2 Conflit limité | tir sur les forces adverses hors de leur territoire (en mer, en l'air, sur notre sol) ; armes spatiales réversibles |
| 3 Conflit ouvert | tir sur les forces adverses sur leur territoire |
| 4 Frappes en profondeur | tir sur les installations fixes de leur territoire ; missile antisatellite |

- **Demander la montée** : la réponse de l'autorité politique arrive après un délai (2 h par défaut). Elle est refusée si la légitimité est sous le seuil.
- **Descendre** : immédiat. Avec une demande en attente, le bouton la retire.
- **Tirs automatiques** : vos unités en armes libres ne tirent jamais au-dessus du niveau autorisé. Seul un **ordre explicite** peut le dépasser : un ordre de tir, un ordre d'attaque, ou une mission de balayage, de frappe, de suppression des défenses ou d'attaque terrestre.
- **Dépassement** : l'acte a lieu, mais il coûte en jauges, et l'adversaire peut monter sans délai au niveau que vous avez atteint. Frapper un **pays neutre** est toujours un dépassement.
- **Affichage › Territoires** montre le territoire de chaque camp (bleu, rouge) et les pays neutres (gris). Les frontières sont celles de Natural Earth, dans la vue « de facto ».

## Les jauges

| Jauge | Ce qu'elle déclenche |
|---|---|
| Légitimité internationale | sous le seuil (repère sur la barre), les demandes de montée sont refusées |
| Opinion nationale | sous 15 : défaite politique, fin de la simulation |
| Cohésion des alliances | sous 30 : les unités des pays alliés passent en armes tenues |

Ce qui les fait bouger :
- les dépassements et les frappes sur un pays neutre ;
- être victime d'un dépassement adverse, ce qui fait gagner des points ;
- les pertes d'aéronefs et de navires, plus coûteuses que celles des véhicules ;
- les objectifs atteints ou perdus ;
- les décisions du menu ;
- les opérations cyber qui vous sont attribuées.

Sans événement, chaque jauge revient lentement vers sa valeur de départ.

**Décisions** : communiqué (opinion +5, recharge 6 h), démarche diplomatique (légitimité et cohésion +5 au bout de 4 h, recharge 12 h), mesure civile (opinion et légitimité +3, recharge 12 h).

En fin de simulation, le **score politique** (moyenne des trois jauges) est affiché au débriefing, à côté du score militaire.

## Le cyber

Onglet **Cyber** de la même fenêtre. Pour lancer une opération : **clic droit sur un contact › Opération cyber**, puis choisir l'opération.

| Opération | Effet | Préparation | Durée |
|---|---|---|---|
| Reconnaissance | la position de la cible reste connue | 1 h | 2 h |
| Coupure de réseau | le réseau de la cible ne transmet plus pour son camp | 2 h | 30 min |
| Brouillage du commandement (poste de commandement) | ordres adverses retardés de 5 min | 2 h | 1 h |
| Neutralisation d'un radar | capteurs de la cible éteints | 3 h | 20 min |
| Paralysie d'une base (piste, abri, dépôt…) | avions au sol réarmés deux fois plus lentement | 4 h | 2 h |
| Produits spatiaux (station sol) | produits adverses retardés de 2 h | 3 h | 2 h |

- **Équipes** : chaque camp en a quelques-unes (2 par défaut). Une équipe est occupée pendant la préparation.
- **Réussite** : 60 %, avec 20 points de moins pour chaque opération déjà menée sur la même cible dans les 24 h.
- **Détection et attribution** : l'adversaire peut détecter l'opération, puis l'attribuer à votre camp quelques heures plus tard. Seule une opération **attribuée** compte pour l'escalade et coûte de la légitimité ; une opération non détectée reste un effet inexpliqué pour lui.
- **Posture défensive** :
  - renforcée : moins de réussite et plus de détection pour l'adversaire, mais vos ordres arrivent un peu plus tard ;
  - maximale : effet doublé, et l'une de vos équipes est mobilisée.

## Arrêts automatiques

Menu **Temps › Arrêts automatiques** :
- dépassement adverse ;
- intrusion cyber détectée ;
- jauge critique (opinion sous 25 ou cohésion sous 40) ;
- événement du scénario.

Le journal a un filtre **Géopolitique**.
