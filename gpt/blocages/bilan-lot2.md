# STORM — bilan du lot 2 « Blocages »

Branche `gpt/blocages-lot2`, créée depuis le lot 1 publié à `661e7e85`. La copie DBS reçoit neuf entrées. Les munitions Hero‑120 et Harop restent descriptives, sans lanceur ni endurance de jeu. Le volume 2 du manuel reçoit la section 6.3, intitulée « Suivre un tir » en français et « Follow a shot » en anglais.

## Fiches

Les chemins sont relatifs à `gpt/blocages/storm-dbs/`. Chaque entrée comporte une description et un nom dans les deux langues. Aucune valeur de classe E n’a été ajoutée.

| Point | État, fichier et choix de saisie |
|---|---|
| B9 — NH90 Sea Lion | Partiel. `platforms/air/nh90-sea-lion.toml` décrit la version allemande de transport maritime et de sauvetage. La description reprend les **18 livraisons entre 2019 et 2023** confirmées par Airbus. Les trois dimensions sont des mesures de famille, rotor tournant. Le millésime 1995 et l’effectif de 525 du tableur ne décrivent pas la mise en service du Sea Lion. La date d’entrée en service opérationnel exacte, les masses, vitesses, carburant, autonomie, capacité cabine et références de propulsion ou de capteurs restent ouvertes faute de confirmation propre à la variante. Les emports repris de descriptions du NFH n’ont pas été attribués au Sea Lion. Le nombre présenté comme « 1000 par minutes » est une cadence, pas une dotation. |
| B4 — H145M LKH | Partiel. `platforms/air/h145m-lkh.toml` distingue le programme LKH du H145M générique. Airbus confirme la première livraison pour l’instruction en novembre 2024 et les deux Arriel 2E. La masse maximale 3 800 kg est celle du H145M actuel publiée par Airbus, retenue pour cette fiche récente. Aucun jeu de capteurs ni emport n’a été attribué à cette configuration. |
| B10 — H145M LUH SOF | Partiel. `platforms/air/h145m-luh-sof.toml` couvre le programme utilitaire allemand antérieur, identifié comme tel dans les sources, avec l’Arriel 2E de la famille H145M. La masse maximale du H145M actuel n’a pas été reportée sur cette variante. Masse, dimensions précises, optronique et emports restent ouverts. |
| B8 — CH‑53G/GS/GA | Partiel. `platforms/air/ch-53g.toml` représente le **G**. La longueur hors tout d’environ 27 m est celle publiée dans le tableau de famille. La description distingue les modernisations GS et GA. Les masses, la variante du moteur et les équipements ne sont pas repris d’un modèle voisin. |
| B13 — KZO | Partiel. `platforms/air/kzo.toml` reprend les dimensions et l’absence d’équipage à bord. Airbus confirme le rôle de reconnaissance et le soutien des systèmes existants. Moteur, optique et équipement de liaison restent ouverts. |
| D43 — Hero‑120 | Partiel. `munitions/hero-120.toml` identifie le matériel et son fabricant à partir d’UVision et Rheinmetall. Cette entrée est descriptive. Endurance, enveloppe, effet, guidage, configuration de lancement et listes de pays restent ouverts. La mention générique de classe C produite par l’outil découle de la catégorie et ne fournit aucun paramètre d’engagement. |
| D44 — Harop | Partiel. `munitions/harop.toml` identifie le matériel et sa filiation Harpy à partir de la page encyclopédique. La page constructeur a renvoyé HTTP 492. Le chiffre de neuf heures du tableur n’a pas été utilisé pour le moteur. Cette entrée est descriptive, sans configuration de lancement, portée, endurance, effet ni capteur opérationnel. |
| R10 — Grisha V | Partiel. `platforms/surface/grisha-v.toml` suit le tableau propre au projet **1124M**. Il donne 1 055 t à pleine charge, contre 980 t dans le tableau agrégé de Wikipédia. L’intitulé Grisha V est conservé suivant le brief et la légende de la photographie. La coque et le déplacement sont renseignés. Les équipements propres au projet restent ouverts. |
| R13 — Raptor | Partiel. `platforms/surface/raptor.toml` suit le tableau du projet **03160** pour la coque et le déplacement. Naval Technology arrondit la longueur à 17 m et donne une largeur de 4 m. La fiche conserve 16,9 m et 4,1 m, avec mention des écarts. Moteurs, hydrojets, capteurs et armes restent ouverts. |

### Photos proposées

| Point | Auteur et licence | Photo |
|---|---|---|
| B9 | u278, CC0 | [NH90 NTH Sea Lion de la marine allemande](https://commons.wikimedia.org/wiki/File:NH_Industries_NH90_NTH_Sea_Lion_Deutsche_Marine_(German_Navy).jpg) |
| B4 | Tim Rademacher, CC BY-SA 4.0 | [H145M allemand de la famille, illustration antérieure au LKH](https://commons.wikimedia.org/wiki/File:Tag_der_Bundeswehr_%281458%29_Airbus_H145M_%28cropped%29.jpg) |
| B10 | Matti Blume, CC BY-SA 4.0 | [H145M LUH SOF](https://commons.wikimedia.org/wiki/File:H145M_LUH_SOF,_ILA_2024,_Schoenefeld_(ILA44671).jpg) |
| B8 | Julian Herzog, CC BY 4.0 | [CH‑53G, ILA 2016](https://commons.wikimedia.org/wiki/File:84%2B99_Sikorsky_CH-53G_Super_Stallion_ILA_Berlin_2016_10.jpg) |
| B13 | Julian Herzog, CC BY 4.0 | [KZO, ILA 2012](https://commons.wikimedia.org/wiki/File:Rheinmetall_KZO_ILA_2012_1.jpg) |
| D43 | — | Aucune photo Commons de la variante exacte trouvée lors de la recherche. |
| D44 | Julian Herzog, CC BY 4.0 | [Harop au salon du Bourget, exemplaire de présentation](https://commons.wikimedia.org/wiki/File:IAI_Harop_PAS_2013_01.jpg) |
| R10 | U.S. Department of Defense, réf. DN-SN-91-02318, domaine public. Versé sur Wikipédia par Victor12 | [Projet 1124M](https://commons.wikimedia.org/wiki/File:Corvette_Grisha_V.jpg) |
| R13 | Andrewrabbott, CC BY-SA 4.0 | [Vedette Raptor](https://commons.wikimedia.org/wiki/File:Russian_Navy_Raptor_near_Kronstadt.jpg) |

## B14 — Manuel

Fait. `docs/manuel/vol2/63-suivre-un-tir.md` et `docs/manuel/en/vol2/63-suivre-un-tir.md` suivent l’ordre, l’attente, le départ, l’observation sur la carte, le guidage, le rôdage et la fin. Les deux `60-engagements.md` annoncent la section. Le manuel distingue l’annulation de l’ordre permanent du vol déjà engagé. Il précise aussi que « guidage perdu » est un résultat du tir direct guidé et qu’il faut quitter le filtre « tirs » pour retrouver certains coups au but.

Captures à prévoir pour une édition illustrée.

- Un tireur sélectionné, une munition survolée et le pointillé qui les relie.
- La fenêtre « Raisonnement de l’unité » avec un ordre en attente de liaison.
- Le journal d’une même salve sous les filtres « tirs » puis « tout ».

## Sources, contrôle et intégration

Sources ajoutées au registre DBS. Airbus pour la livraison du LKH, les caractéristiques du H145M et le KZO, Wikipédia DE pour le CH‑53 et les dimensions du KZO, UVision et Rheinmetall pour le Hero‑120, Wikipédia EN pour le Harop et la classe Grisha, RussianShips.info pour les deux projets navals et Naval Technology pour le Raptor. Les références déjà présentes sur le NH90 et le H145 ont été réemployées.

Wikipédia répondait HTTP 200 au contrôle préalable. Quelques adresses du brief ont échoué pendant le travail. Les dimensions du Raptor ont été vérifiées dans les deux sources de remplacement.

- HTTP 404. [Bundeswehr — LKH](https://www.bundeswehr.de/de/beschaffung/beschaffung-nutzung-truppe/beschaffung-leichter-kampfhubschrauber-5890338), [Bundeswehr — LUH SOF](https://www.bundeswehr.de/de/ausruestung-technik-bundeswehr/luftsysteme-bundeswehr/h145m-luh-sof).
- HTTP 429 sur l’article HTML, titre et liste d’images consultés via l’API Wikipédia. [Wikipédia — Raptor](https://en.wikipedia.org/wiki/Raptor-class_patrol_boat).
- HTTP 492. [IAI — Harop](https://www.iai.co.il/product/harop/).

Le contrôle DBS affiche « aucune » erreur hors images, 470 noms sur 470 et 16 150 notes sur 16 150 en anglais, sans traduction périmée. Le recalcul a touché uniquement les neuf nouvelles fiches. Ses résultats et les traductions sont isolés dans un commit. Un second calcul ne change aucun fichier.

La compilation de la copie DBS vers un fichier de contrôle produit 652 plateformes et 378 fiches d’armes ou de munitions. Les deux éditions HTML du volume 2 ont été construites. La section 6.3 compte 1 443 mots en français et 1 382 en anglais. La section et ses six sous-sections ont été vérifiées dans le sommaire de chaque édition. Aucun changement de moteur dans ce lot.

## Décisions à prendre par P

- Valider que `ch-53g` désigne la variante G dans les scénarios. Des entrées GS et GA séparées permettraient de traiter leurs différences.
- Valider les fiches Hero‑120 et Harop comme références de catalogue. Leur emploi en simulation reste ouvert et demanderait une règle de jeu abstraite dédiée.
- Choisir une photo du LKH exact et une photo libre du Hero‑120 pour remplacer ou compléter les propositions.
