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
