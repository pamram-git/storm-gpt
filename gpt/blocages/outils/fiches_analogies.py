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
