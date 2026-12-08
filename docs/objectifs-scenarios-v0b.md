# Objectifs des scénarios intégrés — lot V0b (proposition à valider par P)

Décision de P du 07/12/2026 : sept scénarios intégrés n'avaient aucun objectif ; leur verdict ne reposait que sur la part des pertes. Claude propose ici, pour chacun, des objectifs pour le camp bleu (joueur) et pour le camp rouge, au format `[[objective]]` (manuel, volume 4, chapitre 10). Les noms sont en français dans le scénario et en anglais dans `data/scenarios/i18n/<scénario>.toml`.

Principes suivis :

- **Valeurs** selon le manuel (10.2.3) : objectif principal 5 à 10, secondaires 3 à 5, appoint 2 ; totaux proches entre les deux camps.
- **« Détruire » sur cible mobile** : l'objectif est atteint quand la cible n'est plus dans la zone, détruite *ou sortie*. Les zones couvrent donc toute la route de la cible pendant la durée du scénario, et, pour un avion, sa base de retour : un avion rentré ne compte pas comme abattu.
- **« Protéger »** cite les unités par leur nom (numéroté quand `count` > 1).
- **Aucun de ces scénarios n'a d'IA** (`[[ai]]`) : les objectifs rouges ne changent pas le comportement du camp rouge. Ils servent au score, au verdict, et au joueur qui prendrait le camp rouge.
- **Fin sur objectifs tranchés** (`[end] objectives`) seulement là où elle ne coupe pas le scénario avant son moment fort (frappe-antinavire, suwalki-bataillon). Ailleurs, la fin reste à l'heure.

Les résultats « sans le joueur » sont ceux de `storm scenario … <durée>` (aucun ordre donné) ; ils montrent que rien n'est acquis d'avance ou, au contraire, ce que le joueur doit aller chercher.

---

## 1. Frappe antinavire (`frappe-antinavire.toml`, 1 h)

Duel Karakurt contre groupe naval (Sachsen, Iver Huitfeldt, Visby). Zone commune : 55,55° N 17,80° E, rayon 50 km (route des deux camps pendant l'heure).

| Camp | Objectif | Type | Valeur | Pourquoi |
|---|---|---|---|---|
| bleu | Couler le Karakurt | détruire (Karakurt) | 6 | but du duel |
| bleu | Protéger la frégate Sachsen | protéger | 3 | ne pas perdre de bâtiment |
| bleu | Protéger la frégate Iver Huitfeldt | protéger | 3 | idem |
| bleu | Protéger la corvette Visby | protéger | 2 | bâtiment le plus petit |
| rouge | Détruire le groupe naval | détruire (F124, Iver Huitfeldt, Visby) | 8 | but de la frappe |
| rouge | Protéger le Karakurt | protéger | 3 | survivre |

**Fin** : ajout de `objectives = "any"` : la partie s'arrête dès que le Karakurt est coulé (ou le groupe naval détruit).
**Sans le joueur** : fin à T+12 min, objectifs bleus tranchés ; bleu 14, rouge −11, victoire bleue décisive.

## 2. Frappe mixte (`frappe-mixte.toml`, 2 h)

Même duel, plus un Su-35S armé de Kh-35U venu de Tchkalovsk. Même zone commune.

| Camp | Objectif | Type | Valeur | Pourquoi |
|---|---|---|---|---|
| bleu | Couler le Karakurt | détruire | 6 | but principal |
| bleu | Interdire le ciel du groupe naval | interdire (air) | 2 | tenir le Su-35S à distance |
| bleu | Protéger la frégate Sachsen / Iver Huitfeldt | protéger | 3 + 3 | |
| bleu | Protéger la corvette Visby | protéger | 2 | |
| rouge | Détruire le groupe naval | détruire | 8 | |
| rouge | Protéger le Karakurt | protéger | 3 | |
| rouge | Protéger le Su-35S | protéger (Flanker) | 2 | |

**Fin** : inchangée (2 h). Pas de fin sur objectifs : le Karakurt coulé tôt arrêterait la partie avant la frappe du Su-35S.
**Sans le joueur** : bleu 16, rouge −9, victoire bleue décisive.

## 3. Raid sur la Baltique (`raid-baltique.toml`, 3 h)

Raid Su-30SM2/Su-34 contre le groupe naval, combat aérien au-dessus de Gotland, Kilo en embuscade sur la route.

| Camp | Objectif | Type | Valeur | Pourquoi |
|---|---|---|---|---|
| bleu | Protéger la frégate Sachsen / Iver Huitfeldt | protéger | 3 + 3 | amener le groupe intact |
| bleu | Protéger la corvette Visby | protéger | 2 | |
| bleu | Couler le sous-marin Kilo | détruire (636.3), zone 15 km autour de l'embuscade | 4 | lever l'embuscade |
| rouge | Couler la frégate Sachsen | détruire, zone 55,55° N 18,30° E, 80 km | 5 | cible du raid |
| rouge | Couler la frégate Iver Huitfeldt | détruire, même zone | 5 | cible du raid |
| rouge | Protéger le sous-marin Kilo | protéger | 2 | |

La zone rouge couvre la route des frégates pendant trois heures (17,1° à 19,5° E).
**Fin** : inchangée (3 h). Pas de fin sur objectifs : le Kilo coulé tôt arrêterait la partie avant le raid.
**Sans le joueur** : bleu 4 (Kilo non coulé), rouge −8 ; victoire bleue décisive. Le joueur doit chasser le Kilo pour un score plein.

## 4. Groupe aéronaval en Baltique (`groupe-aeronaval.toml`, 4 h)

Le Charles de Gaulle met en œuvre sa patrouille, son guet aérien et une frappe Exocet contre un Karakurt ; deux Su-30SM en patrouille devant Kaliningrad.

| Camp | Objectif | Type | Valeur | Pourquoi |
|---|---|---|---|---|
| bleu | Couler le Karakurt | détruire, zone 55,55° N 18,85° E, 30 km | 6 | but de la frappe des Rafale |
| bleu | Protéger le Charles de Gaulle | protéger | 6 | unité capitale |
| bleu | Protéger le Hawkeye | protéger | 2 | guet aérien |
| bleu | Interdire le ciel du groupe aéronaval | interdire (air), zone 55,30° N 16,90° E, 70 km | 3 | rôle de la patrouille |
| rouge | Couler le Charles de Gaulle | détruire, même zone de 70 km | 6 | les Kalibr du Karakurt l'atteignent |
| rouge | Protéger le Karakurt | protéger | 3 | |

La zone de 70 km couvre la route du groupe vers l'est pendant quatre heures.
**Fin** : inchangée (4 h). Pas de fin sur objectifs : le scénario montre aussi l'appontage des avions au retour.
**Sans le joueur** : bleu 17, rouge −9 ; victoire bleue décisive.

## 5. Bataillon près de Suwałki (`suwalki-bataillon.toml`, 2 h)

Groupement blindé polonais contre un groupement russe tenu dans les champs, batterie Buk 5 km plus au nord. Seul scénario de la série à **phases** : prendre les champs (phase 1), puis exploiter vers la batterie (phase 2).

| Camp | Objectif | Type | Phase | Valeur | Pourquoi |
|---|---|---|---|---|---|
| bleu | Prendre les champs au nord de Suwałki | prendre, 54,208° N 22,933° E, 3 km | 1 | 10 | but de l'attaque |
| bleu | Détruire la batterie Buk | détruire (Buk-M1-2, 9S18M1), 1,5 km | 2 | 4 | exploitation, ouvre le ciel aux F-16 |
| bleu | Protéger les F-16 | protéger (Jastrząb 1 et 2) | 1 | 2 | ils traversent l'enveloppe Buk |
| rouge | Tenir les champs au nord de Suwałki | tenir, même zone | 1 | 10 | mission du groupement |
| rouge | Protéger la batterie Buk | protéger (Kupol, Buk 1, Buk 2) | 1 | 4 | |

**Fin** : ajout de `objectives = "blue"` (fin quand le bleu a pris les champs et détruit la batterie) ; **retrait de la fin sur les pertes** (70 % des unités terrestres). Avec objectifs, cette fin arrêtait la partie à T+16 min, au milieu de l'assaut, avant que les champs soient nettoyés : le verdict sur objectifs donnait alors la victoire au rouge (bleu −12, rouge −6) alors que le rouge avait perdu 18 unités sur 25. À valider par P.
**Sans le joueur** : fin à 2 h ; champs pris, batterie intacte ; bleu 8, rouge −6, victoire bleue non décisive. Le joueur doit pousser jusqu'à la batterie pour une victoire décisive.

## 6. Réseaux sur la Baltique (`reseaux-baltique.toml`, 3 h)

Bataille des réseaux : E-3 et Link 16 contre A-50U et TKS-2, CEC, brouillage. Les objectifs portent sur ce que le scénario veut montrer : abattre l'avion radar adverse, garder le sien.

| Camp | Objectif | Type | Valeur | Pourquoi |
|---|---|---|---|---|
| bleu | Abattre l'avion radar A-50U | détruire, zone 54,82° N 20,80° E, 40 km (orbite et Tchkalovsk) | 5 | aveugler les Su-35S |
| bleu | Protéger l'AWACS | protéger (Sentry) | 5 | |
| bleu | Protéger les destroyers Aegis | protéger (Dewey, Pinckney) | 3 | |
| bleu | Tenir la frontière à Braniewo | tenir, 54,36° N 19,82° E, 6 km | 3 | compagnie polonaise |
| rouge | Abattre l'AWACS | détruire, zone 54,50° N 18,60° E, 70 km (orbite et Malbork) | 5 | |
| rouge | Protéger l'avion radar A-50U | protéger (Mainstay) | 5 | |
| rouge | Protéger les corvettes | protéger (Steregushchiy 1 et 2) | 2 | |
| rouge | Tenir le secteur frontalier | tenir, 54,43° N 20,06° E, 6 km | 3 | compagnies russes |

**Fin** : inchangée (3 h).
**Sans le joueur** : bleu 6, rouge 1 (une corvette perdue) ; victoire bleue non décisive.

## 7. Crépuscule sur la Baltique (`crepuscule-baltique.toml`, 4 h)

Scénario d'ambiance né sans combat (lot P3) ; armes et capteurs sont venus depuis. Une colonne blindée russe (4 T-72B3, 4 BMP-3) roule vers la trouée de Suwałki et y arrive en moins de quatre heures. Côté bleu, seuls les Eurofighter de Rostock-Laage emportent des armes air-sol (Brimstone 2).

| Camp | Objectif | Type | Valeur | Pourquoi |
|---|---|---|---|---|
| bleu | Interdire la trouée de Suwałki | interdire (terre), 54,12° N 22,93° E, 10 km | 3 | arrêter la colonne (difficile) |
| bleu | Interdire le ciel de la Baltique centrale | interdire (air), 55,90° N 18,85° E, 50 km | 4 | chasser les Su-35S de leur patrouille |
| bleu | Protéger la corvette Visby | protéger | 2 | |
| rouge | Prendre Suwałki | prendre, même zone que la trouée | 5 | but de la colonne |
| rouge | Interdire le ciel de Kaliningrad | interdire (air), 55,10° N 20,40° E, 60 km | 3 | patrouilles Su-30SM, bases de Tchkalovsk et Donskoïe |
| rouge | Protéger les bâtiments de la flotte | protéger (Steregushchiy, Uragan, B-261) | 2 | |

**Fin** : inchangée (4 h) ; « tenir » et « interdire » se jugent à la fin.
**Sans le joueur** : bleu 3, rouge 10 ; victoire rouge non décisive. Un bleu passif perd : il doit frapper la colonne et disputer le ciel.

---

## Contrôles

- Chaque scénario se charge et tourne (`storm scenario … 30`). Empreintes à 5 min (elles changent : les objectifs entrent dans l'état) :

| Scénario | Empreinte à 5 min |
|---|---|
| crepuscule-baltique | `f6267f79b1eeec6d` |
| frappe-antinavire | `1b319224beb987cf` |
| frappe-mixte | `3fbf4fbce392ef14` |
| groupe-aeronaval | `104e65e1dba6fe21` |
| raid-baltique | `95705a5a4c0483b0` |
| reseaux-baltique | `3f3c958dfcdf06f9` |
| suwalki-bataillon | `1c95496d07e0d175` |

- `scenario_format` : le test des scénarios livrés vérifie désormais au moins trois objectifs bleus et deux rouges dans ces sept scénarios.
- `build.ps1` n'est pas modifié : l'intégration recalculera les empreintes.

## Points à trancher par P

1. Suwałki : retrait de la fin sur les pertes (70 %), remplacée par la fin sur objectifs bleus.
2. Frappe antinavire : fin sur objectifs (la partie dure une douzaine de minutes si le Karakurt est coulé vite).
3. Crépuscule : le scénario devient un vrai scénario de combat ; un bleu passif perd.
