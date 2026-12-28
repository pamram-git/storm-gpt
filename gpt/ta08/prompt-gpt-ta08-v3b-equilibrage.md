# STORM — TA-08 (Estonie), passe d'équilibrage pour GPT

Suite de `prompt-gpt-ta08-v3-drones-estonie.md`. Ta livraison `gpt/ta08-livraison-v3` (d3276a4) est **retenue sur le fond** : forces, théâtre fictif de 2027, objectifs et déroulé sont ceux demandés, merci. Il reste à **équilibrer** la variante bis et à corriger trois points. Même cadre : STORM est un jeu de stratégie solo dans la lignée de *Command: Modern Operations*, règles de jeu simplifiées, aucune planification réelle. **Ne modifie pas le moteur.**

Pars de **`gpt/ta08-livraison-v3`**, fusionne-y `gpt/ta08` (pour ce prompt et le main de storm à jour : P44, retour après esquive, base recompilée), et livre sur **`gpt/ta08-livraison-v4`** dans `gpt/ta08/livraison-v4/` (mêmes noms de fichiers).

## Constats de Claude (storm main 70bc229, mêmes commandes que toi)
- Bis, graine 8301 : **victoire rouge 0–8** ; graines 8302 et 8303 : **nul 0–2** (comme tes 5 graines). Le bleu ne marque **aucun point** sur aucune graine.
- La compagnie de CV90 est **détruite en entier (14 sur 14)** à chaque graine, et 2 ou 3 K9 sur 4 sont perdus : l'objectif « protéger la batterie K9 » échoue toujours.
- Les Gepard tirent 750 à 870 obus par partie ; les Hero-120 et Harop ne touchent presque rien (1 coup au but en 5 parties) ; aucun coup au but FPV (normal : l'IA ne donne pas d'ordre FPV, limite du moteur déjà notée par toi).
- Version joueur : se charge et tourne une heure sans erreur (empreinte 7735f0485bf5b506).

## À faire
1. **Équilibrer la bis** pour un **bleu vainqueur 3 ou 4 fois sur 5** (5 graines sur 361 minutes), avec du combat des deux côtés. Leviers admis, sans retirer aucun rôle de la liste du prompt v3 :
   - positions bleues : CV90 en défense derrière le hameau (couvert, à distance de tir de leurs armes), K9 plus en retrait et dispersés, PC hors de portée de l'artillerie rouge au départ ;
   - effectifs dans les fourchettes du prompt v3 (moins de 2S19 ou de BMP-3, assaut plus tardif, `allowed` de l'objectif « interdire » à 3 ou 4) ;
   - cibles des munitions rôdeuses bleues : missions sur la zone de la défense aérienne, de l'artillerie et de la guerre électronique rouges, une fois ces cibles détectées par les TB2 ;
   - équipes antichars bleues **en plus** si besoin (`dbs:ground:javelin-team` ou `dbs:ground:spike-lr-team`), une ou deux.
2. **FPV** : comme l'IA ne les emploie pas, garde-les dans les deux versions et ajoute dans la bis une consigne claire au joueur (sélectionner un FPV, « Attaquer » sur un blindé identifié de l'assaut). Dans la fiche, distingue bien « partie automatique » et « ce que le joueur fait à la main ».
3. **Déclencheur du premier contact** : si les conditions déclaratives ne le permettent pas, garde l'horodatage mais écris la consigne de façon que le joueur comprenne d'attendre un contact identifié (« dès qu'un contact est identifié… »).
4. Mets à jour la fiche de recette : bilan court en tête, résultats des 5 graines (vainqueur et points, pertes par type, tirs par type, Geran-2 et Gerbera abattus, coups au but des munitions rôdeuses), et ce qui a été changé par rapport à la v3.
