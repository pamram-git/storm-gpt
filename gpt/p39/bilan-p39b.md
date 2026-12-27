# P39b — Règles de jeu de STORM 0.0.226

Branche `gpt/p39b-regles`, issue de `gpt/p39`.

## Économie des munitions

Dans Doctrine et ROE, la case « Économie des munitions » règle le camp. Le sélecteur d’unité permet d’activer, de désactiver ou d’hériter du choix du camp. Les libellés sont définis dans `data/i18n/{fr,en}.toml`. La fenêtre et la commande Tauri se trouvent dans `app/ui/src/panels.js` et `app/src-tauri/src/sim.rs`.

Le scénario accepte une ligne `[[ammo_economy]]` par camp ou unité dans `crates/storm-scenario/src/file.rs`.

```toml
[[ammo_economy]]
side = "blue"
on = true

[[ammo_economy]]
side = "blue"
unit = "Nom de l’unité"
on = false
```

Dans `engine/weapons.rs`, un missile guidé de plus de 100 kg au lancement ou de plus de 20 km de portée aérienne compte comme coûteux. C’est une simplification de jeu. Le choix automatique écarte ces missiles face aux munitions lentes sans retour et aux aéronefs de la catégorie `decoy-drone`. Les autres armes restent éligibles. Un tir redevient éligible à moins de 5 km en distance oblique du lanceur ou d’une unité amie vivante couverte par un objectif `Protect` du camp. Les ordres manuels de tir direct suivent les contrôles habituels.

La commande journalisée `SetAmmoEconomy` est ajoutée en fin d’énumération. L’état est repris depuis une extension de l’image de sauvegarde. **needs save format bump** à l’intégration. Le numéro 66 est conservé sur cette branche. Les réglages sont désactivés par défaut et la nouvelle doctrine n’entre dans l’empreinte que lorsqu’un réglage est enregistré. Lors du relèvement du format, reprendre explicitement la migration de cette extension.

## Accroche infrarouge

Dans `engine/weapons.rs`, les intercepteurs infrarouges terrestres d’au plus 20 km de portée aérienne utilisent 0,02 m² pour une munition lente sans retour. Les deux vitesses, en vol et au catalogue, doivent être inférieures à 100 m/s. Le seuil de 0,05 m² s’applique aux autres cas. `engine/support.rs` partage le critère de vitesse avec la classification de la doctrine.

`tempete-baltique` peut être concerné à durée suffisante, car il réunit des drones à usage unique et de la défense terrestre courte portée. Les 14 empreintes sans espace correspondent à `build.ps1` à cinq minutes. Avec espace, les quatre mesures Linux ci-dessous diffèrent des références Mac. Faute de rejeu témoin Linux sur cette branche, ces écarts ne peuvent pas être attribués à P39b.

| Scénario avec espace | Référence | Mesure Linux |
|---|---|---|
| `crepuscule-baltique` | `dc7b3e55aa9f8c5e` | `d33fcbe8017aa1fe` |
| `espace-baltique` | `87bedcffa8b151f0` | `ede148892ed57da2` |
| `tempete-baltique` | `6e9e4c607fd0b4b5` | `baff539039a9909f` |
| `raid-sebastopol` | `6f69671751bd43f4` | `2d38cd91e48cd15e` |

## TA-05 bis

La copie préparée de `gpt/p39/scenarios/tuto-ta-05b-suppression-kaliningrad-preparee.toml` contient la mission « Couverture de chasse » avec Tygrys 7 et 8. Tygrys 1 à 6 restent affectés à la suppression. Les messages et le briefing sont à jour dans les deux langues.

Les trois parties ont été jouées jusqu’à 240 minutes. Le journal CLI indique que la mission de couverture est terminée dans chaque partie.

| Graine | F-16 perdus | Appareil | Empreinte |
|---|---:|---|---|
| 1 | 0 | — | `5c5570c20080a056` |
| 2 | 0 | — | `2032b3f0839203d9` |
| 3 | 1 | Tygrys 3, à T+68,9 min | `4434f6e6eb3e903d` |

L’EA-37B Axis est aussi perdu sur la graine 3.

## Contrôles

- `cargo test --release -p storm-core -p storm-scenario --lib p39` (3 tests). Les cas couvrent la doctrine activée et désactivée, l’héritage et la dérogation, la proximité du lanceur ou d’une unité protégée, le report sur le canon, la reprise de sauvegarde, le chargement TOML et les limites du seuil infrarouge.
- `cargo test --release -p storm-scenario --test p33b` (2 tests). Le canon et le Grom sont testés séparément sur le même drone détecté par le radar du camp.
- `cargo clippy --release --all-targets -- -D warnings` et `npm run build` dans `app/ui`. Le binaire Tauri reste à vérifier sur une machine disposant de GTK et WebKitGTK.
- `./target/release/storm bench 2000 600` retrouve `212722c3450212c3`. Les contrôles Rust ont utilisé un profil release accéléré, avec optimisation de niveau 1, 32 unités de génération de code et sans LTO.
