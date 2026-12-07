# Technical data sheet of STORM

Builds the promotional technical data sheet (in English) from the repositories, so that its
figures follow each version:

- `storm-technical-sheet.html`: the long page, night and day themes, self-contained (fonts, logo
  and screens embedded);
- `storm-technical-sheet-a4-day.html` and `-a4-night.html`: the two-page A4 version, to print
  to PDF (A4, no margins, background graphics on).

## Build

```
cargo build --release            # the passes come from target/release/storm
python3 tools/datasheet/build.py --dbs ../storm-dbs --date "28 November 2026" --out <dir>/storm-technical-sheet.html
```

On Windows: `py tools\datasheet\build.py --dbs ..\storm-dbs --out ...`.

## What comes from where

| Figure | Source |
|---|---|
| version | `Cargo.toml` |
| base format, models, scenarios | `crates/storm-data`, `crates/storm-tools/src/models.rs`, `data/scenarios/` |
| values P / C / E, coverage by folder | `storm-dbs/reports/couverture.md` (run `storm-tools dbs-report` first) |
| counts of platforms, weapons… | files of `storm-dbs` |
| sources | `storm-dbs/sources/registre.toml` |
| satellite passes | `storm passes` on the scenario of `facts.toml` |
| bench (units, compression) | `facts.toml`, by hand, from the reference machine |

The texts are in `datasheet.html` and `datasheet-a4.html`; the screens of the application are in
`assets/img/` (WebP, taken from the application at v0.0.118, English interface; the night hero `tactical-night` at v0.0.191, 06/12/2026).
