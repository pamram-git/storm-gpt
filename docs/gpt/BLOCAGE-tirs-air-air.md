# Blocage en cours : tirs air-air jamais « accrochés »

Fiche de passation (20/12/2026) pour reprendre l'enquête avec Codex/GPT. Aucun correctif n'a été écrit : c'est une enquête en lecture seule qui n'a pas pu être menée à terme dans l'ancien environnement.

## Symptôme
Dans le scénario tutoriel `tests/scenarios/tuto-ta-02-patrouille-mazurie.toml` (version i18n : `tests/scenarios/i18n/`), les tirs air-air des deux camps n'atteignent jamais leur cible. Dans le moteur, l'état « accroché » n'est presque jamais atteint et le tir se termine toujours par le résultat « manqué ». Les autres types de tir fonctionnent.

Le scénario n'est **pas** dans `data/scenarios/` du dépôt `storm` (seul `tuto-01-police-du-ciel.toml` y est). Il se peut qu'il utilise des champs que le moteur de ce dépôt ne connaît pas encore : à vérifier d'abord.

## Ce qui a été relevé (par un agent, non vérifié)
- Textes d'interface : `data/i18n/fr.toml` — `log.lock = "{0} de {1} accroche {2}"` (l. 237), `log.missed = "manqué"`, `log.loss.missed`, `log.intercept_miss`. Pour retrouver le code qui les émet : `grep -rn "log.lock\|log.intercept_miss\|log.missed" crates app --include=*.rs`.
- Code de fin de course : `crates/storm-core/src/engine/weapons.rs` (`endgame`, `Outcome`, `seeker_noise`, `lethal_radius`) et `crates/storm-core/src/missile.rs`. Non lus en détail.
- Changement « 46.6 » (regroupement des pistes en raids) : commits `c9d93ac`, `7e79501`, `f48b6d1`, `e37e374` ; fusion en un seul contact des avions à moins de 1,5 km, avec un compteur ; pistes perdues puis retrouvées fusionnées. Voir `context/reprises/reprise-session-2026-12-19e.md`.
- Test court existant (tutoriel 1, pistes fantômes) : `cargo test --release -p storm-scenario --test track_ghosts`.

## Hypothèses à tester
1. Régression 46.6 : si le tir désigne un identifiant de piste fusionné ou renuméroté, la cible désignée ne correspond plus à un avion réel.
2. Champ de données lu à zéro ou absent (le scénario utilise-t-il des champs absents de ce moteur ?).
3. Erreur d'unités (m/km, s/ticks), condition inversée, filtre qui écarte la cible, durée de vie du tir trop courte.

## Travail demandé
1. **Localiser** dans le code où se décident l'état « accroché » et le résultat « manqué » : fichiers, fonctions, états, transitions, seuils, champs lus, chemin d'appel depuis la boucle de simulation, et différences avec les types de tir qui fonctionnent.
2. **Cause probable** avec preuves (extraits chemin:ligne, diffs git, `git log`, `git blame`) et niveau de certitude, confirmée par des tests ciblés courts. Pas de compilation complète du workspace ni de suite complète de tests (règle de P).
3. **Proposer une règle simplifiée et robuste** à la place de la logique actuelle ; pas de réalisme recherché sur ce point. Exemple voulu par P : « le tir suit la cible désignée ; à l'arrivée, si elle est dans la portée, touché avec une probabilité forfaitaire lue dans la base ». Indiquer ce qu'on retire et l'ampleur du changement (fichiers, tests à adapter), sans l'implémenter tant que P n'a pas validé.

Rapport attendu en français : chemin du code, cause avec preuves et certitude, proposition de simplification, questions ouvertes.
