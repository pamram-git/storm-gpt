#!/usr/bin/env python3
"""Build the STORM technical data sheet (one self-contained HTML page).

Usage: python3 tools/datasheet/build.py [--dbs ../storm-dbs] [--date "28 November 2026"] [--out storm-technical-sheet.html]

Figures come from the repositories at their current state:
- version (Cargo.toml), base format (storm-data), scenarios (data/scenarios), models (storm-tools);
- coverage and counts from storm-dbs (reports/couverture.md, folders, sources/registre.toml);
- satellite passes from `target/release/storm passes` (build it first);
- the bench figures that only the reference machine gives, from facts.toml.
Fonts, logo and screens of the application are in assets/ and are embedded in the page.
"""
import argparse
import base64
import datetime
import json
import re
import subprocess
import sys
import tomllib
from pathlib import Path

HERE = Path(__file__).resolve().parent
REPO = HERE.parent.parent

# Imaging and listening systems drawn on the pass timeline: system key → label.
SYSTEMS = {
    "cso": "CSO (FR, optical)", "kh-11": "KH-11 (US, optical)", "sarah": "SARah (DE, radar)",
    "sar-lupe": "SAR-Lupe (DE, radar)", "cosmo-skymed": "COSMO-SkyMed (IT, radar)",
    "cosmo-skymed-sg": "CSG (IT, radar)", "ceres": "CERES (FR, ELINT)", "bars-m": "Bars-M (RU, optical)",
    "kondor-fka": "Kondor-FKA (RU, radar)", "lotos-s1": "Lotos-S1 (RU, ELINT)", "pion-nks": "Pion-NKS (RU, ELINT)",
}
# Coverage folders shown, with their English label.
FOLDERS = [("platforms/air", "Aircraft"), ("platforms/surface", "Ships"), ("platforms/subsurface", "Submarines"),
           ("platforms/ground", "Ground systems"), ("munitions", "Munitions"), ("weapons", "Weapons"),
           ("sensors", "Sensors"), ("engines", "Engines"), ("comms", "Communications"), ("orbats", "Formations")]
PLATFORM_KINDS = [("air", "aircraft"), ("surface", "ships"), ("subsurface", "submarines"),
                  ("ground", "ground systems"), ("facility", "facility types"), ("space", "satellite systems")]
IMAGES = ["tactical_night", "carrier_day", "carrier_crop", "globe", "space_passes", "visby", "orkan", "cdg", "cdg2"]


def num(n):
    return f"{n:,}"


def b64(path, mime):
    return f"data:{mime};base64," + base64.b64encode(path.read_bytes()).decode()


def coverage(dbs):
    text = (dbs / "reports" / "couverture.md").read_text(encoding="utf-8")
    rows, total = {}, None
    for line in text.splitlines():
        m = re.match(r"\|\s*(\*\*Total\*\*|[a-z/]+)\s*\|\s*(\d+)\s*\|\s*(\d+)\s*\|\s*(\d+)\s*\|\s*(\d+)\s*\|", line)
        if not m:
            continue
        key, p, c, e, u = m.group(1), int(m.group(2)), int(m.group(3)), int(m.group(4)), int(m.group(5))
        if key == "**Total**":
            total = (p, c, e, u)
        elif key not in rows:
            rows[key] = (p, c, e)
    if total is None:
        sys.exit("couverture.md: total row not found")
    return rows, total


def passes(base, scenario, hours):
    exe = REPO / "target" / "release" / ("storm.exe" if sys.platform == "win32" else "storm")
    out = subprocess.run([str(exe), "passes", str(base), str(scenario), str(hours), "csv"],
                         capture_output=True, text=True, check=True).stdout
    start = tomllib.loads(scenario.read_text(encoding="utf-8"))["scenario"]["start"]
    t0 = datetime.datetime.fromisoformat(start.replace("Z", "+00:00")).timestamp()
    groups = {}
    for line in out.splitlines()[1:]:
        f = line.split(";")
        if len(f) < 6:
            continue
        key = f[1].rsplit(":", 1)[-1]
        if key not in SYSTEMS:
            continue
        g = groups.setdefault(key, {"side": f[2], "p": []})
        g["p"].append([round((float(f[3]) - t0) / 3600, 3), round((float(f[4]) - t0) / 3600, 3)])
    data = [[SYSTEMS[k], groups[k]["side"], sorted(groups[k]["p"])] for k in SYSTEMS if k in groups]
    return data, sum(len(r[2]) for r in data)


def render(name, subs, pdata, cov, extra=None):
    html = (HERE / name).read_text(encoding="utf-8")
    for k, v in (extra or {}).items():
        html = html.replace(k, v)
    for k, v in subs.items():
        html = html.replace("{{" + k + "}}", v)
    left = re.findall(r"\{\{(\w+)\}\}", html)
    if left:
        sys.exit(f"{name}: unfilled placeholders: {sorted(set(left))}")
    fonts = HERE / "assets" / "fonts"
    face = lambda fam, f, w: f'@font-face{{font-family:"{fam}";src:url({b64(fonts / f, "font/woff2")}) format("woff2");font-weight:{w};font-display:swap}}'
    html = html.replace("/*FONTS*/", "\n".join([face("STORM Plex", "IBMPlexSansCondensed-Regular.woff2", 400),
                                                 face("STORM Plex", "IBMPlexSansCondensed-SemiBold.woff2", 600),
                                                 face("STORM Michroma", "michroma-400.woff2", 400)]))
    html = html.replace("__LOGO__", (HERE / "assets" / "logo-path.txt").read_text(encoding="utf-8").strip())
    for k in IMAGES:
        if f"__IMG_{k}__" in html:
            html = html.replace(f"__IMG_{k}__", b64(HERE / "assets" / "img" / (k.replace("_", "-") + ".webp"), "image/webp"))
    html = html.replace("__PASSES__", json.dumps(pdata, separators=(",", ":")))
    html = html.replace("__COVERAGE__", json.dumps(cov, separators=(",", ":")))
    left = re.findall(r"__[A-Z][A-Za-z_]+__", html)
    if left:
        sys.exit(f"{name}: unfilled assets: {sorted(set(left))}")
    return html


def main():
    ap = argparse.ArgumentParser()
    ap.add_argument("--dbs", default=str(REPO.parent / "storm-dbs"))
    ap.add_argument("--date", default=f"{datetime.date.today().day} {datetime.date.today():%B %Y}")
    ap.add_argument("--out", default="storm-technical-sheet.html")
    a = ap.parse_args()
    dbs = Path(a.dbs)
    facts = tomllib.loads((HERE / "facts.toml").read_text(encoding="utf-8"))

    version = re.search(r'^version\s*=\s*"([^"]+)"', (REPO / "Cargo.toml").read_text(encoding="utf-8"), re.M).group(1)
    base_format = re.search(r"pub const BASE_FORMAT: u32 = (\d+);", (REPO / "crates/storm-data/src/lib.rs").read_text(encoding="utf-8")).group(1)
    models = re.search(r"pub const MODELS: \[Model; (\d+)\]", (REPO / "crates/storm-tools/src/models.rs").read_text(encoding="utf-8")).group(1)
    scenarios = len(list((REPO / "data" / "scenarios").glob("*.toml")))

    rows, (p, c, e, u) = coverage(dbs)
    values = p + c + e + u  # unknown values count against the share
    count = lambda d: len(list((dbs / d).glob("*.toml")))
    plat = {k: count(f"platforms/{k}") for k, _ in PLATFORM_KINDS}
    folders = ["weapons", "munitions", "sensors", "comms", "engines", "orbats"]
    counts = {d: count(d) for d in folders}
    objects = sum(plat.values()) + sum(counts.values())
    photos = sum(1 for f in (dbs / "platforms").glob("*/*.toml") if re.search(r"^\[image\]", f.read_text(encoding="utf-8"), re.M))
    register = (dbs / "sources" / "registre.toml").read_text(encoding="utf-8")
    sources = len(tomllib.loads(register).get("source", [])) or len(re.findall(r"^\[\[source\]\]", register, re.M))

    pdata, npasses = passes(REPO / "data/base/storm-base-osint.bin", REPO / facts["passes_scenario"], facts["passes_hours"])

    subs = {
        "version": version, "date": a.date, "base_format": base_format, "models": models, "scenarios": str(scenarios),
        "p": num(p), "c": num(c), "e": str(e), "values": num(values),
        "pc_pct": f"{(p + c) / values * 100:.1f}", "e_pct": f"{e / values * 100:.1f}",
        "platforms": str(sum(plat.values())), "plat_detail": ", ".join(f"{plat[k]} {lbl}" for k, lbl in PLATFORM_KINDS),
        "objects": str(objects), "photos": str(photos), "sources": num(sources), "passes": str(npasses), "pass_systems": str(len(pdata)),
        "bench_units": facts["bench_units"], "bench_speed": facts["bench_speed"],
        **{k: str(v) for k, v in counts.items()},
    }
    cov = {"rows": [[lbl, *rows[f]] for f, lbl in FOLDERS if f in rows], "p": p, "c": c, "e": e}

    out = Path(a.out)
    html = render("datasheet.html", subs, pdata, cov)
    out.write_text(html, encoding="utf-8")
    print(f"{out}: {len(html) // 1024} kB, version {version}, {values} values ({subs['pc_pct']} % P + C), {npasses} passes")
    heroes = {"light": ("__IMG_carrier_day__", "By day over the Baltic: a carrier group launches its combat air patrol and early warning aircraft, catapult by catapult."),
              "dark": ("__IMG_tactical_night__", "At night over the Baltic, 2 × 1,000 units, AI against AI: what NATO measured, with Russian aircraft identified over Kaliningrad, bearing-only tracks at sea, missions and GNSS jamming.")}
    for theme, (img, cap) in heroes.items():
        a4 = render("datasheet-a4.html", subs, pdata, cov, {"__THEME__": theme, "__IMG_HERO__": img, "__HERO_CAP__": cap})
        dest = out.with_name(out.stem + f"-a4-{'day' if theme == 'light' else 'night'}.html")
        dest.write_text(a4, encoding="utf-8")
        print(f"{dest}: {len(a4) // 1024} kB (print to PDF: A4, no margins, background graphics)")


if __name__ == "__main__":
    main()
