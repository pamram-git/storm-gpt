# STORM — bilan P44

Base `gpt/p44-furtifs` à `54a7d296`. Livraison sur `gpt/p44-furtifs-livraison`. Version **0.0.235**, format de sauvegarde **68**.

## Règle de jeu livrée

- Dans `crates/storm-core/src/engine/weapons.rs`, une bombe d’un aéronef affecté à une mission de frappe ou de suppression active attend que l’aéronef atteigne **90 % de l’altitude de mission**. C’est une hypothèse STORM. Le contrôle a lieu lors du largage effectif, y compris pour une salve déjà en file. Une salve bloquée conserve ses munitions.
- Les ordres explicites déclenchent le message « attend son altitude de largage ». Le journal limite les rappels à un par aéronef et par fenêtre de 30 secondes. Les textes sont dans `data/i18n/{fr,en}.toml`.
- Les volumes 1 et 2 du manuel ont été mis à jour en français et en anglais. La version a été relevée dans les manifestes Cargo et les paquets des interfaces.
- Le contrôle réutilise les affectations et les salves existantes. Il ne nécessite aucune donnée sérialisée supplémentaire.

## Suite du P44 — profil d’altitude simplifié

Dans `crates/storm-core/src/engine/airtactics.rs`, l’altitude prévaut dès que les seuls emports restants pour les domaines de la mission sont des bombes. Un appareil déjà dans ce cas dès le départ conserve l’altitude prévue au plan de vol. Si sa dotation change en cours de mission, la surcharge de vol bas est levée à la décision suivante, et l’appareil reprend l’altitude prévue. Le contournement reste disponible. Quand d’autres emports pour les cibles de la mission restent disponibles, le profil de vol bas peut toujours s’appliquer.

Cette hypothèse STORM remplace le déclenchement de la remontée à une distance fixe. Elle vaut pour tous les appareils selon leur dotation de jeu. Aucun seuil de SER ni modèle de montée anticipée n’est ajouté. Le message d’entrée dans le profil est traduit en anglais et en français. Le nouveau profil réutilise le champ sérialisé `popup`, et les anciennes entrées du journal restent traduisibles. La version 0.0.235 et le format de sauvegarde 68 sont conservés.

Le scénario TA‑06 bis n’a pas été rejoué. À l’écran, P peut vérifier dans un scénario fictif que l’entrée dans le profil se journalise une seule fois, que le vol bas cesse après la transition et que le seuil de largage continue de s’appliquer.

## Contrôles

- `python3 tools/manual/check_annex.py` : concordance FR et EN. Les deux fichiers i18n se lisent également avec le parseur TOML.
- Tests ciblés `bomb_release` dans `crates/storm-core/src/engine/tests_air_tactics.rs`. Avant la règle, le test d’ordre direct observe un départ de bombe sous le seuil. Après, les deux tests passent : attente et journal sur ordre direct, reprise au-dessus du seuil, contrôle d’une salve automatique et comportement d’un appareil sans mission. La relance finale a utilisé le profil `release` sans LTO et avec `opt-level=0` pour `storm-core`, via les options de commande Cargo. La suite complète n’a pas été lancée.
- Suite du P44 : quatre tests `bomb_release` passent, dont les deux cas fictifs de maintien et de reprise d’altitude. Sept régressions `a_strike_` passent, ainsi que le test `air_tactics_survive_a_save`. Même profil de test `release` sans LTO et avec `opt-level=0` pour `storm-core`.
- `cargo clippy --release --all-targets -- -D warnings` : réussi.
- `./target/release/storm bench 2000 600` sur le binaire 0.0.235 : **`212722c3450212c3`**, conforme à la référence. Le banc utilise ses propres systèmes de tir et ne simule pas de mission de bombardement.
