# STORM — blocages, lot 2 sur 4 : Compléments utiles et rapides

Lis d'abord `gpt/blocages/CONSIGNES-COMMUNES.md` : elles s'appliquent à tout ce lot. Travaille sur la branche `gpt/blocages-lot2`, créée depuis `gpt/blocages-lot1` si elle existe, sinon depuis `gpt/blocages`. Dix points, dans l'ordre ci-dessous.

Avance partie par partie : un commit et un contrôle à la fin de chaque partie. Si tu dois t'arrêter, termine la partie en cours, pousse et écris le bilan.

## Partie 2A — Hélicoptères allemands

### B9 — NH90 Sea Lion
- Clé : `nh90-sea-lion`. Catégorie : utility-helicopter (existe ; naval-helicopter si P le veut).
- Fiche modèle : `gpt/blocages/storm-dbs/platforms/air/nh90-tth.toml`.
- Déjà en base, réutilisable si une source le confirme : tableur : 29 champs sur 35 ; platforms/air/nh90-tth, nh90-caiman-marine ; engine:rtm322-01-9 ; sensor:enr-ocean-master ; comm:vuhf-average.
- Peut-être à créer (pistes non vérifiées, à confirmer ou écarter) : boule FLIR.
- Valeurs relevées par P : `donnees-p/B9-nh90-sea-lion.csv`. À vérifier une par une, plusieurs sont fausses pour cette version (voir les pièges).
- Attention : in_service=1995 faux pour l'Allemagne.
- Attention : in_service_count=525 = parc NH90 mondial, pas les Sea Lion.
- Attention : gun_rounds='1000 par minutes' est une cadence.
- Attention : engine_power '2388 shp' à convertir en W.
- Attention : MU90, Marte-ER et sonar HELRAS viennent de la version NFH : à écarter pour le Sea Lion sans source DE.
- Attention : Toutes les valeurs citent la page fr.wikipedia générique NH90 (capteurs sans portée).
- Points de départ (à ouvrir et vérifier) : <https://fr.wikipedia.org/wiki/NHIndustries_NH90> (registre : `wikipedia-fr-nh90`) · <https://www.nhindustries.com/en/nh90-nfh> (registre : `nhi-nh90-nfh`) · <https://en.wikipedia.org/wiki/NHIndustries_NH90> (registre : `wikipedia-nh90`).

### B4 — H145M LKH
- Clé : `h145m-lkh`. Catégorie : attack-helicopter (existe ; h145m est utility-helicopter).
- Fiche modèle : `gpt/blocages/storm-dbs/platforms/air/h145m.toml`.
- Déjà en base, réutilisable si une source le confirme : platforms/air/h145m (nations HU, BE, LU ; pas DE) ; engine:arriel-2e ; weapon:fn-mag ; weapon:m621 ; munition:hydra-70-m151 ; comm:vuhf-average.
- Peut-être à créer (pistes non vérifiées, à confirmer ou écarter) : boule optronique HForce ; roquettes guidées ; nacelle 12,7 mm.
- Fiche distincte de `h145m` (HU, BE, LU). Ne pas modifier `h145m`.
- Points de départ (à ouvrir et vérifier) : <https://www.bundeswehr.de/de/beschaffung/beschaffung-nutzung-truppe/beschaffung-leichter-kampfhubschrauber-5890338> · <https://www.airbus.com/en/newsroom/press-releases/2024-11-airbus-delivers-first-of-up-to-82-h145m-helicopters-to-the-german> · <https://en.wikipedia.org/wiki/Airbus_Helicopters_H145> (registre : `wikipedia-h145`).

### B10 — H145M LUH SOF
- Clé : `h145m-luh-sof`. Catégorie : utility-helicopter (existe).
- Fiche modèle : `gpt/blocages/storm-dbs/platforms/air/h145m.toml`.
- Déjà en base, réutilisable si une source le confirme : platforms/air/h145m (même cellule, sans DE) ; engine:arriel-2e ; weapon:fn-mag ; comm:vuhf-average.
- Peut-être à créer (pistes non vérifiées, à confirmer ou écarter) : boule optronique.
- Si rien ne la distingue de `h145m` dans les sources, ajouter l'Allemagne à `h145m` au lieu de créer un doublon, et le dire dans le bilan.
- Points de départ (à ouvrir et vérifier) : <https://www.bundeswehr.de/de/ausruestung-technik-bundeswehr/luftsysteme-bundeswehr/h145m-luh-sof> · <https://www.airbus.com/en/newsroom/press-releases/2024-11-airbus-delivers-first-of-up-to-82-h145m-helicopters-to-the-german> · <https://en.wikipedia.org/wiki/Airbus_Helicopters_H145> (registre : `wikipedia-h145`).

### B8 — CH-53G/GS/GA
- Clé : `ch-53g`. Catégorie : utility-helicopter (existe).
- Fiche modèle : `gpt/blocages/storm-dbs/platforms/air/ch-47f.toml`.
- Déjà en base, réutilisable si une source le confirme : platforms/air/ch-47f (modèle transport lourd) ; weapon:fn-mag ; sensor:helicopter-nvg ; comm:vuhf-average.
- Peut-être à créer (pistes non vérifiées, à confirmer ou écarter) : moteur T64 ; mitrailleuse M3M.
- Attention : Fiche à couvrir G/GS/GA : choisir une version.
- Points de départ (à ouvrir et vérifier) : <https://en.wikipedia.org/wiki/Sikorsky_CH-53_Sea_Stallion> · <https://de.wikipedia.org/wiki/Sikorsky_CH-53>.

## Partie 2B — Drone de reconnaissance et munitions rôdeuses

### B13 — KZO
- Clé : `kzo`. Catégorie : tactical-drone (existe).
- Fiche modèle : `gpt/blocages/storm-dbs/platforms/air/rq-7-shadow.toml`.
- Déjà en base, réutilisable si une source le confirme : sensor:pop-300 (patron) ; comm:vuhf-average.
- Peut-être à créer (pistes non vérifiées, à confirmer ou écarter) : moteur KZO ; caméra thermique.
- Points de départ (à ouvrir et vérifier) : <https://en.wikipedia.org/wiki/Rheinmetall_KZO> · <https://www.bundeswehr.de/de/ausruestung-technik-bundeswehr/luftsysteme-bundeswehr/drohne-kzo> · <https://www.airbus.com/en/products-services/defence/uas/uas-services/kzo>.

### D43 — Hero-120
- Clé : `hero-120`. Catégorie : kind loitering-munition ; lanceur : drone-launcher (existe).
- Fiche modèle : `gpt/blocages/storm-dbs/munitions/switchblade-600.toml`.
- Déjà en base, réutilisable si une source le confirme : tableur : 11/25 ; munitions/switchblade-600 (classe voisine) ; platforms/ground/lancet-launcher (patron de lanceur) ; comm:cnr-average.
- Peut-être à créer (pistes non vérifiées, à confirmer ou écarter) : lanceur (plateforme drone-launcher).
- Valeurs relevées par P : `donnees-p/D43-hero-120.csv`.
- Créer aussi son lanceur (catégorie `drone-launcher`, modèle `platforms/ground/lancet-launcher.toml`), sinon aucune unité ne l'emploie. Saisir `[endurance]` si elle est publiée : sans elle, la munition ne rôde pas. Pays : seulement ceux qu'une source confirme.
- Attention : Sans [endurance] dans la fiche, pas de comportement « rôder » (seul lancet-3 l'a).
- Points de départ (à ouvrir et vérifier) : <https://uvisionusa.com/wp-content/uploads/2025/10/HERO-120-brochure-1.pdf> · <https://uvisionuav.com/loitering-munitions/hero-120/> · <https://www.rheinmetall.com/en/products/weapons-and-ammunition/loitering-munition/loitering-munitions-hero>.

### D44 — Harop
- Clé : `harop`. Catégorie : kind loitering-munition ; lanceur : drone-launcher (existe).
- Fiche modèle : `gpt/blocages/storm-dbs/munitions/lancet-3.toml`.
- Déjà en base, réutilisable si une source le confirme : tableur : 9/25 ; munitions/lancet-3 (patron avec endurance) ; comm:cnr-average.
- Peut-être à créer (pistes non vérifiées, à confirmer ou écarter) : lanceur à conteneurs (drone-launcher).
- Valeurs relevées par P : `donnees-p/D44-harop.csv`.
- Créer aussi son lanceur (`drone-launcher`). Pays : seulement ceux qu'une source confirme.
- Attention : Sans [endurance] dans la fiche, pas de comportement « rôder » (seul lancet-3 l'a).
- Attention : Endurance publiée 9 h au tableur : ordre de grandeur très au-delà du modèle Lancet, à tester.
- Points de départ (à ouvrir et vérifier) : <https://www.iai.co.il/product/harop/>.

## Partie 2C — Petits bâtiments russes

### R10 — Grisha V (projet 1124M)
- Clé : `grisha-v`. Catégorie : corvette (existe).
- Fiche modèle : `gpt/blocages/storm-dbs/platforms/surface/pauk-class.toml`.
- Déjà en base, réutilisable si une source le confirme : munition:9m33m3 ; munition:rgb-60 (RBU-6000) ; munition:set-65 ; munition:53-65k ; weapon:ak-176ma ; weapon:ak-630m ; sensor:mgk-345-bronza (Pauk, à confirmer) ; comm:vuhf-average ; comm:hf-average.
- Peut-être à créer (pistes non vérifiées, à confirmer ou écarter) : sonar de la classe ; radar de veille.
- Si le lot 1 est intégré, réutiliser les composants créés avec R11.
- Points de départ (à ouvrir et vérifier) : <https://en.wikipedia.org/wiki/Grisha-class_corvette> · <https://russianships.info/eng/warships/project_1124.htm>.

### R13 — Raptor (projet 03160)
- Clé : `raptor`. Catégorie : fast-inshore-craft (existe).
- Fiche modèle : `gpt/blocages/storm-dbs/platforms/surface/cb90.toml`.
- Déjà en base, réutilisable si une source le confirme : weapon:kpv ; weapon:pkm ; platforms/surface/cb90 (modèle) ; comm:vuhf-average.
- Peut-être à créer (pistes non vérifiées, à confirmer ou écarter) : boule EO ; moteurs diesel à hydrojets.
- Points de départ (à ouvrir et vérifier) : <https://en.wikipedia.org/wiki/Raptor-class_patrol_boat> · <https://www.naval-technology.com/projects/raptor-project-03160-high-speed-patrol-boat/> · <https://russianships.info/eng/warfareboats/project_03160.htm>.

## Partie 2D — Manuel

### B14 — Manuel, volume 2, section 6.3 « Suivre un tir »
Écrire `docs/manuel/vol2/63-suivre-un-tir.md` et `docs/manuel/en/vol2/63-suivre-un-tir.md`, et annoncer 6.3 dans les deux `60-engagements.md`. Longueur : 1 200 à 2 000 mots par langue.

Contenu : le fil d'un tir vu par le joueur, de l'ordre à la fin du vol. Ordre accepté ou refusé, attente de tir, ligne de départ, munition sur la carte et au survol, guidage poursuivi ou perdu, zone de rôdage, annulation, recherche de la fin dans le journal.

- 6.1 (vol2/61-regles-engagement.md) : fenêtre Doctrine et ROE, héritage, ordre du joueur, zones, posture ; 6.1.4 auto/manuel. → renvoyer, ne pas réexpliquer.
- 6.2 (62-portee-et-cercles.md) : portées, distance de tir, 6.2.4 tir ordonné/automatique et attente à portée (l. 129-148), cercles. → renvoyer pour « pourquoi ça ne tire pas encore » ; ne pas recopier les tableaux.
- 6.4 (64-defense.md) : défense automatique, interception, leurres, saturation. → seulement citer l'interception comme fin possible.
- 6.5 (65-resultats-et-evaluation.md) : arrivée, coup au but, lignes de résultat 6.5.3, états, BDA, journal après coup 6.5.6. → s'arrêter à la fin de vol ; renvoyer.
- 6.3 à écrire : le fil d'un tir : ordre accepté/refusé, attente (fenêtre Raisonnement), ligne de départ, munition en vol sur la carte et au survol, trait munition-tireur, poursuite du guidage et guidage perdu, zone de rôdage, annulation (Attaquer : vol1 §6.6), retrouver la fin dans le journal (filtre « tirs »). → compléments voisins : vol2/28 §2.8.2 (missile en vol), vol1/80 §8.2 (journal), vol1/50-carte l.94 (munitions en vol).
- `app/ui/src/main.js:310-400` : munitions en vol et infobulle (munitionText l.360).
- `app/ui/src/main.js:4211-4235` : Attaquer avec : arme et salve.
- `app/ui/src/main.js:4320-4394` : marques BDA sur la carte.
- `app/ui/src/panels.js:128 (Journal), 1320 (Why)` : journal des engagements et fenêtre de raisonnement.
- `crates/storm-scenario/src/log.rs:19, 35, 85` : fin de tir, munitions adverses, lignes du journal.
- `data/i18n/fr.toml:89, 202, 210-211, 239, 242` : log.launch, log.lost, log.intercept_*, log.refused, log.guidance_lost.

Règles de rédaction :
- décrire seulement ce que font le code et l'interface, vérifié dans les fichiers cités ; reprendre les libellés exacts de `data/i18n/fr.toml` et `en.toml` ;
- aucune référence au développement (lots, dates, « pas encore ») ; dire « simulation » et « joueur », jamais « partie » ;
- français de France, mise en forme des sections voisines ; ne pas répéter 6.1, 6.2, 6.4 et 6.5 : y renvoyer ;
- pas de capture : signaler dans le bilan celles qui seraient utiles.


## Compte rendu
Écris `gpt/blocages/bilan-lot2.md` selon le modèle de `CONSIGNES-COMMUNES.md`, puis pousse la branche.
