# STORM — instructions permanentes pour Codex

STORM (*Simulation of Theater Operations, Realistic & Multidomains*) est une simulation militaire solo de théâtre, multidomaine, écrite en Rust. C'est un jeu de stratégie de loisir, projet personnel de P (Pascal Amram), sans diffusion.

## Ce dépôt
- `storm-migration` ne contient **pas** le code. Il contient le contexte exporté du projet claude.ai « STORM » (20/12/2026) pour reprendre le travail avec Codex/GPT.
- Le code est dans `https://github.com/pamram-git/storm` (branche `main`, branche `macos` aussi). Base de matériels : `pamram-git/storm-dbs`.
- Commencer par `CONTEXT_INDEX.md` (index de tous les fichiers), puis la dernière reprise : `context/reprises/reprise-session-2026-12-19e.md`, puis `context/points-restants.md`.

## Arborescence
| Dossier | Contenu |
|---|---|
| `context/reprises/` | Une fiche de reprise par session (état des dépôts, décisions, reste à faire). La plus récente fait foi. |
| `context/lots/` | Fiches de lots (P0…P21, M15…M31, ED, ML) et comptes rendus. |
| `context/` | `points-restants.md`, `points-restants-court-terme.md`. |
| `specifications/` | Étude validée E1–E10 : vision, exigences fonctionnelles et de réalisme, données, interface, IA adverse. |
| `architecture/` | Architecture et décisions techniques (E11–E14, vision d'architecture, risques, méthode). |
| `docs/` | Guides (créer un scénario, documentation joueur), analyses de bases de données. |
| `tests/` | Cahier de recette (R1), évaluation v1, scénario de test. |

## Langues
- Code, noms, commentaires, messages de commit : **anglais**.
- Fiches, comptes rendus, échanges avec P : **français (France)**, pas de tournures canadiennes.
- Style : direct, orienté action, résultats structurés plutôt que longues explications.

## Règles du moteur (déterminisme au bit près, ADR-03/04)
- Fonctions transcendantes uniquement via `storm_core::math` (libm Rust pur). `f64::sin`, `powi`, etc. sont interdits par `clippy.toml`.
- Pas de `HashMap`/`HashSet` : `BTreeMap`/`BTreeSet` ou listes triées.
- Pas d'horloge machine dans la simulation ; temps en `Tick` entiers de 10 ms.
- Aléatoire uniquement par tirage à compteur `storm_core::rng::uniform(seed, stream, …)`, un flux par sous-système.
- Parallélisme seulement à l'intérieur d'une étape, sur des listes triées par identifiant stable ; écritures appliquées dans un ordre fixe.
- Unités SI dans le moteur ; conversions à l'affichage seulement.

## Organisation du code (dépôt storm)
`crates/storm-core` (monde simulé, ordonnanceur), `storm-geo` (relief, ligne de vue), `storm-data` (base de matériels compilée), `storm-ai` (IA à trois niveaux), `storm-scenario` (scénarios TOML, événements déclaratifs), `storm-cli` (binaire `storm`, bancs), `app/src-tauri` (application Tauri 2), `app/ui` (MapLibre GL JS + milsymbol, hors ligne). Base par défaut : `data/base/storm-base-osint.bin`, scénarios intégrés dans `data/scenarios/`.

## Commandes et tests (règles de P, à respecter)
- `cargo build --release`, `cargo clippy --release --all-targets -- -D warnings`, banc : `./target/release/storm bench 2000 600`.
- **Avant chaque commit** : clippy, banc, et les tests qui couvrent ce qui a changé (`cargo test --release -p <crate> <filtre>`).
- **Suite complète** (`cargo test --release`, environ 25 min sur 2 cœurs) : une seule fois par lot, sur le code intégré, avant de pousser. Ne pas la lancer pour une petite correction ; optimiser le temps de réponse, éviter les compilations et attentes inutiles.
- Préférence du 19/12/2026 : P compile et lance les tests longs sur son Mac ; livrer des correctifs (patchs) et lire les journaux de tests et de build.
- Ne jamais compiler dans un dossier de synchronisation (pCloud).
- Les empreintes attendues sont lues dans `build.ps1` (seule source).

## Procédure de session
- **Début** : relire la dernière reprise, la fiche du lot en cours et les points restants ; vérifier l'état du dépôt ; résumer en trois lignes.
- **Fin** : commit clair ; fiche du lot et feuille de route à jour ; écrire un fichier de reprise (`context/reprises/reprise-session-AAAA-MM-JJx.md` : état des dépôts et commits, lot et tâche en cours, décisions, reste à faire, commandes que P doit lancer).

## Interdits et précautions
- Ne modifier ni supprimer de fichier hors du périmètre demandé ; ne pas pousser sans demande explicite de P.
- Licence : tous droits réservés (`LICENSE`) ; crédits de tiers dans `CREDITS.md`, à tenir à jour.
- Ne jamais écrire de clé, jeton ou mot de passe dans un fichier du dépôt.

## Point ouvert à traiter en priorité
Voir `specifications/BLOCAGE-tirs-air-air.md` : l'état « accroché » n'est presque jamais atteint pour les tirs air-air du scénario `tests/scenarios/tuto-ta-02-patrouille-mazurie.toml`, et l'issue est toujours « manqué ». Enquête à reprendre (localisation du code, cause avec preuves, proposition de règle simplifiée).
