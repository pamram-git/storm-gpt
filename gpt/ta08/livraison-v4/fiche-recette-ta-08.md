# STORM — TA-08, drones et munitions rôdeuses en Estonie

## Bilan court

Les deux variantes, leurs dictionnaires anglais et cette recette sont livrés dans `gpt/ta08/livraison-v4/`. Elles se déroulent dans la crise fictive de juillet 2027, sur le fond de carte du sud-est de l’Estonie. Le hameau des Pins, les pistes Boréale et Grenat et les positions du scénario sont des éléments inventés. Le moteur, la base compilée et les tutoriels intégrés restent en l’état.

La version joueur a passé sa première heure (graine 8301, empreinte `b3a0a87292ca88ea`). Dans la bis, le bleu gagne **trois parties sur cinq**, contre aucune dans les cinq relectures de la V3. Les cinq parties de six heures comportent des combats des deux côtés. Les résultats FPV sont à vérifier en jeu, avec un ordre du joueur. Clippy passe et le banc de référence conserve l’empreinte `212722c3450212c3`.

## Forces et objectifs

| Camp | Forces |
|---|---|
| Bleu | 2 TB2, 1 Hero-120, 1 Harop, 8 FPV, 4 K9, 6 Sting, 2 Gepard, 2 équipes Mistral, 1 compagnie CV90 et le PC Boréal. |
| Rouge | IA vétéran. 2 Orlan-10, 1 Lancet, 3 lanceurs Geran-2, 8 Gerbera, 8 FPV, 3 2S19M2, 1 compagnie T‑72B3 et 1 compagnie BMP-3, 1 Pantsir, 2 Strela-10, 1 Krasukha et 1 Pole-21. |

Les compagnies utilisent les formations de la base. Les K9, CV90 et Mistral utilisent l’identifiant estonien. Pour les matériels alliés, le scénario utilise une nation admise par leur fiche. Cela désigne la variante du catalogue de jeu.

Le camp bleu marque pour la préservation du PC (5) et des K9 (3), l’interdiction du hameau des Pins (5, tolérance de quatre unités) et la destruction du Pantsir (3). Le rouge doit prendre le hameau (5) et détruire la batterie K9 (3). Le modèle de verdict tient aussi compte des objectifs échoués.

## Changements depuis la V3

- Le dispositif bleu est moins concentré. Les quatre K9 occupent des positions distinctes dans la zone de leur objectif. La compagnie CV90 commence en retrait du hameau et la zone de défense de la bis est centrée sur cette position de départ. Les objectifs et leurs valeurs sont repris de la V3, avec une tolérance de quatre unités pour l’interdiction.
- La batterie rouge passe de quatre à trois 2S19. L’assaut arrive autour de T+175 (±5 minutes). Les deux compagnies rouges et la vague de drones restent présentes.
- Dans la bis, Hero et Harop ont deux zones de recherche distinctes. Les missions peuvent lancer sur un contact suivi par le moteur ou sur une zone lorsqu’aucun contact exploitable n’est disponible. Le tutoriel invite le joueur à attendre un contact identifié pour l’étape de reconnaissance et d’appui.
- Les consignes d’assaut donnent la manipulation FPV complète dans les deux langues.

## Recette à l’écran

| Moment | Ce qu’il faut voir |
|---|---|
| T+0 | Le journal affiche « Bienvenue ». La fenêtre Missions et objectifs (F11) présente les objectifs. La variante joueur laisse les missions bleues à créer ; la bis les affiche immédiatement, y compris les missions en attente. |
| T+2 | La bis active la reconnaissance TB2. Dans la version joueur, le message invite à la créer. Vérifier la mission assignée et l’apparition des pistes. |
| T+13 | Ouvrir les pistes et l’appui K9. Attendre qu’un contact soit identifié, puis comparer le type, l’âge et l’incertitude de sa piste. |
| T+35 | Hero et Harop apparaissent, et leurs missions préparées s’activent dans la bis. Le journal des tirs sépare ordre, lancement et issue. |
| T+88 | Vérifier les Sting, les Gepard et les équipes Mistral. La bis active la patrouille Sting. |
| Vers T+105 | L’événement de vague active la mission Geran et fait entrer les Gerbera. Comparer les contacts à l’affichage du journal. |
| T+125 | Le rappel « Brouillage » invite à vérifier l’affichage des liaisons et l’état indiqué pour le brouillage. |
| Vers T+175 | Les deux compagnies rouges rejoignent le scénario. L’activation de l’appui et la présence des FPV sont visibles. Pour jouer un FPV, sélectionner un FPV, puis donner la commande **Attaquer** sur un blindé identifié de l’assaut. |
| T+350 puis T+360 | Le journal annonce la fin. Relever les points, le verdict et les pertes dans le débriefing. |

## Contrôles et observations

Depuis la racine du dépôt, avec l’exécutable de la branche et sa base compilée.

```sh
dir=gpt/ta08/livraison-v4
base=data/base/storm-base-osint.bin
for seed in 8301 8302 8303 8304 8305; do
  STORM_EVENTS=1 STORM_SHOTS=1 STORM_LOG=1 ./target/release/storm scenario "$base" \
    "$dir/tuto-ta-08b-drones-estonie-prepare.toml" 361 --seed "$seed"
done
STORM_EVENTS=1 ./target/release/storm scenario "$base" \
  "$dir/tuto-ta-08-drones-estonie.toml" 60 --seed 8301
```

Les 361 minutes demandées au programme laissent le moteur constater la fin du scénario à T+360 min. La bis est jouée sans ordre manuel.

| Graine | Verdict | Points bleus | Points rouges | Pertes B | Pertes R | Geran‑2 abattus/lancés | Gerbera abattus | Coups au but FPV | Coups au but Hero / Harop / Lancet |
|---|---|---:|---:|---:|---:|---:|---:|---:|---:|
| 8301 | Bleu | 6 | 2 | 16 | 25 | 5/5 | 8 | 0 | 0 / 0 / 0 |
| 8302 | Bleu | 6 | 2 | 16 | 25 | 5/5 | 8 | 0 | 0 / 1 / 0 |
| 8303 | Bleu | 6 | 2 | 16 | 21 | 3/3 | 8 | 0 | 1 / 0 / 0 |
| 8304 | Nul | 0 | 2 | 19 | 18 | 5/5 | 8 | 0 | 0 / 0 / 1 |
| 8305 | Rouge | -6 | 2 | 21 | 15 | 5/6 | 8 | 0 | 0 / 0 / 0 |

### Pertes par type

| Graine | Bleu | Rouge |
|---|---|---|
| 8301 | lanceur Hero ×1, lanceur Harop ×1, CV90 ×14 | Orlan ×2, lanceur Lancet ×1, lanceur Geran ×1, Gerbera ×8, 2S19 ×3, Pantsir ×1, Strela ×2, Krasukha ×1, BMP‑3 ×6 |
| 8302 | lanceur Hero ×1, lanceur Harop ×1, CV90 ×14 | Orlan ×2, lanceur Lancet ×1, lanceur Geran ×1, Gerbera ×8, 2S19 ×3, Pantsir ×1, Strela ×2, Krasukha ×1, BMP‑3 ×6 |
| 8303 | lanceur Hero ×1, lanceur Harop ×1, CV90 ×14 | Orlan ×2, lanceur Lancet ×1, lanceur Geran ×2, Gerbera ×8, 2S19 ×3, Pantsir ×1, Strela ×2, Krasukha ×1, BMP‑3 ×1 |
| 8304 | TB2 ×1, lanceur Hero ×1, lanceur Harop ×1, K9 ×1, Gepard ×1, CV90 ×14 | Orlan ×2, lanceur Geran ×1, Gerbera ×8, 2S19 ×3, Pantsir ×1, Strela ×2, Krasukha ×1 |
| 8305 | TB2 ×1, lanceur Hero ×1, lanceur Harop ×1, K9 ×3, Gepard ×1, CV90 ×14 | Orlan ×2, lanceur Lancet ×1, Gerbera ×8, 2S19 ×1, Strela ×2, Krasukha ×1 |

### Tirs par type

Le récapitulatif compte les tirs suivis par le moteur. Les tirs directs des compagnies figurent dans les deux dernières colonnes, relevées dans le journal détaillé. Les coups au but des munitions rôdeuses sont relevés dans le journal détaillé. Une destruction consécutive au même impact ne compte pas une seconde fois.

| Graine | Tirs suivis, bleu | Tirs suivis, rouge | Tirs directs, bleu | Tirs directs, rouge |
|---|---|---|---|---|
| 8301 | M2HB ×18, K9 ×109, Harop ×2, Hero-120 ×2, Mistral 3 ×2, Gepard ×968 | 2S19 ×65, Strela ×9, Lancet‑3 ×2, Geran‑2 ×5 | Bushmaster III 35 mm (explosif) ×305, Bushmaster III 35 mm (perforant) ×3 | 9M119M Refleks-M (AT-11 Sniper-B) (missile) ×60, 2A46M-5 125 mm (flèche) ×69, 2A70 100 mm (canon-lanceur) (explosif) ×18 |
| 8302 | M2HB ×6, K9 ×145, Harop ×2, Hero-120 ×2, Mistral 3 ×2, Gepard ×758 | 2S19 ×104, 57E6 (Pantsir) ×11, Strela ×3, Lancet‑3 ×1, Geran‑2 ×5 | Bushmaster III 35 mm (explosif) ×507, Bushmaster III 35 mm (perforant) ×4 | 9M119M Refleks-M (AT-11 Sniper-B) (missile) ×60, 2A46M-5 125 mm (flèche) ×39, 2A70 100 mm (canon-lanceur) (explosif) ×18 |
| 8303 | M2HB ×11, K9 ×112, Harop ×2, Hero-120 ×2, Mistral 3 ×2, Gepard ×935 | 2S19 ×44, Strela ×3, Lancet‑3 ×1, Geran‑2 ×3 | Bushmaster III 35 mm (explosif) ×272 | 9M119M Refleks-M (AT-11 Sniper-B) (missile) ×60, 2A46M-5 125 mm (flèche) ×81, 2A70 100 mm (canon-lanceur) (explosif) ×16 |
| 8304 | M2HB ×17, K9 ×192, Harop ×2, Hero-120 ×2, Mistral 3 ×2, Gepard ×427 | 2A38M 30 mm (bitube) ×18, 2S19 ×89, 57E6 (Pantsir) ×11, Strela ×4, Lancet‑3 ×2, Geran‑2 ×5 | Bushmaster III 35 mm (explosif) ×583 | 9M119M Refleks-M (AT-11 Sniper-B) (missile) ×60, 2A46M-5 125 mm (flèche) ×70, 2A70 100 mm (canon-lanceur) (explosif) ×28 |
| 8305 | M2HB ×28, K9 ×176, Harop ×2, Hero-120 ×2, Mistral 3 ×2, Gepard ×388 | 2A38M 30 mm (bitube) ×271, 2S19 ×135, 57E6 (Pantsir) ×12, Strela ×4, Lancet‑3 ×2, NSVT 12,7 mm (Utyos) ×30, Geran‑2 ×6 | Bushmaster III 35 mm (explosif) ×310 | 9M119M Refleks-M (AT-11 Sniper-B) (missile) ×60, 2A46M-5 125 mm (flèche) ×58, 2A70 100 mm (canon-lanceur) (explosif) ×9 |

## Limites et points à voir

La compagnie CV90 est encore perdue en totalité sur les cinq graines. Deux équipes Javelin supplémentaires ont été essayées sur les graines 8301 et 8302 sans préserver de CV90. Cette variante d’essai a été écartée. Les Gepard enregistrent de 388 à 968 tirs suivis par partie.

- Les conditions déclaratives disponibles n’ont pas de déclencheur « premier contact identifié ». Le rappel sur les pistes et l’appui est donc horodaté. Le journal et la liste des pistes permettent de confirmer la détection dans la partie.
- La commande d’attaque FPV requiert un ordre explicite du joueur. Les ordres FPV de l’IA sont écartés par le moteur. Les parties automatiques de la bis couvrent l’artillerie, les munitions rôdeuses et les interceptions. Le joueur vérifie l’étape FPV à la main.
- Le message « Brouillage » signale l’étape pédagogique. Le seul déclenchement de ce message ne prouve pas une perte de liaison. Vérifier ce point dans l’interface et dans le journal.
- Vérification à l’écran encore à faire : la lisibilité des pistes, l’ordre des consignes, le panneau des munitions rôdeuses, l’ordre FPV et le rendu des deux langues.
