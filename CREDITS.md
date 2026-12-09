# Crédits et attributions de STORM

STORM : Developed and Published by StormEngine ; auteur : totobimbo. © 2026 StormEngine, tous droits réservés (voir `LICENSE`). Les composants de tiers ci-dessous restent sous leur propre licence. Les mêmes mentions figurent dans l'écran « À propos de STORM » (menu Aide), attributions cartographiques comprises.

## Base de matériels (DBS)

Base reconstruite à partir de sources ouvertes (dépôt `storm-dbs`, © 2026 StormEngine, tous droits réservés) : documents officiels et constructeurs, publications spécialisées, encyclopédies, presse de défense. Chaque valeur est publiée (classe P, source citée), calculée par un modèle STORM (C) ou estimée par analogie (E). Les sources sont inscrites au registre `storm-dbs/sources/registre.toml` ; leur récapitulatif et les crédits des photos sont générés dans `storm-dbs/reports/credits.md` (`storm-tools dbs-credits`). Aucune valeur reprise d'une base de jeu.

## Photos des matériels

Photos libres de Wikimedia Commons, chacune sous la licence de son auteur (CC BY, CC BY-SA, domaine public, licence « Attribution » de Commons, Open Government Licence britannique avec crédit…). Deux exceptions, créditées comme telles : la silhouette neutre STORM marquée « NOT AVAILABLE » d'un matériel sans photo libre (sous-marin A26 Blekinge, pas encore en service) et une illustration générée par IA fournie par l'auteur (drone de surface Magura V5), toutes deux en CC0. L'auteur et la licence s'affichent sur la fiche d'unité, dans la vue agrandie (avec un lien vers la page source) et dans la liste complète de l'écran « À propos ».

## Données géographiques

| Source | Mention | Licence |
|---|---|---|
| OpenStreetMap | © OpenStreetMap contributors | ODbL 1.0 |
| Protomaps Basemap | Protomaps, à partir des données OpenStreetMap | ODbL 1.0 ; icônes BSD-3-Clause |
| Copernicus DEM GLO-30 / GLO-90 | Produced using Copernicus WorldDEM-30 © DLR e.V. 2010-2014 and © Airbus Defence and Space GmbH 2014-2018, provided under COPERNICUS by the European Union and ESA | Licence Copernicus DEM |
| EMODnet Bathymetry | EMODnet Bathymetry Consortium | Libre, attribution |
| GEBCO | GEBCO Compilation Group | Domaine public, attribution |
| ESA WorldCover 2021 | © ESA WorldCover project / contains modified Copernicus Sentinel data (2021) | CC BY 4.0 |
| Copernicus Marine | E.U. Copernicus Marine Service Information | Licence Copernicus Marine |
| ERA5 | Copernicus Climate Change Service (C3S) | Licence Copernicus |
| World Ocean Atlas 2023 | NOAA National Centers for Environmental Information | Domaine public |
| Marine Regions | Flanders Marine Institute (VLIZ) | CC BY 4.0 |
| Natural Earth (dont frontières Admin 0 au 1/10 M, vue de facto) | naturalearthdata.com | Domaine public |
| CelesTrak, éléments orbitaux GP | CelesTrak (T. S. Kelso), d'après le catalogue de la 18th/19th Space Defense Squadron (space-track.org) | Données publiques, attribution ; non redistribuées : ni dans la base compilée ni dans l'exécutable, téléchargées par l'utilisateur depuis CelesTrak (sans fichier d'orbites, chaque satellite vole sur l'orbite de référence de STORM) |

## Logiciels

| Composant | Auteurs | Licence |
|---|---|---|
| MapLibre GL JS | MapLibre contributors | BSD-3-Clause |
| milsymbol | Måns Beckman | MIT |
| pmtiles (JS, Python, go-pmtiles), @protomaps/basemaps | Protomaps | BSD-3-Clause |
| Preact | Jason Miller et contributeurs | MIT |
| htm | Jason Miller et contributeurs | Apache-2.0 |
| Tauri 2, tauri-plugin-window-state | Tauri Programme within the Commons Conservancy | MIT ou Apache-2.0 |
| Rust et crates (bevy_ecs, rayon, libm, serde, rusqlite, miniz_oxide…) | Projet Rust et auteurs des crates | MIT ou Apache-2.0 pour la plupart ; quelques crates sous Zlib, BSD-3-Clause, ISC ou Unicode-3.0 (licence de chaque crate dans `Cargo.lock` et sur crates.io) |
| cssparser, cssparser-macros, selectors, dtoa-short, option-ext (dépendances de Tauri : dom_query, dirs-sys) | Projet Servo et contributeurs ; auteurs des crates | MPL-2.0 (fichiers non modifiés ; code source sur crates.io) |
| SGP4/SDP4 (propagation des orbites, `storm-core/src/sgp4.rs`) | D. Vallado, P. Crawford, R. Hujsak, T. S. Kelso, « Revisiting Spacetrack Report #3 » (AIAA 2006-6753) ; portage d'après python-sgp4 de Brandon Rhodes ; jeu de vérification `SGP4-VER.TLE` / `tcppver.out` | Code de référence public ; python-sgp4 sous MIT |
| GDAL, rasterio (chaîne de préparation, hors exécutable) | OSGeo, Mapbox | MIT / BSD-3-Clause |

## Polices et symbologie

| Élément | Origine | Licence |
|---|---|---|
| IBM Plex Sans Condensed | IBM Corp. | SIL OFL 1.1 |
| Noto Sans | Google LLC | SIL OFL 1.1 |
| APP-6E, MIL-STD-2525C (codes lus par milsymbol) | OTAN, département de la Défense des États-Unis | Normes publiques |
| Symboles NTDS | Dessinés par STORM | © StormEngine |
