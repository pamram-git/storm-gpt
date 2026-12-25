# STORM 0.0.220 — P33, canon des chasseurs et défense locale

Branche `gpt/p33-canon-couche-courte`, issue de `p33` à `06cd250`. Essais sans intervention du joueur.

## Règle de jeu

- Dans `crates/storm-core/src/engine/support.rs`, l’hypothèse H retient une cible à moins de 100 m/s (`SLOW_AIR`). Un drone à usage unique doit aussi avoir une vitesse de catalogue inférieure à ce seuil. Un missile de croisière encore lent au départ garde ainsi son traitement habituel.
- Le moteur reconnaît le chasseur par son équipement en jeu, un canon antiaérien et un lanceur de missiles air-air, même vide. Un appareil configuré avec le seul canon ne bénéficie donc pas de cette préférence. Il faut au moins 20 obus prêts.
- Dans `missions.rs`, la patrouille sur zone rejoint la cible lente détectée la plus proche dans son secteur, avec une altitude commandée d’au moins 300 m. Elle reprend ensuite sa branche de patrouille et son altitude. Les autres missions gardent leur trajectoire.
- Dans `weapons.rs`, le choix automatique économise les missiles même avant d’entrer à portée du canon. À 500 m au plus, écart d’altitude compris, une rafale consomme 20 obus. La chance de destruction est de 60 % de jour et 30 % de nuit (`AIR_BURST_CHANCE`, `DARK_SHARE`). Le tirage utilise le flux dédié `AirBurst` de `src/rng.rs`. La résolution est immédiate. Le journal associe à chaque lancement un résultat `Effect` pour un aéronef ou `Intercept` pour une munition. Le passage affiché à 0 m est conventionnel. Sans rafale complète, le choix habituel reprend.
- Les champs existants de la patrouille et de la salve suffisent. Aucun champ ajouté, format de sauvegarde 63 conservé.

## Tutoriels TA-09 et TA-09 bis

Dans les deux TOML de `gpt/p33/`, un Biała bleu polonais (`dbs:ground:zsu-23-4mp-biala`) par site à Mościska, Praga, Modlin et Kozienice. Son équipement par défaut combine quatre Grom et un canon AZP-23. La base propose aussi le Poprad et les équipes Piorun et Grom. Le Biała regroupe les deux moyens demandés dans une seule unité. Płock reste sans protection locale.

La base déclare le M61A1 du F-16C avec zéro obus. Le tutoriel attribue explicitement 600 obus par appareil, soit 30 rafales de jeu. Avec 200 obus, sur la graine 1, les quatre avions en patrouille épuisaient leurs 40 rafales et tiraient encore 50 AIM-120C contre 51 avant P33. Cette dotation est propre aux deux scénarios. La base reste intacte.

Les trois messages « Bienvenue », « Lancement des drones » et « Leurres » et le briefing sont bilingues dans le scénario. Les deux fichiers `i18n/` traduisent les nouvelles unités. Les déclencheurs et les autres événements sont conservés.

## Mesures sur 720 minutes

Les cinq parties de TA-09 bis donnent **97 Geran-2 abattus sur 120**, contre 59 sur 120 avec le moteur et le scénario témoins. 23 atteignent leur cible, de 2 à 6 par partie. Les F-16 tirent 128 AIM-120C contre 263 auparavant, soit **51 % de moins**. À partir de la minute 150, ils en tirent 74 contre 209. Ce dernier comptage utilise l’heure du tir et inclut les leurres.

| Graine | Geran-2 abattus / arrivés | Gerbera abattus | AIM-120C des F-16 avant → après | Rafales F-16 | AIM-120C NASAMS | Aster | IRIS-T | Grom | AZP-23 |
|---|---|---|---|---|---|---|---|---|---|
| 1 | 20 / 4 | 11 | 51 → 19 | 82 | 4 | 32 | 24 | 6 | 0 |
| 2 | 19 / 5 | 10 | 48 → 30 | 74 | 5 | 32 | 22 | 2 | 0 |
| 3 | 18 / 6 | 13 | 54 → 22 | 76 | 3 | 32 | 24 | 0 | 0 |
| 4 | 18 / 6 | 13 | 53 → 32 | 86 | 10 | 32 | 24 | 0 | 0 |
| 5 | 22 / 2 | 11 | 57 → 25 | 75 | 0 | 32 | 22 | 1 | 0 |

Les trois réservoirs de Płock sont détruits dans chaque partie. À Praga, les graines 2 et 4 mettent le premier entrepôt hors service. La graine 3 détruit le premier et met le second hors service. Aucun autre site ne subit de destruction ou de mise hors service.

**Limite de l’essai.** Les M61A1 des chasseurs abattent 94 des 97 Geran-2 interceptés. Les Biała tirent neuf Grom au total et aucune rafale d’AZP-23. La défense locale joue donc un rôle limité dans ces parties. La consigne d’économiser les missiles reste un conseil au joueur. Les batteries gardent leur doctrine de tir automatique.

Pour reproduire, remplacer N par 1 à 5 dans la commande suivante. Les lignes de lancement distinguent les AIM-120C de la chasse et du NASAMS. Les mentions « abattu en vol » et « coup au but » permettent de compter les 24 Geran-2 de chaque partie sans compter deux fois une interception. Les leurres perdus par épuisement du carburant sont exclus du nombre de Gerbera abattus. Les 393 rafales ont chacune une ligne de résultat.

```sh
STORM_LOG=1 STORM_SHOTS=1 STORM_EVENTS=1 ./target/release/storm scenario data/base/storm-base-osint.bin gpt/p33/tuto-ta-09b-saturation-varsovie-preparee.toml 720 --seed N
```

## Vérifications

- `cargo clippy --release --all-targets -- -D warnings` et `cd app/ui && npm run build` réussis.
- `cargo test --release -p storm-scenario --test p33` réussit. Avant la règle, le premier essai sur trois Gerbera donnait quatre AIM-120C et aucune rafale. Les deux tests couvrent les cibles lentes et rapides, la différence de hauteur, le canon vide, les obus débités, les fins de tir, la reprise de patrouille et l’égalité des empreintes et journaux après sauvegarde et reprise.
- `cargo test --release -p storm-scenario --test loadouts p28_` (4 tests) et `cargo test --release -p storm-scenario --test p32b p32b_interception_lines` (1 test) réussis. Les deux variantes chargent dans la CLI. Les quatre TOML ont également été relus avec un analyseur TOML.
- Banc `./target/release/storm bench 2000 600` conforme, `hash=212722c3450212c3`. Sous Linux, les compilations de contrôle utilisent le profil release avec `opt-level=1`, 32 unités de génération de code, LTO et compilation incrémentale désactivés pour cette session.
- Aucune empreinte intégrée modifiée par la règle. Les 14 scénarios à cinq minutes correspondent à `build.ps1`. Avec `STORM_SPACE=1`, quatre différences avec le script se reproduisent à l’identique sur le moteur témoin, compilé avant la règle avec le seul changement de version. Les références du script sont conservées.

| Espace activé | Référence du script | Témoin et P33 |
|---|---|---|
| crepuscule-baltique | `d8f196deb62b3f6f` | `ed445a0199ad755a` |
| espace-baltique | `6d4d77e8138d0c8c` | `92be3b7e64e69778` |
| tempete-baltique | `dfa3cf44bf992a83` | `a220e2013349e7fb` |
| raid-sebastopol | `9b0ec59fa3439d79` | `f7867d947a3bf834` |

## À l’intégration

Vérifier les quatre références avec espace sur la machine de contrôle avant tout relevé. La suite complète et le contrôle Windows restent à faire lors de l’intégration. Les tutoriels restent dans `gpt/p33/`.
