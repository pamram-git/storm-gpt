# STORM — bilan P48

Le correctif P47 `5c36ca4e` a été reporté sur `gpt/p48-combat-rebase` à `eca33f58`. Le moteur et les interfaces passent à la version `0.0.239`. Le format de sauvegarde reste à 68.

## Portage

L’application à trois voies s’est faite sans conflit. La comparaison des lignes ajoutées et retirées confirme que le moteur, les tests et le manuel reprennent les modifications P47 à l’identique. Le dossier de travail `gpt/p47-combat/` est exclu du portage.

Dans `weapons::auto_engage`, la liste `near` préserve l’ordre des contacts et les contrôles de portée de 55.7. Le filtre `mission_launcher` et le calcul du nombre de munitions des frappes guidées de 55.6 sont également conservés.

## Contrôles sous Linux

- Six tests ciblés `p47_` réussis dans `storm-core`. La compilation locale des tests utilise le profil release avec l’optimisation de `storm-core` désactivée.
- `cargo clippy --release --locked --all-targets -- -D warnings` réussi.
- `python3 tools/manual/check_annex.py` confirme la concordance des annexes française et anglaise.
- `storm bench 2000 600` retrouve l’empreinte `212722c3450212c3`.

Le scénario TA‑08 bis reste dans `data/tutorials/`. Les cinq graines du tutoriel n’ont pas été rejouées dans ce lot de portage.

## Empreintes à cinq minutes

Chaque scénario est exécuté avec la base compilée du dépôt et sa graine par défaut. Les références sont celles de `build.ps1`. Les relectures sont faites avec le binaire Linux `0.0.239`.

### Scénarios intégrés et tutoriel TA‑01

14 empreintes sur 14 correspondent aux références.

| Scénario | Référence | Mesure Linux | Résultat |
|---|---|---|---|
| `crepuscule-baltique` | `b0df1a9f5a108a10` | `b0df1a9f5a108a10` | Identique |
| `espace-baltique` | `8b599207e1947242` | `8b599207e1947242` | Identique |
| `frappe-antinavire` | `7414dfa178be1250` | `7414dfa178be1250` | Identique |
| `frappe-mixte` | `5935fa7848a6fd8f` | `5935fa7848a6fd8f` | Identique |
| `groupe-aeronaval` | `d41b760050dae065` | `d41b760050dae065` | Identique |
| `ia-kaliningrad` | `1b926fdd6b3bcdf2` | `1b926fdd6b3bcdf2` | Identique |
| `raid-baltique` | `ac2ff2b363a895c8` | `ac2ff2b363a895c8` | Identique |
| `raid-sebastopol` | `603df50164ca870c` | `603df50164ca870c` | Identique |
| `reseaux-baltique` | `7b8e8b3340a69b3a` | `7b8e8b3340a69b3a` | Identique |
| `suwalki-bataillon` | `1b3232e33dbfdfc1` | `1b3232e33dbfdfc1` | Identique |
| `test-ia-contre-ia` | `e1b4873e8609a9b4` | `e1b4873e8609a9b4` | Identique |
| `tempete-baltique` | `83bf242cfd42f92b` | `83bf242cfd42f92b` | Identique |
| `crise-baltique` | `04fabcccddbfe8e0` | `04fabcccddbfe8e0` | Identique |
| `tuto-ta-01-police-du-ciel` | `ce2f2925e41a4ab6` | `ce2f2925e41a4ab6` | Identique |

### Scénarios avec le mode spatial actif

0 empreintes sur 4 correspondent aux références.

| Scénario | Référence | Mesure Linux | Résultat |
|---|---|---|---|
| `crepuscule-baltique` | `1fb1f000416bffe1` | `f4859745306ed4a8` | Écart |
| `espace-baltique` | `266318143234fa0d` | `567d40cd01e01a6c` | Écart |
| `tempete-baltique` | `1aebf5ea642879ff` | `b80c718e34611f89` | Écart |
| `raid-sebastopol` | `3f256705dfb90cb8` | `e3934b25a3e576be` | Écart |

Les écarts sont mesurés par rapport aux références du script. Leur origine entre les changements de la base P48 et le portage P47 n’a pas été isolée. `build.ps1` est conservé pour la vérification à l’intégration.
