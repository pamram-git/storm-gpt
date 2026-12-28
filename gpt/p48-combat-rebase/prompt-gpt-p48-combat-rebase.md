# STORM — lot P48 pour GPT : reporter ta livraison P47 combat sur la branche d'intégration

## Cadre
STORM est un **jeu** de stratégie solo (projet personnel, jamais diffusé), dans la lignée de *Command: Modern Operations*. Il s'agit seulement de reporter tes règles de jeu P47 sur une base plus récente, sans changer leur sens.

Dépôt `pamram-git/storm-gpt`. Lis `CLAUDE.md`. Pars de **`gpt/p48-combat-rebase`** (= `p48-integration`, v0.0.238) et livre sur **`gpt/p48-combat-rebase-livraison`**.

## Ce qui a changé depuis ta base (625a53c)
- 55.7 : dans `weapons::auto_engage`, le filtre `pic.confirmed().filter(... within(tr) ...)` est remplacé par une liste `near` précalculée par camp (contacts confirmés triés par composante z, bande de portée puis test exact de la corde, ordre des contacts conservé).
- 55.6 : `auto_engage` exclut aussi, via `mission_launcher`, les cibles laissées aux tirs de mission calés sur l'heure sur cible ; `rounds` des frappes guidées honorés ; logistique des transports.
- Les tutoriels sont maintenant dans `data/tutorials/` (TA-08 bis : `data/tutorials/tuto-ta-08b-drones-estonie-prepare.toml`).

## À faire
1. Reporte ton commit `5c36ca4` (branche `gpt/p47-combat-livraison`) sur cette base, **sans le dossier `gpt/p47-combat/`**. Garde la liste `near` de 55.7 et `mission_launcher` de 55.6 ; ajoute tes règles par-dessus, à l'identique sur le fond.
2. Version 0.0.239 : `Cargo.toml`, entrées `storm-*` de `Cargo.lock`, `app/ui/package.json`, `app/editor-ui/package.json`, `app/ui/package-lock.json`.
3. Contrôles : tes tests `p47_`, `cargo clippy --release --all-targets -- -D warnings`, banc `storm bench 2000 600` (référence `212722c3450212c3`), `python3 tools/manual/check_annex.py`. Pas besoin de rejouer les 5 graines si le report ne change rien au fond.
4. Si tu peux : relève les empreintes des scénarios intégrés à 5 min (`storm scenario data/base/storm-base-osint.bin data/scenarios/<nom>.toml 5`, et `data/tutorials/tuto-ta-01-police-du-ciel.toml`) et compare-les aux tables de `build.ps1` ; sinon dis-le, elles seront relevées à l'intégration.

## Compte rendu
`gpt/p48-combat-rebase/bilan.md` (en français) : conflits et résolution, contrôles, empreintes relevées.

## Remarque (pas à traiter dans ce lot)
Ton bilan montre que les 14 CV90 sont toujours perdus sans tirer sur l'assaut : ils restent à plus de 3 km, au-delà de la portée de leur canon (2 km). C'est un point de réglage du tutoriel que P tranchera plus tard.
