"""Generator of the scenario « Tempête sur la Baltique » (IA contre IA, ~1 000 unités par camp)."""
import math, os, sys
from land import is_land

OUT = sys.argv[1] if len(sys.argv) > 1 else os.path.join(os.path.dirname(__file__), '..', '..', 'data', 'scenarios', 'tempete-baltique.toml')
L = []          # output lines
names = set()
SIDE = {}
problems = []
count = {'blue': 0, 'red': 0}

def q(s): return '"' + s.replace('"', '\\"') + '"'

def fit(lat, lon, want_land, label):
    """Nudge a point onto land or sea (spiral search, 2 km steps)."""
    if is_land(lat, lon) == want_land: return lat, lon
    for r in range(1, 40):
        for k in range(16):
            a = 2 * math.pi * k / 16
            la = lat + r * 0.018 * math.cos(a); lo = lon + r * 0.018 * math.sin(a) / math.cos(math.radians(lat))
            if is_land(la, lo) == want_land: return round(la, 4), round(lo, 4)
    problems.append(label); return lat, lon

def emit(block, d):
    L.append(f'[[{block}]]')
    for k, v in d.items():
        if v is None: continue
        if isinstance(v, str): L.append(f'{k} = {q(v)}')
        elif isinstance(v, bool): L.append(f'{k} = {"true" if v else "false"}')
        elif isinstance(v, (list, tuple)): L.append(f'{k} = {fmt(v)}')
        elif isinstance(v, dict): L.append(f'{k} = {{ ' + ', '.join(f'{a} = {fmt(b)}' for a, b in v.items()) + ' }')
        else: L.append(f'{k} = {v}')
    L.append('')

def fmt(v):
    if isinstance(v, str): return q(v)
    if isinstance(v, (list, tuple)): return '[' + ', '.join(fmt(x) for x in v) + ']'
    if isinstance(v, dict): return '{ ' + ', '.join(f'{a} = {fmt(b)}' for a, b in v.items()) + ' }'
    return str(v)

def comment(t): L.append(f'# {t}'); L.append('')

def unit(name, plat, side, n=1, lat=None, lon=None, dom='ground', **kw):
    assert name not in names, name
    names.add(name); SIDE[name]=side
    if lat is not None and kw.get('base') is None and kw.get('ship') is None:
        lat, lon = fit(lat, lon, dom == 'ground', name)
    d = dict(name=name, platform=plat, side=side)
    if n > 1: d['count'] = n
    if lat is not None and kw.get('base') is None and kw.get('ship') is None: d['lat'] = round(lat, 4); d['lon'] = round(lon, 4)
    d.update(kw)
    emit('unit', d); count[side] += n
    return name

def grp(name, plat, side, n, lat, lon, per=4, spread_km=6, dom='ground', **kw):
    """n units in several sub-groups of `per`, laid out on a small grid around (lat, lon)."""
    k = math.ceil(n / per); cols = math.ceil(math.sqrt(k)); out = []
    for i in range(k):
        m = min(per, n - i * per)
        r, c = divmod(i, cols)
        la = lat + (r - (cols - 1) / 2) * spread_km / 111
        lo = lon + (c - (cols - 1) / 2) * spread_km / (111 * math.cos(math.radians(lat)))
        nm = name if k == 1 else f'{name} {chr(65 + i)}'
        out.append(unit(nm, plat, side, m, la, lo, dom, **kw))
    return out

FORM_SIZE = {}
def formation(name, key, side, lat, lon, heading, **kw):
    assert name not in names, name
    names.add(name); SIDE[name]=side
    lat, lon = fit(lat, lon, True, name)
    emit('formation', dict(name=name, formation=f'dbs:formation:{key}', side=side, lat=round(lat, 4), lon=round(lon, 4), heading=heading, **kw))
    FORM_SIZE.setdefault(key, []).append(side)
    return name

def line(prefix, key, side, n, lat0, lon0, lat1, lon1, heading, start=1, **kw):
    """n formations evenly spaced on a segment."""
    out = []
    for i in range(n):
        t = i / max(1, n - 1)
        out.append(formation(f'{start + i}{"re" if start + i == 1 else "e"} {prefix}', key, side, lat0 + t * (lat1 - lat0), lon0 + t * (lon1 - lon0), heading, **kw))
    return out

# ================================================================================================
L += [
'# STORM — « Tempête sur la Baltique » : scénario dynamique IA contre IA, environ 1 000 unités par camp,',
'# sur les quatre milieux (air, terre, surface, sous-marin) et l espace. Demandé par P le 27/11/2026 pour',
'# voir et tester le plus grand nombre possible de cas de figure : combat aérien, suppression des défenses,',
'# frappes planifiées, missiles de croisière et balistiques, défense aérienne en couches, combat blindé,',
'# artillerie et contre-batterie, infanterie antichar et sol-air, drones (reconnaissance, rôdeurs, à usage',
'# unique), lutte antinavire et anti-sous-marine, sous-marins, mines et chasse aux mines, missiles côtiers,',
'# porte-aéronefs, ravitaillement des bases par avion, bases attaquables, postes de commandement, réseaux,',
'# guerre électronique, front météo, nuit puis jour, satellites (P11).',
'# Les deux camps sont commandés par l IA. À suivre en mode Ares (Ctrl+Maj+A), à cadence élevée.',
'# Fichier produit par un générateur (positions contrôlées terre/mer sur le trait de côte de l application) ;',
'# les commentaires sont perdus si l éditeur le réenregistre.',
'',
'[scenario]',
'name = "Tempête sur la Baltique — IA contre IA, 2 × 1 000 unités"',
'description = "Test dynamique sur tous les milieux : la Russie (IA, agressive) attaque depuis Kaliningrad et la Biélorussie pour fermer le couloir de Suwałki et interdire la Baltique ; l OTAN (IA, méthodique) tient le couloir, frappe les défenses de Kaliningrad et dispute la mer. Environ 1 000 unités par camp, nuit puis jour, front météo, satellites."',
'start = "2027-10-14T02:30:00Z"',
'seed = 20271014',
'',
'# Fin : première condition atteinte.',
'[end]',
'hours = 24',
'score_margin = 60',
'attrition_pct = 60',
'',
'[weather]',
'wind_from = 230',
'wind_kt = 12',
'cloud_cover = 0.5',
'cloud_base_m = 1500',
'cloud_top_m = 4000',
'visibility_km = 20',
'temperature_c = 9',
'',
'# Front pluvieux venant de l ouest à 20 nœuds : il atteint la côte polonaise vers T+5 h, puis la zone des combats.',
'[[weather.zone]]',
'name = "Front de pluie"',
'polygon = [[53.0, 13.0], [60.0, 13.0], [60.0, 15.5], [53.0, 15.5]]',
'drift_to = 75',
'drift_kt = 20',
'[[weather.zone.step]]',
'at_min = 0',
'wind_from = 240',
'wind_kt = 25',
'cloud_cover = 1.0',
'cloud_base_m = 500',
'cloud_top_m = 7000',
'precip = "rain"',
'precip_mm_h = 4',
'visibility_km = 4',
'temperature_c = 8',
'[[weather.zone.step]]',
'at_min = 600',
'wind_kt = 30',
'visibility_km = 3',
'',
'# Espace (P11) : satellites des deux camps (OTAN et UE ; Russie et Biélorussie), passages calculés autour du théâtre.',
'[space]',
'# Brouillage GNSS de fond de Kaliningrad (P11.5) : 150 km au sol, 400 km en vol, sans leurrage.',
'gnss_kaliningrad = true',
'area = [54.8, 21.5]',
'',
]

# ------------------------------------------------------------------------------------------------
comment('--- Bases aériennes (stocks : réarmement et ravitaillement par avion) ---')
BASES = [
 # red
 ('Chkalovsk', 54.766, 20.397, 40, [('r-77-1', 120), ('r-73', 80), ('kh-31p', 40), ('kh-31a', 30), ('kh-29l', 40), ('kab-500l', 60)]),
 ('Donskoye', 54.940, 19.968, 30, [('r-77-1', 40), ('kh-35u', 24), ('kh-31a', 16)]),
 ('Tcherniakhovsk', 54.601, 21.789, 53, [('r-77-1', 60), ('r-73', 40), ('kh-29l', 30), ('s-8kom', 400), ('9m120-ataka', 64)]),
 ('Lida', 53.877, 25.374, 140, [('r-77-1', 100), ('r-73', 60), ('kh-31p', 30), ('kab-500l', 60), ('fab-500-umpk', 80)]),
 ('Baranovichi', 53.100, 26.030, 190, [('r-77-1', 60), ('r-37m', 24), ('kh-59mk2', 16), ('fab-500-umpk', 60)]),
 ('Pskov', 57.784, 28.395, 50, [('kh-22', 24), ('kh-101', 24), ('r-77-1', 40)]),
 # blue
 ('Malbork', 54.027, 19.134, 18, [('aim-120c', 120), ('aim-9m', 60), ('agm-88-harm', 40), ('gbu-38', 80), ('gbu-31', 40)]),
 ('Łask', 51.552, 19.179, 190, [('aim-120c', 200), ('aim-9m', 80), ('jassm-er', 40), ('gbu-38', 120), ('gbu-39', 80), ('agm-88-harm', 40)]),
 ('Mińsk Mazowiecki', 52.195, 21.656, 185, [('aim-120c', 60), ('aim-9m', 40), ('agm-114r', 120)]),
 ('Šiauliai', 55.894, 23.395, 135, [('aim-120c', 100), ('meteor', 40), ('iris-t', 40), ('gbu-39', 60), ('storm-shadow', 16)]),
 ('Lielvārde', 56.776, 24.854, 30, [('aim-120c', 40), ('agm-114r', 80), ('hydra-70-m151', 400)]),
 ('Ämari', 59.260, 24.208, 20, [('aim-120c', 60), ('meteor', 30), ('iris-t', 30)]),
 ('Ronneby', 56.266, 15.265, 58, [('aim-120c', 60), ('meteor', 30), ('iris-t', 30), ('rbs-15-mk3', 16), ('gbu-39', 40)]),
]
for n, la, lo, el, st in BASES:
    L += ['[[base]]', f'name = {q(n)}', f'lat = {la}', f'lon = {lo}', f'elevation_m = {el}',
          'stock = [' + ', '.join(f'{{ weapon = "dbs:munition:{w}", count = {c} }}' for w, c in st) + ']', '']

comment('--- Routes de patrouille ---')
ROUTES = [('Orbite A-50', [[54.85, 20.5], [55.0, 21.4]]), ('Orbite A-50 Biélorussie', [[53.6, 26.0], [53.9, 26.8]]),
          ('Orbite AWACS sud', [[53.9, 19.4], [54.0, 20.6]]), ('Orbite AWACS nord', [[56.2, 22.5], [56.4, 23.8]]),
          ('Orbite P-8', [[55.9, 18.2], [56.4, 19.4]]), ('Orbite Il-38', [[55.4, 18.9], [55.7, 19.9]]),
          ('Barrière Gotland', [[56.6, 19.6], [57.2, 20.2]]), ('Patrouille Kaliningrad', [[54.4, 20.0], [54.4, 22.2]])]
for n, pts in ROUTES:
    L += ['[[route]]', f'name = {q(n)}', f'points = {fmt(pts)}', '']

# ================================================================================================
comment('================================ ROUGE : Russie et Biélorussie (IA) ================================')
R = 'red'
comment('Postes de commandement, installations des bases (attaquables, cibles planifiées du bleu)')
unit('PC Flotte de la Baltique', 'dbs:facility:command-bunker', R, 1, 54.705, 20.505)
unit('PC Grodno', 'dbs:facility:command-bunker', R, 1, 53.69, 23.86)
for b, la, lo in [('Chkalovsk', 54.766, 20.397), ('Tcherniakhovsk', 54.601, 21.789), ('Lida', 53.877, 25.374)]:
    unit(f'Piste {b}', 'dbs:facility:runway', R, 1, la, lo)
    unit(f'Abris {b}', 'dbs:facility:aircraft-shelter', R, 8, la + 0.006, lo + 0.01)
    unit(f'Cuve {b}', 'dbs:facility:fuel-tank', R, 2, la - 0.005, lo + 0.012)
    unit(f'Dépôt {b}', 'dbs:facility:warehouse', R, 2, la - 0.006, lo - 0.01)
unit('Hangars Chkalovsk', 'dbs:facility:hangar', R, 2, 54.771, 20.41)
unit('Casernes Goussev', 'dbs:facility:barracks', R, 3, 54.59, 22.20)
unit('Usine Kaliningrad', 'dbs:facility:industrial-building', R, 2, 54.69, 20.55)

comment('Groupe Est (Kaliningrad) : percée vers le couloir de Suwałki')
G = []
G += line('cie T-90M', 'ru-t-90m-company', R, 4, 54.62, 22.05, 54.52, 22.55, 140)
G += line('cie T-72B3', 'ru-t-72b3-company', R, 5, 54.66, 21.80, 54.50, 22.35, 140)
G += line('cie T-80BVM', 'ru-t-80bvm-company', R, 3, 54.70, 21.95, 54.62, 22.45, 140)
G += line('cie BMP-3', 'ru-bmp-3-company', R, 5, 54.58, 21.85, 54.48, 22.40, 140)
G += line('cie BMP-2', 'ru-bmp-2-company', R, 4, 54.72, 21.70, 54.68, 22.25, 140)
G += line('cie BTR-82A', 'ru-btr-82a-company', R, 4, 54.54, 21.60, 54.48, 22.10, 140)
comment('Groupe Sud (Kaliningrad) : fixation face à la Pologne (Olsztyn, Elbląg)')
G += line('cie T-72B3 Sud', 'ru-t-72b3-company', R, 3, 54.48, 20.40, 54.46, 21.20, 180, start=6)
G += line('cie BMP-2 Sud', 'ru-bmp-2-company', R, 3, 54.52, 20.30, 54.50, 21.10, 180, start=5)
G += line('cie BTR-82A Sud', 'ru-btr-82a-company', R, 2, 54.55, 20.60, 54.55, 21.30, 180, start=5)
comment('Groupe Biélorussie (Grodno) : attaque du couloir par le sud-est')
G += line('cie T-72B3 Grodno', 'ru-t-72b3-company', R, 4, 53.80, 23.95, 53.60, 24.10, 300, start=9)
G += line('cie T-80BVM Grodno', 'ru-t-80bvm-company', R, 2, 53.75, 24.20, 53.65, 24.30, 300, start=4)
G += line('cie BMP-3 Grodno', 'ru-bmp-3-company', R, 3, 53.85, 24.10, 53.70, 24.25, 300, start=6)
G += line('cie BMP-2 Grodno', 'ru-bmp-2-company', R, 3, 53.62, 23.95, 53.55, 24.20, 300, start=8)
G += line('cie BTR-82A Grodno', 'ru-btr-82a-company', R, 3, 53.90, 24.00, 53.88, 24.40, 300, start=7)
comment('Deuxième échelon (Biélorussie, départ à T+3 h)')
G += line('cie T-90M 2e échelon', 'ru-t-90m-company', R, 2, 53.95, 24.90, 53.85, 25.00, 290, start=5, delay_min=180, goto=[54.05, 23.6])
G += line('cie BMP-3 2e échelon', 'ru-bmp-3-company', R, 2, 53.90, 25.05, 53.80, 25.15, 290, start=9, delay_min=180, goto=[54.0, 23.7])

comment('Artillerie, frappes à longue portée, contre-batterie')
line('bie 2S19M2', 'ru-2s19m2-battery', R, 4, 54.66, 21.55, 54.60, 21.95, 140)
line('bie 2S19M2 Grodno', 'ru-2s19m2-battery', R, 2, 53.78, 24.35, 53.70, 24.45, 300, start=5)
formation('Groupe Iskander Kaliningrad', 'ru-iskander-m-battery', R, 54.70, 20.90, 200)
formation('Groupe Iskander Biélorussie', 'ru-iskander-m-battery', R, 53.95, 25.60, 270)
unit('Zoopark SNAR', 'dbs:ground:snar-10m1', R, 2, 54.63, 21.70, emcon='radars')
unit('SNAR Grodno', 'dbs:ground:snar-10m1', R, 2, 53.74, 24.30, emcon='radars')
grp('Lancet', 'dbs:ground:lancet-launcher', R, 6, 54.60, 21.90, per=2)
grp('Geran', 'dbs:ground:geran-2-launcher', R, 4, 53.90, 25.40, per=2)

comment('Défense aérienne en couches')
formation('Division S-400 Kaliningrad', 'ru-s-400-battalion', R, 54.72, 20.60, 220)
formation('Division S-400 Biélorussie', 'ru-s-400-battalion', R, 53.70, 25.10, 270)
unit('S-300PS', 'dbs:ground:s-300ps-tel', R, 4, 54.86, 21.10)
unit('Tin Shield', 'dbs:ground:36d6', R, 1, 54.865, 21.13)
unit('Flap Lid', 'dbs:ground:5n63s', R, 1, 54.858, 21.12)
unit('Clam Shell', 'dbs:ground:76n6', R, 1, 54.862, 21.14)
unit('Kupol 1', 'dbs:ground:9s18m1', R, 1, 54.58, 21.98)
unit('Kupol 2', 'dbs:ground:9s18m1', R, 1, 53.76, 24.05)
for i in range(1, 7): unit(f'Buk {i}', 'dbs:ground:buk-m1-2', R, 1, 54.58 + 0.01 * (i % 3), 21.95 + 0.03 * i if i <= 3 else 21.95 + 0.03 * (i - 3) + 0.01)
for i in range(7, 11): unit(f'Buk {i}', 'dbs:ground:buk-m1-2', R, 1, 53.75 + 0.01 * (i % 2), 24.00 + 0.03 * (i - 6))
grp('Tor', 'dbs:ground:tor-m2', R, 16, 54.58, 22.10, per=2, spread_km=12)
grp('Tor Grodno', 'dbs:ground:tor-m2', R, 6, 53.72, 24.15, per=2, spread_km=10)
grp('Pantsir', 'dbs:ground:pantsir-s1', R, 12, 54.70, 20.70, per=2, spread_km=14)
grp('Pantsir Biélorussie', 'dbs:ground:pantsir-s1', R, 6, 53.80, 25.20, per=2, spread_km=12)
grp('Igla-S', 'dbs:ground:igla-s-team', R, 20, 54.56, 22.20, per=4, spread_km=10)
grp('Verba', 'dbs:ground:verba-team', R, 16, 53.72, 24.10, per=4, spread_km=10)
grp('Kornet', 'dbs:ground:kornet-team', R, 32, 54.52, 22.30, per=4, spread_km=12)
grp('Kornet Grodno', 'dbs:ground:kornet-team', R, 16, 53.68, 24.05, per=4, spread_km=10)

comment('Défense côtière')
unit('Bastion', 'dbs:ground:k-340p', R, 4, 54.90, 20.25)
unit('Bal', 'dbs:ground:bal-launcher', R, 4, 54.88, 20.05)

comment('Aviation')
unit('Mainstay', 'dbs:aircraft:a-50u', R, 1, base='Chkalovsk', alt_m=9000, patrol='Orbite A-50', roe='tenues')
unit('Mainstay Bie', 'dbs:aircraft:a-50u', R, 1, base='Baranovichi', alt_m=9000, patrol='Orbite A-50 Biélorussie', roe='tenues')
unit('Sokol', 'dbs:aircraft:su-35s', R, 12, base='Chkalovsk', alt_m=9000)
unit('Sokol Lida', 'dbs:aircraft:su-35s', R, 12, base='Lida', alt_m=9000)
unit('Flanker', 'dbs:aircraft:su-30sm', R, 10, base='Tcherniakhovsk', alt_m=8000)
unit('Flanker-H', 'dbs:aircraft:su-30sm2', R, 8, base='Donskoye', alt_m=8000)
unit('Flanker Bie', 'dbs:aircraft:su-30sm', R, 8, base='Baranovichi', alt_m=8000)
unit('Su-27SM', 'dbs:aircraft:su-27sm', R, 8, base='Lida', alt_m=9000)
unit('Foxhound', 'dbs:aircraft:mig-31bm', R, 6, base='Baranovichi', alt_m=12000)
unit('Fulcrum', 'dbs:aircraft:mig-29', R, 6, base='Baranovichi', alt_m=8000)
unit('Utka', 'dbs:aircraft:su-34', R, 16, base='Lida', alt_m=6000)
unit('Utka Kaliningrad', 'dbs:aircraft:su-34', R, 6, base='Chkalovsk', alt_m=6000)
unit('Fencer', 'dbs:aircraft:su-24m', R, 8, base='Chkalovsk', alt_m=5000)
unit('Grach', 'dbs:aircraft:su-25sm3', R, 12, base='Lida', alt_m=3000)
unit('Backfire', 'dbs:aircraft:tu-22m3', R, 6, base='Pskov', alt_m=10000)
unit('Bear', 'dbs:aircraft:tu-95ms', R, 4, base='Pskov', alt_m=10000)
unit('Blackjack', 'dbs:aircraft:tu-160', R, 2, base='Pskov', alt_m=11000)
unit('May', 'dbs:aircraft:il-38n', R, 2, base='Donskoye', alt_m=3000, patrol='Orbite Il-38')
unit('Candid', 'dbs:aircraft:il-76md', R, 4, base='Lida', alt_m=7000)
unit('Alligator', 'dbs:aircraft:ka-52', R, 12, base='Tcherniakhovsk', alt_m=150)
unit('Havoc', 'dbs:aircraft:mi-28n', R, 8, base='Lida', alt_m=150)
unit('Helix ASM', 'dbs:aircraft:ka-27pl', R, 4, base='Donskoye', alt_m=200)
unit('Helix B', 'dbs:aircraft:ka-29', R, 4, base='Donskoye', alt_m=200)
unit('Orlan', 'dbs:aircraft:orlan-10', R, 12, base='Tcherniakhovsk', alt_m=1500)
unit('Forpost', 'dbs:aircraft:forpost-r', R, 4, base='Lida', alt_m=4000)

comment('Flotte de la Baltique (sortie de Baltiysk) et flottille du golfe de Finlande')
unit('Admiral Essen', 'dbs:surface:admiral-grigorovich', R, 1, 55.20, 19.40, dom='sea', speed_kt=16)
unit('Admiral Makarov', 'dbs:surface:admiral-grigorovich', R, 1, 55.25, 19.55, dom='sea', speed_kt=16)
unit('Neustrashimy', 'dbs:surface:neustrashimy', R, 1, 55.10, 19.30, dom='sea', speed_kt=14)
unit('Yaroslav Mudry', 'dbs:surface:neustrashimy', R, 1, 55.15, 19.70, dom='sea', speed_kt=14)
for i, (la, lo) in enumerate([(54.95, 19.45), (55.00, 19.65), (55.05, 19.20), (55.30, 19.80)], 1):
    unit(f'Steregushchiy {i}', 'dbs:surface:steregushchiy', R, 1, la, lo, dom='sea', speed_kt=18)
for i, (la, lo) in enumerate([(54.85, 19.55), (54.90, 19.70), (59.95, 27.20), (59.90, 26.90)], 1):
    unit(f'Buyan-M {i}', 'dbs:surface:buyan-m', R, 1, la, lo, dom='sea')
for i, (la, lo) in enumerate([(54.88, 19.40), (55.40, 19.90), (59.92, 27.50), (60.00, 26.60)], 1):
    unit(f'Karakurt {i}', 'dbs:surface:karakurt', R, 1, la, lo, dom='sea')
for i, (la, lo) in enumerate([(55.45, 19.20), (59.85, 26.30)], 1):
    unit(f'Patrouilleur 22160 {i}', 'dbs:surface:project-22160', R, 1, la, lo, dom='sea')
for i, (la, lo) in enumerate([(54.80, 19.50), (54.82, 19.62), (54.84, 19.74)], 1):
    unit(f'Ropoucha {i}', 'dbs:surface:ropucha', R, 1, la, lo, dom='sea')
for i, (la, lo) in enumerate([(54.78, 19.35), (54.76, 19.45), (55.0, 19.0)], 1):
    unit(f'Alexandrit {i}', 'dbs:surface:alexandrit', R, 1, la, lo, dom='sea')
for i, (la, lo) in enumerate([(55.70, 18.90), (55.90, 19.60), (56.10, 18.70), (55.50, 18.40)], 1):
    unit(f'Varchavianka {i}', 'dbs:subsurface:project-636-3', R, 1, la, lo, dom='sea', depth_m=60, speed_kt=5)
for i, (la, lo) in enumerate([(55.30, 18.60), (59.70, 25.80)], 1):
    unit(f'Kilo {i}', 'dbs:subsurface:project-877', R, 1, la, lo, dom='sea', depth_m=50, speed_kt=4)

# ================================================================================================
comment('================================ BLEU : OTAN (IA) ================================')
B = 'blue'
comment('Postes de commandement, installations des bases (attaquables, cibles planifiées du rouge)')
unit('PC Corps multinational Nord-Est', 'dbs:facility:command-bunker', B, 1, 53.95, 21.90)
unit('PC Division lituanienne', 'dbs:facility:command-bunker', B, 1, 54.90, 23.90)
for b, la, lo in [('Malbork', 54.027, 19.134), ('Šiauliai', 55.894, 23.395), ('Łask', 51.552, 19.179)]:
    unit(f'Piste {b}', 'dbs:facility:runway', B, 1, la, lo)
    unit(f'Abris {b}', 'dbs:facility:aircraft-shelter', B, 8, la + 0.006, lo + 0.01)
    unit(f'Cuve {b}', 'dbs:facility:fuel-tank', B, 2, la - 0.005, lo + 0.012)
    unit(f'Dépôt {b}', 'dbs:facility:warehouse', B, 2, la - 0.006, lo - 0.01)
unit('Hangars Malbork', 'dbs:facility:hangar', B, 2, 54.032, 19.15)
unit('Casernes Orzysz', 'dbs:facility:barracks', B, 3, 53.81, 21.95)

comment('Couloir de Suwałki (Pologne, États-Unis, Allemagne)')
line('Kompania Leopard 2PL', 'pl-leopard-2pl-company', B, 4, 54.20, 22.55, 54.05, 23.10, 330)
line('Kompania Borsuk', 'pl-borsuk-company', B, 4, 54.15, 22.45, 53.98, 23.00, 330)
line('Kompania Rosomak', 'pl-rosomak-company', B, 4, 54.05, 22.60, 53.95, 23.25, 330)
line('Co M1A2', 'us-m1a2-sepv3-company', B, 4, 54.10, 22.70, 53.95, 23.30, 120)
line('Panzerkompanie 2A6', 'de-leopard-2a6-company', B, 3, 54.30, 22.95, 54.25, 23.30, 330)
grp('K2', 'dbs:ground:k2', B, 24, 53.95, 22.40, per=4, spread_km=8)
grp('Stryker', 'dbs:ground:stryker-m1126', B, 24, 54.00, 22.90, per=4, spread_km=8)
grp('Bradley', 'dbs:ground:m2a3-bradley', B, 16, 53.90, 23.10, per=4, spread_km=8)
grp('Puma', 'dbs:ground:puma', B, 12, 54.28, 23.10, per=4, spread_km=6)
comment('Lituanie (brigade allemande, groupement OTAN, Lituaniens)')
line('Kompania Leopard 2PL Lit', 'pl-leopard-2pl-company', B, 2, 54.60, 23.50, 54.55, 23.80, 260, start=5)
grp('Vilkas', 'dbs:ground:vilkas', B, 24, 54.62, 23.60, per=4, spread_km=8)
grp('CV9035NL', 'dbs:ground:cv9035nl', B, 12, 54.80, 23.70, per=4, spread_km=6)
grp('Strv 122', 'dbs:ground:strv-122', B, 12, 54.75, 23.40, per=4, spread_km=6)
grp('CV9040C', 'dbs:ground:cv9040c', B, 12, 54.70, 23.30, per=4, spread_km=6)
grp('Leopard 2A6 Lit', 'dbs:ground:leopard-2a6', B, 12, 54.50, 24.20, per=4, spread_km=6)
grp('Boxer', 'dbs:ground:boxer-gtk', B, 16, 54.55, 24.40, per=4, spread_km=6)
grp('Fennek', 'dbs:ground:fennek', B, 8, 54.40, 23.80, per=4, spread_km=6)
comment('Nord de la Pologne face à Kaliningrad (Olsztyn, Elbląg)')
line('Kompania Rosomak Nord', 'pl-rosomak-company', B, 3, 54.25, 20.20, 54.20, 21.20, 0, start=5)
line('Kompania Borsuk Nord', 'pl-borsuk-company', B, 2, 54.18, 20.60, 54.15, 21.40, 0, start=5)
grp('Challenger 2', 'dbs:ground:challenger-2', B, 12, 54.10, 19.90, per=4, spread_km=6)
grp('Warrior', 'dbs:ground:warrior', B, 12, 54.05, 20.10, per=4, spread_km=6)
grp('Leclerc', 'dbs:ground:leclerc', B, 8, 54.00, 20.50, per=4, spread_km=6)
grp('VBCI', 'dbs:ground:vbci', B, 12, 53.95, 20.70, per=4, spread_km=6)
comment('Réserve (départ à T+4 h)')
line('Co M1A2 réserve', 'us-m1a2-sepv3-company', B, 2, 53.55, 22.20, 53.50, 22.50, 30, start=5, delay_min=240, goto=[54.0, 22.8])
grp('Bradley réserve', 'dbs:ground:m2-a3-bradley' if False else 'dbs:ground:m2a3-bradley', B, 12, 53.52, 22.80, per=4, spread_km=6, delay_min=240, goto=[53.95, 23.0])
comment('Infanterie antichar et sol-air')
grp('Javelin', 'dbs:ground:javelin-team', B, 32, 54.08, 22.85, per=4, spread_km=12)
grp('Spike', 'dbs:ground:spike-lr-team', B, 24, 54.60, 23.55, per=4, spread_km=10)
grp('Stinger', 'dbs:ground:stinger-team', B, 24, 54.05, 22.75, per=4, spread_km=12)

comment('Artillerie et lance-roquettes')
line('Bateria Krab', 'pl-krab-battery', B, 3, 53.90, 22.30, 53.85, 22.80, 330)
line('Batterie PzH 2000', 'de-pzh-2000-battery', B, 2, 54.40, 23.50, 54.35, 23.75, 300)
line('Btry HIMARS', 'us-himars-battery', B, 2, 53.85, 21.90, 53.80, 22.20, 330)
grp('K9', 'dbs:ground:k9', B, 12, 53.80, 22.60, per=6, spread_km=6)
grp('Chunmoo', 'dbs:ground:k239-chunmoo', B, 6, 53.70, 22.30, per=3, spread_km=6)
grp('Caesar', 'dbs:ground:caesar', B, 6, 54.10, 20.80, per=6)
grp('Archer', 'dbs:ground:archer', B, 6, 54.60, 23.90, per=6)
grp('AS-90', 'dbs:ground:as-90', B, 6, 54.12, 20.30, per=6)

comment('Défense aérienne en couches')
line('Bateria Wisła', 'pl-wisla-battery', B, 2, 53.95, 22.10, 54.70, 23.95, 0)
formation('Patriot US', 'us-patriot-battery', B, 54.85, 24.10, 270)
formation('Batterie SAMP/T', 'fr-samp-t-battery', B, 54.15, 19.60, 0)
unit('Sentinel', 'dbs:ground:an-mpq-64f1', B, 2, 54.10, 22.70)
grp('NASAMS', 'dbs:ground:nasams-launcher', B, 8, 54.10, 22.75, per=4, spread_km=6)
unit('TRML-4D', 'dbs:ground:trml-4d', B, 1, 54.55, 24.00)
grp('IRIS-T SLM', 'dbs:ground:iris-t-slm-launcher', B, 6, 54.55, 24.00, per=3, spread_km=6)
unit('Soła', 'dbs:ground:sola', B, 1, 54.10, 20.40)
grp('Narew', 'dbs:ground:narew-launcher', B, 6, 54.10, 20.40, per=3, spread_km=6)

comment('Défense côtière polonaise')
unit('TRS-15C', 'dbs:ground:trs-15c', B, 1, 54.78, 18.20)
unit('NSM côtier', 'dbs:ground:nsm-launcher', B, 4, 54.76, 18.10)

comment('Aviation')
unit('Sentry', 'dbs:aircraft:e-3-sentry', B, 1, base='Malbork', alt_m=9000, patrol='Orbite AWACS sud', roe='tenues')
unit('Sentry Nord', 'dbs:aircraft:e-3-sentry', B, 1, base='Šiauliai', alt_m=9000, patrol='Orbite AWACS nord', roe='tenues')
unit('Poseidon', 'dbs:aircraft:p-8a', B, 4, base='Ronneby', alt_m=3000, patrol='Orbite P-8')
unit('Compass Call', 'dbs:aircraft:ea-37b', B, 2, base='Łask', alt_m=9000)
unit('Lightning', 'dbs:aircraft:f-35a', B, 16, base='Łask', alt_m=10000)
unit('Lightning Nord', 'dbs:aircraft:f-35a', B, 8, base='Šiauliai', alt_m=10000)
unit('Jastrząb', 'dbs:aircraft:f-16c-block-52', B, 16, base='Malbork', alt_m=8000)
unit('Viper', 'dbs:aircraft:f-16c-block-52', B, 8, base='Łask', alt_m=8000)
unit('Typhoon', 'dbs:aircraft:eurofighter-typhoon', B, 12, base='Ämari', alt_m=9000)
unit('Typhoon Šiauliai', 'dbs:aircraft:eurofighter-typhoon', B, 4, base='Šiauliai', alt_m=9000)
unit('Gripen C', 'dbs:aircraft:jas-39c', B, 8, base='Ronneby', alt_m=8000)
unit('Gripen E', 'dbs:aircraft:jas-39e', B, 8, base='Ronneby', alt_m=8000)
unit('Rafale', 'dbs:aircraft:rafale-c', B, 8, base='Šiauliai', alt_m=9000)
unit('Hornet', 'dbs:aircraft:f-a-18c', B, 12, base='Ämari', alt_m=8000)
unit('Reaper', 'dbs:aircraft:mq-9a', B, 6, base='Lielvārde', alt_m=7000)
unit('Bayraktar', 'dbs:aircraft:bayraktar-tb2', B, 6, base='Mińsk Mazowiecki', alt_m=5000)
unit('Apache', 'dbs:aircraft:ah-64e', B, 16, base='Mińsk Mazowiecki', alt_m=150)
unit('Apache Nord', 'dbs:aircraft:ah-64e', B, 8, base='Lielvārde', alt_m=150)
unit('Hercules', 'dbs:aircraft:c-130j', B, 4, base='Łask', alt_m=7000)
unit('Atlas', 'dbs:aircraft:a400m', B, 2, base='Łask', alt_m=7000)
unit('NH90', 'dbs:aircraft:nh90-tth', B, 4, base='Šiauliai', alt_m=200)

comment('Marines alliées : groupe du Queen Elizabeth au sud-est de la Suède, groupes de surface, sous-marins')
unit('Queen Elizabeth', 'dbs:surface:queen-elizabeth', B, 1, 55.55, 16.40, dom='sea', speed_kt=14,
     stock=[{'weapon': 'dbs:munition:aim-120c', 'count': 48}, {'weapon': 'dbs:munition:gbu-38', 'count': 60}, {'weapon': 'dbs:munition:sting-ray', 'count': 24}])
unit('Lightning B', 'dbs:aircraft:f-35b', B, 12, ship='Queen Elizabeth', alt_m=9000)
unit('Merlin', 'dbs:aircraft:merlin-hm2', B, 4, ship='Queen Elizabeth', alt_m=200)
SHIPS_B = [('Duncan', 'type-45-daring', 55.45, 16.70), ('Iron Duke', 'type-23-duke', 55.70, 16.70), ('Kent', 'type-23-duke', 55.40, 16.20),
           ('Sachsen', 'sachsen-f124', 55.80, 17.80), ('Baden-Württemberg', 'baden-wuerttemberg-f125', 55.60, 17.50), ('Brandenburg', 'brandenburg-f123', 55.95, 18.10),
           ('De Zeven Provinciën', 'de-zeven-provincien', 56.10, 17.60), ('Iver Huitfeldt', 'iver-huitfeldt', 56.00, 18.40), ('Niels Juel', 'iver-huitfeldt', 55.30, 17.20),
           ('Absalon', 'absalon', 55.20, 17.80), ('Esbern Snare', 'absalon', 56.40, 18.30), ('Roosevelt', 'arleigh-burke-iia', 56.20, 18.90), ('Paul Ignatius', 'arleigh-burke-iia', 55.90, 19.30),
           ('Aquitaine', 'fremm-aquitaine', 55.60, 18.60), ('Fridtjof Nansen', 'fridtjof-nansen', 56.60, 19.20), ('Thor Heyerdahl', 'fridtjof-nansen', 56.80, 19.70)]
for n, k, la, lo in SHIPS_B: unit(n, f'dbs:surface:{k}', B, 1, la, lo, dom='sea', speed_kt=14)
for i, (la, lo) in enumerate([(54.70, 18.80), (54.85, 18.95), (55.00, 18.40)], 1): unit(f'Braunschweig {i}', 'dbs:surface:braunschweig-k130', B, 1, la, lo, dom='sea')
for i, (la, lo) in enumerate([(57.00, 19.40), (57.30, 19.80), (56.90, 20.10)], 1): unit(f'Visby {i}', 'dbs:surface:visby', B, 1, la, lo, dom='sea')
for i, (la, lo) in enumerate([(59.70, 24.40), (59.65, 24.90), (59.75, 23.90)], 1): unit(f'Hamina {i}', 'dbs:surface:hamina', B, 1, la, lo, dom='sea')
for i, (la, lo) in enumerate([(54.75, 18.70), (54.68, 18.95)], 1): unit(f'Kormoran {i}', 'dbs:surface:kormoran-ii', B, 1, la, lo, dom='sea', speed_kt=6)
for i, (la, lo) in enumerate([(54.80, 18.55), (54.95, 18.80)], 1): unit(f'Orkan {i}', 'dbs:surface:orkan', B, 1, la, lo, dom='sea')
SUBS_B = [('Gotland', 'gotland', 56.30, 19.60), ('Uppland', 'gotland', 55.80, 18.70), ('U-33', 'type-212a', 55.50, 18.30), ('U-34', 'type-212a', 55.30, 17.70),
          ('U-35', 'type-212a', 56.00, 17.30), ('Astute', 'astute', 55.70, 17.00), ('Walrus', 'walrus', 56.50, 18.60)]
for n, k, la, lo in SUBS_B: unit(n, f'dbs:subsurface:{k}', B, 1, la, lo, dom='sea', depth_m=60, speed_kt=5)

# ================================================================================================
comment('================================ Commandement, IA, objectifs, missions ================================')
L += ['[[command]]', 'side = "red"', 'post = "PC Flotte de la Baltique"', 'delays = "simplified"', '',
      '[[command]]', 'side = "blue"', 'post = "PC Corps multinational Nord-Est"', '']
L += ['[[battery]]', 'name = "Batterie Buk Kaliningrad"', 'cp = "Kupol 1"', f'members = {fmt([f"Buk {i}" for i in range(1, 7)])}', '',
      '[[battery]]', 'name = "Batterie Buk Grodno"', 'cp = "Kupol 2"', f'members = {fmt([f"Buk {i}" for i in range(7, 11)])}', '']
L += ['[[ai]]', 'side = "red"', 'doctrine = "russie"', 'profile = "agressif"', 'difficulty = "expert"']
for la, lo, d, c, e in [(54.10, 22.80, 'terre', 30, 25), (54.65, 23.70, 'terre', 20, 30), (54.10, 20.40, 'terre', 15, 30), (55.80, 17.80, 'surface', 12, 60), (54.03, 19.13, 'air', 24, 20)]:
    L += ['[[ai.intel]]', f'lat = {la}', f'lon = {lo}', f'domain = "{d}"', f'count = {c}', f'error_km = {e}']
L += ['', '[[ai]]', 'side = "blue"', 'doctrine = "otan"', 'profile = "methodique"', 'difficulty = "expert"']
for la, lo, d, c, e in [(54.60, 22.00, 'terre', 40, 25), (53.75, 24.10, 'terre', 25, 30), (54.72, 20.60, 'terre', 10, 10), (55.10, 19.50, 'surface', 10, 40), (54.77, 20.40, 'air', 30, 15)]:
    L += ['[[ai.intel]]', f'lat = {la}', f'lon = {lo}', f'domain = "{d}"', f'count = {c}', f'error_km = {e}']
L.append('')

def obj(side, name, kind, value, **kw):
    emit('objective', dict(side=side, name=name, kind=kind, value=value, **kw))
Z = lambda la, lo, r: {'lat': la, 'lon': lo, 'radius_km': r}
obj(R, 'Prendre le couloir de Suwałki', 'prendre', 25, zone=Z(54.15, 23.05, 15))
obj(R, 'Prendre Marijampolė', 'prendre', 10, zone=Z(54.56, 23.35, 8))
obj(R, 'Tenir Kaliningrad', 'tenir', 15, zone=Z(54.70, 20.50, 30))
obj(R, 'Interdire la baie de Gdańsk', 'interdire', 8, zone=Z(54.75, 19.20, 35), domains=['surface', 'sous-marin'])
obj(R, 'Détruire les Patriot du couloir', 'detruire', 8, zone=Z(53.95, 22.10, 10), platforms=['dbs:ground:patriot-m903-mse'])
obj(R, 'Protéger le Mainstay', 'proteger', 5, units=['Mainstay'])
obj(B, 'Tenir le couloir de Suwałki', 'tenir', 25, zone=Z(54.15, 23.05, 15))
obj(B, 'Tenir Vilnius', 'tenir', 10, zone=Z(54.68, 25.28, 12))
obj(B, 'Détruire le S-400 de Kaliningrad', 'detruire', 10, zone=Z(54.72, 20.60, 8), platforms=['dbs:ground:s-400-tel', 'dbs:ground:92n6e'])
obj(B, 'Interdire le ciel du couloir', 'interdire', 6, zone=Z(54.15, 23.05, 40), domains=['air'])
obj(B, 'Interdire la Baltique centrale', 'interdire', 8, zone=Z(55.80, 18.50, 70), domains=['surface', 'sous-marin'])
obj(B, 'Protéger le Queen Elizabeth', 'proteger', 8, units=['Queen Elizabeth'])
obj(B, 'Durer 24 heures', 'durer', 5, until_min=1440)

def mis(side, name, kind, units, **kw):
    emit('mission', dict(side=side, name=name, kind=kind, units=units, **kw))
n = lambda base, k: [f'{base} {i}' for i in range(1, k + 1)]
comment('Missions de départ (l IA garde la main ensuite et crée les siennes)')
# red
mis(R, 'CAP Kaliningrad', 'patrouille-aerienne', n('Sokol', 6), zone=Z(54.70, 21.00, 40), alt=9000)
mis(R, 'Balayage du couloir', 'balayage', n('Flanker', 6), zone=Z(54.20, 22.90, 40), alt=8000, delay_min=20)
mis(R, 'SEAD couloir', 'suppression', n('Utka', 4), zone=Z(54.05, 22.70, 30), alt=6000, delay_min=40)
mis(R, 'Frappe couloir', 'frappe', n('Utka', 16)[4:12], zone=Z(54.10, 22.90, 25), alt=6000, delay_min=50, domains=['terre'])
mis(R, 'Escorte frappe', 'escorte', n('Sokol Lida', 4), lead='Frappe couloir', delay_min=50)
mis(R, 'Appui rapproché', 'frappe', n('Grach', 8), zone=Z(54.30, 22.70, 20), alt=3000, delay_min=60, domains=['terre'])
mis(R, 'Frappe antinavire', 'frappe', n('Backfire', 6), zone=Z(55.80, 17.80, 60), alt=10000, delay_min=90, domains=['surface'])
mis(R, 'Frappe Kh-101', 'frappe', n('Bear', 4), zone=Z(53.95, 21.90, 30), alt=10000, delay_min=30)
mis(R, 'Lutte ASM Baltique', 'anti-sous-marine', n('May', 2) + n('Helix ASM', 4), zone=Z(55.50, 19.00, 50))
mis(R, 'Patrouille de surface', 'patrouille-navale', ['Admiral Essen', 'Admiral Makarov', 'Steregushchiy 1', 'Steregushchiy 2'], zone=Z(55.40, 19.30, 50))
mis(R, 'Barrage sous-marin', 'anti-sous-marine', n('Varchavianka', 4), zone=Z(55.90, 18.80, 50))
mis(R, 'Reconnaissance couloir', 'reconnaissance', n('Orlan', 6), zone=Z(54.20, 23.00, 30))
mis(R, 'Reconnaissance Lituanie', 'reconnaissance', n('Forpost', 2), zone=Z(54.70, 23.80, 30))
mis(R, 'Attaque hélicoptères', 'attaque', n('Alligator', 8), zone=Z(54.25, 22.70, 20), delay_min=30)
mis(R, 'Ravitaillement Chkalovsk', 'ravitaillement', n('Candid', 2), **{'from': 'Lida', 'to': 'Chkalovsk'},
    load=[{'weapon': 'dbs:munition:r-77-1', 'count': 30}, {'weapon': 'dbs:munition:kh-31p', 'count': 12}], repeat=True)
# blue
mis(B, 'CAP couloir', 'patrouille-aerienne', n('Jastrząb', 8), zone=Z(54.15, 22.80, 40), alt=8000)
mis(B, 'CAP Lituanie', 'patrouille-aerienne', n('Typhoon Šiauliai', 4) + n('Rafale', 4), zone=Z(54.90, 23.60, 40), alt=9000)
mis(B, 'Balayage Kaliningrad', 'balayage', n('Lightning', 8), zone=Z(54.70, 21.20, 50), alt=10000, delay_min=30)
mis(B, 'SEAD Kaliningrad', 'suppression', n('Viper', 8) + n('Compass Call', 2), zone=Z(54.70, 20.80, 40), alt=8000, delay_min=40)
mis(B, 'Frappe S-400', 'frappe', n('Lightning', 16)[8:16], zone=Z(54.72, 20.60, 15), alt=10000, delay_min=60, domains=['terre'])
mis(B, 'Escorte frappe S-400', 'escorte', n('Lightning Nord', 4), lead='Frappe S-400', delay_min=60)
mis(B, 'Frappe Storm Shadow', 'frappe', n('Rafale', 8)[4:8], zone=Z(54.70, 20.50, 10), alt=9000, delay_min=45)
mis(B, 'Frappe antinavire Gripen', 'frappe', n('Gripen E', 4), zone=Z(55.20, 19.50, 40), alt=8000, delay_min=60, domains=['surface'])
mis(B, 'Lutte ASM', 'anti-sous-marine', n('Poseidon', 4) + n('Merlin', 4), zone=Z(55.70, 18.20, 60))
mis(B, 'Chasse aux mines Gdańsk', 'patrouille-navale', ['Kormoran 1', 'Kormoran 2'], zone=Z(54.75, 19.00, 15))
mis(B, 'Groupe de surface', 'patrouille-navale', ['Sachsen', 'Baden-Württemberg', 'Iver Huitfeldt', 'Roosevelt'], zone=Z(55.70, 18.80, 50))
mis(B, 'Barrière sous-marine', 'anti-sous-marine', ['Gotland', 'Uppland', 'U-33', 'U-34'], zone=Z(55.60, 18.80, 40))
mis(B, 'Reconnaissance Kaliningrad', 'reconnaissance', n('Reaper', 4), zone=Z(54.60, 21.50, 40))
mis(B, 'Attaque Apache', 'attaque', n('Apache', 8), zone=Z(54.40, 22.50, 20), delay_min=40)
mis(B, 'Défense du couloir', 'defense', n('Bayraktar', 6), zone=Z(54.15, 23.00, 20))
mis(B, 'Ravitaillement Malbork', 'ravitaillement', n('Hercules', 2), **{'from': 'Łask', 'to': 'Malbork'},
    load=[{'weapon': 'dbs:munition:aim-120c', 'count': 40}, {'weapon': 'dbs:munition:gbu-38', 'count': 30}], repeat=True)

comment('Cibles planifiées (installations connues dès le départ)')
emit('planned_target', dict(side=B, units=['PC Flotte de la Baltique', 'PC Grodno', 'Piste Chkalovsk', 'Piste Tcherniakhovsk', 'Usine Kaliningrad 1']))
emit('planned_target', dict(side=R, units=['PC Corps multinational Nord-Est', 'PC Division lituanienne', 'Piste Malbork', 'Piste Šiauliai', 'Piste Łask']))

comment('Champs de mines posés avant le début')
emit('minefield', dict(side=R, weapon='dbs:munition:mdm-1', lat=54.72, lon=19.15, radius_km=6, count=24))
emit('minefield', dict(side=R, weapon='dbs:munition:mdm-1', lat=55.05, lon=19.90, radius_km=5, count=16))

open(OUT, 'w', encoding='utf-8').write('\n'.join(L) + '\n')
print('declared units (formations counted apart):', count, 'formations:', sum(len(v) for v in FORM_SIZE.values()))
print('position problems:', problems)

