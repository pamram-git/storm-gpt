# STORM — TA-08, drones et munitions rôdeuses en Estonie

## Bilan court

Les deux variantes, leurs dictionnaires anglais et cette recette sont livrés dans `gpt/ta08/livraison-v3/`. Elles se déroulent dans la crise fictive de juillet 2027, sur le fond de carte du sud-est de l’Estonie. Le hameau des Pins, les pistes Boréale et Grenat et les positions du scénario sont des éléments inventés. Le moteur, la base compilée et les tutoriels intégrés restent en l’état.

La version joueur a passé sa première heure (graine 8301, empreinte `5bd8cdebfbd1d14e`). La bis a terminé ses cinq parties de six heures. L’artillerie, les munitions rôdeuses et les interceptions ont été observées. Les cinq parties sont déclarées nulles (0–2). L’objectif de trois à quatre victoires bleues sur cinq reste à atteindre. Les parties ont été jouées sans ordre manuel et n’ont enregistré aucun coup au but FPV.

Clippy passe. L’empreinte de référence de `storm bench 2000 600` est `212722c3450212c3`.

## Forces et objectifs

| Camp | Forces |
|---|---|
| Bleu | 2 TB2, 1 Hero-120, 1 Harop, 8 FPV, 4 K9, 6 Sting, 2 Gepard, 2 équipes Mistral, 1 compagnie CV90 et le PC Boréal. |
| Rouge | IA vétéran. 2 Orlan-10, 1 Lancet, 3 lanceurs Geran-2, 8 Gerbera, 8 FPV, 4 2S19M2, 1 compagnie T‑72B3 et 1 compagnie BMP-3, 1 Pantsir, 2 Strela-10, 1 Krasukha et 1 Pole-21. |

Les compagnies utilisent les formations de la base. Les K9, CV90 et Mistral utilisent l’identifiant estonien. Pour les matériels alliés, le scénario utilise une nation admise par leur fiche. Cela désigne la variante du catalogue de jeu.

Le camp bleu marque pour la préservation du PC (5) et des K9 (3), l’interdiction du hameau des Pins (5, tolérance de deux unités) et la destruction du Pantsir (3). Le rouge doit prendre le hameau (5) et détruire la batterie K9 (3). Le modèle de verdict tient aussi compte des objectifs échoués.

## Recette à l’écran

| Moment | Ce qu’il faut voir |
|---|---|
| T+0 | Le journal affiche « Bienvenue ». La fenêtre Missions et objectifs (F11) présente les objectifs. La variante joueur laisse les missions bleues à créer ; la bis les affiche immédiatement, y compris les missions en attente. |
| T+2 | La bis active la reconnaissance TB2. Dans la version joueur, le message invite à la créer. Vérifier la mission assignée et l’apparition des pistes. |
| T+13 | Ouvrir les pistes et l’appui K9. Comparer type, âge et incertitude sur un contact confirmé. |
| T+35 | Hero et Harop apparaissent, et leurs missions préparées s’activent dans la bis. Le journal des tirs sépare ordre, lancement et issue. |
| T+88 | Vérifier les Sting, les Gepard et les équipes Mistral. La bis active la patrouille Sting. |
| Vers T+105 | L’événement de vague active la mission Geran et fait entrer les Gerbera. Comparer les contacts à l’affichage du journal. |
| T+125 | Le rappel « Brouillage » invite à vérifier l’affichage des liaisons et l’état indiqué pour le brouillage. |
| Vers T+165 | Les deux compagnies rouges rejoignent le scénario. L’activation de l’appui et la présence des FPV sont visibles. Pour jouer un FPV, utiliser la commande **Attaquer** sur un contact du jeu. |
| T+350 puis T+360 | Le journal annonce la fin. Relever les points, le verdict et les pertes dans le débriefing. |

## Contrôles et observations

Lancer `storm scenario data/base/storm-base-osint.bin <fichier> <minutes> --seed N`. Donner **361 minutes** au programme pour laisser le moteur constater la fin du scénario à T+360 min. `STORM_EVENTS=1` affiche les événements, `STORM_SHOTS=1` les salves suivies par la simulation, et `STORM_LOG=1` le journal détaillé. Les données ci-dessous sont celles de la simulation du jeu.

| Graine | Verdict | Points B–R | Pertes B | Pertes R | Geran‑2 abattus/lancés | Gerbera abattus | Coups au but FPV | Coups au but Hero / Harop / Lancet |
|---|---|---:|---:|---:|---:|---:|---:|---:|
| 8301 | Nul | 0–2 | 19 | 24 | 1/1 | 8 | 0 | 0 / 1 / 0 |
| 8302 | Nul | 0–2 | 19 | 21 | 1/1 | 8 | 0 | 0 / 0 / 0 |
| 8303 | Nul | 0–2 | 18 | 22 | 3/3 | 8 | 0 | 0 / 0 / 0 |
| 8304 | Nul | 0–2 | 19 | 21 | 6/6 | 8 | 0 | 0 / 0 / 0 |
| 8305 | Nul | 0–2 | 18 | 25 | 1/1 | 8 | 0 | 0 / 0 / 0 |

### Pertes par type

| Graine | Bleu | Rouge |
|---|---|---|
| 8301 | lanceur Hero ×1, lanceur Harop ×1, K9 ×3, CV90 ×14 | Orlan ×1, lanceur Lancet ×1, lanceur Geran ×3, Gerbera ×8, 2S19 ×4, Pantsir ×1, Strela ×2, Krasukha ×1, BMP‑3 ×3 |
| 8302 | lanceur Hero ×1, lanceur Harop ×1, K9 ×3, CV90 ×14 | Orlan ×1, lanceur Lancet ×1, lanceur Geran ×3, Gerbera ×8, 2S19 ×4, Pantsir ×1, Strela ×2, Krasukha ×1 |
| 8303 | lanceur Hero ×1, lanceur Harop ×1, K9 ×2, CV90 ×14 | Orlan ×2, lanceur Lancet ×1, lanceur Geran ×2, Gerbera ×8, 2S19 ×4, Pantsir ×1, Strela ×2, Krasukha ×1, BMP‑3 ×1 |
| 8304 | lanceur Hero ×1, lanceur Harop ×1, K9 ×3, CV90 ×14 | Orlan ×1, lanceur Lancet ×1, Gerbera ×8, 2S19 ×4, Pantsir ×1, Strela ×2, Krasukha ×1, BMP‑3 ×3 |
| 8305 | lanceur Hero ×1, lanceur Harop ×1, K9 ×2, CV90 ×14 | Orlan ×1, lanceur Lancet ×1, lanceur Geran ×3, Gerbera ×8, 2S19 ×4, Pantsir ×1, Strela ×2, Krasukha ×1, T‑72B3 ×1, BMP‑3 ×3 |

### Tirs par type

Le récapitulatif compte les tirs suivis par le moteur. Les tirs directs des compagnies figurent dans les deux dernières colonnes, relevées dans le journal détaillé. Les coups au but des munitions rôdeuses additionnent les résultats « touché » et « détruit ».

| Graine | Tirs suivis, bleu | Tirs suivis, rouge | Tirs directs, bleu | Tirs directs, rouge |
|---|---|---|---|---|
| 8301 | M2HB ×59, K9 ×107, Harop ×2, Hero-120 ×2, Mistral 3 ×2, Gepard ×777 | 2S19 ×56, Strela ×8, Lancet‑3 ×1, Geran‑2 ×1 | Bushmaster III 35 mm (explosif) ×425, Bushmaster III 35 mm (perforant) ×2 | 9M119M Refleks-M (AT-11 Sniper-B) (missile) ×60, 2A46M-5 125 mm (flèche) ×50, 2A46M-5 125 mm (explosif) ×15, 2A70 100 mm (canon-lanceur) (explosif) ×20 |
| 8302 | M2HB ×21, K9 ×101, Harop ×2, Hero-120 ×2, Mistral 3 ×1, Gepard ×754 | 2S19 ×107, Strela ×9, Lancet‑3 ×1, Geran‑2 ×1 | Bushmaster III 35 mm (explosif) ×455 | 9M119M Refleks-M (AT-11 Sniper-B) (missile) ×60, 2A46M-5 125 mm (flèche) ×58, 2A70 100 mm (canon-lanceur) (explosif) ×21 |
| 8303 | M2HB ×36, K9 ×192, Harop ×2, Hero-120 ×2, Mistral 3 ×2, Gepard ×749 | 2S19 ×101, Strela ×5, Lancet‑3 ×2, Geran‑2 ×3 | Bushmaster III 35 mm (explosif) ×273 | 9M119M Refleks-M (AT-11 Sniper-B) (missile) ×60, 2A46M-5 125 mm (flèche) ×71, 2A70 100 mm (canon-lanceur) (explosif) ×54 |
| 8304 | M2HB ×8, K9 ×92, Harop ×2, Hero-120 ×2, Mistral 3 ×2, Gepard ×871 | 2S19 ×108, Strela ×11, Lancet‑3 ×1, Geran‑2 ×6 | Bushmaster III 35 mm (explosif) ×429, Bushmaster III 35 mm (perforant) ×1 | 9M119M Refleks-M (AT-11 Sniper-B) (missile) ×60, 2A46M-5 125 mm (flèche) ×40, 2A70 100 mm (canon-lanceur) (explosif) ×16 |
| 8305 | M2HB ×17, K9 ×131, Harop ×2, Hero-120 ×2, Mistral 3 ×2, Gepard ×742 | 2S19 ×75, Strela ×12, Lancet‑3 ×2, Geran‑2 ×1 | Bushmaster III 35 mm (explosif) ×443 | 9M119M Refleks-M (AT-11 Sniper-B) (missile) ×60, 2A46M-5 125 mm (flèche) ×58, 2A46M-5 125 mm (explosif) ×4, 2A70 100 mm (canon-lanceur) (explosif) ×24 |

## Limites et points à voir

- Les conditions déclaratives disponibles n’ont pas de déclencheur « premier contact identifié ». Le rappel sur les pistes et l’appui est donc horodaté. Le journal et la liste des pistes permettent de confirmer la détection dans la partie.
- La commande d’attaque FPV requiert un ordre explicite du joueur. Les ordres FPV de l’IA sont écartés par le moteur. En conséquence, les relectures passives de la bis ne mesurent pas les résultats de l’étape FPV interactive.
- Le message « Brouillage » signale l’étape pédagogique. Le seul déclenchement de ce message ne prouve pas une perte de liaison. Vérifier ce point dans l’interface et dans le journal.
- Vérification à l’écran encore à faire : la lisibilité des pistes, l’ordre des consignes, le panneau des munitions rôdeuses, l’ordre FPV et le rendu des deux langues.
