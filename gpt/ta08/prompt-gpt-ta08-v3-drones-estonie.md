# STORM — tutoriel TA-08 pour GPT, version 3 : drones et munitions rôdeuses (Estonie, crise fictive de 2027)

**Ce prompt remplace les deux précédents** (`prompt-gpt-ta08-drones-donbass.md` et `prompt-gpt-ta08-v2-drones-donbass.md`). Le théâtre n'est plus le Donbass : P l'a déplacé en **Estonie**, dans la même **crise fictive de 2027** que les autres tutoriels de la série. Il ne s'agit donc d'aucune guerre réelle en cours.

La première livraison (`gpt/ta08-livraison`, 8cc7614) n'a pas été retenue : c'était un « terrain d'école » sans combat (balises, drones d'observation, aucune unité rouge armée). **Ne refais pas d'exercice fictif sans combat**, ne remplace pas les matériels demandés, n'en retire aucun. Si un élément est impossible avec le moteur, garde tout le reste et explique pourquoi dans la fiche de recette.

## Cadre
STORM est un **jeu** de stratégie solo, projet personnel de P, jamais diffusé, dans la lignée de *Command: Modern Operations*. Ses tutoriels mettent en scène une **crise fictive de 2027 entre l'OTAN et la Russie autour de la Baltique**, comme tout jeu de guerre du commerce : forces nommées, matériels de la base du jeu, combat simulé avec des **règles de jeu simplifiées**. Ce n'est **pas** de la planification opérationnelle réelle ; on n'optimise aucun système réel. Le but est d'apprendre au joueur l'interface et les mécanismes du jeu.

Les tutoriels déjà livrés suivent ce modèle (TA-01 police du ciel balte, TA-03 combat aérien, TA-04 frappe sur Kaliningrad, TA-05 suppression des défenses, TA-06 renseignement face à Kaliningrad, TA-07 appui aérien dans la trouée de Suwałki, TA-09 défense de Varsovie contre une frappe de missiles et de drones). Les fichiers de TA-06 et TA-07 sont fournis comme exemples dans `gpt/ta08/modeles/`.

Dépôt : `pamram-git/storm-gpt`, copie de travail de `pamram-git/storm`. Lis `CLAUDE.md` à la racine. Pars de la branche **`gpt/ta08`** et livre sur **`gpt/ta08-livraison-v3`**, sans rien fusionner. **Ne modifie pas le moteur.** Ne mets pas les fichiers dans `data/scenarios/`.

## À livrer, dans `gpt/ta08/livraison-v3/`
- `tuto-ta-08-drones-estonie.toml` : version joueur (le joueur crée ses missions) ;
- `tuto-ta-08b-drones-estonie-prepare.toml` : variante bis (mêmes forces, missions déjà en place) ;
- `i18n/` : les deux fichiers de textes anglais, au format des modèles ;
- `fiche-recette-ta-08.md` (en français).

## Modèles
Suis de près `gpt/ta08/modeles/` (TA-06, TA-06 bis, TA-07, TA-07 bis et leurs `i18n/`) : structure, clés, consignes pas à pas déclenchées par des événements, briefing français et anglais, objectifs, fin, réglages `[[ai]]`. Format : volume 4 du manuel (`docs/manuel/vol4/`) et en-tête de `crates/storm-scenario/src/file.rs`.

Clés de plateformes : `cargo build --release -p storm-tools`, puis `./target/release/storm-tools export-json data/base/storm-base-osint.bin /tmp/base.json` ; champs `platforms[].key` et `formations`. N'utilise que des clés qui existent ; si l'une manque, prends la plus proche du même rôle et dis-le.

## Contenu obligatoire (les deux versions ont les mêmes forces)
**Théâtre** : est de l'Estonie, zone frontalière entre Tartu et Narva (par exemple autour de Võru et Räpina, ou de Jõhvi), coordonnées plausibles, unités terrestres sur la terre ferme. Départ de jour en été (par exemple 06 h 00 UTC), **durée 6 h**. Titres en jeu : « Aérien 8 : drones et munitions rôdeuses en Estonie » et « Aérien 8 bis : drones et munitions rôdeuses, missions prêtes ».

**Bleu (forces de défense estoniennes, nation EE, alliés admis comme dans les autres tutoriels)** :
| Rôle | Clé de plateforme | Nombre indicatif |
|---|---|---|
| Drone armé de reconnaissance (choix de jeu de P) | `dbs:aircraft:bayraktar-tb2` | 2 |
| Munitions rôdeuses | `dbs:ground:hero-120-launcher`, `dbs:ground:harop-launcher` | 1 lanceur de chaque |
| Drones FPV | `dbs:aircraft:fpv-ua` (unité FPV du jeu) | 6 à 12 |
| Artillerie | `dbs:ground:k9` (K9 estonien) | une batterie de 3 ou 4 |
| Défense contre les drones | `dbs:aircraft:sting` (intercepteurs), `dbs:ground:gepard`, `dbs:ground:mistral-team` ou `dbs:ground:piorun-team` | 6 Sting, 2 Gepard, 2 équipes |
| Unités au contact | `dbs:ground:cv9035nl` (CV90 estonien) | une compagnie |
| Poste de commandement à protéger | `dbs:ground:mungo` ou `dbs:facility:command-bunker` | 1 |

**Rouge (nation RU), IA vétéran** :
| Rôle | Clé de plateforme | Nombre indicatif |
|---|---|---|
| Reconnaissance pour l'artillerie | `dbs:aircraft:orlan-10` | 2 |
| Munitions rôdeuses | `dbs:ground:lancet-launcher` | 1 |
| Drones d'attaque sur l'arrière | `dbs:ground:geran-2-launcher` | 2 à 4 lanceurs |
| Leurres | `dbs:aircraft:gerbera` | 6 à 10 |
| Drones FPV | `dbs:aircraft:fpv-ru` | 6 à 12 |
| Artillerie | `dbs:ground:2s19m2` | une batterie |
| Groupe d'assaut | `dbs:ground:t-72b3` ou `dbs:ground:t-90m`, `dbs:ground:bmp-3` | une compagnie de chars, une de VCI (en formation si la base en a) |
| Défense aérienne courte portée | `dbs:ground:pantsir-s1`, `dbs:ground:strela-10` | 1 et 2 |
| Guerre électronique | `dbs:ground:krasukha-4` (et `dbs:ground:pole-21` si le brouillage GNSS est modélisé) | 1 |

**Objectifs** (valeurs comme dans les modèles) :
- bleu : protéger le poste de commandement (5) ; protéger la batterie K9 (3) ; arrêter l'assaut, objectif « interdire » d'une localité ou d'une zone avec tolérance `allowed` (5) ; détruire le Pantsir ou l'unité de guerre électronique (3) ;
- rouge : prendre la localité (5) ; détruire la batterie bleue (3).

## Ce que le tutoriel apprend (fiche de la série)
- La boucle drone puis artillerie : le drone repère, l'artillerie tire.
- Les munitions rôdeuses et leurs priorités de cibles.
- Les drones FPV contre les blindés (règle du jeu : 30 % d'atteinte de jour, 15 % de nuit ; char détruit une fois sur trois, VCI 45 %).
- La défense contre les drones et les leurres, et le brouillage.

## Déroulé par événements (consignes pas à pas, français et anglais, comme TA-07)
1. T+0 « Bienvenue » : la situation, la fenêtre Missions et objectifs, la pause.
2. Reconnaissance : créer une mission de reconnaissance pour les TB2 sur la zone de rassemblement rouge (bis : mission en place) ; les Orlan rouges cherchent la batterie K9.
3. Premier contact identifié : la boucle drone puis artillerie (le TB2 voit, la batterie tire sur le contact).
4. Munitions rôdeuses : lancer Hero-120 et Harop sur des cibles de valeur (défense aérienne, artillerie, guerre électronique) ; leurs priorités de cibles.
5. Geran-2 et Gerbera vers T+90 à T+120 sur l'arrière bleu : défense par les Sting et les canons, reconnaître les leurres.
6. Brouillage : la Krasukha gêne les drones bleus ; montrer l'effet et la réponse (frapper l'émetteur).
7. Assaut rouge vers T+150 à T+180 : FPV contre les blindés, artillerie, munitions rôdeuses.
8. Fin à 6 h, débriefing.

## Méthode et critères d'acceptation
- Les deux fichiers se chargent : `./target/release/storm scenario data/base/storm-base-osint.bin <fichier> <minutes> --seed N` (`STORM_EVENTS=1` affiche les événements).
- **Bis, 5 graines sur 360 minutes** : du combat en termes de jeu (tirs d'artillerie, munitions rôdeuses lancées, Geran-2 lancés et interceptés, FPV en action, pertes des deux côtés). Bleu vainqueur 3 ou 4 fois sur 5. Pour chaque graine : vainqueur et points, pertes par camp et par type, tirs par type, Geran-2 et Gerbera abattus, coups au but des FPV et des munitions rôdeuses.
- **Version joueur** : elle se charge et sa première heure tourne sans erreur.
- Si le moteur ne sait pas faire un point, **ne change pas le moteur et ne retire pas le point** : garde l'unité et l'événement, et décris la limite dans la fiche, section « Limites et points à voir ».
- Textes français en français de France, anglais naturel.

## Fiche de recette (`fiche-recette-ta-08.md`)
En tête, un bilan court : fichiers, forces et objectifs, résultats des 5 graines, limites du moteur, ce que P doit vérifier à l'écran. Puis le tableau « ce qu'il faut voir à l'écran », étape par étape, comme pour les autres tutoriels.
