# STORM — blocages, lot 1 sur 4 : Trous de capacité du théâtre Baltique

Lis d'abord `gpt/blocages/CONSIGNES-COMMUNES.md` : elles s'appliquent à tout ce lot. Travaille sur la branche `gpt/blocages-lot1`, créée depuis `gpt/blocages`. Dix points, dans l'ordre ci-dessous.

Avance partie par partie : un commit et un contrôle à la fin de chaque partie. Si tu dois t'arrêter, termine la partie en cours, pousse et écris le bilan.

## Partie 1A — Avions et hélicoptère de combat allemands

### B1 — Tornado IDS
- Clé : `tornado-ids`. Catégorie : attack (existe ; fighter est l'alternative).
- Fiche modèle : `gpt/blocages/storm-dbs/platforms/air/f-4e-2020.toml`.
- Déjà en base, réutilisable si une source le confirme : weapon:bk-27 ; sensor:litening-iii ; munition:agm-88-harm ; munition:gbu-12 ; munition:gbu-38 ; munition:chaff-cartridge ; munition:flare-cartridge ; comm:link-16 ; comm:vuhf-average.
- Peut-être à créer (pistes non vérifiées, à confirmer ou écarter) : moteur RB199 ; radar de navigation/attaque et suivi de terrain Tornado ; missile Taurus KEPD 350 ; réservoirs Tornado.
- Créer cette fiche avant B2 (cellule commune). N'ajouter que les capteurs et munitions qu'une source attribue à la version allemande.
- Points de départ (à ouvrir et vérifier) : <https://en.wikipedia.org/wiki/Panavia_Tornado> · <https://de.wikipedia.org/wiki/Panavia_Tornado> · <https://www.bundeswehr.de/de/ausruestung-technik-bundeswehr/luftsysteme-bundeswehr/pa-200-tornado>.

### B2 — Tornado ECR
- Clé : `tornado-ecr`. Catégorie : electronic-warfare (existe ; attack est l'alternative).
- Fiche modèle : `gpt/blocages/storm-dbs/platforms/air/f-4e-2020.toml`.
- Déjà en base, réutilisable si une source le confirme : munition:agm-88-harm ; weapon:bk-27 ; comm:link-16 ; comm:vuhf-average.
- Peut-être à créer (pistes non vérifiées, à confirmer ou écarter) : fiche B1 (cellule commune) ; localisateur d'émetteurs ELS ; moteur RB199.
- Reprendre la cellule de B1. L'emport d'AGM-88 (`dbs:munition:agm-88-harm`, déjà en base) est l'intérêt de la fiche : le relier avec sa source et une configuration `[[loadout]]` publiée.
- Le tableur de P est vide pour cette fiche.
- Points de départ (à ouvrir et vérifier) : <https://en.wikipedia.org/wiki/Panavia_Tornado_ECR> · <https://de.wikipedia.org/wiki/Panavia_Tornado>.

### B3 — Tigre UHT
- Clé : `tiger-uht`. Catégorie : attack-helicopter (existe).
- Fiche modèle : `gpt/blocages/storm-dbs/platforms/air/tigre-had.toml`.
- Déjà en base, réutilisable si une source le confirme : platforms/air/tigre-had (modèle) ; engine:mtr390-e ; sensor:strix ; munition:hot-3 ; munition:fim-92-stinger ; comm:vuhf-average.
- Peut-être à créer (pistes non vérifiées, à confirmer ou écarter) : viseur de mât Osiris ; missile PARS 3 LR ; roquettes 70 mm ou nacelle HMP400.
- Partir de `tigre-had`, mais vérifier moteur, viseur et armement : la version UHT est différente.
- Attention : Le Tigre HAD porte FR et ES seulement ; canon GIAT 30 non repris sans source.
- Points de départ (à ouvrir et vérifier) : <https://en.wikipedia.org/wiki/Eurocopter_Tiger> (registre : `wikipedia-tiger`) · <https://de.wikipedia.org/wiki/Eurocopter_Tiger>.

## Partie 1B — Aéronavale et drone allemands

### B5 — NH90 Sea Tiger
- Clé : `nh90-sea-tiger`. Catégorie : naval-helicopter (existe).
- Fiche modèle : `gpt/blocages/storm-dbs/platforms/air/nh90-caiman-marine.toml`.
- Déjà en base, réutilisable si une source le confirme : platforms/air/nh90-caiman-marine et sh-90a (mêmes cellules NH90 NFH) ; platforms/air/nh90-tth (nations dont DE) ; engine:rtm322-01-9 ; sensor:enr-ocean-master ; sensor:flash ; sensor:helras ; munition:mu90 ; munition:marte-mk2s ; comm:vuhf-average.
- Peut-être à créer (pistes non vérifiées, à confirmer ou écarter) : missile Marte ER ; boule FLIR ; ESM.
- Une source doit établir le sonar, le radar et l'armement de la version allemande ; ne pas les déduire du Caïman.
- Attention : Ne pas recopier le tableur B9 (autre version) ; sonar Flash ou HELRAS à établir par source.
- Points de départ (à ouvrir et vérifier) : <https://www.bundeswehr.de/de/ausruestung-technik-bundeswehr/luftsysteme-bundeswehr/bordhubschrauber-nh-90-sea-tiger> · <https://www.airbus.com/en/newsroom/press-releases/2025-12-german-navy-takes-over-first-nh90-sea-tiger> · <https://en.wikipedia.org/wiki/NHIndustries_NH90> (registre : `wikipedia-nh90`).

### B6 — Sea Lynx Mk 88A
- Clé : `sea-lynx-mk88a`. Catégorie : naval-helicopter (existe).
- Fiche modèle : `gpt/blocages/storm-dbs/platforms/air/wildcat-hma2.toml`.
- Déjà en base, réutilisable si une source le confirme : munition:mk-46 ; engine:gem-2-1004d (A129, variante à confirmer) ; munition:mu90 ; comm:vuhf-average.
- Peut-être à créer (pistes non vérifiées, à confirmer ou écarter) : moteur Gem 42 ; radar Seaspray Mk 3000 ; sonar trempé AQS-18 ; missile Sea Skua.
- Relier les armes seulement si une source les attribue au Mk 88A.
- Attention : Cité comme hélicoptère embarqué des F123/F124 (surface/sachsen-f124.toml) : à relier à leurs groupes aériens.
- Points de départ (à ouvrir et vérifier) : <https://www.bundeswehr.de/de/ausruestung-technik-bundeswehr/luftsysteme-bundeswehr/bordhubschrauber-mk88a-sea-lynx-> · <https://en.wikipedia.org/wiki/Westland_Lynx>.

### B7 — Heron TP
- Clé : `heron-tp`. Catégorie : male-drone (existe).
- Fiche modèle : `gpt/blocages/storm-dbs/platforms/air/mq-9b.toml`.
- Déjà en base, réutilisable si une source le confirme : engine:pt6a-60a (famille PT6, variante à confirmer) ; sensor:hermes-900-eo (patron) ; comm:milsatcom-terminal ; comm:vuhf-average.
- Peut-être à créer (pistes non vérifiées, à confirmer ou écarter) : moteur PT6A-67 ; boule EO/IR MOSP ; radar SAR/GMTI ; armements (non publiés ?).
- Ne saisir aucun armement si aucune source n'en publie le type.
- Points de départ (à ouvrir et vérifier) : <https://en.wikipedia.org/wiki/IAI_Eitan> · <https://de.wikipedia.org/wiki/IAI_Heron_TP>.

## Partie 1C — Corvettes russes de la Baltique

### R11 — Parchim II (projet 1331M)
- Clé : `parchim-ii`. Catégorie : corvette (existe).
- Fiche modèle : `gpt/blocages/storm-dbs/platforms/surface/pauk-class.toml`.
- Déjà en base, réutilisable si une source le confirme : munition:rgb-60 ; munition:9m32m-strela-2m ; weapon:ak-176ma ; weapon:ak-630m ; comm:vuhf-average ; comm:hf-average.
- Peut-être à créer (pistes non vérifiées, à confirmer ou écarter) : torpilles 400 mm ; sonar de coque et trempé.
- Points de départ (à ouvrir et vérifier) : <https://en.wikipedia.org/wiki/Parchim-class_corvette> · <https://globalmilitary.net/ships/parchim>.

### R9 — Tarantul III (projet 1241.1M)
- Clé : `tarantul-iii`. Catégorie : corvette (existe).
- Fiche modèle : `gpt/blocages/storm-dbs/platforms/surface/tarantul.toml`.
- Déjà en base, réutilisable si une source le confirme : platforms/surface/tarantul (Tarantul I, nations RO ; la description couvre aussi le Mulniya bulgare) ; weapon:ak-176ma ; weapon:ak-630m ; munition:9m32m-strela-2m ; sensor:garpun-bal ; comm:vuhf-average ; comm:hf-average.
- Peut-être à créer (pistes non vérifiées, à confirmer ou écarter) : missile P-270 Moskit.
- Fiche distincte de `tarantul` (Tarantul I roumain et bulgare), à ne pas modifier.
- Attention : Ne pas modifier la fiche tarantul (empreintes des scénarios).
- Points de départ (à ouvrir et vérifier) : <https://en.wikipedia.org/wiki/Tarantul-class_corvette> (registre : `wikipedia-tarantul`) · <https://www.globalmilitary.net/ships/tarantul>.

### R8 — Nanuchka III (projet 1234.1)
- Clé : `nanuchka-iii`. Catégorie : corvette (existe).
- Fiche modèle : `gpt/blocages/storm-dbs/platforms/surface/karakurt.toml`.
- Déjà en base, réutilisable si une source le confirme : munition:9m33m3 (Osa) ; weapon:ak-176ma ; weapon:ak-630m ; sensor:mineral-me ; comm:vuhf-average ; comm:hf-average.
- Peut-être à créer (pistes non vérifiées, à confirmer ou écarter) : missile P-120 Malakhit ; lanceur Osa-MA ; radar Titanit.
- Points de départ (à ouvrir et vérifier) : <https://en.wikipedia.org/wiki/Nanuchka-class_corvette> · <https://naval-encyclopedia.com/cold-war/ussr/nanuchka-class-corvette.php?amp=1>.

## Partie 1D — Règle de jeu des drones FPV

### B21 — Emploi des drones FPV (moteur, registre 24.20)
Les fiches `fpv-ru` et `fpv-ua` existent, mais une unité FPV n'a aucun effet dans le jeu. On veut une **règle de jeu abstraite**, la plus simple possible, sans modèle de pilotage, de charge ou de brouillage réel.

Règle voulue :
1. Un ordre « Attaquer » donné à une unité `fpv-drone` sur un contact au sol l'envoie vers ce contact.
2. À l'arrivée, un seul tirage (`rng::uniform`) décide : réussite 40 % de jour, moitié de nuit. L'unité est consommée dans les deux cas.
3. En cas de réussite, l'effet passe par la chaîne de dégâts existante, avec le projectile antichar déjà en base `dbs:munition:rpg-7` comme équivalent de jeu.
4. Liaison perdue ou bout de fibre atteint : le comportement existant de `linkloss.rs` s'applique, sans attaque.
5. L'IA et le tir automatique ne s'en servent pas dans ce lot.
6. Une ligne de journal par issue, en anglais et en français.

Les valeurs 40 %, moitié la nuit et l'équivalent RPG-7 sont des **hypothèses STORM à valider par P** : constantes nommées et commentées « hypothèse H, lot blocages 1 ».

Repères (relevés le 27/12/2026, les lignes peuvent avoir bougé) :
- `crates/storm-core/src/engine/weapons.rs` 1099-1120 : Loiterers, constantes LOITER_* (munitions rôdeuses : endurance, altitude, orbite, identification)
- `crates/storm-core/src/engine/weapons.rs` 1394 (refus de zone 1431-1432) : accept_fire (acceptation d un tir, Aim::Area réservé aux rôdeuses)
- `crates/storm-core/src/engine/weapons.rs` 1454-1735 (départ 1628-1635, rôdage 1716-1720) : step (vol et guidage des munitions)
- `crates/storm-core/src/engine/weapons.rs` 2174-2236 : loiter_step (recherche sur zone et choix de cible)
- `crates/storm-core/src/engine/weapons.rs` 2237-2260 : loiter_class (priorité des cibles)
- `crates/storm-core/src/engine/weapons.rs` 2680-3185 (rôdeuses 2784-2791, 3109-3180) : auto_engage (engagement automatique)
- `crates/storm-core/src/engine/weapons.rs` 2886-2940 : auto_engage (interception) (avions contre drones lents)
- `crates/storm-core/src/engine/mod.rs` 1155-1161 : set_loiter / loiter_endurance (API)
- `crates/storm-core/src/engine/mod.rs` 2307-2308 : application des commandes (coupe un ordre au bout de la fibre)
- `crates/storm-core/src/engine/comms.rs` 118-196 (et 396-430) : fpv_radio_link (145), fiber_link (152), is_operator, is_wired (liaisons radio FPV (10 km) et fibre)
- `crates/storm-core/src/engine/linkloss.rs` 98-135 : is_lost, set_link_drone, operator_link_lost, fiber_length (état de liaison)
- `crates/storm-core/src/engine/linkloss.rs` 135-205 : fiber_reach, tether_goto (145), run_fiber_tether (172) (laisse de la fibre)
- `crates/storm-core/src/engine/linkloss.rs` 205-275 : run_link_loss, run_link_states (211), set_link_order, link_event (liaison perdue : maintien, retour, reprise)
- `crates/storm-core/src/engine/tests_v0b_fiber.rs / tests_v0b_link.rs` fichiers entiers : tests (à étendre)
- `crates/storm-scenario/src/models.rs` 636-663, 666-726 (710-714) : DRONE_CLASSES, control_link_model, fit_comms (quels drones reçoivent une liaison opérateur)
- `crates/storm-scenario/src/arms.rs` 160-167 : chargement d arme (set_loiter selon l endurance)
- `crates/storm-scenario/src/log.rs` 330-339 : lines (journal de liaison)
- `crates/storm-tools/src/compile.rs` 765-806 : control_link (control_link / fiber_length -> CommFit (fpv-drone = radio par défaut))
- `crates/storm-tools/src/weapons.rs` 156-258 (235, 253) : munition (endurance seulement pour kind loitering-munition)
- `crates/storm-tools/src/dbs.rs` 35, 263 : CONTROL_LINKS (contrôle du champ)
- `app/src-tauri/src/sim.rs` 1645-1647, 2368-2369, 2520 : commande « loiter », fiche d arme (interface côté Rust)
- `app/ui/src/main.js` 2430-2480, 2825, 3930-3936, 4049-4055 : loiterHere et zones (menu radial et carte)
- `data/i18n/fr.toml (et en.toml)` 2004-2010, 2199-2204 : rad.loiter, loiter.*, log.link_*, log.fiber_limit (textes)

Contraintes propres à B21 :
- travailler dans `crates/` et `data/i18n/`, pas dans la copie de la base ;
- pas de modification de `data/base/storm-base-osint.bin` ni de `build.ps1` ;
- si l'état sauvegardé change, ne pas changer le format (67) : écrire « needs save format bump » dans le bilan ;
- tests : réussite, échec, nuit, liaison perdue, reprise de sauvegarde si un état est ajouté ;
- `cargo clippy --release --all-targets -- -D warnings`, tests ciblés, puis `./target/release/storm bench 2000 600` : `hash=212722c3450212c3` attendu.


## Compte rendu
Écris `gpt/blocages/bilan-lot1.md` selon le modèle de `CONSIGNES-COMMUNES.md`, puis pousse la branche.
