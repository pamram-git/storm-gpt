# P28 — règles de jeu et vérification

## Hypothèses H

- Au chargement, l’inventaire des canons fixes est conservé, sauf quantité imposée. Le GAU-22/A reste visible sans portée de tir lorsque la portée manque.
- Les avions de catégorie `attack` disposent d’un modèle de canon distinct. Le profil de vol existant reste maître de la trajectoire. Le tir au sol exige un écart d’altitude de 500 m au plus avec la cible et une rafale complète de 20 obus. Une rafale a 40 % de chances de toucher de jour, 20 % de nuit. Les effets passent par le modèle existant du véhicule.
- Le kit de tir direct aérien privilégie son emplacement de missile guidé au-delà de 1 500 m. La portée du canon est plafonnée à 1 500 m. Les limites de la base et les règles de contact continuent de s’appliquer. Aucun tir à une distance précise n’est garanti. Un hélicoptère reste une cible aérienne pour les défenses, même pendant un tir direct.
- La désignation est une capacité du camp. Le moteur vérifie une vue dégagée par un équipement actif compatible au départ, chaque seconde et à l’arrivée. Sans désignation au départ, le stock reste intact. Une interruption en vol entraîne un échec. Un équipier peut prendre le relais. En cas de choix, le plus petit identifiant est retenu.
- Faute d’indicateur dédié dans le catalogue, les libellés de la liste de `support.rs` font foi. Le viseur générique portant la mention « laser » représente celui de l’Apache. La nuit, seule la voie thermique est admise à demi-portée. La probabilité de réussite des canons et roquettes non guidées concernés est divisée par deux.
- Une mitrailleuse de char ne peut intercepter aucune munition. Contre un aéronef, chaque rafale arrivée à destination peut occasionner des dégâts avec une probabilité de 2 %. La portée est plafonnée à 1 km.
- Les messages de décision sont traduits en français et en anglais. La commande ci-dessous affiche les clés brutes pour faciliter le comptage. Le format de sauvegarde reste à 61.

## Reproduction

```sh
cargo test --release -p storm-core --lib -- p28_ a_ship_defends_itself a_command_missile_is_lost vehicles_engage_on_their_own save_resume_and_replay_with_munitions
cargo test --release -p storm-scenario --test loadouts
cargo clippy --release --all-targets -- -D warnings
cargo build --release
./target/release/storm bench 2000 600
STORM_LOG=1 STORM_DECISIONS=mis.p28 ./target/release/storm scenario data/base/storm-base-osint.bin gpt/p28/diag.toml 60
```

## Contrôle Linux

17 tests ciblés réussis, Clippy sans avertissement, compilation et banc réussis. Profil release accéléré pour ces contrôles (optimisation 1, LTO désactivée, 32 unités de génération, compilation incrémentale). Empreinte du banc `212722c3450212c3`. La suite complète et les empreintes des scénarios de `build.ps1` restent à vérifier à l’intégration.

Sur `diag.toml`, graine 2028, à 60 min, l’empreinte est `c226b3c4393b548c`. Les deux A-10C ont tiré 19 et 16 rafales, dont 12 au but au total. Les deux Apache ont chacun tiré une fois au M230 et n’ont lancé aucun Hellfire. Les 10 tirs avec désignation sont 8 Hellfire du Reaper et 2 GBU-12. Aucun refus ni perte de désignation dans ce rejeu de jour. Le Tor a tiré 16 fois, le Strela 12 fois et les deux Verba une fois chacun. Les Kord n’ont intercepté aucune munition. Pertes à 60 minutes, 13 unités rouges et aucune bleue.

Le test de catalogue vérifie séparément, sur ordre, le tir direct de l’Apache et la possibilité pour chacune des trois défenses de tirer sur lui. Il ne garantit pas la priorité de ce contact en mode automatique. Le résultat très asymétrique de cette partie demande une revue d’équilibre sur d’autres graines.
