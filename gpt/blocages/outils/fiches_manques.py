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
