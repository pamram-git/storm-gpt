# STORM — TA-08, recette du tutoriel drones

## Bilan court

Deux fichiers de scénario, deux dictionnaires anglais et cette recette. La version joueur commence sans mission. La version bis propose deux missions de reconnaissance, activées par le journal. Le terrain d’exercice, les équipes et leurs positions sont fictifs. L’atelier FPV est une action de jeu facultative sur une cible d’exercice distincte.

La version joueur tourne pendant 60 minutes. La bis se termine à six heures sur les cinq graines et les dix événements s’y déclenchent. L’atelier facultatif a été vérifié séparément par injection de la commande de jeu : cinq actions FPV aboutissent à une résolution, dont une réussie.

## Forces et objectifs

| Camp | Unités de jeu | Objectif |
|---|---|---|
| Bleu | Vigie 1 et Vigie 2, deux drones Vector d’observation. PC-École, véhicule de liaison. Pion-FPV, unité de jeu pour l’atelier facultatif. | Préserver le PC-École, 5 points. Exercice pédagogique en deux temps avec observation puis relève. |
| Rouge | Témoin, une balise terrestre fixe. Balise-Mobile, un drone sans armement sur un circuit. Cible-École, un véhicule immobile réservé à l’atelier. | Préserver la balise Témoin, 3 points. Les mouvements de la balise mobile sont scénarisés. |

Les unités d’observation sont en tir tenu. Le Pion-FPV peut recevoir un ordre explicite sur un contact identifié. Les consignes et les briefings sont bilingues dans le scénario. Les libellés de missions, d’objectifs et d’événements sont traduits dans les fichiers `i18n/`.

## Recette à l’écran

| Moment ou déclencheur | Ce qu’il faut voir |
|---|---|
| Début | Le journal affiche « Bienvenue ». Dans Missions et objectifs (F11), les deux drones bleus sont disponibles. La version joueur ne contient aucune mission. Dans la bis, les deux missions attendent leur activation. |
| T+1 min | Dans la bis, « Observer les balises » devient active. Dans la version joueur, le journal indique comment créer la mission et y affecter Vigie 1. |
| Entrée en zone nord | Le journal signale l’entrée d’un aéronef bleu dans la zone. Vérifier l’unité via sa fiche et comparer date, type et incertitude sur les pistes. |
| Vers T+7 min | « Balise mobile » apparaît. Vérifier que le contact peut changer de position et qu’une piste peut s’actualiser. Le décalage d’une minute au plus est tiré à partir de la graine. |
| T+14 min | La version joueur invite à créer la relève. La bis active « Relève d’observation ». À l’entrée d’un aéronef bleu dans la zone sud après T+14 min, vérifier son nom et son affectation. L’événement signale une présence dans la zone. |
| T+20 min | Atelier facultatif. Dans la liste des contacts, sélectionner Cible-École avec Pion-FPV et utiliser la commande de jeu **Attaquer**. Vérifier l’issue dans le journal. |
| T+45 min | Comparer journal et objectifs. |
| T+240 min | Comparer l’heure de la piste et l’heure de la simulation après le passage à la nuit. |
| T+350 puis T+360 min | Le journal annonce la fin. Le débriefing affiche les points et les pertes. |

## Essais sans affichage

Utiliser `storm scenario data/base/storm-base-osint.bin <fichier> <minutes> --seed N`. Donner **361 minutes** au programme pour laisser le moteur constater la fin scénarisée à T+360. `STORM_EVENTS=1` affiche le déclenchement des événements et `STORM_SHOTS=1` les tirs enregistrés.

| Graine | Apparition de la balise | Points bleu–rouge | Pertes bleu / rouge | Tirs automatiques | Atelier FPV sur ordre séparé | Empreinte de la bis |
|---:|---:|---:|---:|---:|---|---|
| 808 | 7,6 min | 5–3 | 0 / 0 | 0 | Manqué | `07ba4625d5f65c06` |
| 809 | 7,3 min | 5–3 | 0 / 0 | 0 | Manqué | `069c47540f4de0c9` |
| 810 | 7,0 min | 5–3 | 0 / 0 | 0 | Manqué | `f09fa0711441042d` |
| 811 | 7,3 min | 5–3 | 0 / 0 | 0 | Réussi | `3a8c4c5ae6ed2dff` |
| 812 | 6,7 min | 5–3 | 0 / 0 | 0 | Manqué | `832b3e2e53bd2c4f` |

- Sans ordre joué dans la bis, les deux appareils atteignent leurs zones vers T+5,8 et T+15,6 min. La partie se termine à T+360 min pour chaque graine. Aucun drone abattu. La répétition de la graine 808 reproduit l’empreinte `07ba4625d5f65c06`.
- Version joueur à T+60 min, graine 808. Empreinte `f46d9a1571ec1bc8`, aucun tir. Les messages qui attendent l’entrée d’un drone en zone restent en attente sans mission du joueur.
- Atelier séparé. À l’ouverture de l’atelier, le test local utilise l’API du moteur pour jouer la commande `Attack` sur la piste Cible-École. Il observe une résolution FPV par graine. La colonne Atelier donne cette issue, distincte du verdict de la bis.
- Les trois clés de plateforme sont présentes dans l’export JSON de la base compilée. Les deux TOML chargent. Les 10 messages de chaque variante disposent des deux langues, et tous les libellés attendus figurent dans les dictionnaires anglais.
- `cargo clippy --release --all-targets -- -D warnings` passe. Le banc de référence retrouve `212722c3450212c3`.

## Limites et points à voir

- Les conditions déclaratives disponibles signalent ici une entrée en zone. Le message ne certifie pas l’identification d’un contact particulier ni l’unité qui l’a identifié.
- Le verdict attribue les points aux objectifs de préservation. Les cinq graines contrôlent le déroulé et le déterminisme du tutoriel. Elles ne calibrent pas un taux de victoire au combat.
- L’atelier FPV passe par un ordre explicite. Le lancement automatique de la bis ne donne pas cet ordre au joueur.
- Le scénario traite la reconnaissance, le suivi des pistes, la relève et la commande de jeu FPV. Il ne comprend pas la chaîne artillerie-drone, les munitions rôdeuses, le brouillage ni les raids du brief initial.
- Reste à vérifier dans l’interface la lisibilité de l’ordre des consignes, le sélecteur d’attaque de l’atelier et le rendu des deux langues.
