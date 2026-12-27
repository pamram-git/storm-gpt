# STORM — blocages : compléter et corriger toutes les fiches (lots 1 à 4)

STORM est un jeu de stratégie militaire solo. Ce travail complète des fiches encyclopédiques à partir de sources publiques.

Dépôt `pamram-git/storm-gpt`. Pars de la dernière branche livrée (`gpt/blocages-lot4`) et livre sur `gpt/blocages-complement`. Relis `gpt/blocages/CONSIGNES-COMMUNES.md` : les mêmes règles s'appliquent. Ne touche ni à `crates/`, ni à `data/`, ni à `docs/` : ces parties sont relues et intégrées de notre côté.

## Constat
Les valeurs saisies aux lots 1 et 2 semblent justes, mais ces fiches sont trop vides pour servir : il manque **240 champs ou liens** sur 16 fiches. Aucune n'a de capteur, d'arme ni de radio. Une unité ainsi décrite ne peut ni se déplacer correctement, ni voir, ni agir.

« Partiel » n'est acceptable que pour une valeur réellement introuvable. Beaucoup figurent dans les tableaux des pages déjà ouvertes.

## Méthode
1. Enregistre les deux outils donnés en fin de prompt dans `gpt/blocages/outils/`, puis lance-les. `fiches_manques.py` compare chaque fiche à sa fiche modèle ; `fiches_analogies.py` signale les valeurs de classe E qui diffèrent du matériel cité.
2. Complète chaque manque, dans cet ordre de préférence :
   - valeur publiée pour la version exacte : classe P ;
   - valeur publiée pour la famille, quand rien n'indique que la version diffère : classe P aussi, avec une `note` qui le précise (exemple : la cellule du H145M ou du NH90) ;
   - sinon, analogie : classe E, avec `like` et `why`. La valeur est alors **exactement celle du matériel comparable**, réellement proche (même rôle, même génération) ;
   - sinon, champ absent, avec les pages consultées dans le bilan.

   **Aucune valeur inventée.** N'écris jamais un chiffre arrondi, « d'équilibrage » ou volontairement différent du matériel réel : la base ne contient que des faits publiés, des calculs et des analogies fidèles. Si tu préfères ne pas relever une caractéristique publiée, laisse le champ absent et inscris-le dans une liste « à fournir par P », avec l'adresse de la page. P la complétera lui-même.
3. Liens `[[engine]]`, `[[sensor]]`, `[[weapon]]`, `[[store]]`, `[[comm]]` : réemploie les clés existantes de la base. Si le composant n'y est pas, crée sa fiche avec sa source. Un équipement cité par la page suffit pour créer le lien, même sans ses performances détaillées.
4. Radio non publiée : `dbs:comm:vuhf-average` pour un aéronef, plus `dbs:comm:hf-average` pour un navire et `dbs:comm:cnr-average` pour une équipe au sol. Reprends le `model` et la note de la fiche modèle.
5. Navires : liste les bâtiments en service (`[[ship]]`), avec leur source.

Termine par les deux mêmes outils. `fiches_analogies.py` doit afficher « Écarts : 0 » sur toutes les fiches ajoutées aux lots 1 à 4. Tout manque restant doit être expliqué dans le bilan.

## Corrections relevées à la relecture
**Lot 1**
1. `tiger-uht` : remplacer la hauteur calculée (4,31 m) par la valeur publiée pour l'UHT sur la page allemande déjà citée (5,20 m, à revérifier).
2. `sea-lynx-mk88a` : la source annonce un retrait prévu pour fin 2026, pas accompli. Retirer `[retired]`, écrire « retrait prévu » dans les deux langues et mettre `nations = ["DE"]`. Les scénarios se passent en 2026.
3. `nh90-sea-tiger` et `sea-lynx-mk88a` : `chaff_load` et `flare_load` s'appuient sur `crew`, absent. Saisir `[crew]`, puis relancer le calcul.
4. `tornado-ecr` : ajouter la longueur, présente dans la même colonne de la source. Relier `dbs:munition:agm-88-harm`, avec sa source et une configuration `[[loadout]]` publiée : c'est l'intérêt principal de la fiche. Vérifier si l'Italie l'emploie encore.
5. `tornado-ids` : revérifier `mass_empty` et `ceiling`. Trancher les pays utilisateurs actuels.
6. `heron-tp` : masse maximale, charge utile et endurance sont publiées. Si deux pages se contredisent, retenir la mieux sourcée et citer l'autre dans `note`. Vérifier l'Inde parmi les utilisateurs.
7. `tarantul-iii` : la source ne dit pas que 549 t est le déplacement à pleine charge. Vérifier aussi la désignation (1241.1 ou 1241.1M).
8. `parchim-ii` : « escorte côtière » n'est pas dans la source.

**Lot 2**

9. Hélicoptères : le diamètre du rotor se saisit dans `rotor_diameter`, pas dans `span`. Corriger `nh90-sea-lion` et vérifier les autres.
10. `h145m-lkh` et `h145m-luh-sof` : reprendre les valeurs de famille déjà sourcées dans `h145m.toml`, avec une `note`.
11. `ch-53g` : la variante G est retenue. La masse, la vitesse, le moteur et la capacité figurent dans le tableau de la page de famille.
12. `hero-120` et `harop` : relever les caractéristiques générales que publient le constructeur ou l'encyclopédie (masse, envergure, endurance, distance, vitesse de croisière). Les valeurs du dossier `donnees-p/` donnent les pages. Si tu préfères ne pas traiter ces deux fiches, dis-le simplement dans le bilan : elles seront retirées de la base.

**Lot 3**

13. Retirer toutes les valeurs de classe E différentes de celles du matériel cité dans `like` : munitions `9m111`, `9m113`, `spike-firefly` et `spike-nlos` ; plateformes `project-677` et `grachonok`. Les remplacer selon la méthode ci-dessus, ou les laisser absentes et les inscrire dans la liste « à fournir par P ».
14. Retirer des notes les formules « équivalence de jeu », « valeur d'équilibrage » et « volontairement distincte ».
15. `bora`, `grachonok` et `project-677` : relier l'armement et les capteurs que la page de la classe attribue au bâtiment. Retirer les liens notés « équipement réel non attesté » si aucune source ne les confirme. Ajouter les bâtiments en service.
16. `fagot-team`, `konkurs-team` : vérifier les pays utilisateurs actuels (Grèce, Roumanie, Bulgarie, Slovaquie étaient visés) et ne garder que ceux qu'une source confirme.
17. `spike-nlos` (munition et lanceur) : mettre `nations = ["GR"]`, puisque la source établit l'acquisition grecque.
18. `global-6000-pegasus` : mettre `nations = ["DE"]`. Garder dans la description que l'appareil n'est pas encore livré.
19. `carl-gustaf-team`, `at4-team` : ajouter `in_service`. Pour toutes les équipes, retirer `rangefinder` s'il n'est pas sourcé.

**Lot 4**

20. Même correction qu'au point 13 pour les munitions `m72`, `milan` et `rgw-90`, et pour les plateformes `luna-ng`, `project-949a` et `buyan` (effectif : une valeur publiée, ou la fourchette citée dans `note`).
21. `project-949a` : la dotation de 4 missiles P-700 n'est pas celle de la classe. Saisir le nombre publié par la page déjà citée. Même contrôle pour les torpilles et pour `project-677`.
22. `m72-team`, `milan-team`, `rgw-90-team` : l'année de service doit être celle du pays, ou rester absente. Pays visés au départ : Finlande (M72), Grèce et Turquie (MILAN), Belgique (RGW 90). Ne garder que ceux qu'une source confirme.
23. `luna-ng` : mettre `nations = ["DE"]`. Garder dans la description que l'appareil est en essais.
24. `buyan` et `project-949a` : ajouter les bâtiments en service. Retirer les liens notés « équipement réel non attesté » si aucune source ne les confirme.
25. Katran, Morok, Toloka et photos manquantes : rien à refaire.

## Contrôles et bilan
`sh gpt/blocages/outils/controle.sh --calcul`, traduction des notes, puis `sh gpt/blocages/outils/controle.sh` : aucune erreur attendue. Pas de compilation du moteur ni de banc.

Écris `gpt/blocages/bilan-complement.md` : pour chaque fiche, les manques avant et après, les valeurs de classe E, et chaque champ laissé vide avec les pages consultées. Termine par la liste « à fournir par P » : fiche, champ, unité, adresse de la page.

## Outils
`fiches_manques.py` :
```python
#!/usr/bin/env python3
"""Compare chaque fiche des lots « blocages » à sa fiche modèle et liste ce qui manque.
Usage : python3 gpt/blocages/outils/fiches_manques.py [clé…]   (depuis la racine de storm-gpt)"""
import os, sys, tomllib
R = "gpt/blocages/storm-dbs/"
M = {
 "air/tornado-ids": "air/f-4e-2020", "air/tornado-ecr": "air/f-4e-2020", "air/tiger-uht": "air/tigre-had",
 "air/nh90-sea-tiger": "air/nh90-caiman-marine", "air/sea-lynx-mk88a": "air/wildcat-hma2", "air/heron-tp": "air/mq-9b",
 "surface/parchim-ii": "surface/pauk-class", "surface/tarantul-iii": "surface/tarantul", "surface/nanuchka-iii": "surface/karakurt",
 "air/nh90-sea-lion": "air/nh90-tth", "air/h145m-lkh": "air/h145m", "air/h145m-luh-sof": "air/h145m", "air/ch-53g": "air/ch-47f",
 "air/kzo": "air/rq-7-shadow", "surface/grisha-v": "surface/pauk-class", "surface/raptor": "surface/cb90",
 "ground/fagot-team": "ground/tow-team", "ground/konkurs-team": "ground/tow-team", "ground/carl-gustaf-team": "ground/panzerfaust-3-team",
 "ground/at4-team": "ground/panzerfaust-3-team", "surface/bora": "surface/karakurt", "surface/grachonok": "surface/project-22160",
 "subsurface/project-677": "subsurface/project-636-3", "ground/spike-nlos": "ground/fennek-mrat", "air/global-6000-pegasus": "air/s-102b-korpen",
 "ground/m72-team": "ground/panzerfaust-3-team", "ground/rgw-90-team": "ground/panzerfaust-3-team", "ground/milan-team": "ground/spike-lr-team",
 "air/luna-ng": "air/vector-qs", "surface/buyan": "surface/buyan-m", "subsurface/project-949a": "subsurface/project-885m",
}
SKIP = {"image", "description", "official", "nato", "nations", "derived_from", "loadout", "store_group", "ir_suppressor", "rotor_layout"}
want, total = set(sys.argv[1:]), 0
for f, m in M.items():
    p = R + "platforms/" + f + ".toml"
    if want and f.split("/")[1] not in want: continue
    if not os.path.exists(p):
        print(f"{f} : fiche absente"); continue
    a, b = (tomllib.load(open(x, "rb")) for x in (p, R + "platforms/" + m + ".toml"))
    miss = [k for k, v in b.items() if k not in a and k not in SKIP and not (isinstance(v, dict) and v.get("class") == "C")]
    if not a.get("nations"): miss.append("nations")
    total += len(miss)
    print(f"{f} (modèle {m}) : {len(miss)} manque(s)" + (" : " + ", ".join(miss) if miss else ""))
print("Total :", total)
```

`fiches_analogies.py` :
```python
#!/usr/bin/env python3
"""Signale les valeurs de classe E différentes de celles du matériel cité dans `like`.
Usage : python3 gpt/blocages/outils/fiches_analogies.py <fiche.toml…>   (depuis la racine de storm-gpt)"""
import os, sys, tomllib
R = "gpt/blocages/storm-dbs/"
D = {"aircraft": "platforms/air", "ground": "platforms/ground", "surface": "platforms/surface", "subsurface": "platforms/subsurface",
     "munition": "munitions", "engine": "engines", "sensor": "sensors", "weapon": "weapons"}
bad = 0
for p in sys.argv[1:]:
    a = tomllib.load(open(p, "rb"))
    for k, v in a.items():
        if not (isinstance(v, dict) and v.get("class") == "E" and "like" in v): continue
        _, t, n = v["like"].split(":")
        f = f"{R}{D[t]}/{n}.toml"
        r = tomllib.load(open(f, "rb")).get(k) if os.path.exists(f) else None
        ref = r.get("value") if isinstance(r, dict) else None
        if ref != v["value"]:
            bad += 1
            print(f"{os.path.basename(p)} : {k} = {v['value']} ({n} : {ref})")
print("Écarts :", bad)
```
