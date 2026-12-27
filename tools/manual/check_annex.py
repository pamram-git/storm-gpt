#!/usr/bin/env python3
"""Checks that annex A of the volume 4 (docs/manuel/vol4/94-annexe-a-cles.md and its English
twin docs/manuel/en/vol4/94-annexe-a-cles.md) lists the keys
the scenario loader accepts (crates/storm-scenario/src/file.rs), table by table.

Each annex table label maps to the loader structs that read its keys. Exit status 1 when a
mapped table has a key missing from the annex, or a key listed in the annex that the loader does
not read (aliases are accepted in the annex only when the loader declares them), or a table of
the annex that TABLES does not map.

Usage: python3 tools/manual/check_annex.py
"""
import collections, pathlib, re, sys

ROOT = pathlib.Path(__file__).resolve().parents[2]
LOADER = ROOT / "crates/storm-scenario/src/file.rs"
ANNEX = ROOT / "docs/manuel/vol4/94-annexe-a-cles.md"
ANNEX_EN = ROOT / "docs/manuel/en/vol4/94-annexe-a-cles.md"

# annex table label -> loader structs whose fields are its keys
TABLES = {
    "[scenario]": ["Header"],
    "[briefing.blue]": ["SideBriefing"],
    "[briefing.red]": ["SideBriefing"],
    "[weather]": ["WeatherSpec", "CondSpec"],
    "[[weather.zone]]": ["ZoneSpec"],
    "[[weather.front]]": ["FrontSpec"],
    "[[weather.zone.step]]": ["StepSpec", "CondSpec"],
    "[[weather.front.step]]": ["StepSpec", "CondSpec"],
    "[[base]]": ["BaseSpec"],
    "[[base.stock]]": ["StockSpec"],
    "[[route]]": ["RouteSpec"],
    "[[unit]]": ["UnitFileSpec"],
    "[[unit.stock]]": ["StockSpec"],
    "[[unit.stores]]": ["StoreSpec"],
    "[[formation]]": ["FormationFileSpec"],
    "[[battery]]": ["BatteryFileSpec"],
    "[[command]]": ["CommandFileSpec"],
    "[[ai]]": ["AiFileSpec"],
    "[[ai.intel]]": ["IntelFileSpec"],
    "[[objective]]": ["ObjectiveFileSpec"],
    "[[mission]]": ["MissionFileSpec"],
    "[[mission.load]]": ["StockSpec"],
    "[[mission.waypoints]]": ["WaypointFileSpec"],
    "[mission.zone]": ["ZoneFileSpec"],
    "[mission.fallback]": ["ZoneFileSpec"],
    "[objective.zone]": ["ZoneFileSpec"],
    "[[coord_group]]": ["CoordGroupFileSpec"],
    "[[planned_target]]": ["PlannedFileSpec"],
    "[[minefield]]": ["MinefieldFileSpec"],
    "[[mine_channel]]": ["MineChannelFileSpec"],
    "[end]": ["EndFileSpec"],
    "[space]": ["SpaceFileSpec"],
    "[[space.gnss_zone]]": ["GnssZoneSpec"],
    "[[space.satcom_zone]]": ["SatcomZoneSpec"],
    "[[space.side]]": ["SpaceSideSpec"],
    "[geopolitics]": ["GeopoliticsFileSpec"],
    "[[geopolitics.event]]": ["GeoEventSpec"],
    "[[geopolitics.side]]": ["GeoSideSpec"],
    "[[weapon_doctrine]]": ["WeaponDoctrineFileSpec"],
    "[[air_tactics]]": ["AirTacticsFileSpec"],
    "[[air_logistics]]": ["AirLogisticsFileSpec"],
    "[[sub_reflex]]": ["SubReflexFileSpec"],
    "[[roe_zone]]": ["RoeZoneFileSpec"],
    "[[fire_reserve]]": ["FireReserveFileSpec"],
    "[[ammo_economy]]": ["AmmoEconomyFileSpec"],
    "[[event]]": ["EventFileSpec"],
    "[event.trigger]": ["EventCondFileSpec"],
    "[[event.condition]]": ["EventCondFileSpec"],
    "[event.message]": ["EventMessageFileSpec"],
    "[event.roe]": ["EventRoeFileSpec"],
}


def loader_structs(text):
    """Fields (and declared aliases) of every Deserialize struct, read by brace matching."""
    found = {}
    for m in re.finditer(r'#\[derive\([^\)]*Deserialize[^\)]*\)\]\s*\n(?:#\[[^\n]*\]\s*\n)*\s*pub struct (\w+)\s*\{', text):
        start = m.end() - 1
        depth, k = 0, start
        while True:
            c = text[k]
            if c == '{':
                depth += 1
            elif c == '}':
                depth -= 1
                if depth == 0:
                    break
            k += 1
        body = text[start + 1:k]
        own, d = [], 0
        for ch in body:
            if ch == '{':
                d += 1
            elif ch == '}':
                d -= 1
            elif d == 0:
                own.append(ch)
        own_text = ''.join(own)
        # serde(flatten) fields are not keys: their own fields are read in the enclosing table
        flattened = set(re.findall(r'serde\(flatten\)\]\s*\n?\s*pub (\w+)\s*:', own_text)) | set(re.findall(r'serde\(flatten\)\][^\n]*?pub (\w+)\s*:', own_text))
        renamed = dict((f, n) for n, f in re.findall(r'rename\s*=\s*"(\w+)"\)\]\s*\n?\s*pub (\w+)\s*:', own_text))
        fields = set(renamed.get(f, f) for f in re.findall(r'pub (\w+)\s*:', own_text) if f not in flattened)
        aliases = set(re.findall(r'alias\s*=\s*"(\w+)"', body))
        found[m.group(1)] = (fields, aliases)
    return found


def annex_keys(text):
    keys = collections.defaultdict(set)
    for line in text.split('\n'):
        if not line.startswith('| `'):
            continue
        cells = [c.strip() for c in line.strip().strip('|').split('|')]
        key = re.sub(r'\s*\(alias.*', '', cells[0]).strip('`')
        # a cell may name several tables: "`[event.trigger]`, `[[event.condition]]`"
        for table in re.findall(r'`([^`]+)`', cells[1]):
            keys[table].add(key)
    return keys


def main():
    structs = loader_structs(LOADER.read_text(encoding='utf-8'))
    failures = 0
    for path in (ANNEX, ANNEX_EN):
        print(f"--- {path.relative_to(ROOT)}")
        text = path.read_text(encoding='utf-8')
        failures += check(structs, annex_keys(text))
        # the count of key lines announced in the introduction
        said = re.search(r'(\d+) (?:lignes|lines), ', text)
        rows = sum(1 for l in text[text.index('A.3'):].split('\n') if l.startswith('| `'))
        if not said or int(said.group(1)) != rows:
            print(f"nombre de lignes annoncé {said.group(1) if said else '?'}, compté {rows}")
            failures += 1
    print("annexe A : concordance parfaite (FR et EN)" if failures == 0 else f"annexe A : {failures} table(s) en écart")
    return 1 if failures else 0


def check(structs, annex):
    failures = 0
    for label, names in TABLES.items():
        missing_struct = [n for n in names if n not in structs]
        if missing_struct:
            print(f"{label}: structure introuvable {missing_struct}")
            failures += 1
            continue
        fields, aliases = set(), set()
        for n in names:
            fields |= structs[n][0]
            aliases |= structs[n][1]
        listed = annex.get(label, set())
        if not listed:
            print(f"{label}: table absente de l'annexe")
            failures += 1
            continue
        missing = sorted(fields - listed)
        unknown = sorted(listed - fields - aliases)
        if missing or unknown:
            failures += 1
            if missing:
                print(f"{label}: clés du chargeur absentes de l'annexe : {', '.join(missing)}")
            if unknown:
                print(f"{label}: clés de l'annexe inconnues du chargeur : {', '.join(unknown)}")
    unchecked = sorted(t for t in annex if t not in TABLES)
    if unchecked:
        print(f"tables de l'annexe non vérifiées (à ajouter à TABLES) : {', '.join(unchecked)}")
        failures += 1
    return failures


if __name__ == '__main__':
    sys.exit(main())
