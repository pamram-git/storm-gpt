# STORM — lot P28 « attaque au sol » (jeu)

Tu travailles sur **STORM**, un jeu vidéo de simulation de théâtre en solo (projet personnel, sans diffusion), écrit en Rust. Dépôt : `pamram-git/storm`, branche `main` au commit `a4a0a0f` (v0.0.208). Livre ton travail sur une branche `gpt/p28-attaque-sol` du dépôt `pamram-git/storm-gpt`, comme pour les lots précédents (P25, tir à distance).

**C'est un jeu.** Le joueur doit voir des règles **simples, approximatives et lisibles dans le journal**, pas un modèle exact. Préfère des forfaits (constantes nommées, commentées « hypothèse H, lot P28 ») aux modèles détaillés.

## Règles du dépôt (à respecter)
Lis `CLAUDE.md` à la racine. En résumé :
- déterminisme au bit près : fonctions transcendantes par `storm_core::math` seulement, pas de `HashMap`/`HashSet` (`BTreeMap`, listes triées), pas d'horloge machine (temps en `Tick` de 10 ms), aléatoire par `storm_core::rng::uniform(seed, stream, …)` ;
- unités SI dans le moteur ;
- code, commentaires et messages de commit en anglais ;
- ne modifie pas les données de la base (dépôt `storm-dbs`) : si une valeur manque, mets un paramètre de modèle documenté dans le code.

## Diagnostic déjà fait (fichiers joints `diag.toml` et `diag.log`)
Scénario d'essai de 60 min, de jour, trouée de Suwałki. Rouge : 4 T-90M, 3 BMP-3, 2 BTR-82A, 1 Tor-M2, 1 Strela-10, 2 Verba. Bleu : 2 A-10C (`appui-rapproche-2017`), 2 AH-64E (`anti-armor`), 1 MQ-9A (`hellfire-8`), 1 F-35A (`frappe-interne`), tous en mission `frappe`, `domains = ["terre"]`. Lancement : `./target/release/storm scenario data/base/storm-base-osint.bin diag.toml …` (voir `crates/storm-cli/src/main.rs`).

Constats :
1. **Canons d'avion sans rôle sol** : dans `crates/storm-tools/src/compile.rs` (~l. 1830-1840, `gun_targets`), la branche `Domain::Air` hors hélicoptère ne met que la cible air (`e[0] = true`). Le GAU-8/A (A-10C) et le GSh-30-2 (Su-25) n'ont donc pas de portée sol, alors que la base a `range_effective` 1 220 m et `penetration_kinetic` 63,5 mm pour le GAU-8.
2. **Canons fixes perdus avec une configuration** : `crates/storm-scenario/src/arms.rs`, `fit_weapons` (l. 314-326) ne garde que les emports de la configuration (`loadout`/`stores`) et les leurres. L'A-10C perd son GAU-8, le F-35A son GAU-22, et l'Apache perd l'obus du M230 de son kit de tir direct (l. 328-333, `a.he = n` avec n = 0).
3. **Apache** : vole à 100 m (altitude de mission), tire ses Hellfire par la chaîne de tir direct terrestre (« … — 50 % de toucher »), bon résultat. Le M230 ne tire pas (point 2). Le Tor et le Strela n'ont pas engagé les Apache (ils tiraient sur les munitions en approche) ; règle actuelle de `combat.rs` : « un hélicoptère qui tire par la chaîne de tir direct n'en est pas une cible » → pas de riposte sol.
4. **Désignation laser absente** : GBU-12 et AGM-65E sont classés `Guidance::Optical` (`crates/storm-tools/src/weapons.rs`, l. 34), donc autonomes. L'AGM-114R est `SemiActive` (`needs_channel = true`, `arms.rs` l. 67), mais le MQ-9A (0 canal) a tout de même tiré 8 Hellfire. Aucun lien entre les nacelles (Sniper, AN/AAS-52, EOTS) et les tirs ; jour et nuit sans effet.
5. Divers : l'A-10C descend à ~110 m sol par le profil d'attaque (`airtactics.rs`, `LOW_AGL`) même avec une mission à 4 000 m ; **la mitrailleuse Kord 12,7 mm des T-90M abat des roquettes Hydra, des Hellfire et une GBU-31 en vol, et a abattu un A-10C à T+2,8 min**, ce qui n'est pas crédible.

## Travail demandé (au plus simple)
1. **Garder les canons fixes** quand une configuration est imposée (`arms.rs`) : garder les entrées `dbs:weapon:` comme les leurres, sauf si la configuration les nomme. Rends au kit de tir direct de l'Apache les obus du M230.
2. **Canon d'avion contre le sol** pour les avions de catégorie `attack` (A-10C, Su-25) au minimum : soit un kit de tir direct comme les hélicoptères d'attaque (`compile.rs` ~l. 1306, lot P10.65) pour passer par `combat.rs::auto_fire` (qui gère la perforation et le journal), soit `gun_targets`. Règle de jeu : passe de tir à basse altitude dans la portée efficace du canon, rafale, toucher et effet forfaitaires (le PGU-14/B perce environ 55-70 mm : efficace contre les blindés légers et le dessus ou l'arrière des chars). L'avion reste exposé aux défenses courte portée pendant la passe.
3. **Apache** : Hellfire tirés de préférence à distance (~7-8 km) avant la portée des MANPADS (Verba, ~6 km), M230 à courte portée (~1,5 km) ; **riposte possible du Tor, du Strela-10 et des Verba** contre un hélicoptère qui tire par la chaîne de tir direct (revoir la règle de `combat.rs`).
4. **Désignation laser simplifiée** : une arme à guidage laser (GBU-12, AGM-65E, AGM-114 Hellfire) n'est guidée que si un désignateur ami voit la cible pendant le vol de l'arme : la nacelle du tireur, le viseur de l'Apache (TADS) ou un autre désignateur ami (MQ-9, EOTS du F-35). Sinon, probabilité de toucher fortement réduite (forfait) ou tir non lancé (choisis la règle la plus simple et explique-la). Reclasse ces armes en conséquence (une nouvelle classe de guidage, ou un indicateur), sans casser les autres armes optiques.
5. **Jour et nuit (forfaits)** : la nuit, la désignation reste possible par la voie thermique des nacelles, avec une portée réduite ; canon et roquettes non guidées moins précis.
6. **Mitrailleuses de char** : elles ne doivent pas intercepter des munitions en vol (bombes, missiles, roquettes), et leur tir contre aéronef reste un forfait faible, à courte portée.
7. Chaque règle laisse une **ligne lisible dans le journal** (modèle : la journalisation des règles de suppression du lot P25 dans `strikes.rs`).

## Contrôles et livraison
- `cargo build --release`, `cargo clippy --release --all-targets -- -D warnings`, tests ciblés pour chaque règle (`cargo test --release -p <crate> <filtre>`) : canon d'A-10C contre un blindé, canon conservé avec une configuration, Apache face au Tor et aux Verba, bombe laser avec et sans désignateur, nuit, Kord sans interception.
- Pas besoin de la suite complète (elle est longue) ; elle sera lancée une fois à l'intégration.
- Banc : `./target/release/storm bench 2000 600` doit donner **212722c3450212c3** si possible ; s'il change, explique pourquoi. Les empreintes de scénarios de `build.ps1` peuvent changer : ne les modifie pas, liste celles que tu as vues changer.
- Si l'état sauvegardé change, incrémente le format de sauvegarde (actuellement 61) en gardant la lecture de l'ancien.
- Rejoue `diag.toml` et donne le bilan (tirs au canon des A-10C, Hellfire et M230 des Apache, riposte des défenses, tirs laser désignés ou non).
- Commits en anglais sur `gpt/p28-attaque-sol` ; compte rendu en français : règles ajoutées et valeurs, fichiers modifiés, tests et résultats, clippy, banc, empreintes touchées, limites.
