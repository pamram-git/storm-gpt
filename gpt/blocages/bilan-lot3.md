# STORM — bilan du lot 3 « Blocages »

Branche `gpt/blocages-lot3`, créée depuis le lot 2 publié à `aa9b991e`. Les dix entrées sont dans la copie DBS. Quatre munitions et l’équipe Firefly s’y ajoutent. La consigne de jouabilité est appliquée aux fiches du lot 3.

Une valeur **P** décrit un fait publié pour la variante ou pour la famille, avec la distinction indiquée dans la référence. Une valeur **E** indique explicitement une analogie avec une fiche existante de STORM. Les profils de tir et de recherche ajoutés pour les nouvelles armes sont des hypothèses de jeu volontairement simplifiées. Les champs sans équivalent applicable, par exemple un moteur pour une équipe débarquée, restent absents.

## Fiches

Les chemins sont relatifs à `gpt/blocages/storm-dbs/`. Chaque entrée a un nom et une description dans les deux langues. Les radios génériques sont des références de jeu.

| Point | État, fichiers et principaux choix |
|---|---|
| C5 — Équipe Fagot | Jouable. `platforms/ground/fagot-team.toml` et `munitions/9m111.toml`. Effectif et dotation E par analogie avec l’équipe TOW, effets de jeu E à partir du rôle du 9M14M. L’Allemagne et la Pologne ne sont pas ajoutées comme utilisateurs actuels. |
| C6 — Équipe Konkurs | Jouable. `platforms/ground/konkurs-team.toml` et `munitions/9m113.toml`. Effectif et dotation E par analogie avec l’équipe TOW, effets de jeu E à partir du rôle du 9M14M. Le modèle représente l’équipe débarquée. Les véhicules BRDM-2, BMP-2 et BMD-2 et leurs emports restent hors de ce profil. |
| C1 — Équipe Carl Gustaf | Jouable. `platforms/ground/carl-gustaf-team.toml`. Effectif et dotation E par analogie avec l’équipe Panzerfaust 3. La fiche réutilise la munition Carl Gustaf déjà présente. |
| C2 — Équipe AT4 | Jouable. `platforms/ground/at4-team.toml`. Effectif et dotation E par analogie avec l’équipe Panzerfaust 3. La fiche réutilise la munition AT4 de la base. |
| D45 — Firefly | Jouable. `munitions/spike-firefly.toml` et `platforms/ground/spike-firefly-team.toml`. Équipe issue du gabarit léger d’infanterie, munition et endurance E par analogie avec le rôle de recherche sur zone du Lancet dans STORM. Le tableur juxtapose des durées pour des configurations différentes et libelle la masse « à vide ». Le jeu utilise un seul profil fictif avec un gabarit optique générique et ne reprend aucune de ces valeurs comme mesure réelle. |
| R12 — Bora | Jouable. `platforms/surface/bora.toml`. Dimensions, déplacement à pleine charge, équipage et vitesse maximale P d’après le tableau du projet 1239. Wikipédia agrège des dimensions arrondies. Courbe de locomotion et champs manquants E à partir du Karakurt. Canon, radar de jeu et radios équipent la coque. La propulsion à effet de surface dispose d’un profil naval générique et les emports restent abstraits. |
| R14 — Grachonok | Jouable. `platforms/surface/grachonok.toml`. Géométrie, équipage et vitesse maximale publiés pour le projet 21980. Le déplacement publié est standard ou non qualifié selon la source, donc la masse à pleine charge de la simulation est E. Propulsion et mobilité E à partir du rôle de patrouille du projet 22160, avec un gabarit léger. Canon léger de jeu, viseur thermique générique et radios. |
| R6 — Lada | Jouable. `platforms/subsurface/project-677.toml`. Le jeu retient les dimensions et déplacements de classe de Wikipédia. RussianShips.info publie un autre jeu de chiffres selon le projet et la version, dont le 677E. Profondeurs, déplacement tactique et autonomie de jeu E à partir du profil conventionnel du projet 636.3, avec des valeurs arrondies. Torpille, sonar et radio sont des équivalents de jeu. Aucun AIP n’est attribué au Lada. |
| C8 — Spike NLOS terrestre | Jouable. `platforms/ground/spike-nlos.toml` et `munitions/spike-nlos.toml`. La source grecque établit l’acquisition du système. La fiche utilise un porteur générique, dont le gabarit E reprend le Fennek MRAT. Le projectile a un effet et une portée de jeu E, par rôle comparable au Spike LR. Le châssis grec exact et une configuration aérienne ne sont pas attribués. |
| B11 — PEGASUS | Jouable comme appareil d’évaluation. `platforms/air/global-6000-pegasus.toml`. Hensoldt confirme le premier vol en 2024. L’échéance 2027 publiée est une prévision, sans réception opérationnelle confirmée par les sources consultées. La cellule de jeu reprend en E les champs manquants du GlobalEye de même famille. Le moteur BR710 et les radios sont référencés. Le capteur d’écoute est un substitut de jeu existant et aucune performance du système PEGASUS réel n’est renseignée. |

## Photos proposées

| Point | Auteur et licence | Photo |
|---|---|---|
| C5 | Dmitry Shutov, CC BY 4.0 | [Système Fagot exposé](https://commons.wikimedia.org/wiki/File:9K111_Fagot_(12-05-2021)_01.jpg) |
| C6 | Mohit S, CC BY 2.0 | [Lanceur Konkurs](https://commons.wikimedia.org/wiki/File:Konkurs_Anti_Tank_Missile_launcher._(49222458682).jpg) |
| C1 | MKFI, domaine public | [Carl Gustaf M4 exposé](https://commons.wikimedia.org/wiki/File:Carl_Gustav_M4_Kokonaisturvallisuus_2015_(cropped).jpg) |
| C2 | Armémuseum, CC BY 4.0 | [Pansarskott m/86](https://commons.wikimedia.org/wiki/File:Pansarskott_m1986_AM.126306_(1).jpg) |
| D45 | Swadim, CC BY-SA 4.0 | [Firefly exposé](https://commons.wikimedia.org/wiki/File:SPIKE_IMG_7898.jpg) |
| R12 | A. Blinov, CC BY 4.0 | [Samum, projet 1239](https://commons.wikimedia.org/wiki/File:%C2%AB%D0%A1%D0%B0%D0%BC%D1%83%D0%BC%C2%BB.jpg) |
| R14 | Anton Blinov, CC BY 4.0 | [P-351, projet 21980](https://commons.wikimedia.org/wiki/File:%C2%AB%D0%9F-351%C2%BB.jpg) |
| R6 | Vitaly V. Kuzmin, CC BY-SA 4.0 | [Saint-Pétersbourg, projet 677](https://commons.wikimedia.org/wiki/File:International_Maritime_Defence_Show_2011_(375-27).jpg) |
| C8 | Petrovbg, CC BY 4.0 | [Porteur bulgare, illustration et non identification du porteur grec](https://commons.wikimedia.org/wiki/File:Bulgarian_Army_Land_Cruiser_70_with_Spike_NLOS_Mk._5.jpg) |
| B11 | Boevaya mashina, CC BY-SA 3.0 DE | [Maquette du PEGASUS](https://commons.wikimedia.org/wiki/File:PEGASUS_scale_model_left_side_Schleswig_AB_2025.jpg) |

## Sources et contrôle

Le registre ajoute les pages encyclopédiques Fagot, Konkurs, Firefly, Bora, Grachonok, Lada et Hensoldt Pegasus, les fiches Saab et Rafael, les trois tableaux de RussianShips.info, GlobalMilitary pour le Grachonok, Proto Thema pour l’acquisition grecque et Hensoldt pour le programme PEGASUS. Les références en place sur Carl Gustaf, AT4, Spike et Global 6000 sont également utilisées.

Wikipédia a répondu HTTP 200 au contrôle préalable. Quelques adresses ont échoué.

- HTTP 403. [GlobalSecurity — projet 677](https://www.globalsecurity.org/military/world/russia/677.htm), [TASS — Lada](https://tass.com/defense/2059523/amp) et [Kathimerini — acquisition grecque](https://www.ekathimerini.com/politics/foreign-policy/1279143/greece-receives-apache-spare-parts-and-spike-nlos-missiles/).
- HTTP 404. [Bundeswehr — programme PEGASUS](https://www.bundeswehr.de/de/organisation/cyber-und-informationsraum/aktuelles/aufklaerungssystem-pegasus-6050538) et [BMVg — annonce de décembre](https://www.bmvg.de/de/beschaffung-25-millionen-euro-vorlagen/ruestung-weltraumsicherheit-kampfpanzer-raketenartillerie-6181118).

Le recalcul a touché uniquement les nouvelles fiches de `9m111`, `9m113`, `spike-firefly`, `spike-nlos` (munition et porteur), `global-6000-pegasus`, `project-677`, `bora` et `grachonok`. Le second calcul ne change aucun fichier. Le contrôle DBS affiche « aucune » erreur hors des images absentes de la copie, 470 noms sur 470 et 16 301 notes et justifications sur 16 301 traduites en anglais.

La copie DBS compile vers un fichier de contrôle avec 662 plateformes et 382 armes ou munitions. Un scénario de chargement dédié instancie les dix unités et avance brièvement l’horloge. Le rapport compilé confirme les dotations des équipes, les deux coups du porteur Spike NLOS et le profil optique avec endurance de l’équipe Firefly. Aucun engagement n’a été joué dans ce scénario. Le lot porte sur les données et le bilan.

## Décisions à prendre par P

- Valider les analogies d’équilibrage des munitions et les équipements de substitution des trois bâtiments dans le théâtre du jeu.
- Garder le porteur Spike NLOS comme profil terrestre générique jusqu’à ce qu’une version précise soit retenue pour les scénarios.
- Réserver le PEGASUS aux scénarios d’évaluation tant que le calendrier prévu pour 2027 reste à confirmer.
