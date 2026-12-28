# STORM — tutoriel TA-08 pour GPT : drones et munitions rôdeuses (Donbass)

## Cadre
STORM est un **jeu** de stratégie solo (projet personnel, sans diffusion), dans la lignée des jeux de guerre sur ordinateur. Les scénarios sont des **scénarios de jeu** : plausibles et simplifiés, sans planification opérationnelle réelle. Il ne s'agit pas d'optimiser ni de modéliser fidèlement des systèmes réels. En cas de doute, simplifie.

Dépôt : `pamram-git/storm-gpt`, copie de travail de `pamram-git/storm`. Lis `CLAUDE.md` à la racine. Pars de la branche **`gpt/ta08`** (storm main 70bc229, version 0.0.235) et livre sur **`gpt/ta08-livraison`**, sans rien fusionner. **Ne modifie pas le moteur** ; ne mets pas les fichiers dans `data/scenarios/` (les tutoriels restent hors du dépôt jusqu'à la validation de toute la série).

## À livrer, dans `gpt/ta08/livraison/`
- `tuto-ta-08-drones-donbass.toml` : version joueur, le joueur crée ses missions ;
- `tuto-ta-08b-drones-donbass-prepare.toml` : variante bis, missions prêtes ;
- `i18n/tuto-ta-08-drones-donbass.toml` et `i18n/tuto-ta-08b-drones-donbass-prepare.toml` : textes anglais, au format des modèles ;
- `fiche-recette-ta-08.md` (en français) : forces, objectifs, déroulé des événements, ce qu'il faut voir à l'écran étape par étape, résultats des essais sans affichage, limites relevées.

## Modèles à suivre de près
`gpt/ta08/modeles/` : TA-06, TA-06 bis, TA-07, TA-07 bis et leurs fichiers `i18n/` (structure, clés, consignes pas à pas déclenchées par des événements, briefing français et anglais, objectifs, fin, réglages de l'IA). Le format des scénarios est décrit au volume 4 du manuel (`docs/manuel/vol4/`) et dans l'en-tête de `crates/storm-scenario/src/file.rs`, qui liste toutes les clés.

Les clés de plateformes viennent de la base compilée : après `cargo build --release -p storm-tools`, `./target/release/storm-tools export-json data/base/storm-base-osint.bin /tmp/base.json`, puis cherche `platforms[].key` et `formations`. Clés présentes (à vérifier) :
- drones et munitions : `dbs:aircraft:bayraktar-tb2`, `dbs:ground:hero-120-launcher`, `dbs:ground:harop-launcher`, `dbs:aircraft:fpv-ua`, `dbs:aircraft:fpv-ru`, `dbs:aircraft:sting`, `dbs:aircraft:orlan-10`, `dbs:ground:lancet-launcher`, `dbs:ground:geran-2-launcher`, `dbs:aircraft:gerbera` ;
- artillerie : `dbs:ground:krab`, `dbs:ground:caesar`, `dbs:ground:2s19m2` ;
- blindés : `dbs:ground:t-72b3`, `dbs:ground:t-90m`, `dbs:ground:bmp-3`, `dbs:ground:leopard-2a4`, `dbs:ground:m2a3-bradley` ;
- défense aérienne et guerre électronique : `dbs:ground:gepard`, `dbs:ground:strela-10`, `dbs:ground:pantsir-s1`, `dbs:ground:zu-23-2`, `dbs:ground:krasukha-4`, `dbs:ground:pole-21`.
N'utilise que des clés qui existent.

## Choix de P (28/12/2026)
- Théâtre : **Donbass**, front terrestre. Choisis un secteur cohérent (par exemple à l'ouest de Donetsk), avec des coordonnées plausibles, unités sur la terre ferme.
- Bleu (Ukraine, nation UA) au premier plan : **Bayraktar TB2, munitions rôdeuses (lanceurs Hero-120 et Harop), drones FPV, défense contre les drones (intercepteurs Sting, canons tels que le Gepard, brouillage)**, une artillerie à appuyer.
- Rouge (Russie, nation RU), **IA vétéran** : Orlan-10 qui renseigne l'artillerie, Lancet, Geran-2 et leurres Gerbera sur l'arrière, assaut d'un groupe mécanisé, défense aérienne courte portée (Pantsir, Strela-10), guerre électronique (Krasukha, Pole-21 si le brouillage satellite est modélisé).
- **Le joueur crée ses missions, plus une variante bis aux missions prêtes**, comme TA-05, TA-07 et TA-09.
- Durée de 6 à 8 h de jeu, départ de jour, avec une période de nuit si elle sert la démonstration.

## Ce que le tutoriel apprend
- La boucle drone puis artillerie : un TB2 trouve, l'artillerie tire.
- Les munitions rôdeuses et leurs priorités de cibles.
- Les frappes FPV contre les blindés (règle du jeu : 30 % d'atteinte de jour, 15 % de nuit ; char détruit une fois sur trois, transport ou véhicule de combat 45 %).
- La défense contre les drones et les leurres, et le brouillage.

## Méthode
1. Écris les deux scénarios avec des consignes pas à pas, comme les modèles : bienvenue, premier contact, mission de reconnaissance du TB2, appel à l'artillerie, munitions rôdeuses, FPV, défense contre les drones, raid de Geran-2 sur l'arrière avec leurres Gerbera, assaut rouge, fin. Objectifs bleus (protéger l'artillerie, le poste de commandement ou une ville ; arrêter l'assaut ; détruire la défense aérienne ou l'unité de guerre électronique) et rouges, avec des valeurs comme dans les modèles.
2. Vérifie qu'ils se chargent et tournent sans affichage :
   `./target/release/storm scenario data/base/storm-base-osint.bin <fichier> <minutes> --seed N`.
   Pour la bis, fais 5 graines sur toute la durée et note les résultats (objectifs, pertes, tirs, coups au but des FPV et des munitions rôdeuses, drones abattus). Équilibre pour que la bis soit gagnable sans être facile (bleu vainqueur 3 ou 4 fois sur 5). Pour la version joueur, vérifie qu'elle se charge et que la première heure tourne.
3. Si le moteur ne permet pas quelque chose dont le tutoriel a besoin, **ne modifie pas le moteur** : note-le dans la fiche de recette, section « Limites et points à voir », avec ce que tu as observé.
4. Textes français en français de France, textes anglais en anglais naturel.

## Compte rendu
Dans `fiche-recette-ta-08.md`, ajoute en tête un bilan court : fichiers livrés, forces et objectifs en quelques lignes, résultats des 5 graines de la bis, limites du moteur relevées, ce que P doit vérifier à l'écran.
