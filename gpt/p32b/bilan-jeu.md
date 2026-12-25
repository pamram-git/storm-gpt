# STORM P32b — journal de session et dégâts des installations

Branche `gpt/p32b-journal-degats`, issue de `p32` à `80cdcb4` (fiche et données d’essai sur la version 0.0.218 à `5bc135f`).

## Intercepteurs

Le moteur émettait bien `Event::Intercept` pour une tentative résolue, réussie ou manquée. Le journal de jeu traduisait déjà cet événement. Dans le journal de session, `app/src-tauri/src/sim.rs` l’ignorait. Pour la partie fournie, 191 départs et 105 fins donnent 86 fins absentes, dont 54 sur 75 AIM-120C, 15 sur 32 Aster et 17 sur 24 IRIS-T. Ces absences ne prouvent pas que les 86 interceptions ont réussi.

La fonction `diag_events` utilise désormais `storm_scenario::log::shot_end`. Une fin est un effet, une perte ou une tentative d’interception résolue. L’arrivée, l’accrochage et la perte d’accrochage sont des événements intermédiaires. Par exemple, `m36 intercepted munition m2` termine l’intercepteur 36 et `m2 lost: Intercepted` termine sa cible. Une tentative ratée donne `missed munition`.

Dans `crates/storm-core/src/engine/weapons.rs`, le moteur classe la fin de vol en `TargetGone` si la cible n’existe plus ou si un autre intercepteur l’a déjà abattue pendant le même pas. La durée du vol et l’occupation des canaux sont conservées. La cause est ajoutée en dernier dans `Loss`, sans décaler les valeurs précédentes. Les sauvegardes restent au format 63. Traductions dans `data/i18n/{fr,en}.toml`.

## Installations

Les points de jeu proviennent de la base compilée. Le chargeur lit la résistance et la règle de service dans `crates/storm-scenario/src/models.rs:547–560`. La charge de jeu du Geran-2 vaut 22,113 et fournit les dégâts nominaux dans `arms.rs:106`. Le moteur applique les dégâts sur l’emprise de l’installation et les réduit au-delà. Dans `crates/storm-core/src/engine/damage.rs`, `hit` cumule les points perdus, `check_out` vérifie le seuil et `lost` constate la destruction. La réparation réduit les dégâts résiduels.

| Type du catalogue | Points de structure | Seuil hors service | Réparation |
|---|---:|---:|---:|
| Bâtiment industriel | 300 | 50 % | 24 h |
| Entrepôt | 90 | 50 % | 12 h |
| Piste | 1 125 | 25 % | 4 h |

Le journal de session omettait également `OutOfAction` et `BackInAction`. Ces deux transitions y figurent maintenant. Le rejeu de référence montre déjà l’entrepôt 7 hors service à 256,1 minutes, puis détruit à 437,3 minutes. La partie du joueur et le rejeu automatique ont des déroulements différents. L’ancien fichier de session ne suffit pas pour conclure à l’absence d’une panne.

**Décision de jeu.** Conserver le cumul, les seuils et le score actuels. Uniformiser le seuil à 50 % rendrait la piste plus résistante aux interruptions. Dans `missions.rs`, « protéger » exige que les unités soient vivantes. Dans `ends.rs`, son échec peut décider de la fin de partie avant la limite de temps. Assimiler une panne réparable à une destruction changerait donc tous les scénarios concernés. Si P souhaite distinguer la continuité du service, une option serait de vérifier la disponibilité uniquement au verdict final. Une autre serait un objectif distinct de maintien en service continu. Aucun de ces changements d’équilibre n’est appliqué.

## Rejeu et rapprochement des compteurs

TA-09, graine 20271118, 720 minutes, sans commandes manuelles. Les nombres de départs diffèrent de la partie fournie, qui inclut les décisions du joueur. Les deux colonnes portent sur le même rejeu automatique.

| Comptage par identifiant de munition | Avant | Après |
|---|---:|---:|
| Départs | 134 | 134 |
| Fins écrites | 91 | 134 |
| Fins manquantes | 43 | 0 |
| Fins en double | 0 | 0 |
| Fins AIM-120C sur 18 départs | 7 | 18 |
| Interceptions réussies écrites côté intercepteur | 0 | 22 |
| Interceptions manquées écrites côté intercepteur | 0 | 21 |
| Cibles abattues, côté cible | 22 | 22 |
| Cibles disparues | 0 | 20 |
| Autres fins « manqué » | 30 | 10 |
| Énergie épuisée | 11 | 11 |
| Impacts sur unités | 28 | 28 |

Les 43 tentatives, 22 cibles abattues, 20 cibles disparues, 10 autres échecs, 11 épuisements et 28 impacts totalisent 134 fins. Le test vérifie l’égalité des ensembles d’identifiants, pas uniquement les totaux. Il ne reste aucune munition en vol. L’empreinte TA-09 reste `ad0fc6541145bc01`.

Le rejeu laisse le poste électrique et la piste endommagés, avec chacun 88,452 points perdus. L’entrepôt 7 a subi cinq impacts dans ce rejeu, contre quatre dans le fichier fourni. Ces quatre impacts à l’intérieur de l’emprise représentent 88,452 points, ce qui dépasse le seuil d’interruption de 45 sans atteindre les 90 points de destruction. L’absence de ligne de panne dans l’ancien journal est donc cohérente avec l’omission diagnostiquée.

## Vérification

```sh
export CARGO_PROFILE_RELEASE_LTO=off CARGO_PROFILE_RELEASE_CODEGEN_UNITS=32
export CARGO_PROFILE_RELEASE_OPT_LEVEL=1 CARGO_PROFILE_RELEASE_INCREMENTAL=false
cargo clippy --release --all-targets -- -D warnings
cargo test --release -p storm-scenario --test p32b -- --nocapture
cargo test --release -p storm-core --lib -- p32b_ a_ship_defends_itself save_resume_and_replay_with_munitions
cargo build --release -p storm-cli
./target/release/storm bench 2000 600
STORM_LOG=1 ./target/release/storm scenario data/base/storm-base-osint.bin gpt/p32b/tuto-ta-09-saturation-varsovie.toml 720 --seed 20271118
```

Le test de rejeu utilise une copie identique du scénario dans `crates/storm-scenario/tests/data/` pour rester autonome à l’intégration. La compilation de l’interface Tauri complète nécessite WebKitGTK 4.1, absent du conteneur. Pour vérifier le chemin réel du journal, la fonction `diag_events` extraite avant et après correction a été compilée et exécutée avec le moteur, en redirigeant la sortie vers un fichier. Le contrôle porte sur TA-09, qui reste sous la limite du journal de 4 096 événements. Les autres scénarios de `build.ps1` et la suite complète n’ont pas été lancés.

Les six tests ciblés passent, dont la reprise de sauvegarde et le cumul des dégâts jusqu’à la panne puis la destruction. Clippy passe sans avertissement sur les crates par défaut. Banc inchangé, `hash=212722c3450212c3`. Aucune empreinte modifiée parmi les deux contrôlées. Ni la base ni `build.ps1` n’ont changé.
