# STORM — lot P47 (registre 55.3) pour GPT : règles de tir direct, munitions rôdeuses et canons antiaériens

## Cadre
STORM est un **jeu** de stratégie solo (projet personnel, jamais diffusé), dans la lignée de *Command: Modern Operations*. Les règles sont des **règles de jeu** simplifiées ; il ne s'agit pas d'optimiser des systèmes réels, seulement de corriger des règles du moteur qui donnent des parties absurdes. En cas de doute, simplifie.

Dépôt : `pamram-git/storm-gpt`. Lis `CLAUDE.md` (déterminisme au bit près : pas de `HashMap`, `storm_core::math`, aléatoire par `storm_core::rng::uniform`). Pars de **`gpt/p47-combat`** (storm main 12dd29b, v0.0.237, sauvegarde format 68) et livre sur **`gpt/p47-combat-livraison`**, sans rien fusionner, sans changer la version.

## Scénario d'observation
`gpt/p47-combat/tuto-ta-08b-drones-estonie-prepare.toml` (tutoriel du jeu, crise fictive de 2027 ; ne pas le modifier, ne pas le mettre dans `data/scenarios/`) :
`./target/release/storm scenario data/base/storm-base-osint.bin gpt/p47-combat/tuto-ta-08b-drones-estonie-prepare.toml 361 --seed N` (graines 8301 à 8305 ; `STORM_SHOTS=1`, `STORM_LOG=1` pour le détail).

## Diagnostic déjà établi (graine 8301, terrain plat)
1. **Surtir et cadence des missiles tirés au canon** : les 10 T-72B3 tirent leurs 6 missiles 9M119M Refleks chacun (dotation correcte), mais **tous sur le même CV90** ; et à une cadence d'un missile toutes les 15 s, **plus courte que le temps de vol** : un tireur guide deux missiles à la fois.
2. **Les CV90 ne ripostent jamais** contre la colonne : les 14 CV90 (`dbs:ground:cv9035nl`) sont détruits en 3 minutes (T+179,6 à T+182,3) sans un tir sur les chars ni les BMP-3.
3. **Munitions gaspillées** : vers T+4, les CV90 vident environ 520 obus explosifs de 35 mm sur une Krasukha et des Strela que l'IA rouge envoie au contact.
4. **Munitions rôdeuses** Hero-120 et Harop (`dbs:ground:hero-120-launcher`, `dbs:ground:harop-launcher`) : presque aucun coup au but (1 sur 5 parties). À analyser : recherche dans la zone, choix de la cible, attaque terminale, expiration.
5. **Gepard** (`dbs:ground:gepard`) : 400 à 970 obus de 35 mm par partie. À analyser : rafales, portée efficace, tirs répétés sur des cibles hors de portée ou sur des leurres.

## À faire (moteur : `crates/storm-core/src/engine/combat.rs`, `damage.rs`, `weapons.rs`, logique des munitions rôdeuses `Loiterers`, missions des lanceurs)
1. Répartition des cibles en tir direct : une cible déjà prise à partie par assez de tireurs (ou déjà visée par un missile en vol) n'attire plus les autres ; chacun prend la cible suivante.
2. Un tireur de missile guidé (tiré au canon ou lanceur antichar) n'a qu'**un missile en guidage à la fois** : il attend la fin du vol avant le suivant.
3. Les véhicules de combat d'infanterie et les chars ripostent sur les ennemis en portée et en vue ; vérifie pourquoi les CV90 ne tirent pas (ligne de vue, posture, règles d'engagement, choix de l'arme, portée du canon de 35 mm contre les blindés).
4. Pas de vidage de soutes sur une seule cible : nombre de rafales limité par cible et par minute, et priorité aux cibles dangereuses (chars, VCI) sur les véhicules de soutien.
5. Munitions rôdeuses : corrige ce qui les empêche de trouver ou d'atteindre leurs cibles dans leur zone.
6. Gepard : rafales raisonnables, seulement dans la portée efficace, pas de tirs répétés sur une cible hors d'atteinte.
Chaque correction : un test ciblé dans le moteur. Si l'état sauvegardé change de forme, passe la sauvegarde au format 69 avec lecture du 68.

## Contrôles
- Tests ciblés, `cargo clippy --release --all-targets -- -D warnings`.
- Banc `./target/release/storm bench 2000 600` : référence `212722c3450212c3` ; dis s'il change et pourquoi.
- 5 graines de la bis : vainqueur et points, CV90 perdus, Refleks tirés, coups au but des munitions rôdeuses, obus des Gepard.
- Manuel : mets à jour les règles décrites au volume 2 (`docs/manuel/vol2/`, jumeaux anglais `docs/manuel/en/vol2/`), puis `python3 tools/manual/check_annex.py`.

## Compte rendu
`gpt/p47-combat/bilan.md` (en français) : causes, corrections, tests, résultats des 5 graines, banc, empreintes qui devraient changer.
