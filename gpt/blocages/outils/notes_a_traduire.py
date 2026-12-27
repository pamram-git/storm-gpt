#!/usr/bin/env python3
"""Squelette de traduction (i18n/en/notes.toml) des notes d'une fiche.
Usage : python3 gpt/blocages/outils/notes_a_traduire.py <fiche.toml> <dbs:domaine:clé>
Affiche chaque note française, son chemin et son empreinte FNV-1a 64 bits ; remplacer « TODO » par l'anglais."""
import sys, tomllib

def fnv(s):
    h = 0xcbf29ce484222325
    for b in s.encode():
        h = ((h ^ b) * 0x100000001b3) & (2**64 - 1)
    return f"{h:016x}"

def walk(node, path, out):
    fields = {}
    for k in ("note", "why"):
        if isinstance(node.get(k), str) and path and not path.startswith("image"):
            print(f"# {path} {k}: {node[k]}")
            fields[k] = fnv(node[k])
    if fields:
        out.append((path, fields))
    for k, v in node.items():
        if isinstance(v, dict):
            walk(v, f"{path}.{k}" if path else k, out)
        elif isinstance(v, list):
            for n, i in enumerate(v):
                if isinstance(i, dict):
                    walk(i, f"{path + '.' if path else ''}{k}[{i.get('key', n)}]", out)

out = []
walk(tomllib.load(open(sys.argv[1], "rb")), "", out)
print(f'\n["{sys.argv[2]}"]')
for path, f in out:
    body = ", ".join(f'{k} = "TODO", {k}_fr = "{h}"' for k, h in f.items())
    print(f'"{path}" = {{ {body} }}')
