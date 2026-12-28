# STORM — tutoriel TA-08 pour GPT, version 2 : drones et munitions rôdeuses (Donbass)

**Ce prompt remplace `prompt-gpt-ta08-drones-donbass.md`.** La première livraison (`gpt/ta08-livraison`, 8cc7614) n'a pas été retenue : elle remplaçait le tutoriel par un « terrain d'école » fictif sans combat (balises, drones d'observation, aucune unité rouge armée, aucun tir sur 5 graines). **Ce n'est pas ce qui est demandé.** Ne refais pas un exercice fictif, ne remplace pas les matériels demandés par d'autres, ne retire aucun élément de la liste ci-dessous. Si un élément est impossible avec le moteur, garde tout le reste et explique pourquoi dans la fiche de recette.

## Cadre
STORM est un **jeu** de stratégie solo (projet personnel, sans diffusion), dans la lignée de *Command: Modern Operations* ou *Flashpoint Campaigns*. Ses tutoriels mettent en scène des engagements militaires comme le fait tout jeu de guerre du commerce : forces nommées, matériels réels de la base du jeu, combat simulé avec des règles de jeu simplifiées. Il ne s'agit **pas** de planification opérationnelle réelle ni d'optimiser des systèmes réels : les valeurs sont celles du jeu, et l'objectif est d'apprendre au joueur l'interface et les mécanismes du jeu. Les neuf tutoriels aériens déjà livrés (TA-01 à TA-07, TA-09) suivent exactement ce modèle ; les fichiers de TA-06 et TA-07 sont fournis comme exemples.

Dépôt : `pamram-git/storm-gpt`, copie de travail de `pamram-git/storm`. Lis `CLAUDE.md` à la racine. Pars de la branche **`gpt/ta08`** (storm main 70bc229, version 0.0.235) et livre sur **`gpt/ta08-livraison-v2`**, sans rien fusionner. **Ne modifie pas le moteur.** Ne mets pas les fichiers dans `data/scenarios/`.

## À livrer, dans `gpt/ta08/livraison-v2/`
- `tuto-ta-08-drones-donbass.toml` : version joueur (le joueur crée ses missions) ;
- `tuto-ta-08b-drones-donbass-prepare.toml` : variante bis (les mêmes forces, missions déjà en place) ;
- `i18n/` : les deux fichiers de textes anglais, au format des modèles ;
- `fiche-recette-ta-08.md` (en français).

## Contenu obligatoire (les deux versions ont les mêmes forces)
**Théâtre** : front du Donbass, secteur à l'ouest de Donetsk (environ 48,0° N, 37,2 à 37,8° E), coordonnées plausibles, unités terrestres sur la terre ferme. Départ de jour (par exemple 06 h 00 UTC en été), **durée 6 h**, période de nuit facultative. Titres en jeu : « Aérien 8 : drones et munitions rôdeuses dans le Donbass » et « Aérien 8 bis : drones et munitions rôdeuses, missions prêtes ».

**Bleu (nation UA)**, chaque ligne présente :
| Rôle | Clé de plateforme | Nombre indicatif |
|---|---|---|
| Drone armé de reconnaissance | `dbs:aircraft:bayraktar-tb2` | 2 |
| Munitions rôdeuses | `dbs:ground:hero-120-launcher` et `dbs:ground:harop-launcher` | 1 lanceur de chaque |
| Drones FPV | `dbs:aircraft:fpv-ua` | 6 à 12 |
| Artillerie | `dbs:ground:krab` ou `dbs:ground:caesar` | une batterie (3 ou 4 pièces) |
| Défense contre les drones | `dbs:aircraft:sting` (intercepteurs) et `dbs:ground:gepard` | 6 Sting, 2 Gepard |
| Unités au contact | `dbs:ground:leopard-2a4` et/ou `dbs:ground:m2a3-bradley` | une compagnie |
| Poste de commandement à protéger | un véhicule de commandement de la base | 1 |

**Rouge (nation RU), IA vétéran** (`[[ai]]` comme dans les modèles), chaque ligne présente :
| Rôle | Clé de plateforme | Nombre indicatif |
|---|---|---|
| Reconnaissance pour l'artillerie | `dbs:aircraft:orlan-10` | 2 |
| Munitions rôdeuses | `dbs:ground:lancet-launcher` | 1 |
| Drones d'attaque sur l'arrière | `dbs:ground:geran-2-launcher` | 2 à 4 lanceurs |
| Leurres | `dbs:aircraft:gerbera` | 6 à 10 |
| Drones FPV | `dbs:aircraft:fpv-ru` | 6 à 12 |
| Artillerie | `dbs:ground:2s19m2` | une batterie |
| Groupe d'assaut | `dbs:ground:t-72b3` ou `dbs:ground:t-90m`, `dbs:ground:bmp-3` | une compagnie de chars et une de VCI, en formation |
| Défense aérienne courte portée | `dbs:ground:pantsir-s1`, `dbs:ground:strela-10` | 1 et 2 |
| Guerre électronique | `dbs:ground:krasukha-4` (et `dbs:ground:pole-21` si le brouillage GNSS est modélisé) | 1 |

Vérifie chaque clé dans l'export de la base (`./target/release/storm-tools export-json data/base/storm-base-osint.bin /tmp/base.json`, champ `platforms[].key`, et `formations` pour les formations). Si une clé n'existe pas, prends la plus proche du même rôle **dans cette liste de familles** et dis-le.

**Objectifs** (valeurs comme dans les modèles) :
- bleu : protéger le poste de commandement (5) ; protéger la batterie d'artillerie (3) ; arrêter l'assaut, objectif « interdire » d'une localité ou d'une zone avec tolérance `allowed` (5) ; détruire le Pantsir ou l'unité de guerre électronique (3) ;
- rouge : prendre la localité (5) ; détruire la batterie bleue (3).

**Déroulé par événements** (consignes pas à pas, français et anglais, comme TA-07) :
1. T+0 « Bienvenue » : la situation, la fenêtre Missions et objectifs, la pause.
2. Reconnaissance : créer une mission de reconnaissance pour les TB2 sur la zone de rassemblement rouge (bis : mission déjà en place) ; les Orlan rouges cherchent la batterie bleue.
3. Premier contact identifié : la boucle drone puis artillerie (le TB2 voit, ordonner le tir de la batterie sur le contact, ou mission d'artillerie si le moteur en propose).
4. Munitions rôdeuses : lancer Hero-120 et Harop sur des cibles de valeur (défense aérienne, artillerie, guerre électronique) ; expliquer leurs priorités de cibles.
5. Geran-2 et Gerbera vers T+90 à T+120 sur l'arrière bleu : défense par les Sting et les Gepard, leurres à reconnaître.
6. Brouillage : la Krasukha (et Pole-21) gêne les drones bleus ; montrer l'effet et la réponse (frapper l'émetteur).
7. Assaut rouge vers T+150 à T+180 : FPV contre les blindés (règle du jeu : 30 % de jour, 15 % de nuit ; char détruit une fois sur trois, VCI 45 %), artillerie, munitions rôdeuses.
8. Fin à 6 h, débriefing.

## Méthode et critères d'acceptation
- Les deux fichiers se chargent : `./target/release/storm scenario data/base/storm-base-osint.bin <fichier> <minutes> --seed N`.
- **Bis, 5 graines sur 360 minutes** : il doit y avoir du combat (tirs d'artillerie, munitions rôdeuses lancées, Geran-2 lancés et interceptés, FPV en action, pertes des deux côtés). Équilibre pour que le bleu gagne 3 ou 4 fois sur 5. Donne pour chaque graine : vainqueur et points, pertes par camp et par type, tirs par type, Geran-2 et Gerbera abattus, coups au but des FPV et des munitions rôdeuses.
- **Version joueur** : elle se charge et la première heure tourne sans erreur (`STORM_EVENTS=1` pour voir les événements).
- Si le moteur ne sait pas faire un point (un ordre manque, un comportement ne marche pas), **ne change pas le moteur et ne retire pas le point** : garde l'unité et l'événement, et décris la limite dans la fiche de recette, section « Limites et points à voir ».
- Textes français en français de France, anglais naturel.
- Une livraison sans combat, sans les matériels listés ou sur un théâtre fictif sera refusée.

## Fiche de recette (`fiche-recette-ta-08.md`)
En tête, un bilan court : fichiers, forces et objectifs, résultats des 5 graines, limites du moteur, ce que P doit vérifier à l'écran. Puis le tableau « ce qu'il faut voir à l'écran » étape par étape, comme pour les autres tutoriels.
