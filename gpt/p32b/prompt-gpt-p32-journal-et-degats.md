# STORM — lot P32b pour GPT : fin des intercepteurs dans le journal, dégâts des drones contre les installations

## Cadre
STORM est un **jeu** de stratégie solo (projet personnel, sans diffusion), dans la lignée des jeux de guerre sur ordinateur. Les règles sont des **règles de jeu** : approximations et simplifications assumées. Il ne s'agit **pas** d'optimiser ni de modéliser fidèlement des systèmes réels ; on cherche seulement un comportement de jeu cohérent et un journal lisible. Si une règle doit être simplifiée pour rester jouable, simplifie.

Dépôt : `pamram-git/storm` (Rust, Bevy ECS sans affichage pour le moteur, Tauri 2 pour l'application). Lis `CLAUDE.md` à la racine et respecte-le :
- code, commentaires, messages de commit en anglais ;
- déterminisme au bit près : pas de `HashMap`/`HashSet`, fonctions mathématiques via `storm_core::math`, aléatoire via `storm_core::rng::uniform` ;
- textes de l'interface en anglais et en français (`data/i18n/en.toml`, `fr.toml`).

Pars de la branche **`p32`** (commit `5bc135f`, version 0.0.218). Travaille dans une branche `gpt/p32b-journal-degats` de ton dépôt `pamram-git/storm-gpt`. Ne fusionne rien dans `main`.

Fichiers dans le dépôt (dossier gpt/p32b/) :
- `gpt/p32b/storm-20261225-165033.log` : journal d'une partie du tutoriel « Aérien 9 » (12 h de jeu) ;
- `gpt/p32b/tuto-ta-09-saturation-varsovie.toml` : le scénario.

Pour rejouer sans affichage : `STORM_LOG=1 ./target/release/storm scenario data/base/storm-base-osint.bin gpt/p32b/tuto-ta-09-saturation-varsovie.toml 720 --seed 20271118`.

## Tâche 1 — chaque intercepteur a une fin dans le journal

Constat dans le journal joint :
- 75 AIM-120C sont tirés contre des cibles aériennes du scénario, et 54 d'entre eux n'ont aucune ligne de fin.
- Diagnostic d'un premier agent : ces intercepteurs atteignent leur cible. Le moteur enregistre ce résultat comme une interception, mais `diag_events` (dans `app/src-tauri/src/sim.rs`) n'écrit pas ce type d'événement dans le journal de session.
- Second défaut : un intercepteur dont la cible a déjà été abattue par un autre tir finit en « lost: Missed », alors que « cible disparue » serait plus juste.

À faire :
1. Dans `diag_events`, écrire une ligne pour l'événement d'interception, au même format que les autres lignes `[shot]`. Exemple : `m67 intercepted munition m4`.
2. Ajouter une cause de fin « cible disparue » (`TargetGone`), **à la fin** de l'énumération des causes, pour garder la compatibilité des sauvegardes. Mets ses traductions dans les clés `log.loss.*`, en/fr. Utilise-la quand la cible d'un intercepteur n'existe plus.
3. Vérifie sur une partie rejouée que chaque munition tirée a exactement une ligne de fin, et que les compteurs (tirées, abattues, au but) concordent.

## Tâche 2 — dégâts des drones contre les installations

Constat dans la même partie :
- 12 drones Geran-2 atteignent leur cible, à raison de 4 chacun sur un poste électrique (`dbs:facility:industrial-building`), un entrepôt de gare (`dbs:facility:warehouse`) et une piste (`dbs:facility:runway`).
- Aucune de ces installations n'est mise hors service ni détruite.

Pour le jeu, quelques coups au but d'un drone devraient pouvoir rendre une installation légère inutilisable, même s'ils ne la détruisent pas. Ce n'est pas une question de réalisme fin, mais de retour visible pour le joueur.

À faire :
1. Lire, dans la base compilée et le moteur, comment les dégâts d'une munition s'appliquent à une installation : charge du Geran-2, résistance et points de structure des trois types d'installation, cumul ou non des coups.
2. Proposer **une règle de jeu simple**, par exemple :
   - les dégâts se cumulent d'un coup à l'autre ;
   - un état « hors service » est atteint à 50 % de la résistance, avant « détruit ».
   L'objectif « protéger » compte alors l'installation hors service comme perdue.
3. Appliquer la règle seulement si elle est isolée et simple. Ne modifie pas les données de la base (dépôt séparé `storm-dbs`). Si la règle change l'équilibre de façon discutable, décris les options sans les appliquer.

## Contrôles
- Lance `cargo clippy --release --all-targets -- -D warnings`, puis les tests ciblés des fichiers touchés avec un test pour chaque tâche.
- Lance le banc `./target/release/storm bench 2000 600` : la valeur attendue est `hash=212722c3450212c3`. Si elle change, explique pourquoi.
- Si les empreintes des scénarios changent, liste-les : elles seront relevées ensuite.
- Le format de sauvegarde est 63. Si tu le changes, ajoute la lecture des anciens formats.

## Compte rendu
Rédige un fichier `gpt/p32b/bilan-jeu.md` qui contient :
- la cause de la tâche 1 et les chiffres avant et après ;
- la règle choisie pour la tâche 2 ;
- les tests ;
- le banc et les empreintes.
