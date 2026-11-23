"""Rewrite the old-base scenarios onto the storm-dbs keys (lot P10.39). Historical: since the switch
of lot P10.8 the rewritten scenarios are data/scenarios/*.toml and the old ones data/scenarios-dbs10/."""
import re, sys, pathlib
ROOT = pathlib.Path(__file__).resolve().parent.parent
SRC = ROOT / "data/scenarios-dbs10"
DST = ROOT / "data/scenarios-converted"
KEYS = {
 'aircraft:98':'aircraft:f-16c-block-52','aircraft:268':'aircraft:su-35s','aircraft:962':'aircraft:jas-39c',
 'aircraft:981':'aircraft:su-27sm','aircraft:722':'aircraft:su-30sm2','aircraft:664':'aircraft:orlan-10',
 'aircraft:593':'aircraft:f-35a','aircraft:566':'aircraft:su-34','aircraft:390':'aircraft:su-34',
 'aircraft:545':'aircraft:ea-37b','aircraft:466':'aircraft:eurofighter-typhoon','aircraft:419':'aircraft:mig-31bm',
 'aircraft:403':'aircraft:su-30sm','aircraft:371':'aircraft:a-50u','aircraft:320':'aircraft:e-3-sentry',
 'aircraft:232':'aircraft:f-a-18c',
 'submarine:37':'subsurface:project-636-3','submarine:117':'subsurface:project-877',
 'ship:625':'surface:iver-huitfeldt','ship:604':'surface:arleigh-burke-iia','ship:391':'surface:arleigh-burke-iia',
 'ship:528':'surface:sachsen-f124','ship:509':'surface:visby','ship:399':'surface:karakurt','ship:26':'surface:steregushchiy',
 'ground:203':'ground:bmp-3k','ground:100':'ground:t-72b3','ground:201':'ground:bmp-3',
 'facility:288':'ground:buk-m1-2','facility:235':'ground:9s18m1','facility:133':'ground:snar-10m1',
 'formation:3':'formation:pl-leopard-2pl-company','formation:1004':'formation:ru-bmp-3-company',
 'formation:262':'formation:pl-rosomak-company',
}
# Old-base loadout names have no meaning in storm-dbs: replaced by an explicit `stores` list.
LOADOUTS = {
 'Kh-31A, ASM]': 'stores = [{ weapon = "dbs:munition:kh-31a", count = 2 }]',
 'Kh-35U Star]': 'stores = [{ weapon = "dbs:munition:kh-35u", count = 2 }]',
 'Max Intercept': 'stores = [{ weapon = "dbs:munition:meteor", count = 2 }, { weapon = "dbs:munition:iris-t", count = 2 }]',
 'R-37M], AA-12': 'stores = [{ weapon = "dbs:munition:r-37m", count = 4 }, { weapon = "dbs:munition:r-77-1", count = 2 }]',
}
# Loads given by the scenario where storm-dbs publishes no default number (compatible stores only).
AAM = '[{ weapon = "dbs:munition:r-77-1", count = 4 }, { weapon = "dbs:munition:r-73", count = 2 }]'
DEFAULT_STORES = {
 'aircraft:su-35s': AAM, 'aircraft:su-27sm': AAM, 'aircraft:su-30sm': AAM, 'aircraft:su-30sm2': AAM,
 'aircraft:su-34': '[{ weapon = "dbs:munition:kh-31a", count = 2 }]',
 # 96 cells of the Mk 41 VLS: 64 SM-2, 8 cells of 4 ESSM, 24 Tomahawk.
 'surface:arleigh-burke-iia': '[{ weapon = "dbs:munition:sm-2-block-3a", count = 64 }, { weapon = "dbs:munition:essm", count = 32 }, { weapon = "dbs:munition:tomahawk-block-4", count = 24 }]',
}
def add_defaults(text):
    parts = re.split(r'(?m)^(?=\[\[)', text)
    out = []
    for b in parts:
        m = re.search(r'^platform = "dbs:([a-z]+:[a-z0-9-]+)"', b, re.M)
        if b.startswith('[[unit]]') and m and m.group(1) in DEFAULT_STORES and not re.search(r'^stores = ', b, re.M):
            body = b.rstrip('\n')
            tail = b[len(body):]
            # Keep trailing comment lines (section headers) after the inserted line.
            lines = body.split('\n')
            k = len(lines)
            while k > 0 and (lines[k-1].startswith('#') or lines[k-1].strip() == ''): k -= 1
            lines.insert(k, 'stores = ' + DEFAULT_STORES[m.group(1)])
            b = '\n'.join(lines) + tail
        out.append(b)
    return ''.join(out)

def convert(text):
    def key(m):
        k = m.group(1)
        if k not in KEYS: sys.exit(f'unmapped key dbs:{k}')
        return '"dbs:' + KEYS[k] + '"'
    text = re.sub(r'"dbs:([a-z]+:\d+)"', key, text)
    text = re.sub(r'formation = "MBT Company /3"\nnation = "RU"', 'formation = "dbs:formation:ru-t-72b3-company"', text)
    def lo(m):
        if m.group(1) not in LOADOUTS: sys.exit(f'unmapped loadout {m.group(1)}')
        return LOADOUTS[m.group(1)]
    text = re.sub(r'^loadout = "([^"]*)"', lo, text, flags=re.M)
    assert 'MBT Company' not in text
    return add_defaults(text)
for name in ['crepuscule-baltique','ia-kaliningrad','raid-baltique','reseaux-baltique','suwalki-bataillon']:
    t = (SRC/f'{name}.toml').read_text()
    head = f'# Version base reconstruite (storm-dbs) de scenarios/{name}.toml, générée par tools/scen_convert.py : mêmes positions et ordres, clés storm-dbs.\n'
    (DST/f'{name}-dbs.toml').write_text(head + convert(t))
    print('ok', name)
