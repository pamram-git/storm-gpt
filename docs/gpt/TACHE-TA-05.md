# Tâche GPT/Codex — trois règles de jeu pour le tutoriel TA-05

## 1. Contexte
STORM est la simulation militaire solo personnelle de P (jeu de stratégie du type « Command: Modern Operations »), moteur Rust déterministe. Les règles demandées sont des **hypothèses de jeu** (classe H), pas des performances réelles : aucune recherche sur du matériel réel n'est nécessaire.

- Dépôt de travail : `pamram-git/storm-gpt`, branche `gpt/ta-05-regles`, créée depuis `pamram-git/storm` `main` à `bddc915`.
- Lire d'abord `CLAUDE.md` à la racine : ses règles de code et de déterminisme s'appliquent à Codex aussi. Le contexte général du projet est dans `pamram-git/storm-migration` (`AGENTS.md`).
- Code, commentaires et commits en anglais ; comptes rendus en français (France).
- Fonctions mathématiques seulement via `storm_core::math` ; `BTreeMap`, jamais `HashMap` ; déterminisme au bit près ; unités SI.
- Pas de suite complète : tests ciblés et clippy sur les crates touchées.
- Travailler seulement sur `gpt/ta-05-regles` ; ne rien pousser avant que P ait vu le résultat.

## 2. Demande de P
Chaque correction a un petit test qui échoue avant et passe après. L'hypothèse retenue est documentée dans le commentaire du module.

1. **Choix de cible des missiles antiradar.** Parmi les émetteurs connus du tireur, à portée de l'arme et dans la zone de la mission : préférer les radars qui conduisent les tirs de défense aérienne moyenne et longue portée (conduite de tir, multifonctions, acquisition) aux radars de défense rapprochée, puis le plus proche. Répartir les missiles sur plusieurs émetteurs. Ordre déterministe par identifiant.
2. **Effet d'un missile antiradar.** S'il arrive dans son rayon d'effet sur un radar en émission, ce radar est mis hors service (capteurs radar détruits ou plateforme neutralisée), avec les mécanismes de dégâts existants. L'effet des autres armes ne change pas.
3. **Cibles d'une frappe.** Une mission de frappe n'engage que des cibles dans sa zone, plus une petite marge, la cible planifiée d'abord. Trouver la cause et corriger.
4. **Facultatif, si simple et déterministe.** Le brouillage d'escorte reste actif tant que les munitions du paquet escorté sont en vol, ou au moins quelques minutes.

Code à examiner : `crates/storm-core/src/engine` (missions, weapons, combat, airtactics, strikes, damage, flightplan).

## 3. Ce qui est déjà fourni dans la branche
- `crates/storm-scenario/tests/data/ta-05-suppression.toml` : le scénario d'essai demandé par P.
- `crates/storm-scenario/tests/sead_rules.rs` : un rapport de 130 minutes simulées, **sans aucune vérification**. Les tests restent à écrire.
- `docs/gpt/essai-avant.txt` : la sortie de ce rapport sur le code d'origine.

Choix faits dans le scénario, à revoir au besoin : le QG est une cible planifiée du camp bleu ; le radar de chaque batterie est à la fois son poste de commandement et l'un de ses membres ; le 96L6 est hors batterie ; aucune IA ne commande les camps ; les positions non données par P sont inventées.

## 4. Constats avant correction
- **Missiles antiradar :** 10 tirés. 4 accrochent d'abord le Kupol, 6 le Pantsir 2 ; un des 4 se reporte ensuite sur le Pantsir 2. Aucun n'accroche le 92N6E. Les missiles accrochent souvent un autre émetteur que le contact visé.
- **Issue de ces tirs :** 8 interceptés. 1 arrive à 17,0 m du Kupol et le laisse « Unharmed ». 1 arrive à 1,2 m et le détruit.
- **Frappe :** 8 missiles de croisière tirés, le premier sur le contact 1, les autres sur plusieurs contacts différents. Tous accrochent d'abord le Buk 3, à environ 25 km de la zone. 4 détruisent les 4 lanceurs Buk, 4 sont interceptés. Le QG n'est jamais accroché.
- **Causes probables, à confirmer :** les tirs automatiques d'une frappe ne semblent pas bornés à sa zone, et les autodirecteurs accrochent en route.
- **Brouillage :** allumé à 58,4 min, éteint à 59,7 min, à la fin de la mission de suppression.
- **Détruits à la minute 130 :** côté rouge, le Kupol, les 4 Buk et un Su-35S ; côté bleu, 5 F-16. Le QG et le S-400 sont intacts.

L'essai de P comptait 16 missiles sur le Pantsir 2. Celui-ci donne d'autres nombres, car les positions et la graine diffèrent, mais les mêmes défauts.

## 5. Commandes
```
cargo test --release -p storm-scenario --test sead_rules -- --ignored --nocapture
cargo test --release -p <crate> <filtre>
cargo clippy --release -p storm-core -p storm-scenario --all-targets -- -D warnings
cargo build --release -p storm-cli
./target/release/storm bench 2000 600
```
Empreinte attendue du banc : `212722c3450212c3` (vérifiée sur `bddc915`). Si elle change, donner la nouvelle et expliquer pourquoi. Les empreintes des scénarios dans `build.ps1` peuvent changer aussi : le signaler, ne pas les modifier sans l'accord de P.

## 6. Compte rendu attendu (court, en français)
- Fichiers modifiés, règles implémentées, tests ajoutés avec leur résultat avant et après, clippy.
- Essai rejoué : ce que visent les missiles antiradar, ce qui est détruit à la minute 130, si le QG est touché, empreinte du banc.
- Un commit par règle, pour que l'intégration dans `storm` soit simple.

## 7. État côté Claude
Claude a reproduit les défauts, puis un contrôle de sécurité automatique a interrompu l'écriture des règles. Son ébauche, non compilée et non testée, n'est pas fournie : partir du code d'origine.
