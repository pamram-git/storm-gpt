# STORM — bilan P44

Base `gpt/p44-furtifs` à `54a7d296`. Livraison sur `gpt/p44-furtifs-livraison`. Version **0.0.235**, format de sauvegarde **68**.

## Règle de jeu livrée

- Dans `crates/storm-core/src/engine/weapons.rs`, une bombe d’un aéronef affecté à une mission de frappe ou de suppression active attend que l’aéronef atteigne **90 % de l’altitude de mission**. C’est une hypothèse STORM. Le contrôle a lieu lors du largage effectif, y compris pour une salve déjà en file. Une salve bloquée conserve ses munitions.
- Les ordres explicites déclenchent le message « attend son altitude de largage ». Le journal limite les rappels à un par aéronef et par fenêtre de 30 secondes. Les textes sont dans `data/i18n/{fr,en}.toml`.
- Les volumes 1 et 2 du manuel ont été mis à jour en français et en anglais. La version a été relevée dans les manifestes Cargo et les paquets des interfaces.
- Le contrôle réutilise les affectations et les salves existantes. Il ne nécessite aucune donnée sérialisée supplémentaire.

## Périmètre et vérification à l’écran

Ce lot livre le seuil de largage indépendant des performances de l’aéronef. Il ne couvre ni l’exemption de descente fondée sur la SER, ni le calcul d’anticipation de la ressource, ni la répétition de la frappe TA‑06 bis. Aucune altitude au largage ni aucun résultat de frappe TA‑06 bis n’est donc rapporté. Dans un scénario fictif sans défense, P peut vérifier que le journal français et anglais affiche l’attente et que la salve reprend quand l’altitude est atteinte.

## Contrôles

- `python3 tools/manual/check_annex.py` : concordance FR et EN. Les deux fichiers i18n se lisent également avec le parseur TOML.
- Tests ciblés `bomb_release` dans `crates/storm-core/src/engine/tests_air_tactics.rs`. Avant la règle, le test d’ordre direct observe un départ de bombe sous le seuil. Après, les deux tests passent : attente et journal sur ordre direct, reprise au-dessus du seuil, contrôle d’une salve automatique et comportement d’un appareil sans mission. La relance finale a utilisé le profil `release` sans LTO et avec `opt-level=0` pour `storm-core`, via les options de commande Cargo. La suite complète n’a pas été lancée.
- `cargo clippy --release --all-targets -- -D warnings` : réussi.
- `./target/release/storm bench 2000 600` sur le binaire 0.0.235 : **`212722c3450212c3`**, conforme à la référence. Le banc utilise ses propres systèmes de tir et ne simule pas de mission de bombardement.
