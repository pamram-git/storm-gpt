# STORM — lot P29 « désignation laser et drone » (jeu)

**Important : STORM est un jeu vidéo de simulation militaire**, solo, sans diffusion (projet personnel). On ne cherche **aucune optimisation de systèmes réels** ni aucune fidélité opérationnelle : seulement des **règles de jeu simplifiées**, approximatives si nécessaire, cohérentes pour le joueur et lisibles dans le journal. Quand un choix se présente, prends la règle la plus simple.

Dépôt : `pamram-git/storm-gpt`, branche `gpt/p29-designation-drone` (copie de `pamram-git/storm` `main` au commit `fa492b9`, v0.0.210). Les fichiers de travail sont dans `gpt/p29/` : `storm-20261224-124609.log` (journal d'une partie du joueur dans le tutoriel « Aérien 7 bis ») et `tuto-ta-07b-appui-suwalki-preparee.toml` (le scénario). Livre ton travail sur cette même branche.

## Règles du dépôt
Lis `CLAUDE.md`. Déterminisme au bit près (`storm_core::math`, pas de `HashMap`/`HashSet`, temps en `Tick`, aléatoire par `storm_core::rng::uniform`), unités SI, code et commits en anglais, ne modifie pas la base de données (`storm-dbs`) : un paramètre manquant devient une constante nommée et commentée (« hypothèse H, lot P29 »).

## Constats dans la partie du joueur (lot P28 en place)
Les numéros d'unités du journal : 14 et 15 = MQ-9A « Reaper » (configuration `hellfire-8`), 16 à 19 = A-10C, 20-21 = F-35A, 22 à 25 = AH-64E, 27-28 = T-90M (Kord).
1. **Désignation laser trop sévère** (`crates/storm-core/src/engine/support.rs`, `Markers::provider`) : 12 tirs de Hellfire « refusés, aucune désignation alliée » (dont les MQ-9 de jour, alors qu'ils portent la nacelle AN/AAS-52 MTS-B) et 17 Hellfire « désignation perdue en vol », Apache compris (unité 22). Pistes : capteur éteint par la discrétion d'émission (`f.on`) alors que c'est un capteur passif, portée `range_max` trop courte pour une cible terrestre, masque du terrain à basse altitude, ou contrôle à chaque seconde trop strict.
2. **Le MQ-9 descend en passe basse** comme un avion d'attaque (« Aéronef … : descente à … m du sol, défense sol-air connue », `crates/storm-core/src/engine/airtactics.rs`, profil d'attaque, `LOW_AGL`) et se fait tirer dessus par les mitrailleuses Kord des chars (21 rafales sur un Reaper).

## Travail demandé (règles de jeu simples)
1. **Le tireur se désigne lui-même** tant qu'il voit sa cible : un aéronef qui porte une nacelle de désignation (Sniper, AAS-52, EOTS, TADS de l'Apache) n'a pas besoin d'un autre désignateur. Un équipier ami peut toujours désigner à sa place.
2. **Visibilité de la désignation simplifiée** : portée forfaitaire de désignation (par exemple 15 km de jour, la moitié de nuit, constantes nommées), indépendante de la discrétion d'émission (la nacelle est passive), ligne de vue seulement contrôlée au tir et à l'arrivée (plus de perte « à la seconde » sauf si le désignateur est détruit ou s'éloigne au-delà de la portée).
3. **Les drones de surveillance armés (MQ-9) restent en altitude** : pas de profil d'attaque à basse altitude pour eux ; ils tirent depuis leur altitude de mission.
4. Une ligne lisible dans le journal pour chaque règle (comme le lot P28).

## Contrôles et livraison
- `cargo build --release`, `cargo clippy --release --all-targets -- -D warnings`, tests ciblés (`cargo test --release -p <crate> <filtre>`) : MQ-9 qui tire et désigne ses propres Hellfire de jour, Apache qui garde sa désignation, tir désigné par un équipier, nuit à demi-portée, MQ-9 qui ne descend pas.
- Pas de suite complète (elle sera lancée à l'intégration).
- Banc `./target/release/storm bench 2000 600` : **212722c3450212c3** attendu ; sinon explique pourquoi. Ne modifie pas `build.ps1`.
- Si l'état sauvegardé change, incrémente le format de sauvegarde (61 aujourd'hui) en gardant la lecture de l'ancien.
- Rejoue `gpt/p29/tuto-ta-07b-appui-suwalki-preparee.toml` sur 3 graines (`seed = …` dans `[scenario]`) et donne le bilan : tirs de Hellfire lancés, refusés, perdus en vol, au but ; altitude des MQ-9 ; pertes des deux camps.
- Commits en anglais sur `gpt/p29-designation-drone` ; compte rendu en français : règles, valeurs, fichiers, tests, clippy, banc, limites.
