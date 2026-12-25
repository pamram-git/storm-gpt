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

## Sons

Alertes sonores (lot P21 bis). Les fichiers ne sont pas dans l'exécutable : STORM les installe dans le dossier du joueur (`Documents/STORM/sons/`), où chacun peut les remplacer. Les sons d'origine sont listés ci-dessous, avec leur source, leur auteur et leur licence ; la même liste figure dans l'écran « À propos de STORM ».

| Fichier (dans `sons/`) | Source | Auteur | Licence |
|---|---|---|---|
| `air/decollage-chasseur.mp3` | Créé avec ElevenLabs | totobimbo | ElevenLabs, offre payante (usage commercial autorisé) |
| `air/decollage-helicoptere.mp3` | Créé avec ElevenLabs | totobimbo | ElevenLabs, offre payante (usage commercial autorisé) |
| `air/catapultage.mp3` | Freesound [n° 162446](https://freesound.org/s/162446/) « EMALS E-2D Advanced Hawkeye Lauch.flac » (extrait) | qubodup | CC0 1.0 |
| `air/decollage-porteur.mp3` | Freesound [n° 143559](https://freesound.org/s/143559/) « B-25s Taking Off » (extrait) | Fight2FlyPhoto | CC BY 3.0 |
| `air/decollage-transport.mp3` | Créé avec ElevenLabs | totobimbo | ElevenLabs, offre payante (usage commercial autorisé) |
| `air/frappe-partie.mp3` | Freesound [n° 520363](https://freesound.org/s/520363/) « Ruger that.wav » | alean | CC0 1.0 |
| `air/frappe-en-retard.mp3` | Freesound [n° 389511](https://freesound.org/s/389511/) « Digital Alarm Loop.wav » | bbrocer | CC0 1.0 |
| `air/carburant.mp3` | Synthèse STORM | StormEngine | © StormEngine |
| `air/verrouillage-missile.mp3` | Freesound [n° 189327](https://freesound.org/s/189327/) « missile lock on sound » | Alxy | CC0 1.0 |
| `air/missile-en-approche.mp3` | Freesound [n° 189327](https://freesound.org/s/189327/) « missile lock on sound » | Alxy | CC0 1.0 |
| `air/avion-abattu.mp3` | Créé avec ElevenLabs | totobimbo | ElevenLabs, offre payante (usage commercial autorisé) |
| `air/avion-ennemi-abattu.mp3` | Synthèse STORM | StormEngine | © StormEngine |
| `air/raid-hostile.mp3` | Créé avec ElevenLabs | totobimbo | ElevenLabs, offre payante (usage commercial autorisé) |
| `air/decollage-ennemi.mp3` | Freesound [n° 221667](https://freesound.org/s/221667/) « PracticeScramble.WAV » (extrait) | daveincamas | CC BY 4.0 |
| `air/parachutage.mp3` | Créé avec ElevenLabs | totobimbo | ElevenLabs, offre payante (usage commercial autorisé) |
| `air/liaison-drone-perdue.mp3` | Créé avec ElevenLabs | totobimbo | ElevenLabs, offre payante (usage commercial autorisé) |
| `mer/contact-surface.mp3` | Freesound [n° 529559](https://freesound.org/s/529559/) « Ping.wav » | DrMrSir | CC BY 4.0 |
| `mer/missile-antinavire.mp3` | Freesound [n° 882940](https://freesound.org/s/882940/) « Missile Lock Warning » | Qvantor | CC0 1.0 |
| `mer/missile-intercepte.mp3` | Freesound [n° 664262](https://freesound.org/s/664262/) « Confirm Beeps (No Delay).wav » | SilverIllusionist | CC BY 4.0 |
| `mer/navire-touche.mp3` | Freesound [n° 430977](https://freesound.org/s/430977/) « Big impact.wav » | AudioPapkin | CC0 1.0 |
| `mer/incendie-voie-eau.mp3` | Freesound [n° 266157](https://freesound.org/s/266157/) « FmKlaxonReverberant.wav » | zimbot | CC BY 4.0 |
| `mer/navire-coule.mp3` | Freesound [n° 886833](https://freesound.org/s/886833/) « Ship Systems Power Down » | Qvantor | CC0 1.0 |
| `mer/mine-explosion.mp3` | Freesound [n° 819744](https://freesound.org/s/819744/) « UnderWater_Explosion2 » | Akkaittou | CC BY 4.0 |
| `mer/mine-detectee.mp3` | Freesound [n° 883525](https://freesound.org/s/883525/) « Sonar Ping » | Qvantor | CC0 1.0 |
| `mer/convoi-perdu.mp3` | Créé avec ElevenLabs | totobimbo | ElevenLabs, offre payante (usage commercial autorisé) |
| `mer/embarquement.mp3` | Freesound [n° 446108](https://freesound.org/s/446108/) « Hatch/Door Open » | JustInvoke | CC BY 4.0 |
| `mer/debarquement-impossible.mp3` | Freesound [n° 493163](https://freesound.org/s/493163/) « Buzzer sounds (Wrong answer / Error) » | Breviceps | CC0 1.0 |
| `mer/unites-perdues.mp3` | Créé avec ElevenLabs | totobimbo | ElevenLabs, offre payante (usage commercial autorisé) |
| `sous-marin/contact-sonar.mp3` | Créé avec ElevenLabs | totobimbo | ElevenLabs, offre payante (usage commercial autorisé) |
| `sous-marin/torpille-detectee.mp3` | Créé avec ElevenLabs | totobimbo | ElevenLabs, offre payante (usage commercial autorisé) |
| `sous-marin/pinge-sonar-actif.mp3` | Créé avec ElevenLabs | totobimbo | ElevenLabs, offre payante (usage commercial autorisé) |
| `sous-marin/torpille-lancee.mp3` | Créé avec ElevenLabs | totobimbo | ElevenLabs, offre payante (usage commercial autorisé) |
| `sous-marin/sous-marin-touche.mp3` | Créé avec ElevenLabs | totobimbo | ElevenLabs, offre payante (usage commercial autorisé) |
| `sous-marin/sous-marin-ennemi-coule.mp3` | Créé avec ElevenLabs | totobimbo | ElevenLabs, offre payante (usage commercial autorisé) |
| `terre/contact-terrestre.mp3` | Créé avec ElevenLabs | totobimbo | ElevenLabs, offre payante (usage commercial autorisé) |
| `terre/feu-direct.mp3` | Créé avec ElevenLabs | totobimbo | ElevenLabs, offre payante (usage commercial autorisé) |
| `terre/artillerie-entrante.mp3` | Créé avec ElevenLabs | totobimbo | ElevenLabs, offre payante (usage commercial autorisé) |
| `terre/vehicule-detruit.mp3` | Créé avec ElevenLabs | totobimbo | ElevenLabs, offre payante (usage commercial autorisé) |
| `terre/vehicule-ennemi-detruit.mp3` | Freesound [n° 372086](https://freesound.org/s/372086/) « Distant Explosion » | Mr_KeybOred | CC0 1.0 |
| `terre/immobilise.mp3` | Freesound [n° 882941](https://freesound.org/s/882941/) « Warning Beep » | Qvantor | CC0 1.0 |
| `terre/repli-couverture.mp3` | Créé avec ElevenLabs | totobimbo | ElevenLabs, offre payante (usage commercial autorisé) |
| `terre/riposte-impossible.mp3` | Créé avec ElevenLabs | totobimbo | ElevenLabs, offre payante (usage commercial autorisé) |
| `terre/degats-graves.mp3` | Créé avec ElevenLabs | totobimbo | ElevenLabs, offre payante (usage commercial autorisé) |
| `espace/satellite-ennemi.mp3` | Créé avec ElevenLabs | totobimbo | ElevenLabs, offre payante (usage commercial autorisé) |
| `espace/tir-balistique.mp3` | Créé avec ElevenLabs | totobimbo | ElevenLabs, offre payante (usage commercial autorisé) |
| `espace/imagerie-recue.mp3` | Synthèse STORM | StormEngine | © StormEngine |
| `espace/antisatellite.mp3` | Freesound [n° 190469](https://freesound.org/s/190469/) « Rapid Missile launch » | Alxy | CC BY 4.0 |
| `ge-cyber/gnss-perdu.mp3` | Créé avec ElevenLabs | totobimbo | ElevenLabs, offre payante (usage commercial autorisé) |
| `ge-cyber/leurrage-gnss.mp3` | Créé avec ElevenLabs | totobimbo | ElevenLabs, offre payante (usage commercial autorisé) |
| `ge-cyber/intrusion-cyber.mp3` | Créé avec ElevenLabs | totobimbo | ElevenLabs, offre payante (usage commercial autorisé) |
| `ge-cyber/cyber-echec.mp3` | Créé avec ElevenLabs | totobimbo | ElevenLabs, offre payante (usage commercial autorisé) |
| `munitions/munition-approche.mp3` | Montage STORM : Freesound [n° 221667](https://freesound.org/s/221667/) « PracticeScramble.WAV » (extraits accélérés et mixés) et [n° 372086](https://freesound.org/s/372086/) « Distant Explosion » (filtré) | daveincamas ; Mr_KeybOred | CC BY 4.0 ; CC0 1.0 |
| `munitions/tir-impossible.mp3` | Freesound [n° 581602](https://freesound.org/s/581602/) « Beep error » | SamsterBirdies | CC0 1.0 |
| `missions/mission-accomplie.mp3` | Créé avec ElevenLabs | totobimbo | ElevenLabs, offre payante (usage commercial autorisé) |
| `missions/mission-echouee.mp3` | Créé avec ElevenLabs | totobimbo | ElevenLabs, offre payante (usage commercial autorisé) |
| `missions/objectif-atteint.mp3` | Freesound [n° 418525](https://freesound.org/s/418525/) « fasching fanfare - Karnevals Tusch [Tataa] (short) » | Audeption | CC0 1.0 |
| `missions/objectif-echoue.mp3` | Freesound [n° 878452](https://freesound.org/s/878452/) « Game Over Digital Shutdown » | zenosounds | CC BY 4.0 |
| `missions/evenement-scenario.mp3` | Créé avec ElevenLabs | totobimbo | ElevenLabs, offre payante (usage commercial autorisé) |
| `missions/message.mp3` | Créé avec ElevenLabs | totobimbo | ElevenLabs, offre payante (usage commercial autorisé) |
| `geopolitique/adversaire-franchit.mp3` | Freesound [n° 125714](https://freesound.org/s/125714/) « Red Alert Klaxon Re-Creation » (extrait) | wrstone | CC0 1.0 |
| `geopolitique/depassement.mp3` | Freesound [n° 150326](https://freesound.org/s/150326/) « Warning.ogg » | Serithi | CC BY 4.0 |
| `geopolitique/jauge-critique.mp3` | Freesound [n° 886126](https://freesound.org/s/886126/) « Critical Hull Breach Error - Sci-Fi Alarm » | oddwaveaudio | CC0 1.0 |
| `geopolitique/allies-cessez-le-feu.mp3` | Freesound [n° 273148](https://freesound.org/s/273148/) « Long low beep.wav » | ZvinbergsA | CC0 1.0 |
| `systeme/ordre-refuse.mp3` | Créé avec ElevenLabs | totobimbo | ElevenLabs, offre payante (usage commercial autorisé) |
| `systeme/fin-simulation.mp3` | Freesound [n° 741977](https://freesound.org/s/741977/) « Victory sting 5 » | Victor_Natas | CC BY 4.0 |
| `systeme/defaite.mp3` | Créé avec ElevenLabs | totobimbo | ElevenLabs, offre payante (usage commercial autorisé) |
| `systeme/sauvegarde-echouee.mp3` | Freesound [n° 372201](https://freesound.org/s/372201/) « Error Bleep 5 » | original_sound | CC BY 3.0 |
| `systeme/moteur-arrete.mp3` | Créé avec ElevenLabs | totobimbo | ElevenLabs, offre payante (usage commercial autorisé) |
