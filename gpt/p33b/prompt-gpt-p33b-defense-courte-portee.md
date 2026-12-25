# STORM — lot P33b pour GPT : la défense à très courte portée des sites ne s'engage pas dans le tutoriel TA-09

## Cadre
STORM est un **jeu** de stratégie solo (projet personnel, sans diffusion), dans la lignée des jeux de guerre sur ordinateur. Les règles sont des **règles de jeu** : approximations et simplifications assumées. Il ne s'agit **pas** d'optimiser ni de modéliser fidèlement des systèmes réels ; on cherche seulement un comportement de jeu cohérent et lisible pour le joueur. En cas de doute, simplifie.

Dépôt : `pamram-git/storm-gpt`, copie de travail de `pamram-git/storm`. Lis `CLAUDE.md` à la racine et respecte-le :
- code, commentaires et commits en anglais ;
- déterminisme au bit près : pas de `HashMap`, mathématiques via `storm_core::math`, aléatoire via `storm_core::rng::uniform` ;
- textes en anglais et en français dans `data/i18n`.

Pars de la branche **`p33`** (version 0.0.220). Travaille dans `gpt/p33b-defense-courte-portee` et pousse cette branche, sans rien fusionner. Si tu changes le moteur, monte la version à 0.0.221 dans `Cargo.toml`, `Cargo.lock` (paquets storm-*), `app/ui/package.json`, `app/editor-ui/package.json` et `app/ui/package-lock.json`.

Les fichiers se trouvent dans `gpt/p33b/` :
- `tuto-ta-09b-saturation-varsovie-preparee.toml` et `tuto-ta-09-saturation-varsovie.toml`, avec leurs fichiers `i18n/` ;
- `ta09b-p33-1.log` et `ta09b-p33-2.log`, deux parties de la bis jouées sur le Mac de P en v0.0.220, graines 20271111 et 20271112.

## Le constat
Dans TA-09, une unité « Canon de … » est placée sur quatre sites : Mościska, gare de Praga, Modlin et Kozienice. Ces unités utilisent la plateforme `dbs:ground:zsu-23-4mp-biala` (4 Grom et un canon AZP-23 de 2 000 coups, voir les lignes `arms 67` à `70` des journaux). Elles doivent former la couche bon marché contre les drones lents.

Sur 5 parties de 720 minutes :
- **aucune de ces unités ne tire une seule fois** ;
- pourtant, 7 à 14 drones Geran-2 par partie touchent la gare de Praga et la piste de Modlin, c'est-à-dire les positions mêmes de ces unités.

Les drones sont abattus seulement par les chasseurs F-16, et un par le NASAMS. Une version précédente, dans les essais de la branche `gpt/p33-canon-couche-courte`, donnait aussi très peu de tirs : 9 Grom sur 5 parties, et aucun obus.

## Tâche
1. Trouver pourquoi ces unités n'engagent pas les drones qui arrivent sur leur site. Pistes à vérifier :
   - la plateforme a-t-elle un capteur dans la base compilée qui détecte une cible basse et lente à quelques kilomètres ?
   - reçoit-elle les pistes du réseau du camp ?
   - sa catégorie est-elle prise en compte par l'engagement automatique contre les munitions (`auto_engage` dans `crates/storm-core/src/engine/weapons.rs`, conditions `slow_low` et domaines) ?
   - les portées et domaines du Grom et de l'AZP-23 sont-ils corrects ?
   - les règles d'engagement et la doctrine du camp les autorisent-elles à tirer ?

   Pour répondre, utilise le scénario fourni et le journal sans affichage : `STORM_LOG=1 STORM_SHOTS=1 STORM_EVENTS=1 ./target/release/storm scenario data/base/storm-base-osint.bin gpt/p33b/tuto-ta-09b-saturation-varsovie-preparee.toml 720 --seed 20271112`. Le journal des décisions s'obtient avec `STORM_AI=1`.
2. Corriger :
   - si la cause est dans le scénario (placement, configuration, règles), corrige les deux fichiers de `gpt/p33b/` ;
   - si elle est dans le moteur, applique la correction la plus simple et isolée ;
   - si elle vient d'une donnée manquante de la base (par exemple aucun capteur), ne modifie pas la base, qui est dans le dépôt séparé `storm-dbs` : décris la donnée à ajouter et, pour le tutoriel, propose un contournement dans le scénario, comme rattacher l'unité à un radar proche du même camp.
3. Rejouer la bis sur 5 graines (20271111 à 20271115, 720 min). Pour chaque graine, relever :
   - les Geran-2 abattus, en distinguant le tireur : F-16, unités « Canon de … » (missile et canon séparément), batteries ;
   - les drones qui atteignent leur cible et les sites hors service ;
   - les AIM-120C tirés.

   Objectif de jeu : les unités de site abattent une part visible des drones qui arrivent, sans que la partie devienne triviale ; quelques drones passent encore.

## Contrôles
- Lance `cargo clippy --release --all-targets -- -D warnings`, puis les tests ciblés. Ajoute un test pour le défaut trouvé : une unité de ce type engage un drone lent qui arrive sur sa position.
- Lance le banc `./target/release/storm bench 2000 600` : la valeur attendue est `hash=212722c3450212c3`.
- Si les empreintes des scénarios intégrés changent, liste-les : elles seront relevées ensuite.
- Le format de sauvegarde est 63. Si tu le changes, garde la lecture des anciens formats.

## Compte rendu
Rédige `gpt/p33b/bilan-jeu.md` avec :
- la cause trouvée, avec un extrait du journal ;
- la correction, en précisant si elle porte sur le scénario, le moteur ou une donnée à ajouter ;
- les tests ;
- les chiffres des 5 graines ;
- le banc et les empreintes ;
- ce qui reste à faire.
