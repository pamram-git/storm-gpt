# P37b — Champs laser du catalogue STORM

Branche de travail `gpt/p37b-laser-a10c`, issue de `gpt/p37b`. La version de STORM reste 0.0.224.

## Point 49.6

Les blocs TOML `[laser_guided]` et `[laser_designator]` portent un booléen tracé. Le compilateur les range par clé de matériel dans la base au format 29. Il propage la valeur de désignation aux variantes compilées jour et thermique. Le format 28 se lit avec deux tables vides et conserve son identifiant lorsque ses données sont inchangées.

Le chargeur transmet les valeurs aux modèles d’arsenal, de tir direct et de capteurs. Les viseurs générés d’après un télémètre de type `laser` sont déclarés désignateurs. Le moteur applique les règles de jeu existantes aux modèles marqués. Les libellés historiques restent utiles si le champ est absent. Une valeur explicite `false` désactive le repli. La sauvegarde passe au format 66 et les sauvegardes antérieures se chargent avec le repli historique.

## Copies de storm-dbs

Le schéma est documenté dans `schema/README.md`. Les six valeurs `true` sont de classe P et renvoient aux identifiants déjà cités dans les fiches fournies. L’extrait du registre ne contient pas les notices correspondantes. Les titres et adresses ci-dessous servent à les retrouver dans le registre complet. Les fiches locales ont été consultées le 26 décembre 2026. Les notices en ligne n’ont pas pu être vérifiées dans cet environnement.

| Fiche | Référence reprise | Titre et éditeur | Adresse |
|---|---|---|---|
| `munitions/gbu-12.toml` | `wikipedia-gbu-12` | GBU-12 Paveway II, Wikipédia | <https://en.wikipedia.org/wiki/GBU-12_Paveway_II> |
| `munitions/agm-65e.toml` | `navy-agm-65` | AGM-65 Maverick, US Navy | Adresse canonique dans le registre complet |
| `munitions/agm-114r.toml` | `wikipedia-hellfire` | AGM-114 Hellfire, Wikipédia | <https://en.wikipedia.org/wiki/AGM-114_Hellfire> |
| `sensors/sniper-atp.toml` | `af-sniper` | Sniper Advanced Targeting Pod, US Air Force | Adresse canonique dans le registre complet |
| `sensors/an-aas-52-mts-b.toml` | `wikipedia-mq-9` | General Atomics MQ-9 Reaper, Wikipédia | <https://en.wikipedia.org/wiki/General_Atomics_MQ-9_Reaper> |
| `sensors/an-aaq-40-eots.toml` | `wikipedia-sniper` | Sniper Advanced Targeting Pod, Wikipédia | <https://en.wikipedia.org/wiki/Sniper_Advanced_Targeting_Pod> |

À l’intégration, vérifier les notices existantes et leurs dates, en particulier la mention du désignateur de l’EOTS. Recompiler ensuite la base depuis le dépôt complet. Les copies fournies ne contiennent ni le registre complet ni les gabarits nécessaires à une compilation intégrale.

## Point 49.4

L’A-10C conserve **6,5 g en classe E**, l’estimation existante par analogie avec le Su-25SM3. Aucune source admissible confirmant l’autre valeur n’a pu être consultée. Les accès aux pages publiques de l’US Air Force, de RTX et de Wikipédia ont renvoyé un refus HTTP 403. La fiche du détecteur et son rattachement restent à compléter après confirmation de la variante exacte sur l’A-10C. La photo libre reste à traiter avec cette fiche.

## Contrôles

- `cargo clippy --release --all-targets -- -D warnings`.
- Trois tests ciblés P37b réussis. Ils vérifient la lecture du booléen dans le compilateur, les valeurs explicites avec des noms arbitraires ou historiques, la reprise au format 66 et la lecture du format 65. Les tests de compatibilité de la base, du format de sauvegarde 39 et de la désignation historique P28 passent aussi.
- La CLI charge la base embarquée au format 28. Le banc `./target/release/storm bench 2000 600` retrouve `212722c3450212c3`. La base embarquée a été conservée.
- Les contrôles Linux utilisent un profil release accéléré pour cette session, avec `opt-level=1`, 32 unités de génération de code et sans LTO. La validation de la recompilation depuis le catalogue complet reste à faire à l’intégration.
