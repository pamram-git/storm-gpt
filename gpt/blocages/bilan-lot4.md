# STORM — bilan du lot 4 « Blocages »

Branche `gpt/blocages-lot4`, issue du lot 3 publié à `be806c63`. Six plateformes, trois munitions et un moteur ont été ajoutés dans la copie DBS. Les champs du modèle nécessaires au jeu sont renseignés ou calculés. Les analogies sont de classe E et les équipements génériques sont signalés dans leurs liens.

## 4A et 4B — Fiches jouables

Les chemins ci-dessous sont relatifs à `gpt/blocages/storm-dbs/`. Les équipes à pied suivent le modèle d’infanterie du catalogue. Ce modèle renseigne l’effectif, la visée, la dotation et la radio. Les masses, vitesses et portées propres aux projectiles figurent sur les fiches de munitions.

| Point | État, fichiers et choix |
|---|---|
| C3 — M72 LAW | Fait. `platforms/ground/m72-team.toml`, `munitions/m72.toml`. La désignation finlandaise 66 KES 12 est documentée. Effectif, viseur et dotation E par analogie avec l’équipe Panzerfaust 3, profil de projectile E inspiré de l’AT4, radio de combat générique. L’année citée correspond à la famille M72. |
| C4 — RGW 90 | Fait. `platforms/ground/rgw-90-team.toml`, `munitions/rgw-90.toml`. Les sources distinguent plusieurs variantes commerciales. La fiche de jeu représente la famille RGW 90, avec l’équipe et le projectile du Panzerfaust 3 comme analogues E et une radio de combat générique. L’affectation par pays reste ouverte. |
| C7 — MILAN 2 | Partiel sur l’affectation par pays, fiche jouable. `platforms/ground/milan-team.toml`, `munitions/milan.toml`. Effectif, viseur, dotation et profil de projectile E d’après le Spike LR, avec une radio de combat générique. Les sources consultées distinguent MILAN 2 et MILAN 3 sans établir l’affectation actuelle des deux versions par pays. |
| B12 — LUNA NG | Fait comme appareil d’évaluation. `platforms/air/luna-ng.toml`, `engines/luna-ng-piston.toml`. Dimensions, masse maximale, vitesse maximale, plafond et puissance du moteur à pistons viennent de la fiche LUNA NG. L’envergure renseignée est l’envergure publiée de 5,3 m, distincte de la largeur maximale de 5,34 m. Masse à vide et carburant de jeu E à partir du Hermes 900, ramenés au gabarit LUNA NG. Croisière, autonomie et distances E d’après le Vector. Le jeu utilise la boule EO du Vector et une radio générique. Les essais de janvier 2026 sont attestés. La date d’entrée en service, la référence industrielle du moteur et la liaison exacte restent à confirmer. Ce drone de reconnaissance a une configuration sans armement. |
| R7 — Buyan (projet 21630) | Fait. `platforms/surface/buyan.toml`. Dimensions, vitesse maximale et puissance publiées pour le 21630. La fiche retient 508 t à pleine charge, cohérentes avec les quelque 500 t de l’autre source. Hauteur, croisière et autonomie E d’après le Buyan-M. L’effectif de jeu est fixé à 32, dans la fourchette publiée de 29 à 36. Les A-190 et AK-630M sont reliés sur la base de la source, avec KPV et un viseur thermique de substitution et deux radios génériques. Le Grad-M, la Gibka et le radar propre à la classe restent ouverts. Le projet 21630 a sa propre clé et sa fiche est sans Kalibr. |
| R2 — Oscar II (projet 949A) | Fait pour le profil historique. `platforms/subsurface/project-949a.toml`. Dimensions et effectif d’après NTI. Les estimations de déplacement divergent selon les sources. La fiche retient la paire cohérente de 14 700 t en surface et 19 400 t en plongée publiée pour le 949A. Propulsion nucléaire documentée. Profil de déplacement, profondeur et autonomie de jeu E d’après le projet 885M. L’année d’entrée en service de 1986 est indicative pour le 949A, le millésime de 1980 des sources généralistes incluant le 949. Dotations de jeu avec P-700 et torpille générique TEST-71, sonar de substitution et radio HF générique. Le radar de surface et la configuration précise du sonar restent à confirmer. Les équipements du 949AM sont hors de ce profil historique. |

## 4C — Recontrôles et photos

| Point | Résultat |
|---|---|
| D13 — Katran | Fiche laissée en attente. L’article de Militarnyi est antérieur au 4 décembre 2026 et ne documente pas les trois mesures pour la variante visée. Aucun résultat plus récent ne réunissait dimensions, masse et vitesse pour cette variante. Le Katran X1 ukrainien est un homonyme. [Militarnyi](https://militarnyi.com/en/news/diu-reveals-details-of-russian-naval-drones-from-skanda-to-kamikaze-usvs/) |
| D17 — Morok | Fiche laissée en attente. Les points de départ datent d’avril 2026 et de novembre 2023. Aucune publication plus récente vérifiée ne donne ensemble dimensions, masse et vitesse. [ArmyInform](https://armyinform.com.ua/2026/04/14/lyutyj-morok-fp-1-yaki-dalekobijni-drony-vygotovlyayut-ukrayinski-zbroyari/), [Defence Blog](https://defence-blog.com/ukraine-morok-drone-strikes-russia-defense/) |
| D29 — Toloka | Fiche laissée en attente. Flank date du 8 novembre 2026 et présente plusieurs versions. StrategyPage est antérieur au premier contrôle. Aucune publication plus récente vérifiée ne réunit les trois mesures pour une seule variante. [Flank](https://flank.bg/en/equipment/toloka), [StrategyPage](https://www.strategypage.com/htmw/htairw/2025120851350.aspx) |

**B19 — Partiel.** Une maquette libre est proposée pour le Hisar. Pour les sept emplacements du brief, aucune photo du matériel exact et sous licence admissible n’a été confirmée.

| Fiche | Résultat sur Wikimedia Commons |
|---|---|
| `pohjanmaa-class` | Photo libre du programme de corvettes non confirmée. L’ancien mouilleur de mines homonyme a été écarté. |
| `hisar-a` | Photo libre du lanceur chenillé HİSAR-A+ non confirmée. Les modèles HİSAR-O+ sont distincts. |
| `korkut` | Photo libre du véhicule de tir Korkut SSA non confirmée. |
| `hisar-class-opv` | Maquette de la corvette légère roumaine de classe Hisar, MApN, CC BY-SA 4.0. À valider comme illustration. [Fichier Commons](https://commons.wikimedia.org/wiki/File:Romania_Hisar-class_light_corvette_scale_model.jpg) |
| `a18-m` | Photo libre attribuable précisément à l’A18-M non confirmée. |
| 91N6A(M) | Une photo générale étiquetée S-500 n’identifie pas ce radar. Photo libre non confirmée. |
| 76T6 | Photo libre avec identification explicite du 76T6 non confirmée. |

### Photos proposées pour les nouvelles fiches

| Point | Auteur et licence | Illustration |
|---|---|---|
| C3 | ZiaLater, CC0 | [M72A2, désignation finlandaise 66 KES 75, illustration de famille](https://commons.wikimedia.org/wiki/File:M72A2_LAW.png) |
| C4 | MORH / T. Brandt, CC BY 4.0 | [RGW 90](https://commons.wikimedia.org/wiki/File:Tigrovi_na_obuci_s_protuoklopnim_sustavom_RGW90_V.jpg) |
| C7 | Rama, CC BY-SA 2.0 FR | [MILAN exposé, illustration de famille](https://commons.wikimedia.org/wiki/File:Euromissile_Milan_img_2355.jpg) |
| B12 | Julian Herzog, CC BY 4.0 | [LUNA X-2000, illustration de famille](https://commons.wikimedia.org/wiki/File:91%2B02_German_Army_EMT_LUNA_UAV_ILA_Berlin_2016_05.jpg) |
| R7 | Vissarion, domaine public | [Volgodonsk, projet 21630](https://commons.wikimedia.org/wiki/File:Caspian_Corvette_Volgodonsk.jpg) |
| R2 | Sergey Konovalov, CC BY 4.0 | [Tomsk, projet 949A](https://commons.wikimedia.org/wiki/File:%D0%A2%D0%BE%D0%BC%D1%81%D0%BA_%D0%B2_%D0%92%D0%B8%D0%BB%D1%8E%D1%87%D0%B8%D0%BD%D1%81%D0%BA%D0%B5.jpg) |

## Sources et vérification

- Le contrôle web préalable a obtenu HTTP 200 sur Wikipédia. Le registre ajoute les pages M72, MATADOR/RGW 90, MILAN, Buyan et Oscar, le site et la brochure RGW 90, les fiches Army Technology et ES&T pour le LUNA NG, Naval Technology pour le Buyan et NTI pour le 949A.
- HTTP 403 lors de la consultation des sources. [GlobalSecurity — projet 949](https://globalsecurity.org/military/world/russia/949.htm), [Australian Army Research Centre — dossier sur les drones](https://researchcentre.army.gov.au/library/occasional-papers/drones-modern-warfare-lessons-learnt-war-ukraine). L’interrogation des catégories Commons a aussi répondu 403 avec un premier client HTTP, puis 200 avec un second. [API Commons](https://commons.wikimedia.org/w/api.php)
- Le calcul touche uniquement les trois nouvelles munitions, le LUNA NG, le Buyan et l’Oscar II. Le second calcul ne change aucun fichier. Le contrôle DBS ne relève aucune erreur hors images absentes de la copie. Il compte 471 noms sur 471 et 16 389 notes et justifications sur 16 389 traduites en anglais.
- La copie DBS compile avec 668 plateformes, 386 capteurs et 385 armes ou munitions. Le rapport compilé confirme deux munitions antichars par équipe selon la dotation de jeu. Le LUNA NG utilise le modèle de vol à hélice. Un scénario de chargement dédié instancie les six unités et avance brièvement l’horloge sans engagement. Empreinte de ce scénario de contrôle `d4eb44c024ef217c`.

## Décisions à prendre par P

- Valider les analogies d’équilibrage des trois munitions, les emports de jeu des deux bâtiments et l’usage du LUNA NG comme appareil d’évaluation.
- Valider les illustrations de famille et la maquette Hisar avant intégration. Les autres photos B19 restent à identifier.
