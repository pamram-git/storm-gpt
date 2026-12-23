# Player documentation of STORM

Four volumes, one self-contained HTML page each (night and day themes, fonts and pictures embedded):

| Volume | Sources | Title |
|---|---|---|
| vol1 | `docs/manuel/vol1/` | Prise en main |
| vol2 | `docs/manuel/vol2/` | Manuel de référence (comportements des unités et de l'IA) |
| vol3 | `docs/manuel/vol3/` | L'IA adverse |
| vol4 | `docs/manuel/vol4/` | Création de scénarios |

```
python3 tools/manual/build.py vol2 --out <dir>/storm-manuel-vol2.html
```

Sources: one Markdown file per sub-chapter, sorted by name (`20-…` opens chapter 2 with its picture).
Blocks: `:::fiche Title` (behaviour card, one `**Label** : text` per line), `:::conseil`, `:::attention`,
closed by `:::`. No reference to development (lots, commits, registry) in the texts.

## Bibliothèque technique (page d'aide)

`python3 tools/manual/library.py --out <dossier>` construit les quatre volumes et `index.html`, la page d'accueil de l'aide : étagère de classeurs (un par volume, couleur codée), ouverture sur les intercalaires, recherche dans les quatre volumes, accès rapides, bulletin de révision, liste des chapitres en vigueur. Volumes nommés `storm-manual-vol<n>_<LANG>.html` (LANG = FR, EN) ; tous les fichiers vont ensemble (liens relatifs). Édition et bulletin : constantes `EDITION` et `REVISIONS` de `library.py`.

Pictures: `docs/manuel/<vol>/img/<name>.webp`, shared by both languages, referenced as `![caption](img/<name>.webp)`. A picture not taken yet stays in the source as an HTML comment (`<!-- CAPTURE À FAIRE … -->` in French, `<!-- SCREENSHOT TO TAKE … -->` in English) holding the ready-made image line: once the `.webp` file exists, uncomment the line (a missing file stops the build).
