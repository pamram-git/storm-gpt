# STORM — lot P44 pour GPT : les avions furtifs bombardent depuis leur altitude de mission

## Cadre
STORM est un **jeu** de stratégie solo (projet personnel, sans diffusion), dans la lignée des jeux de guerre sur ordinateur. Les règles sont des **règles de jeu** : approximations et simplifications assumées. Il ne s'agit **pas** d'optimiser ni de modéliser fidèlement des systèmes réels ; on veut seulement que le comportement des avions du jeu soit plausible pour le joueur. En cas de doute, simplifie.

Dépôt : `pamram-git/storm-gpt`, copie de travail de `pamram-git/storm`. Lis `CLAUDE.md` à la racine et respecte-le :
- code, commentaires et commits en anglais ;
- déterminisme au bit près : pas de `HashMap`/`HashSet`, mathématiques via `storm_core::math`, aléatoire via `storm_core::rng::uniform` ;
- textes en anglais et en français dans `data/i18n` ;
- manuel en français (France) et en anglais : `docs/manuel/` et `docs/manuel/en/`.

Pars de la branche **`gpt/p44-furtifs`** (storm main c70239c, version 0.0.234, format de sauvegarde 68). Travaille dans **`gpt/p44-furtifs-livraison`** et pousse cette branche, sans rien fusionner. Passe la version à 0.0.235 (`Cargo.toml`, les entrées storm-* de `Cargo.lock`, `app/ui/package.json`, `app/editor-ui/package.json`, `app/ui/package-lock.json`).

## Constat (partie du joueur, tutoriel TA-06 bis)
Dans `gpt/p44/tuto-ta-06b-renseignement-kaliningrad-prepare.toml` (copie du tutoriel, à ne pas intégrer dans `data/scenarios/`), quatre F-35A « Lightning » ont une mission de frappe contre les lanceurs Iskander, avec une altitude de mission de 9 000 m (`alt_m = 9000`). Ils sont partis à cette altitude, puis sont descendus à très basse altitude en approchant des défenses russes, et ont **largué leurs GBU-31 (JDAM) à environ 200 m du sol**.

Ce qu'on veut : **un avion furtif en mission de frappe reste à son altitude de mission** pour s'approcher et larguer ses bombes. Il ne fait pas de pénétration à basse altitude.

## D'où vient le comportement
`crates/storm-core/src/engine/airtactics.rs`, comportement **Attack profile** (`PROFILE`, description en tête du fichier, code vers les lignes 700 à 810) :
- à moins de `LOW_INGRESS` (40 km) du bord d'une bulle de défense connue, l'avion descend à `LOW_AGL` (100 m) en suivi de terrain ;
- il remonte à son altitude de mission pour le largage (« pop-up ») quand il ne lui reste que des bombes et qu'il est à moins de leur portée plus `POPUP_LEAD` (3 km) de la cible ;
- la portée d'une bombe guidée est fixe dans la base (`range_max`, 24 km pour la GBU-31), quelle que soit l'altitude de largage. L'avion peut donc tirer pendant qu'il remonte, ou sans être remonté du tout. C'est probablement ce qui a donné le largage à 200 m.

La signature radar de chaque type d'avion est dans la base compilée : `rcs` (par aspect) dans les signatures de `crates/storm-core/src/engine/sense.rs` (vers la ligne 291). Valeurs de face actuelles : F-35A 0,00135 m² (classe C, signature de 5e génération), F-16C et Typhoon nettement plus haut.

## À faire
1. **Avions furtifs** : un avion dont la SER de face (`rcs`, aspect avant, la valeur la plus basse si plusieurs bandes) est inférieure à un seuil `LOW_OBSERVABLE_RCS` (hypothèse de jeu, H : **0,01 m²**) **ne descend pas** à basse altitude dans le profil d'attaque. Il garde son altitude de mission jusqu'au largage. Le contournement des bulles (`detour`) reste actif pour lui. Écris la décision dans le journal des décisions, comme les autres comportements (une ligne au début du segment d'attaque suffit, clé i18n en français et en anglais).
2. **Pas de largage de bombe pendant le pop-up** : pour tous les avions, une bombe (`WeaponKind::Bomb`, chute libre ou planante) n'est larguée que si l'avion est à son altitude de mission (à une marge près, H : 90 % de l'altitude de mission, ou 300 m de moins, la plus simple des deux règles). Tant qu'il remonte, il continue vers la cible sans tirer. Si un ordre du joueur « Attaquer » ou « Attaquer avec… » demande le tir, garde la même règle mais signale-la dans le journal (« attend son altitude de largage »).
3. **Pop-up assez tôt** : le pop-up commence assez loin pour que l'avion atteigne son altitude de mission avant d'être à portée. Calcule la distance avec sa vitesse et son taux de montée (simplifié : temps de montée × vitesse sol, plus `POPUP_LEAD`). Si le modèle de vol n'a pas de taux de montée simple, prends une valeur de jeu documentée (H).
4. Ne change pas le comportement des avions non furtifs **hors** des points 2 et 3 (ils descendent toujours à basse altitude près des défenses).
5. Si le comportement doit pouvoir se couper, réutilise le mécanisme existant (`Command::SetAirTactic`, table de scénario `[[air_tactics]]`) plutôt qu'un nouveau. N'ajoute pas de nouvelle règle de jeu si ce n'est pas nécessaire. Si un nouvel état doit être sauvegardé, passe le format de sauvegarde à 69 avec lecture du format 68 (exemple : `crates/storm-core/src/engine/save.rs`, la lecture des formats précédents) ; sinon ne le change pas.

## Tests
- Test ciblé 1 : un F-35A (ou un avion de test avec une SER de face de 0,001 m²) en mission de frappe à 9 000 m contre une cible sous une bulle de défense connue garde son altitude de mission (au moins 8 000 m) jusqu'au largage.
- Test ciblé 2 : un avion non furtif dans la même situation descend à basse altitude, remonte, et **ne largue pas** sa bombe sous 90 % de son altitude de mission.
- Essai du scénario sans affichage (base dans `data/base/storm-base-osint.bin`) :
  `./target/release/storm scenario data/base/storm-base-osint.bin gpt/p44/tuto-ta-06b-renseignement-kaliningrad-prepare.toml 200`
  Indique dans le bilan l'altitude des F-35A au largage, et si les Iskander sont touchés.
- `cargo clippy --release --all-targets -- -D warnings`.
- Banc `./target/release/storm bench 2000 600` : donne l'empreinte obtenue. Elle peut changer si le banc contient des frappes à la bombe ; dis lesquelles et pourquoi. Ne lance pas la suite complète (`cargo test --release`) : elle sera lancée à l'intégration.

## Manuel
Mets à jour le profil d'attaque, en français et en anglais :
- `docs/manuel/vol2/` : section des tactiques aériennes (cherche « pop-up » ou « basse altitude ») ;
- `docs/manuel/vol1/` si le comportement y est décrit.
Indique les hypothèses (seuil de SER, marge d'altitude, taux de montée) comme « hypothèse STORM ». Lance `python3 tools/manual/check_annex.py`.

## Compte rendu
Rédige `gpt/p44/bilan.md` (en français) :
- ce qui a changé (fichiers, comportement), avec les valeurs des hypothèses ;
- format de sauvegarde (changé ou non) ;
- tests lancés et résultats, essai du scénario TA-06 bis (altitude au largage, résultat de la frappe), clippy, empreinte du banc ;
- ce qui reste à faire ou à vérifier par P à l'écran.
