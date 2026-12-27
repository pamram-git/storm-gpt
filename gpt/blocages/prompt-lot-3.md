# STORM — blocages, lot 3 sur 4 : Séries terrestre et sous-marine

Lis d'abord `gpt/blocages/CONSIGNES-COMMUNES.md` : elles s'appliquent à tout ce lot. Travaille sur la branche `gpt/blocages-lot3`, créée depuis `gpt/blocages-lot2` si elle existe, sinon depuis `gpt/blocages`. Dix points, dans l'ordre ci-dessous.

Avance partie par partie : un commit et un contrôle à la fin de chaque partie. Si tu dois t'arrêter, termine la partie en cours, pousse et écris le bilan.

## Partie 3A — Équipes antichar

### C5 — Équipe 9K111 Fagot
- Clé : `fagot-team`. Catégorie : infantry-team (existe).
- Fiche modèle : `gpt/blocages/storm-dbs/platforms/ground/tow-team.toml`.
- Déjà en base, réutilisable si une source le confirme : comm:cnr-average ; munition:9m14m (autre missile filoguidé, patron).
- Peut-être à créer (pistes non vérifiées, à confirmer ou écarter) : munition 9M111.
- Attention : Vérifier les retraits de service (précédent 18.4 : Strela-10 bulgare).
- Points de départ (à ouvrir et vérifier) : <https://en.wikipedia.org/wiki/9K111_Fagot>.

### C6 — Équipe 9K113 Konkurs
- Clé : `konkurs-team`. Catégorie : infantry-team (existe ; tank-destroyer pour la version BRDM-2).
- Fiche modèle : `gpt/blocages/storm-dbs/platforms/ground/tow-team.toml`.
- Déjà en base, réutilisable si une source le confirme : comm:cnr-average ; platforms/ground/bmp-2, bmd-2 (mentionnent 9M113 : à relier à la munition).
- Peut-être à créer (pistes non vérifiées, à confirmer ou écarter) : munition 9M113 ; véhicule BRDM-2 / 9P148 (absent, facultatif).
- La version sur BRDM-2 est facultative.
- Points de départ (à ouvrir et vérifier) : <https://en.wikipedia.org/wiki/9M113_Konkurs>.

### C1 — Équipe Carl Gustaf
- Clé : `carl-gustaf-team`. Catégorie : infantry-team (existe).
- Fiche modèle : `gpt/blocages/storm-dbs/platforms/ground/panzerfaust-3-team.toml`.
- Déjà en base, réutilisable si une source le confirme : munition:carl-gustaf (déjà portée par baltic-infantry-section) ; comm:cnr-average.
- Peut-être à créer (pistes non vérifiées, à confirmer ou écarter) : rien d'obligatoire (munitions HE/fumigène facultatives).
- La munition `carl-gustaf` existe : ne pas la recréer. Créer seulement l'équipe.
- Points de départ (à ouvrir et vérifier) : <https://en.wikipedia.org/wiki/Carl_Gustaf_8.4_cm_recoilless_rifle> (registre : `wikipedia-carl-gustaf`) · <https://www.saab.com/products/carl-gustaf>.

### C2 — Équipe AT4
- Clé : `at4-team`. Catégorie : infantry-team (existe).
- Fiche modèle : `gpt/blocages/storm-dbs/platforms/ground/panzerfaust-3-team.toml`.
- Déjà en base, réutilisable si une source le confirme : munition:at4 (portée par fr- et se-mechanised-section) ; comm:cnr-average.
- La munition `at4` existe : ne pas la recréer. Créer seulement l'équipe.
- Points de départ (à ouvrir et vérifier) : <https://en.wikipedia.org/wiki/AT4> (registre : `wikipedia-at4`) · <https://www.saab.com/products/at4>.

### D45 — Spike Firefly
- Clé : `spike-firefly`. Catégorie : kind loitering-munition ; porteur : infantry-team (existe).
- Fiche modèle : `gpt/blocages/storm-dbs/munitions/switchblade-300.toml`.
- Déjà en base, réutilisable si une source le confirme : tableur : 14/25 ; munitions/switchblade-300 (classe voisine) ; comm:cnr-average.
- Peut-être à créer (pistes non vérifiées, à confirmer ou écarter) : équipe porteuse (infantry-team).
- Valeurs relevées par P : `donnees-p/D45-spike-firefly.csv`.
- Créer aussi l'équipe porteuse (`infantry-team`).
- Attention : Sans [endurance] dans la fiche, pas de comportement « rôder » (seul lancet-3 l'a).
- Attention : Deux endurances (0,25 h armé, 0,5 h reco) et portées selon terrain : retenir une valeur.
- Attention : mass_empty=3 kg au tableur : vérifier le champ (masse munition).
- Points de départ (à ouvrir et vérifier) : <https://www.rafael.co.il/wp-content/uploads/2024/07/SPIKE-FIREFLY-Brochure_compressed.pdf>.

## Partie 3B — Bâtiments russes

### R12 — Bora (projet 1239)
- Clé : `bora`. Catégorie : corvette (existe).
- Fiche modèle : `gpt/blocages/storm-dbs/platforms/surface/karakurt.toml`.
- Déjà en base, réutilisable si une source le confirme : munition:9m33m3 ; weapon:ak-176ma ; weapon:ak-630m ; sensor:mineral-me ; comm:vuhf-average ; comm:hf-average.
- Peut-être à créer (pistes non vérifiées, à confirmer ou écarter) : missile P-270 Moskit ; lanceur Osa-M.
- Si le lot 1 est intégré, réutiliser le missile créé avec R9.
- Points de départ (à ouvrir et vérifier) : <https://en.wikipedia.org/wiki/Bora-class_corvette> · <https://hisutton.com/Russian-BORA-Class-Misssile-Hovercraft.html>.

### R14 — Grachonok (projet 21980)
- Clé : `grachonok`. Catégorie : patrol-vessel (existe).
- Fiche modèle : `gpt/blocages/storm-dbs/platforms/surface/project-22160.toml`.
- Déjà en base, réutilisable si une source le confirme : weapon:kpv ; sensor:ship-thermal-sight ; comm:vuhf-average ; comm:hf-average.
- Peut-être à créer (pistes non vérifiées, à confirmer ou écarter) : lance-grenades DP-64 ; sonar anti-plongeurs ; missiles Igla.
- Points de départ (à ouvrir et vérifier) : <https://en.wikipedia.org/wiki/Grachonok-class_patrol_boat> · <https://www.globalmilitary.net/ships/grachonok/>.

### R6 — Lada (projet 677)
- Clé : `project-677`. Catégorie : ssk (existe).
- Fiche modèle : `gpt/blocages/storm-dbs/platforms/subsurface/project-636-3.toml`.
- Déjà en base, réutilisable si une source le confirme : munition:3m-54 ; munition:3m-14 ; munition:53-65k ; munition:test-71 ; munition:mdm-1 ; comm:hf-average.
- Peut-être à créer (pistes non vérifiées, à confirmer ou écarter) : sonar Lira.
- Attention : AIP non en service (hypothèse) : ne pas le saisir sans source.
- Points de départ (à ouvrir et vérifier) : <https://en.wikipedia.org/wiki/Lada-class_submarine> · <https://www.globalsecurity.org/military/world/russia/677.htm> · <https://tass.com/defense/2059523/amp>.

## Partie 3C — Fiches lourdes ou peu documentées

### C8 — Spike NLOS (lanceur terrestre)
- Clé : `spike-nlos`. Catégorie : tank-destroyer (existe).
- Fiche modèle : `gpt/blocages/storm-dbs/platforms/ground/fennek-mrat.toml`.
- Déjà en base, réutilisable si une source le confirme : munition:spike-er, spike-lr (patrons) ; platforms/ground/fennek-mrat (Spike sur véhicule) ; comm:cnr-average.
- Peut-être à créer (pistes non vérifiées, à confirmer ou écarter) : munition Spike NLOS ; véhicule porteur grec.
- Attention : Onglet « lanceur terrestre » ; porteur (véhicule, hélicoptère) à préciser ; la clé n'est pas une équipe.
- Points de départ (à ouvrir et vérifier) : <https://en.wikipedia.org/wiki/Spike_(missile)> (registre : `wikipedia-spike`) · <https://www.rafael.co.il/>.

### B11 — Global 6000 PEGASUS
- Clé : `global-6000-pegasus`. Catégorie : reconnaissance (existe).
- Fiche modèle : `gpt/blocages/storm-dbs/platforms/air/s-102b-korpen.toml`.
- Déjà en base, réutilisable si une source le confirme : engine:br710-a2-20 ; platforms/air/globaleye et s-102b-korpen (modèles) ; sensor:rc-135-sigint (patron) ; comm:milsatcom-terminal ; comm:vuhf-average ; comm:hf-average.
- Peut-être à créer (pistes non vérifiées, à confirmer ou écarter) : suite SIGINT Kalaetron.
- Une source doit indiquer l'état des livraisons. Les performances du système d'écoute ne sont pas publiées : les laisser absentes (classe I), ne pas les estimer.
- Attention : Règle 17.8/19.3 : vérifier une livraison avant fin 2027, sinon hors champ.
- Points de départ (à ouvrir et vérifier) : <https://www.bundeswehr.de/de/organisation/cyber-und-informationsraum/aktuelles/aufklaerungssystem-pegasus-6050538> · <https://en.wikipedia.org/wiki/Bombardier_Global_6000> (registre : `wikipedia-bombardier-global-6000`) · <https://www.hensoldt.net/programs/pegasus-persistent-german-airborne-surveillance-system>.

## Compte rendu
Écris `gpt/blocages/bilan-lot3.md` selon le modèle de `CONSIGNES-COMMUNES.md`, puis pousse la branche.
