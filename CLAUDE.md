# STORM — consignes du dépôt

STORM (*Simulation of Theater Operations, Realistic & Multidomains*) : simulation militaire solo de théâtre, multidomaine, « CMO en mieux ». Projet personnel de P, sans diffusion. L'étude (E1–E14) est validée ; ses fiches sont dans le projet claude.ai « STORM » et sur pCloud (`P:\Mes projets\claude\STORM\etude\`).

## Langues
- Code, noms, commentaires, messages de commit : **anglais**.
- Fiches, comptes rendus, échanges avec P : **français** (France).

## Organisation
| Dossier | Rôle |
|---|---|
| `crates/storm-core` | Monde simulé, ordonnanceur, modèles physiques ; aucune dépendance graphique |
| `crates/storm-geo` | Géodésie, relief, ligne de vue (E8) |
| `crates/storm-data` | Base de matériels compilée (E7, ADR-05) |
| `crates/storm-ai` | IA à trois niveaux (E10) |
| `crates/storm-scenario` | Scénarios TOML, événements déclaratifs (ADR-06/07) |
| `crates/storm-cli` | Binaire `storm` : mode sans affichage, bancs |
| `app/src-tauri` | Application Tauri 2 (hors `default-members`, compilée par l'intégration continue Windows) |
| `app/ui` | Interface : MapLibre GL JS + milsymbol, bibliothèques copiées localement (hors ligne) |

## Règles du moteur (déterminisme au bit près, ADR-03/04)
- Fonctions transcendantes uniquement via `storm_core::math` (libm Rust pur). `f64::sin`, `powi`, etc. sont interdits par `clippy.toml`.
- Pas de `HashMap`/`HashSet` (ordre aléatoire) : `BTreeMap`/`BTreeSet` ou listes triées.
- Pas d'horloge machine dans la simulation ; temps en `Tick` entiers de 10 ms.
- Aléatoire uniquement par tirage à compteur `storm_core::rng::uniform(seed, stream, …)`, un flux par sous-système.
- Parallélisme seulement à l'intérieur d'une étape, sur des listes triées par identifiant stable ; écritures appliquées dans un ordre fixe.
- Unités SI dans le moteur ; conversions à l'affichage seulement.

## Base de matériels (bascule P10.8, licence P10.10)
- Licence : tous droits réservés (`LICENSE`) ; crédits de tiers dans `CREDITS.md` et l'écran « À propos », à tenir à jour avec E13 §5.
- Base par défaut : la base reconstruite `data/base/storm-base-osint.bin`, compilée depuis `pamram-git/storm-dbs` (`storm-tools dbs-compile`) et intégrée à l'exécutable. À recopier dans `data/base/` à chaque lot de données.
- Scénarios intégrés : `data/scenarios/` (clés `dbs:`). L'ancienne base (format 10) et ses scénarios ne sont plus lus depuis le lot 130 (P10.10) ; ils restent seulement dans l'historique git, conservé tel quel (décision de P du 26/11/2026).

## Commandes
- `cargo build --release` / `cargo test --release` / `cargo clippy --release --all-targets -- -D warnings`
- `./target/release/storm bench 2000 600` : banc de référence (compression et empreinte d'état).
- Interface : `cd app/ui && npm install && npm run build`, puis `cargo build --release -p storm-app` (Windows, ou Linux avec WebKitGTK).
- macOS (lot P13.2, MacBook Pro M1 de P) : `./build.sh [--check] [--bundle] [--archive] [--no-pull]`, pendant de `build.ps1` ; les empreintes attendues sont lues dans `build.ps1` (seule source). `--bundle` fait `STORM.app` et le `.dmg` (`app/src-tauri/tauri.macos.bundle.json`), signés Developer ID et notarisés si `~/.storm/apple.env` existe, sinon signés ad hoc. STORM Editor (lot P18.8) : `build.sh` le compile toujours ; avec `--bundle`, `STORM Editor.app` (`app/editor-tauri/tauri.macos.bundle.json`) et une image disque `STORM-<version>-macos.dmg` avec les deux applications ; « Play in STORM » cherche `STORM.app` à côté de `STORM Editor.app`, puis dans `/Applications` et `~/Applications` (`launch::storm_exe_for`). Dans un paquet `.app`, les fichiers livrés sont lus dans `Contents/Resources` et les packs géographiques s'installent dans `~/Library/Application Support/eu.stormengine.storm/geo` (`paths::resource_dirs`, `paths::install_dir`).

## Intégration continue
`.github/workflows/ci.yml` : **à la demande seulement** depuis le 19/11/2026 (minutes GitHub Actions limitées, les machines Windows comptent double). Lancée à la main pour publier une version : clippy + tests sous Linux et Windows, même empreinte d'état sur les deux, exécutables Windows en artefact.
- Avant chaque commit : clippy et banc dans le conteneur Linux, et les tests qui couvrent ce qui a changé (`cargo test --release -p <crate> <filtre>`).
- Suite complète (`cargo test --release`, environ 25 min sur 2 cœurs) : une seule fois par lot, sur le code intégré, avant de pousser (règle de P du 04/12/2026). Les agents d'un lot ne la lancent pas : ils lancent leurs tests ciblés, clippy et le banc ; la conversation qui intègre lance la suite complète une fois. P contrôle ensuite sous Windows avec `build.cmd -Check`.
- **Petite correction** (règle de P du 05/12/2026) : si les empreintes de `build.ps1` ne bougent pas, test ciblé + clippy + banc suffisent pour pousser ; la suite complète attend le lot suivant ou le `build.cmd -Check` de P. De manière générale, optimiser le temps de réponse : éviter les compilations et attentes non nécessaires.
- Fin de lot : P compile sur son PC (`C:\STORM-build\storm`, Rust stable, outils C++ de Visual Studio, Node.js ; `npm.cmd` dans PowerShell) et compare l'empreinte de `storm.exe bench 2000 600` à celle du conteneur.

## Procédure de session (E14 §7)
- **Début** : relire la feuille de route, la fiche du lot en cours, le journal des décisions ; vérifier l'état du dépôt et de l'intégration continue ; résumer en trois lignes.
- **Fin** : commit clair ; fiche du lot et feuille de route à jour ; synchronisation pCloud avec noms de fichiers uniques et contrôle d'empreinte ; compte rendu court pour P.
- **Fin de lot** : démonstration, revue des risques (E13), `git bundle` + exécutable dans `STORM\versions\`.
- **Systématique, à chaque étape terminée et en fin de session** (règle de P du 27/11/2026) :
  - mettre à jour la feuille de route sur pCloud (`STORM\feuille-de-route.html`) avec une copie datée à côté (`feuille-de-route-AAAA-MM-JJx.html`), et sa copie dans le projet claude.ai ;
  - écrire un fichier de reprise pour une autre conversation : `STORM\contexte\reprise-session-AAAA-MM-JJx.md` sur pCloud et `claude/contexte/` dans le projet (état des dépôts et commits, lot et tâche en cours, décisions prises, ce qui reste à faire, commandes que P doit lancer), et tenir à jour `STORM\contexte\memoire-storm.md` ;
  - contrôler les empreintes des copies pCloud.
- Ne jamais compiler dans un dossier pCloud.
