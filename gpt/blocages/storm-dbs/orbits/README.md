# Éléments orbitaux publics (lots P11.2 et diffusion 2)

Un dossier par téléchargement (`AAAA-MM-JJ`), un fichier `<clé>.tle` par système de `platforms/space/` (nom du satellite puis les deux lignes du TLE, format CelesTrak).

## Usage

- **Fichier d'orbites du développeur** : `storm-tools dbs-orbits <storm-dbs> <AAAA-MM-JJ|latest> <sortie.tle>` écrit, depuis un dossier de téléchargement, un fichier d'orbites au format de l'application (jeux d'éléments regroupés sous des en-têtes `# system dbs:satellite:<clé>`). `build.ps1 -Check` le produit (téléchargement du 28/11/2026, `target\release\orbits-dev.tle`) et le désigne par la variable d'environnement `STORM_ORBITS`, pour que les empreintes de contrôle et les tests restent ceux d'avant le format 26.
- **Base compilée (format 26)** : `storm-tools dbs-compile` n'y met plus les éléments orbitaux, seulement, pour chaque système, sa requête CelesTrak (bloc `[tle]` de la fiche : groupe GP, noms d'objets ou numéros NORAD) et son orbite de référence (périgée, apogée, inclinaison, plans). Les éléments ne sont donc pas redistribués dans l'exécutable.
- **Application publique** : elle télécharge les éléments chez CelesTrak au premier lancement, ou à la demande depuis Options › Espace, dans `Documents\STORM\orbites\gp-AAAA-MM-JJ.tle`, et lit le plus récent au chargement d'un scénario. Sans fichier, chaque satellite vole sur l'orbite de référence de son système. Une sauvegarde garde l'orbite de chaque satellite : la reprise ou la relecture d'une partie ne relit pas le fichier.

## Historique

- Source : `celestrak-gp-AAAA-MM-JJ` dans `sources/registre.toml` ; téléchargés par P avec `storm/tools/space/storm-tle-telecharger.ps1`.
- 27/11/2026 (lot P11.2) : premier téléchargement. Sans élément public : CSO, SARah, CERES, KH-11 ; un seul SAR-Lupe publié sur cinq.
- 28/11/2026 (lot P11.6.a) : nouveau téléchargement, avec WGS (9 sur 10 ; WGS-10 demandé par son numéro 44071 au prochain téléchargement), Skynet 5, Blagovest, Meridian (quatre satellites récents gardés sur sept trouvés) ; Sicral 2 absent du catalogue courant (numéro 40614 demandé au prochain téléchargement).
- Le moteur vole sans traînée les éléments éloignés de plus de 30 jours de la date du scénario (satellites opérationnels maintenus sur leur orbite).
