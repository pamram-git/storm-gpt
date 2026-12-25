# STORM — lot P33 pour GPT : canon des chasseurs contre les cibles lentes, couche de défense bon marché dans le tutoriel TA-09

## Cadre
STORM est un **jeu** de stratégie solo (projet personnel, sans diffusion), dans la lignée des jeux de guerre sur ordinateur. Les règles sont des **règles de jeu** : approximations et simplifications assumées. Il ne s'agit **pas** d'optimiser ni de modéliser fidèlement des systèmes réels ; on cherche seulement un comportement de jeu lisible pour le joueur. En cas de doute, simplifie.

Dépôt : `pamram-git/storm-gpt` (copie de travail de `pamram-git/storm` ; Rust, Bevy ECS sans affichage pour le moteur, Tauri 2 pour l'application). Lis `CLAUDE.md` à la racine et respecte-le :
- code, commentaires, messages de commit en anglais ;
- déterminisme au bit près : pas de `HashMap`/`HashSet`, mathématiques via `storm_core::math`, aléatoire via `storm_core::rng::uniform` avec un flux dédié ;
- textes de l'interface en anglais et en français (`data/i18n/en.toml`, `fr.toml`).

Pars de la branche **`p33`** (version 0.0.219). Travaille dans une branche `gpt/p33-canon-couche-courte` et pousse-la. Ne fusionne rien. Monte la version à 0.0.220 dans les fichiers suivants : `Cargo.toml`, `Cargo.lock` (paquets storm-*), `app/ui/package.json`, `app/editor-ui/package.json`, `app/ui/package-lock.json`.

## Le constat dans le jeu
Le tutoriel « Aérien 9 » (TA-09) se joue en deux phases :
- d'abord des missiles de croisière lancés sur des sites autour de Varsovie ;
- puis des drones lents et des leurres.

Dans une partie de 12 h, les chasseurs du joueur ont tiré 68 missiles air-air à longue portée, dont une grande part sur des drones lents. 29 ont manqué. Le joueur n'a pas de moyen moins coûteux contre les drones. Le tutoriel doit pourtant apprendre la défense en couches et l'économie des munitions.

## Tâche 1 — règle de jeu : le canon des chasseurs contre les cibles aériennes lentes
Le lot P28 a déjà donné aux avions d'attaque des rafales de canon contre le sol, avec une règle simple :
- passe à 500 m au plus ;
- rafale de 20 coups ;
- probabilité forfaitaire de toucher, divisée par deux la nuit.

Le code se trouve dans `crates/storm-core/src/engine/support.rs`, ainsi que dans `combat.rs` et `airtactics.rs`. Étends cette règle, sur le même modèle, aux cibles aériennes lentes :
- Une cible aérienne « lente » vole à moins d'environ 100 m/s. Utilise une constante nommée. La règle couvre les drones et les leurres, mais pas les avions rapides ni les missiles de croisière.
- Un chasseur qui dispose d'un canon interne (l'arme canon de l'aéronef dans la base compilée) et qui engage une cible lente choisit le canon plutôt qu'un missile, tant qu'il lui reste des obus. Il garde ses missiles pour les autres cibles. Sans obus, le comportement actuel s'applique.
- Résolution : une rafale quand le chasseur est à 500 m au plus de la cible. La probabilité de destruction par rafale est une constante, par exemple 0,6 de jour, divisée par deux la nuit. La rafale consomme des obus.
- Chaque rafale a ses événements dans le journal, avec une ligne de fin (les mêmes événements que les rafales P28 conviennent).

Commence par lire comment l'engagement air-air automatique choisit son arme (`weapons.rs`, choix du lanceur) et comment P28 a branché les rafales contre le sol. Réutilise le plus possible et garde la règle courte et isolée.

Ajoute un test ciblé avec un F-16C armé d'un canon et d'AIM-120C :
- contre quelques drones lents, il tire au canon et ne tire aucun AIM-120C ;
- contre un avion rapide, il tire un AIM-120C.

Si tu ajoutes un état sérialisé, monte le format de sauvegarde (actuellement 63) et garde la lecture des anciens formats. Ajoute alors un test de sauvegarde puis reprise au bit près.

## Tâche 2 — scénario : une couche de défense bon marché autour des sites
Les fichiers à modifier se trouvent dans ce dossier `gpt/p33/` :
- `tuto-ta-09-saturation-varsovie.toml` : le joueur crée ses patrouilles ;
- `tuto-ta-09b-saturation-varsovie-preparee.toml` : les patrouilles sont en place ;
- les fichiers de même nom dans `i18n/`.

Modifie-les sur place, dans ce dossier.

Étapes :
1. Cherche dans la base compilée (`data/base/storm-base-osint.bin` ; les sous-commandes de `./target/release/storm` permettent de l'inspecter) les systèmes sol-air à très courte portée ou les canons antiaériens disponibles pour un camp polonais. N'utilise que ce que la base contient et n'ajoute aucune donnée.
2. Place une petite couche bon marché sur les sites visés par les drones : poste de Mościska, gare de triage de Praga, piste de Modlin, centrale de Kozienice. Compte une ou deux unités par site, dans le camp bleu. Le dépôt de Płock reste sans défense, et c'est voulu.
3. Adapte les consignes, c'est-à-dire les événements « Bienvenue », « Lancement des drones » et « Leurres », ainsi que le briefing en français et en anglais. Explique la défense en couches :
   - missiles à longue et moyenne portée contre les missiles de croisière ;
   - défense à très courte portée et canons contre les drones ;
   - chasseurs au canon.
   Textes courts, en français de France.
4. Vérifie que les deux fichiers se chargent. Joue la bis sur 5 graines, 720 minutes chacune : `STORM_LOG=1 ./target/release/storm scenario data/base/storm-base-osint.bin gpt/p33/tuto-ta-09b-saturation-varsovie-preparee.toml 720 --seed <n>`.

Pour chaque graine, relève :
- les drones abattus et ceux qui atteignent leur cible ;
- les sites hors service ou détruits ;
- les AIM-120C tirés ;
- les rafales de canon des chasseurs ;
- les intercepteurs dépensés (Aster, IRIS-T et les nouveaux systèmes).

Objectif de jeu : nettement moins de missiles air-air dépensés sur les drones et plus de drones abattus, sans que la partie devienne triviale. Quelques drones doivent encore passer.

## Contrôles
- Lance `cargo clippy --release --all-targets -- -D warnings`, puis tes tests ciblés.
- Lance le banc `./target/release/storm bench 2000 600` : la valeur attendue est `hash=212722c3450212c3`. Si elle change, explique pourquoi.
- Liste les empreintes de scénarios intégrés que la tâche 1 change : elles seront relevées ensuite.
- Si tu touches l'interface, lance `cd app/ui && npm run build`.

## Compte rendu
Rédige `gpt/p33/bilan-jeu.md` avec :
- la règle implémentée : constantes et fichiers ;
- les tests ;
- les chiffres des 5 graines ;
- les systèmes de défense choisis dans la base ;
- le banc et les empreintes ;
- ce qui reste à faire.
