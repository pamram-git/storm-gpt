# P29 — désignation et drones

## Diagnostic

Le journal de la partie contient 12 refus de tir de Hellfire, 17 pertes de désignation et 21 rafales de Kord sur l’unité 15. Les descentes à 100 m signalées concernent les unités 16 à 19 et 22 à 25. Aucune ne concerne les Reaper 14 et 15. Dans le tutoriel, ceux-ci sont affectés à une reconnaissance. Le profil de passe basse de `run_profiles` ne s’appliquait déjà qu’aux missions de frappe ou de suppression.

Un test avec le catalogue a reproduit une autre cause. Le moteur acceptait un tir de mitrailleuse sur un drone à 6 000 m car il comparait la seule distance horizontale au plafond de portée P28. Un second test a reproduit les refus sur les deux circuits de tir quand les capteurs étaient marqués éteints. Ces tests isolent des défauts possibles. Le journal seul ne permet pas d’attribuer chaque refus à une cause précise.

## Hypothèses H de jeu

- Le tireur fournit la désignation en priorité. À défaut, le premier équipier admissible par identifiant prend le relais. Les libellés de nacelles restent ceux du catalogue, faute d’indicateur dédié.
- La portée horizontale est de 15 km le jour et de 7,5 km la nuit. La nuit exige la voie infrarouge. Le réglage d’émission et la portée publiée du capteur n’interviennent pas dans cette capacité passive.
- Le relief est vérifié au départ et à l’arrivée. En vol, le moteur vérifie chaque seconde la présence d’un porteur allié vivant, en vol et à portée. Le circuit des munitions utilise le dernier point connu pour éviter qu’un numéro de contact perdu interrompe à lui seul la désignation. Les autres causes d’échec des tirs restent applicables.
- Au chargement, les appareils de classe `male-drone` reçoivent le réglage individuel désactivant le profil d’attaque. Le joueur peut le modifier. La consigne de mission reste applicable sans bloquer la physique du vol, les manœuvres d’urgence ou le retour à la base. Les anciennes sauvegardes conservent leurs réglages. Le format reste à 61.
- La limite de 1 km des mitrailleuses de chars inclut désormais le dénivelé pour les ordres explicites, la sélection automatique et le départ du coup.

## Contrôles reproductibles

Depuis la racine du dépôt, sous Linux, avec le profil release accéléré utilisé pour les essais.

```sh
export CARGO_PROFILE_RELEASE_LTO=off CARGO_PROFILE_RELEASE_CODEGEN_UNITS=32
export CARGO_PROFILE_RELEASE_OPT_LEVEL=1 CARGO_PROFILE_RELEASE_INCREMENTAL=true
cargo test --release -p storm-core --lib -- p28_ p29_
cargo test --release -p storm-scenario --test p29 --test loadouts
cargo test --release -p storm-scenario --test p29 p29_report -- --ignored --nocapture
cargo clippy --release --all-targets -- -D warnings
cargo build --release
./target/release/storm bench 2000 600
```

Le test de nuit P28 vérifie maintenant les deux côtés du seuil de 7,5 km. Les deux tests de catalogue P29 échouaient avant correction. Les tests de terrain et de disparition du porteur utilisent des situations synthétiques.

## Tutoriel Aérien 7 bis

Chaque partie dure quatre heures. Le test utilise le scénario fourni avec la géopolitique activée, sans relief externe ni commandes manuelles. Les altitudes en mètres sont relevées chaque seconde en mission, hors retour et stationnement. Les colonnes de tir comptent les Hellfire des deux circuits. Un coup au but est un impact ou un tir direct qui touche, que le véhicule soit détruit ou non. Les refus correspondent aux lignes du journal, qui regroupe les répétitions pendant 30 secondes. Les pertes de désignation excluent les interceptions et autres échecs.

| Graine | Lancés | Refus | Désignations perdues | Au but | MQ-9 n°14 | MQ-9 n°15 | Pertes bleues / rouges | Empreinte |
|---|---:|---:|---:|---:|---:|---:|---:|---|
| 20271014 | 82 | 4 | 0 | 32 | 4 792–6 000 | 5 437–6 000 | 0 / 33 | `8d07d42e64703070` |
| 20271015 | 60 | 3 | 0 | 20 | 4 602–6 000 | 5 042–6 000 | 2 / 32 | `e9b4c626994be4b6` |
| 20271016 | 48 | 2 | 0 | 13 | 4 731–6 000 | 5 336–6 000 | 2 / 30 | `9aab6a5fd16ece8b` |

La référence avant P29, avec le même test et dans le même ordre de graines, donne 83, 58 et 48 départs, 8, 6 et 4 refus, 0, 0 et 1 perte de désignation et 31, 21 et 15 coups au but. Les pertes bleues et rouges sont respectivement de 0/33, 2/32 et 2/27. Les plages d’altitude restent identiques. Aucune rafale de Kord visant directement les drones n’apparaît dans ces six rejeux. C’est le test de catalogue isolé qui reproduit le défaut de portée du journal du joueur.

## Livraison

Les 8 tests moteur, les 7 tests de configuration, les 2 tests de catalogue P29 et le test de rejeu passent. Clippy sans avertissement, compilation réussie, empreinte du banc inchangée `212722c3450212c3`. La suite complète reste à l’intégration. Ni la base ni `build.ps1` n’ont changé.

Fichiers moteur dans `crates/storm-core/src/engine/` — `support.rs`, `combat.rs`, `weapons.rs`, `mod.rs`, `airtactics.rs`, `tests.rs`. Chargement et tests dans `crates/storm-scenario/` — `src/models.rs` et `tests/p29.rs`. Journal dans `data/i18n/fr.toml` et `data/i18n/en.toml`.
