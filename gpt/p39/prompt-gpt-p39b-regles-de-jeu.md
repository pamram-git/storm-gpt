# STORM — lot P39b pour GPT : option « économie des munitions », accroche infrarouge des drones lents, escorte de TA-05 bis

## Cadre
STORM est un **jeu** de stratégie solo, projet personnel sans diffusion, dans la lignée des jeux de guerre sur ordinateur. Tout ce qui suit relève de **règles de jeu** et d'équilibrage : des approximations et des simplifications assumées. Il ne s'agit **pas** d'optimiser ni de modéliser fidèlement des systèmes réels. En cas de doute, simplifie.

Dépôt : `pamram-git/storm-gpt`, copie de travail de `pamram-git/storm`. Pars de la branche **`gpt/p39`** (main b88775b, version 0.0.226, format de sauvegarde 66). Travaille sur la branche `gpt/p39b-regles` et pousse-la, sans rien fusionner. Ne change pas la version.

Lis d'abord `CLAUDE.md` et respecte-le :
- code, commentaires et commits en anglais ;
- textes de l'interface en anglais et en français (France) dans `data/i18n/en.toml` et `fr.toml` ;
- déterminisme au bit près : pas de `HashMap`, mathématiques via `storm_core::math`, aléatoire via `storm_core::rng::uniform`, pas d'horloge machine.

## 1. Option « économie des munitions » (registre 51.11)
- Ajouter une option de doctrine « économie des munitions » dans Doctrine et ROE.
- Elle se règle par camp et par unité, comme les options de tactique aérienne et la doctrine d'armes existantes : commande journalisée, clé de scénario, case dans la fenêtre Doctrine et ROE.
- Option activée : un lanceur ne tire pas un missile intercepteur « coûteux » sur une cible « bon marché » (drone lent sans retour, leurre), sauf si cette cible est à moins de 5 km du lanceur ou d'une unité qu'un objectif « protéger » de son camp couvre. Les canons et les armes légères tirent toujours.
- « Coûteux » est une règle de jeu simple, sans champ de coût dans la base : missile guidé de plus de 100 kg au lancement, ou de plus de 20 km de portée. Documente-la comme une simplification de jeu.
- **Désactivée par défaut partout** : aucune empreinte ne doit bouger.
- Tests : activée, désactivée, et menace proche toujours prise à partie.

## 2. Accroche infrarouge des drones lents (registre 51.9)
- Dans `crates/storm-core/src/engine/weapons.rs`, un seuil de jeu, `SMALL_MUNITION_RCS` ou équivalent (aire de jeu 0,05 m²), empêche les missiles infrarouges à courte portée de la défense sol (les « Grom » des véhicules « Biała » dans le jeu) d'accrocher le drone sans retour « Geran-2 » (aire de jeu 0,038 m²). Ils ne visent que les leurres.
- Règle de jeu voulue : un missile infrarouge à courte portée peut accrocher un drone lent à hélice, qui a un moteur chaud. Abaisse le seuil à 0,02 m² pour les cibles lentes (moins de 100 m/s), ou ajoute une règle « moteur chaud ». Tout le reste reste inchangé.
- Ajoute un test.
- Le banc doit rester à `212722c3450212c3`. Indique quels scénarios intégrés pourraient changer d'empreinte.

## 3. Escorte préparée dans TA-05 bis (registre 48.23)
- Les fichiers du tutoriel sont dans `gpt/p39/scenarios/` : la version joueur et la version « bis » aux missions préparées. Modifie **seulement** la copie du bis.
- La version joueur demande désormais, à l'étape « Couverture », d'escorter la suppression avec les deux F-16 « Tygrys 7 » et « Tygrys 8 ».
- Dans le bis, ajoute la mission d'escorte préparée correspondante avec Tygrys 7 et 8. La suppression se fait alors avec Tygrys 1 à 6. Mets les messages d'étape à jour en français et en anglais.
- Lance le scénario sans affichage pendant 240 min avec les graines 1, 2 et 3 :
  `./target/release/storm scenario data/base/storm-base-osint.bin gpt/p39/scenarios/tuto-ta-05b-suppression-kaliningrad-preparee.toml 240 --seed N`
  Note les F-16 perdus.

## Contrôles
- `cargo clippy --release --all-targets -- -D warnings`, puis les tests ciblés.
- Banc `./target/release/storm bench 2000 600` : attendu `hash=212722c3450212c3`.
- Si une nouvelle commande est journalisée, ne change pas le format de sauvegarde toi-même : écris « needs save format bump ».

## Compte rendu
Rédige `gpt/p39/bilan-p39b.md` en français :
- par point, ce qui a été fait, les fichiers, les constantes et les options (noms, clés) ;
- les mesures et les F-16 perdus par graine ;
- les contrôles ;
- ce qui reste à faire.
