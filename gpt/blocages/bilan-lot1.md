# STORM — bilan du lot 1 « Blocages »

Base de travail `gpt/blocages` à `b3704951`. Livraison sur `gpt/blocages-lot1`. Le lot ajoute neuf entrées encyclopédiques dans la copie de la base et une règle FPV de jeu. Les fiches restent partielles pour leur emploi en scénario.

## Fiches

Les chemins sont relatifs à `gpt/blocages/storm-dbs/`. Chaque fiche a une description bilingue et un nom dans les deux tables `i18n/*/platforms.toml`. Aucune valeur de classe E pour les neuf entrées. Les valeurs de classe C sont celles de l’outil DBS et leurs notes sont traduites.

| Point | État, fichier et données laissées ouvertes |
|---|---|
| B1 — Tornado IDS | Partiel. `platforms/air/tornado-ids.toml` contient la géométrie, l’équipage, la masse à vide et le plafond du tableau IDS. La longueur de l’entrée anglophone correspond à une autre section de spécifications (GR4). Le tableau germanophone distingue IDS et ADV et sert de référence pour la longueur de l’IDS. Les équipements et les configurations d’emport restent à compléter. |
| B2 — Tornado ECR | Partiel. `platforms/air/tornado-ecr.toml` indique la filiation IDS, l’équipage et les dimensions communes sourcées. Les masses spécifiques, le localisateur et le chargement HARM restent ouverts. |
| B3 — Tigre UHT | Partiel. `platforms/air/tiger-uht.toml` contient la longueur du fuselage, le diamètre du rotor et l’équipage. L’identification du viseur de mât figure dans la description. Le moteur, les capteurs et les emports restent ouverts. |
| B5 — NH90 Sea Tiger | Partiel. `platforms/air/nh90-sea-tiger.toml` s’appuie sur Airbus pour la première livraison et sur les données de la famille NH90 pour les dimensions communes. Les masses et les modèles précis du sonar, du radar et des emports restent ouverts. |
| B6 — Sea Lynx Mk 88A | Partiel. `platforms/air/sea-lynx-mk88a.toml` inclut la variante allemande et son retrait, daté de décembre 2026 par la source anglophone. Airbus annonçait son remplacement progressif en décembre 2025. `nations` est donc vide conformément à la définition de service actuel. Les liens aux groupes aériens F123/F124 nécessitent une décision sur la date des scénarios historiques. Les données de propulsion, de capteurs et d’emports restent ouvertes. |
| B7 — Heron TP | Partiel. `platforms/air/heron-tp.toml` contient les dimensions, l’absence d’équipage à bord et les utilisateurs confirmés par la source germanophone. Le français et l’anglais distinguent la variante TP de la famille Heron. Les pages anglaise et allemande donnent 5 400 et 5 670 kg de masse maximale, respectivement. Cette valeur est laissée vide, comme les équipements et l’armement. |
| R11 — Parchim II | Partiel. `platforms/surface/parchim-ii.toml` contient la longueur, la largeur et le déplacement à pleine charge. GlobalMilitary recense cette classe dans la marine russe et Wikipédia rattache explicitement le projet 133.1M à la flotte de la Baltique. Les équipements et le tirant d’eau spécifique restent ouverts. |
| R9 — Tarantul III | Partiel. `platforms/surface/tarantul-iii.toml` contient la longueur et le déplacement à pleine charge, recoupés par une source spécialisée dont la fiche porte sur le Tarantul III. Les données propres aux séries et les équipements restent ouverts. |
| R8 — Nanuchka III | Partiel. `platforms/surface/nanuchka-iii.toml` contient la longueur, la largeur et le déplacement publiés pour la classe. L’entrée identifie le projet 1234.1. Les équipements et les différences entre bâtiments refondus restent ouverts. |

### Photos proposées

| Point | Auteur et licence | Photo |
|---|---|---|
| B1 | SSgt. David Nolan, USAF, domaine public | [Tornado IDS](https://commons.wikimedia.org/wiki/File:F-15C_Tornado_IDS_DFST8901717.JPEG) |
| B2 | TSgt. Brad Fallin, USAF, domaine public | [Tornado ECR](https://commons.wikimedia.org/wiki/File:Tornado_ECR_JaBoG_32_1997.JPEG) |
| B3 | KrisfromGermany, domaine public | [Tigre UHT](https://commons.wikimedia.org/wiki/File:TigerUHT1.jpg) |
| B5 | Julian Herzog, CC BY-SA 4.0 | [NH90 NFH italien, illustration de la cellule commune](https://commons.wikimedia.org/wiki/File:NHIndustries_NH-90_NFH_MM81581_(cropped).jpg) |
| B6 | Adrian Pingstone, domaine public | [Sea Lynx Mk 88A allemand](https://commons.wikimedia.org/wiki/File:Westland_WG-13_Super_Lynx_Mk88a_%28code_83%2B25%29_of_the_German_Navy_at_RIAT_Fairford_17July2017_arp.jpg) |
| B7 | MathKnight et Zachi Evenor, CC BY 4.0 | [Heron TP israélien](https://commons.wikimedia.org/wiki/File:IAF-Eitan--Independence-Day-2017-Tel-Nof-IZE-099.jpg) |
| R11 | Eduardo Raboso, CC BY-SA 3.0 | [Kazanets](https://commons.wikimedia.org/wiki/File:Kazanets.jpg) |
| R9 | Ministère russe de la Défense, CC BY 4.0 | [Dimitrovgrad](https://commons.wikimedia.org/wiki/File:Missile_boat_Dimitrovgrad_during_the_naval_parade._July_31%2C_2022.png) |
| R8 | Ministère japonais de la Défense, CC BY 4.0 | [Smerch après refonte](https://commons.wikimedia.org/wiki/File:Russian_corvette_Smerch_%28423%29%2C_after_upgrades_%282019%29.jpg) |

## B21 — règle de jeu FPV

L’ordre joueur « Attaquer » envoie l’unité vers le contact terrestre. L’arrivée est évaluée sur la carte à l’aide du rayon de contact déjà utilisé par le moteur (15 m horizontalement). Le résultat unique dépend alors du tirage déterministe dédié. L’hypothèse H est de 40 % de jour et 20 % de nuit avec l’équivalent de dégâts RPG-7 déjà présent dans la base. Le drone est consommé après succès ou échec. La perte de liaison ou l’atteinte de la limite de la fibre bloque la résolution. Journal français et anglais. Le tir automatique et les ordres d’attaque de l’IA ne déclenchent pas cette action.

Fichiers `crates/storm-core/src/engine/{fpv,mod,weapons}.rs`, `crates/storm-core/src/rng.rs`, `crates/storm-scenario/src/{arms,log}.rs`, `crates/storm-scenario/tests/fpv_attack.rs` et `data/i18n/{en,fr}.toml`.

L’ordre en cours, la charge de jeu et le résultat utilisent des structures déjà sauvegardées. Les variantes sérialisées de type de charge et d’événement sont ajoutées en fin d’énumération. **needs save format bump** avant intégration pour signaler aux exécutables antérieurs qu’ils ne peuvent pas lire les sauvegardes contenant ces variantes. Le numéro a été laissé à 67 dans ce lot.

## Sources et contrôle

Nouvelles entrées dans `sources/registre.toml` pour Panavia Tornado (Wikipédia EN et DE), Eurocopter Tiger (Wikipédia DE), la livraison du NH90 Sea Tiger (Airbus), Westland Lynx (Wikipédia EN), Heron TP (Wikipédia DE, comparée à IAI Eitan sur Wikipédia EN), Parchim et Nanuchka (Wikipédia EN), ainsi que Parchim et Tarantul III (GlobalMilitary). Les sources déjà inscrites pour le Tigre, le NH90 et le Tarantul ont été réemployées.

Wikipédia répondait HTTP 200 au contrôle préalable. Une première tentative d’accès aux articles avec le client Python a renvoyé 403. Les adresses suivantes ont répondu 200 au contrôle avec `curl`.

- [Tornado ECR](https://en.wikipedia.org/wiki/Panavia_Tornado_ECR), [Panavia Tornado](https://de.wikipedia.org/wiki/Panavia_Tornado) et [Eurocopter Tiger](https://de.wikipedia.org/wiki/Eurocopter_Tiger)
- [Westland Lynx](https://en.wikipedia.org/wiki/Westland_Lynx) et [IAI Heron TP](https://de.wikipedia.org/wiki/IAI_Heron_TP). La variante a aussi été vérifiée sur [IAI Eitan](https://en.wikipedia.org/wiki/IAI_Eitan)
- [Parchim](https://en.wikipedia.org/wiki/Parchim-class_corvette), [Tarantul](https://en.wikipedia.org/wiki/Tarantul-class_corvette) et [Nanuchka](https://en.wikipedia.org/wiki/Nanuchka-class_corvette)

Les liens Bundeswehr du brief pour le Tornado, le Sea Tiger et le Sea Lynx ont renvoyé 404. La page constructeur IAI a renvoyé HTTP 492.

- [Bundeswehr — Tornado](https://www.bundeswehr.de/de/ausruestung-technik-bundeswehr/luftsysteme-bundeswehr/pa-200-tornado)
- [Bundeswehr — Sea Tiger](https://www.bundeswehr.de/de/ausruestung-technik-bundeswehr/luftsysteme-bundeswehr/bordhubschrauber-nh-90-sea-tiger)
- [Bundeswehr — Sea Lynx](https://www.bundeswehr.de/de/ausruestung-technik-bundeswehr/luftsysteme-bundeswehr/bordhubschrauber-mk88a-sea-lynx-)
- [IAI — Heron TP](https://www.iai.co.il/p/heron-tp)

Le recalcul des fiches existantes touche seulement le texte de la note `height-length-v1` d’un groupe d’aéronefs. L’ajout de la fiche du Tornado IDS fait passer de 140 à 141 l’effectif entrant dans le calcul, avec la même valeur médiane arrondie et les mêmes hauteurs calculées. Les fichiers concernés sous `platforms/air/` sont `altius-u`, `anka`, `bayraktar-tb2`, `coyote-block-2`, `forpost-r`, `fpv-ru`, `fpv-ua`, `furia`, `gerbera`, `hermes-900`, `jas-39e`, `leleka-100`, `mi-24`, `mi-35m`, `mohajer-6`, `mq-9b`, `nh90-caiman-marine`, `nh90-tth`, `orion-inokhodets`, `orlan-10`, `orlan-30`, `patroller`, `protector-rg1`, `scaneagle`, `supercam-s350`, `tekever-ar3`, `vector-qs`, `watchkeeper` et `zala-421-16e` (`.toml`). Le commit de calcul contient aussi les traductions et la correction de l’équipage du Heron TP, qui empêche que le calcul lui attribue des leurres génériques d’avion habité.

Le contrôle DBS compte 651 références à des fichiers image absents dans la copie fournie et aucune autre erreur. Les 470 noms français à traduire et les 16 103 notes et justifications ont leur traduction anglaise, sans note périmée. Un second calcul ne modifie aucun fichier. La compilation de la copie DBS vers un fichier de contrôle produit 645 plateformes. Le binaire de base livré avec STORM est intact.

## Vérifications moteur

- `cargo test --release -p storm-core engine::fpv::tests` couvre le succès et les dégâts, l’échec, les seuils jour/nuit, la perte de liaison, la limite de fibre et la reprise avant et après résolution. Quatre tests réussis.
- Le filtre `engine::tests_v0b_` couvre les suites existantes de liaison et de fibre. Trois tests réussis.
- `cargo test --release -p storm-scenario --test fpv_attack` vérifie le chargement depuis la base intégrée, l’ordre d’attaque côté moteur et le journal dans les deux langues. Un test réussi.
- `cargo clippy --release --all-targets -- -D warnings` réussit.
- `./target/release/storm bench 2000 600` retrouve `212722c3450212c3` avec l’exécutable reconstruit, comme avec l’exécutable de départ. Le banc ne comporte pas d’action FPV.

## Décisions à prendre par P

- Valider les 40 % de jour, le multiplicateur de 0,5 de nuit et l’équivalent de dégâts de jeu pour B21.
- Confirmer l’usage historique du Sea Lynx Mk 88A dans les scénarios antérieurs au retrait avant de modifier les groupes aériens F123/F124.
- Valider l’illustration NFH italienne comme photo provisoire du Sea Tiger.
