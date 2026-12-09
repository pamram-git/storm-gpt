# STORM

*Simulation of Theater Operations, Realistic & Multidomains* — simulateur militaire de théâtre, solo et multidomaine : air, surface, sous-marin, terre, espace, réseaux et guerre électronique, géopolitique et cyber.

## Présentation

- **Moteur** en Rust, déterministe au bit près : une même graine et les mêmes ordres donnent exactement le même déroulement, sous Windows comme sous Linux.
- **Interface** cartographique 2D/3D (Tauri 2, MapLibre GL JS, symbologie APP-6 / MIL-STD-2525 et NTDS), en français et en anglais, utilisable hors ligne.
- **Base de matériels** (DBS) reconstruite à partir de sources ouvertes : chaque valeur est publiée (source citée), calculée par un modèle STORM ou estimée par analogie ; photos libres de Wikimedia Commons.
- **IA** à trois niveaux (commandement, formations, unités), avec doctrines OTAN et Russie, profils et niveaux de difficulté.
- **Scénarios** intégrés (Baltique, Suwałki, mer Noire…) et éditeur de scénario avec assistant, contrôles en direct et essai de dix minutes.
- **Manuel** en quatre volumes (prise en main, modèles par domaine, IA, création de scénarios), en français et en anglais, et aide intégrée.

## Organisation et compilation

| Dossier | Contenu |
|---|---|
| `crates/` | moteur (`storm-core`), géodésie et relief (`storm-geo`), base de matériels (`storm-data`), IA (`storm-ai`), scénarios (`storm-scenario`), binaire sans affichage (`storm-cli`), outils (`storm-tools`) |
| `app/` | application Tauri (`src-tauri`) et interface (`ui`) |
| `data/` | base compilée, scénarios intégrés, textes de l'interface et de l'aide |
| `docs/manuel/` | manuel (Markdown, FR et EN) |

- Moteur et outils : `cargo build --release`, puis `./target/release/storm bench 2000 600` (banc de référence).
- Interface : `cd app/ui && npm ci && npm run build`, puis `cargo build --release -p storm-app` (Windows, ou Linux avec WebKitGTK).

### Dossiers de l'application

Le code ne contient aucun chemin propre à un ordinateur. Chaque dossier est cherché dans cet ordre :

| Dossier | 1. variable d'environnement | 2. choix des Options | 3. par défaut |
|---|---|---|---|
| Données géographiques | `STORM_GEO` | « Dossier des données géographiques » | `geo` à côté de l'exécutable (packs installés), puis le dossier du développeur, puis `Documents\STORM\geo` |
| Journaux de diagnostic | `STORM_LOGS` | « Dossier des journaux » | le dossier du développeur, puis `Documents\STORM\journaux` |

Les choix des Options sont enregistrés dans `Documents\STORM\options.toml` (à côté des sauvegardes) et prennent effet au lancement suivant. Sans données géographiques, l'application démarre sans relief ni océan et ouvre la fenêtre des packs avec un message.

**Poste du développeur.** Ses propres dossiers sont dans un fichier local non versionné, `%USERPROFILE%\.storm\paths.toml` (clés `geo_dir`, `log_dir`, `pack_dir` : dossier supplémentaire où chercher les archives de packs), lu après les Options. `build.ps1` y ajoute, quand ils existent et n'y figurent pas encore, les dossiers indiqués en tête du script (`$DevPaths`) ; une clé déjà présente n'est jamais modifiée. Exemple :

```toml
geo_dir = 'D:\STORM-geo'
log_dir = 'P:\Mes projets\claude\STORM\journaux'
```

## Licence et crédits

Developed and Published by StormEngine ; auteur : totobimbo. © 2026 StormEngine, tous droits réservés (voir `LICENSE`). Données, bibliothèques, polices et photos de tiers : voir `CREDITS.md` et l'écran « À propos de STORM » (menu Aide).
