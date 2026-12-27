# STORM — blocages, lot 4 sur 4 : Faible priorité et recontrôles

Lis d'abord `gpt/blocages/CONSIGNES-COMMUNES.md` : elles s'appliquent à tout ce lot. Travaille sur la branche `gpt/blocages-lot4`, créée depuis `gpt/blocages-lot3` si elle existe, sinon depuis `gpt/blocages`. Dix points, dans l'ordre ci-dessous.

Avance partie par partie : un commit et un contrôle à la fin de chaque partie. Si tu dois t'arrêter, termine la partie en cours, pousse et écris le bilan.

## Partie 4A — Équipes antichar secondaires

### C3 — Équipe M72 LAW
- Clé : `m72-team`. Catégorie : infantry-team (existe).
- Fiche modèle : `gpt/blocages/storm-dbs/platforms/ground/panzerfaust-3-team.toml`.
- Déjà en base, réutilisable si une source le confirme : comm:cnr-average.
- Peut-être à créer (pistes non vérifiées, à confirmer ou écarter) : munition M72.
- Attention : 66 KES 12 = désignation finlandaise (onglet C3).
- Points de départ (à ouvrir et vérifier) : <https://en.wikipedia.org/wiki/M72_LAW>.

### C4 — Équipe RGW 90
- Clé : `rgw-90-team`. Catégorie : infantry-team (existe).
- Fiche modèle : `gpt/blocages/storm-dbs/platforms/ground/panzerfaust-3-team.toml`.
- Déjà en base, réutilisable si une source le confirme : comm:cnr-average.
- Peut-être à créer (pistes non vérifiées, à confirmer ou écarter) : munition RGW 90.
- Points de départ (à ouvrir et vérifier) : <https://en.wikipedia.org/wiki/MATADOR> · <https://dn-defence.com/de/rgw-90/> · <https://www.gd-ots.com/wp-content/uploads/2021/12/400000583-RGW90-RGW60-DND-GD-OTS-Brochure-2021.pdf>.

### C7 — Équipe MILAN
- Clé : `milan-team`. Catégorie : infantry-team (existe).
- Fiche modèle : `gpt/blocages/storm-dbs/platforms/ground/spike-lr-team.toml`.
- Déjà en base, réutilisable si une source le confirme : comm:cnr-average ; marder-1a5, vbl (mentionnent MILAN).
- Peut-être à créer (pistes non vérifiées, à confirmer ou écarter) : munition MILAN.
- Attention : MILAN 2 et 3 : choisir la version par pays.
- Points de départ (à ouvrir et vérifier) : <https://en.wikipedia.org/wiki/MILAN> · <https://www.mbda-systems.com/>.

## Partie 4B — Compléments

### B12 — LUNA NG
- Clé : `luna-ng`. Catégorie : tactical-drone (existe).
- Fiche modèle : `gpt/blocages/storm-dbs/platforms/air/vector-qs.toml`.
- Déjà en base, réutilisable si une source le confirme : sensor:vector-eo (patron) ; comm:vuhf-average.
- Peut-être à créer (pistes non vérifiées, à confirmer ou écarter) : moteur LUNA NG ; boule EO/IR ; liaison de données.
- Points de départ (à ouvrir et vérifier) : <https://www.army-technology.com/projects/luna-ng-air-supported-reconnaissance-drone-germany/> · <https://esut.de/2026/01/meldungen/67397/erfolgreiche-erprobung-der-rheinmetall-drohne-luna-ng/> · <https://en.wikipedia.org/wiki/EMT_Luna_X-2000>.

### R7 — Buyan (projet 21630)
- Clé : `buyan`. Catégorie : corvette (existe).
- Fiche modèle : `gpt/blocages/storm-dbs/platforms/surface/buyan-m.toml`.
- Déjà en base, réutilisable si une source le confirme : platforms/surface/buyan-m ; weapon:a-190 ; weapon:ak-630m ; weapon:kpv ; munition:9m22u (roquettes 122 mm) ; comm:vuhf-average ; comm:hf-average.
- Peut-être à créer (pistes non vérifiées, à confirmer ou écarter) : système A-215 Grad-M (arme) ; missile Gibka/Igla ; radar.
- Fiche distincte de `buyan-m`, à ne pas modifier.
- Attention : Buyan-M (21631) est un autre navire : pas de Kalibr sur le 21630.
- Points de départ (à ouvrir et vérifier) : <https://en.wikipedia.org/wiki/Buyan-class_corvette> (registre : `wikipedia-buyan`) · <https://www.naval-technology.com/projects/buyan-class-corvettes-project-21630-russia/>.

### R2 — Oscar II (projet 949A)
- Clé : `project-949a`. Catégorie : ssgn (existe).
- Fiche modèle : `gpt/blocages/storm-dbs/platforms/subsurface/project-885m.toml`.
- Déjà en base, réutilisable si une source le confirme : munition:p-700-granit ; munition:65-76 ; munition:53-65k ; munition:test-71 ; sensor:mgk-540-skat-3 ; comm:hf-average.
- Peut-être à créer (pistes non vérifiées, à confirmer ou écarter) : sonar MGK-540 propre à la classe à confirmer ; radar de surface/ciblage.
- Attention : Version refondue 949AM (Kalibr/Oniks) : ne pas mélanger.
- Points de départ (à ouvrir et vérifier) : <https://www.wikipedia.org/wiki/Project_949> · <https://globalsecurity.org/military/world/russia/949.htm> · <https://www.nti.org/media/pdfs/project_949A_antey_oscarII_1.pdf>.

## Partie 4C — Recontrôles : ne créer que si de nouvelles valeurs sont publiées

### D13 — Katran (drone de surface)
- Clé : `katran-usv`. Catégorie : unmanned-surface-vessel (existe).
- Fiche modèle : `gpt/blocages/storm-dbs/platforms/surface/magura-v7.toml`.
- Déjà en base, réutilisable si une source le confirme : tableur : 6/18 ; platforms/surface/magura-v5, magura-v7, sea-baby.
- Peut-être à créer (pistes non vérifiées, à confirmer ou écarter) : capteur EO.
- Première recherche infructueuse le 04/12/2026. Rechercher une publication plus récente donnant au moins dimensions, masse et vitesse. Sinon, ne rien créer et l'écrire dans le bilan.
- Attention : Homonyme : Katran X1 ukrainiens de MAC Hub (remarque du tableur).
- Points de départ (à ouvrir et vérifier) : <https://militarnyi.com/en/news/diu-reveals-details-of-russian-naval-drones-from-skanda-to-kamikaze-usvs/>.

### D17 — Morok
- Clé : `morok`. Catégorie : one-way-attack-drone (existe).
- Fiche modèle : `gpt/blocages/storm-dbs/munitions/liutyi.toml`.
- Déjà en base, réutilisable si une source le confirme : tableur : 4/25 (charge 30 kg, portée 800 km) ; munitions/liutyi (même source armyinform-lyutyj-morok-fp1) ; platforms/ground/geran-2-launcher.
- Peut-être à créer (pistes non vérifiées, à confirmer ou écarter) : lanceur ukrainien (facultatif).
- Première recherche infructueuse le 04/12/2026. Rechercher une publication plus récente donnant au moins dimensions, masse et vitesse. Sinon, ne rien créer et l'écrire dans le bilan.
- Points de départ (à ouvrir et vérifier) : <https://armyinform.com.ua/2026/04/14/lyutyj-morok-fp-1-yaki-dalekobijni-drony-vygotovlyayut-ukrayinski-zbroyari/> (registre : `armyinform-lyutyj-morok-fp1`) · <https://defence-blog.com/ukraine-morok-drone-strikes-russia-defense/>.

### D29 — Toloka (drone sous-marin)
- Clé : `toloka`. Catégorie : unmanned-underwater-vehicle (existe).
- Fiche modèle : `gpt/blocages/storm-dbs/platforms/subsurface/remus.toml`.
- Déjà en base, réutilisable si une source le confirme : tableur : 6/14 ; platforms/subsurface/remus, hugin (patrons).
- Première recherche infructueuse le 04/12/2026. Rechercher une publication plus récente donnant au moins dimensions, masse et vitesse. Sinon, ne rien créer et l'écrire dans le bilan.
- Points de départ (à ouvrir et vérifier) : <https://flank.bg/en/equipment/toloka> · <https://www.strategypage.com/htmw/htairw/2025120851350.aspx> · <https://researchcentre.army.gov.au/library/occasional-papers/drones-modern-warfare-lessons-learnt-war-ukraine>.

### B19 — Sept photos libres manquantes
- Plateformes : `pohjanmaa-class`, `hisar-a`, `korkut`, `hisar-class-opv`, `a18-m` ; radars 91N6AM et 76T6.
- Donner pour chacune l'adresse du fichier Commons, l'auteur et la licence. Licences admises : domaine public, CC0, CC BY, CC BY-SA, « Attribution », OGL, Licence Ouverte. Jamais NC ni ND, ni image générée. Ne pas télécharger : Claude intégrera.

## Compte rendu
Écris `gpt/blocages/bilan-lot4.md` selon le modèle de `CONSIGNES-COMMUNES.md`, puis pousse la branche.
