#!/usr/bin/env python3
"""STORM — conversion des photos choisies des plateformes (lot P10.107).

Pour chaque choix `clé=n` (n : rang du candidat dans la liste), prend l'image téléchargée par
storm-images-telecharger.ps1, la recadre en 16:9 au centre, la réduit à 480 × 270 et l'écrit en
WebP (qualité 72) dans storm-dbs/images/<domaine>/<clé>.webp, puis écrit le bloc [image] (titre,
auteur, licence, page d'origine) du fichier de la plateforme.

Usage : storm-images-convertir.py <storm-dbs> <candidats.json> <dossier images-candidats> dbs:aircraft:ka-29=1 ...
"""
import json, os, re, sys
# tomllib (Python 3.11+) only checks the rewritten file; older Pythons (3.9 of Visual Studio) skip it.
try:
    import tomllib
except ModuleNotFoundError:
    tomllib = None
from PIL import Image

FOLDER = {'aircraft': 'air', 'surface': 'surface', 'subsurface': 'subsurface', 'ground': 'ground', 'facility': 'facility', 'satellite': 'space'}

def q(s):
    return '"' + str(s).replace('\\', '\\\\').replace('"', '\\"') + '"'

def clean(a):
    a = re.sub(r'\s+', ' ', a or '').strip()
    return (a[:117] + '…') if len(a) > 118 else (a or 'inconnu')

def main():
    dbs, liste, dossier = sys.argv[1:4]
    items = json.load(open(liste, encoding='utf-8'))
    for arg in sys.argv[4:]:
        key, n = arg.rsplit('=', 1)
        c = next(i for i in items if i['key'] == key and i['n'] == int(n))
        lic = c['license'] or ''
        # Licences free for any use with the author credited; the French Licence Ouverte (Etalab), accepted
        # by P on 17/12/2026; the UK Open Government Licence (OGL)
        # accepted by P on 04/12/2026 and confirmed on 12/12/2026 (as `dbs-check`).
        if 'NC' in lic or 'ND' in lic or not re.search(r'public domain|^PD|CC0|CC BY|^Attribution|^OGL|^Licence Ouverte|Etalab', lic, re.I):
            sys.exit(f'{key}: licence {lic!r} refusée')
        _, dom, name = key.split(':')
        folder = FOLDER[dom]
        im = Image.open(os.path.join(dossier, c['file'])).convert('RGB')
        w, h = im.size
        tw = min(w, int(h * 16 / 9)); th = int(tw * 9 / 16)
        im = im.crop(((w - tw) // 2, (h - th) // 2, (w - tw) // 2 + tw, (h - th) // 2 + th)).resize((480, 270), Image.LANCZOS)
        rel = f'images/{folder}/{name}.webp'
        os.makedirs(os.path.join(dbs, 'images', folder), exist_ok=True)
        im.save(os.path.join(dbs, rel), 'WEBP', quality=72, method=6)
        block = (f'[image]\nfile = {q(rel)}\ntitle = {q(c["title"].replace("File:", ""))}\nauthor = {q(clean(c["author"]))}\n'
                 f'license = {q(lic)}\n' + (f'license_url = {q(c["licenseurl"])}\n' if c.get('licenseurl') else '') + f'page = {q(c["page"])}\n')
        if folder == 'facility':
            block += 'illustration = true\nnote = "photo d\'un exemple réel du type, à titre d\'illustration"\n'
        elif c.get('note'):
            block += f'illustration = true\nnote = {q(c["note"])}\n'
        fp = os.path.join(dbs, 'platforms', folder, name + '.toml')
        s = open(fp, encoding='utf-8').read()
        s = re.sub(r'\n\[image\]\n(?:(?!\n\[)[\s\S])*?(?=\n\[|\Z)', '', s).rstrip('\n') + '\n\n' + block
        if tomllib: tomllib.loads(s)
        open(fp, 'w', encoding='utf-8').write(s)
        print(key, os.path.getsize(os.path.join(dbs, rel)), 'octets', lic)

if __name__ == '__main__':
    main()
