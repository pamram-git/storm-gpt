# storm-dbs

Base de matériels de STORM (DBS), reconstruite à partir de sources ouvertes. Chaque valeur est citée d'une source publique (classe P, public), calculée par un modèle de STORM (classe C, calculé), estimée d'après un matériel comparable avec justification (classe E, estimation), ou déclarée inconnue (classe I, inconnu).

| Dossier | Contenu |
|---|---|
| `schema/` | Schéma des fichiers (`README.md`), modèle conceptuel (`mcd.html`) |
| `taxonomy.toml` | Catégories STORM (hiérarchie, libellés, symbole APP-6) |
| `sources/registre.toml` | Registre des sources ouvertes |
| `platforms/{air,surface,subsurface,ground,facility}/` | Une plateforme par fichier |
| `engines/`, `sensors/`, `comms/`, `weapons/`, `munitions/` | Un équipement par fichier |
| `orbats/` | Ordres de bataille publics, un fichier par pays (formations, dotations, inventaire en service) |
| `sites/` | Bases aériennes, ports, garnisons |
| `countries/` | Pays et marines : qualité de la lutte contre les avaries (registre 26.79), un fichier par pays (`us.toml`) |
| `images/{air,surface,subsurface,ground,facility}/` | Une photo libre par plateforme (WebP 480 × 270, crédit dans le bloc `[image]` du fichier de la plateforme) |
| `reports/` | Rapports générés par storm-tools : crédits des photos et récapitulatif des sources (`dbs-credits`), couverture (taux P/C/E/I, `dbs-report`), compilation (`dbs-compile`), tableau de bord autonome `dashboard.html` à ouvrir dans un navigateur (`dbs-dashboard`) |

Couverture visée à terme : armées d'Europe, des Amériques et d'Asie. Ordre de travail : matériels des scénarios STORM, puis Baltique, puis compléments.

## Licence et crédits

Developed and Published by StormEngine ; auteur : totobimbo. © 2026 StormEngine, tous droits réservés (voir `LICENSE`). Les photos restent sous la licence de leur auteur ; les sources et les crédits des photos sont récapitulés dans `reports/credits.md`, généré par `storm-tools dbs-credits`.
