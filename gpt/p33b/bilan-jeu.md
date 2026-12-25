# STORM 0.0.221 — P33b, défense locale de TA-09

## Diagnostic

Le rejeu Linux de la graine 20271112 sur `p33` (`dccd745`) donne la même empreinte que le journal Mac fourni, `29ff95640368186e`. Quatorze Geran-2 atteignent leur cible et les quatre unités « Canon de … » ne tirent pas. Extrait de `ta09b-p33-2.log`, lignes 517–518.

```text
  T+ 251.7 min  Shahed-136 / Geran-2 → Gare de triage de Praga 1 : coup au but (passage 3 m)
  T+ 251.7 min  Gare de triage de Praga 1 hors service (remise en service dans 12 h)
```

- **Détection.** La plateforme Biała n’a pas de capteur de catalogue. Le chargement lui donne un équipement générique. Dans `sense.rs`, `detect_munitions` publie les détections radar dans `Threats`, directement accessibles à tout le camp pendant trois secondes. La trace de la graine 20271112 montre notamment six Geran-2 détectés à moins de 2,2 km de Praga au moment de la première vague. Une liaison ou une batterie supplémentaire est donc superflue pour cet engagement.
- **Catégorie et autorisation.** Dans `weapons.rs`, le Biała est une unité terrestre éligible à l’interception des munitions. `slow_low` limite cette branche pour les aéronefs. Les quatre unités sont en tir libre. La défense contre les munitions entrantes précède les filtres de doctrine applicables aux contacts ordinaires.
- **Armes.** Dans la base compilée, l’AZP-23 est déclaré uniquement dans le domaine terrestre. Ses 2 500 m deviennent une portée air de zéro dans le modèle chargé. Le Grom a une portée air de 400 à 5 500 m, mais le filtre infrarouge des petites munitions l’écarte ici. L’aire utilisée par le moteur pour le Geran-2 est de 0,0381 m², sous le seuil de jeu de 0,05 m².

## Correction

`crates/storm-scenario/src/arms.rs` ajoute le domaine air à la copie du modèle AZP-23 montée sur le Biała, en réutilisant la portée déjà présente dans le catalogue. Le chargeur applique ce complément seulement lorsque la donnée air manque. Le moteur réutilise sa résolution d’interception et ses événements existants. La déclinaison concerne ce seul montage. Le format de sauvegarde reste 63. Les versions Rust et des paquets UI passent à 0.0.221.

La donnée à corriger dans `storm-dbs` est le domaine de l’AZP-23 du Biała, qui doit inclure l’air et le sol. La base compilée et les deux scénarios ont été conservés. Une sauvegarde antérieure à P33b conserve les modèles d’armes déjà chargés. Pour bénéficier de cette correction dans TA-09, commencer une nouvelle partie.

## Résultats

Cinq parties de 720 minutes, sans intervention du joueur, avec `STORM_LOG=1 STORM_SHOTS=1 STORM_EVENTS=1 STORM_AI=1`. Les colonnes de tireurs comptent les Geran-2 abattus en vol. Les deux colonnes AIM-120C comptent tous les tirs, quelle que soit la cible. Les trois réservoirs de Płock sont détruits à chaque partie.

| Graine | F-16 | Grom des sites | AZP-23 des sites | Batteries | Geran-2 arrivés | AIM-120C F-16 | AIM-120C NASAMS | Autres sites touchés au point d’être indisponibles |
|---|---|---|---|---|---|---|---|---|
| 20271111 | 12 | 0 | 2 | 0 | 10 | 41 | 13 | Praga 1 hors service |
| 20271112 | 10 | 0 | 6 | 0 | 8 | 32 | 15 | Praga 2 hors service |
| 20271113 | 11 | 0 | 4 | 1 | 8 | 24 | 15 | Praga 1 hors service |
| 20271114 | 13 | 0 | 4 | 0 | 7 | 41 | 15 | Praga 2 hors service |
| 20271115 | 10 | 0 | 4 | 0 | 10 | 31 | 14 | Praga 2 hors service |
| **Total** | 56 | 0 | 20 | 1 | 43 | 169 | 72 |  |

Les canons de site abattent 20 des 120 Geran-2, soit 26 % des drones interceptés. Entre sept et dix drones atteignent encore leur cible par partie. Sur la graine témoin 20271112, le nombre de drones arrivés passe de 14 à 8 et seul le second entrepôt de Praga est mis hors service. Extrait du rejeu après correction.

```text
  T+ 251.4 min  AZP-23 Amur 23 mm (quadritube, ZSU-23-4) de Canon de Praga abat Shahed-136 / Geran-2 (passage 0 m)
```

```sh
STORM_LOG=1 STORM_SHOTS=1 STORM_EVENTS=1 STORM_AI=1 ./target/release/storm scenario data/base/storm-base-osint.bin gpt/p33b/tuto-ta-09b-saturation-varsovie-preparee.toml 720 --seed 20271112
```

## Vérifications

Le test `p33b_site_engages_a_slow_drone_seen_by_another_unit` lance un Geran-2 vers le Biała avec un radar distinct dans le même camp. Avant correction, l’assertion de détection passe, puis le test échoue avec `site shots: []`. Après correction, le test vérifie un tir du canon au sol sur le drone.

- Clippy réussi avec `cargo clippy --release --all-targets -- -D warnings`. Tests ciblés `p33b`, `p33` et `loadouts` réussis, avec 1, 2 et 7 tests respectivement. L’interface compile avec `npm run build` et les deux scénarios chargent dans la CLI.
- Banc `./target/release/storm bench 2000 600` conforme, `hash=212722c3450212c3`. Les contrôles Linux ont utilisé le profil release avec `opt-level=1`, 32 unités de génération de code et sans LTO ni compilation incrémentale.
- Aucun changement sur les 14 scénarios intégrés testés à cinq minutes, ni sur les quatre essais avec espace activé. Les quatre écarts entre les références Mac de `build.ps1` avec espace activé et les mesures Linux sont déjà présents sur le témoin.
- À l’intégration, corriger la donnée dans `storm-dbs` puis retirer le complément local une fois la nouvelle base intégrée. Les vérifications complètes et le contrôle sur Mac ou Windows restent à faire lors de l’intégration.
