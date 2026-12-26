# STORM — lot P37b pour GPT : champ « guidage laser » dans la base, et données de l'A-10C

## Cadre
STORM est un **jeu** de stratégie solo (projet personnel, sans diffusion), dans la lignée des jeux de guerre sur ordinateur. Les règles sont des **règles de jeu** : approximations et simplifications assumées. Il ne s'agit **pas** d'optimiser ni de modéliser fidèlement des systèmes réels ; on veut seulement que le jeu lise une information au bon endroit (un champ de données plutôt qu'un nom), et que la fiche d'un avion du jeu soit complète. En cas de doute, simplifie.

Dépôt : `pamram-git/storm-gpt`, copie de travail de `pamram-git/storm`. Lis `CLAUDE.md` à la racine et respecte-le :
- code, commentaires et commits en anglais ;
- déterminisme au bit près : pas de `HashMap`, mathématiques via `storm_core::math`, aléatoire via `storm_core::rng::uniform` ;
- textes en anglais et en français dans `data/i18n`.

Pars de la branche **`gpt/p37b`** (main 9ac8631, version 0.0.224, format de sauvegarde 65). Travaille dans `gpt/p37b-laser-a10c` et pousse cette branche, sans rien fusionner. Ne change pas la version.

La base de matériels est dans un **dépôt séparé**, `storm-dbs`, auquel tu n'as pas accès. Une copie des fichiers utiles est dans `gpt/p37b/storm-dbs/` (schéma, munitions, capteurs, A-10C, AH-64E, F-16C, fin du registre des sources, consignes du dépôt dans `CLAUDE-storm-dbs.md`). **Modifie ces copies** : elles seront reportées dans storm-dbs à l'intégration. Respecte les règles de `CLAUDE-storm-dbs.md` (aucune valeur reprise d'une base de jeu ; sources ouvertes admises seulement ; chaque valeur a une classe P/C/E/I ; unités SI ; chaque source inscrite au registre).

## Point 49.6 — guidage laser lu dans la base
Aujourd'hui, le jeu reconnaît les munitions à guidage laser et les capteurs qui désignent une cible au laser **par leur nom** :
- munitions : `crates/storm-core/src/engine/support.rs` lignes 28 à 30 (`fn laser`), appelée dans `weapons.rs` (lignes ~1551, 1650, 1966), `combat.rs` (~586, 606, 781) et `engine/mod.rs` (~926) ;
- capteurs : `support.rs` ligne ~59 ; le libellé « (laser) » vient des viseurs générés dans `crates/storm-scenario/src/ground.rs` lignes 40 à 43 quand `rangefinder = "laser"` est saisi (exemple : `platforms/air/ah-64e.toml`, bloc `[rangefinder]`).
- Dans la base, le champ `[guidance]` des munitions existe mais en texte libre. Munitions reconnues aujourd'hui par le nom : `gbu-12`, `agm-65e`, `agm-114r`. Capteurs : `sniper-atp`, `an-aas-52-mts-b`, `an-aaq-40-eots`.
- Compilation : `crates/storm-tools/src/compile.rs` (`sensors_of` vers la ligne 1006, lecture de `guidance` vers la ligne 1439). Structures `Weapon` et `Sensor` dans `crates/storm-data/src/lib.rs` (lignes ~556 et ~571), format de la base 28.

À faire :
1. Ajouter au schéma (`gpt/p37b/storm-dbs/schema/README.md`) un champ explicite pour les munitions à guidage laser (par exemple `laser_guided = true`, ou une valeur normalisée de `guidance`) et un champ pour les capteurs désignateurs (`laser_designator = true`).
2. Remplir ces champs dans les copies des 6 fichiers cités (fait public : classe P, source citée et inscrite au registre).
3. Les compiler dans la base (`storm-data` : nouveaux champs, format de la base 29, lecture de l'ancien format avec valeur par défaut) et faire lire ces champs par le moteur. Garder la règle des noms **seulement** quand le champ est absent, avec un commentaire.
4. Test : une munition marquée `laser_guided` est traitée comme guidée laser même si son nom ne correspond à aucune règle.

## Point 49.4 — A-10C
- Le facteur de charge de l'A-10C est en classe E (6,5 g, par analogie avec le Su-25SM3) faute de source admise pour 7,33 g. Cherche une source admise (fiche de l'US Air Force, constructeur, presse spécialisée, encyclopédie). Si tu en trouves une, passe la valeur en classe P avec la source ; sinon, garde 6,5 g en classe E et dis-le.
- Son détecteur d'alerte radar n'est pas rattaché : l'AN/ALR-69(A) n'existe pas dans la base. Crée `sensors/an-alr-69a.toml` sur le modèle des autres détecteurs (`an-alr-56`, `an-alr-66`, `an-alr-67` fournis), avec les valeurs publiques et leurs sources, et rattache-le à l'A-10C. Ajoute le nom français et anglais si le schéma le demande. La photo libre (Wikimedia Commons) peut être signalée comme point restant si tu ne peux pas la produire.

## Contrôles
- `cargo clippy --release --all-targets -- -D warnings`, tests ciblés (au moins le nouveau test).
- Banc `./target/release/storm bench 2000 600` : attendu `hash=212722c3450212c3` tant que la base compilée n'est pas régénérée (elle le sera à l'intégration).
- Ne modifie pas `data/base/storm-base-osint.bin` : il sera recompilé depuis storm-dbs à l'intégration.

## Compte rendu
Rédige `gpt/p37b/bilan.md` :
- les champs ajoutés (schéma, compilation, moteur) et la règle des noms gardée en repli ;
- les fichiers de `gpt/p37b/storm-dbs/` modifiés ou créés, avec les sources (titre, éditeur, adresse, date de consultation) et les classes ;
- le facteur de charge retenu et sa classe ;
- les contrôles et ce qui reste à faire.
