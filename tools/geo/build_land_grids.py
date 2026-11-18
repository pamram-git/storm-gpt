#!/usr/bin/env python3
"""STORM lot P3.5: land-cover and bare-earth engine grids.

Usage: build_land_grids.py SOURCES OUT [--budget SECONDS] [--only cover|bare]

SOURCES holds worldcover/ (ESA WorldCover 2021 v200, 3x3 degree tiles, 10 m) and fabdem/
(FABDEM V1-2, 1x1 degree tiles, 1 arc-second). OUT receives, in the terrain cell format of
crates/storm-geo/src/terrain.rs (format 1, int16 values):

- landcover/L0/  WorldCover class code (10 ... 100, 0 = no data) per 1 arc-second pixel,
                 majority ("mode") of the 10 m pixels it covers;
- bare/L0/       FABDEM bare-earth height (m, rounded) per 1 arc-second pixel, on the STORM grid
                 (pixel-is-area: FABDEM samples sit on whole arc-seconds, so each STORM pixel is
                 the mean of the 2 x 2 FABDEM samples around its centre); sea and no data = 0;
- bare/L1/       3 arc-second mean of bare/L0 (3 x 3 blocks: same centres).

Resumable: existing cells are skipped; --budget stops cleanly (exit code 3 = run again).
"""
import argparse, glob, os, sys, time

import numpy as np
import rasterio
from rasterio.enums import Resampling
from rasterio.windows import from_bounds

from build_engine_grids import encode, write, ster_name

PER = 3600


def cover_cells(sources, out, deadline, force=False):
    os.makedirs(os.path.join(out, "landcover", "L0"), exist_ok=True)
    tiles = sorted(glob.glob(os.path.join(sources, "worldcover", "ESA_WorldCover_10m_2021_v200_N*E*_Map.tif")))
    todo = []
    for t in tiles:
        b = os.path.basename(t).split("_")[5]          # N54E018
        lat0, lon0 = int(b[1:3]), int(b[4:7])
        for lat in range(lat0, lat0 + 3):
            for lon in range(lon0, lon0 + 3):
                todo.append((t, lat, lon))
    done = 0
    for k, (t, lat, lon) in enumerate(todo):
        path = os.path.join(out, "landcover", "L0", ster_name(lat, lon))
        if os.path.exists(path) and not (force and os.path.getmtime(path) < force):
            done += 1
            continue
        if time.time() > deadline:
            print(f"cover: {done}/{len(todo)} cells, out of time", flush=True)
            return 3
        # Full resolution (no overview): the majority is taken over the 10 m pixels themselves.
        with rasterio.open(t, OVERVIEW_LEVEL="NONE") as src:
            w = from_bounds(lon, lat, lon + 1, lat + 1, src.transform)
            v = src.read(1, window=w, out_shape=(PER, PER), resampling=Resampling.mode)
        write(path, encode(v.astype(np.int16), 0, lat, lon))
        done += 1
    print(f"cover: {done}/{len(todo)} cells", flush=True)
    return 0


def fabdem(sources, lat, lon):
    p = os.path.join(sources, "fabdem", f"N{lat:02d}E{lon:03d}_FABDEM_V1-2.tif")
    if not os.path.exists(p):
        return None
    with rasterio.open(p) as src:
        v = src.read(1).astype(np.float64)
        nd = src.nodata
    if nd is not None:
        v[v == nd] = 0.0
    v[~np.isfinite(v)] = 0.0
    return v


def bare_cells(sources, out, deadline):
    for l in ("L0", "L1"):
        os.makedirs(os.path.join(out, "bare", l), exist_ok=True)
    names = sorted(glob.glob(os.path.join(sources, "fabdem", "N*E*_FABDEM_V1-2.tif")))
    cells = [(int(os.path.basename(p)[1:3]), int(os.path.basename(p)[4:7])) for p in names]
    done = 0
    for lat, lon in cells:
        p0 = os.path.join(out, "bare", "L0", ster_name(lat, lon))
        p1 = os.path.join(out, "bare", "L1", ster_name(lat, lon))
        if os.path.exists(p0) and os.path.exists(p1):
            done += 1
            continue
        if time.time() > deadline:
            print(f"bare: {done}/{len(cells)} cells, out of time", flush=True)
            return 3
        # FABDEM row R of tile (lat, lon) sits at lat + 1 - R/3600; STORM row r at lat + 1 - (r + 0.5)/3600:
        # the mean of FABDEM rows r and r + 1 (and columns c, c + 1). Row 3600 is row 0 of the tile to
        # the south, column 3600 column 0 of the tile to the east; edge rows are repeated when absent.
        f = fabdem(sources, lat, lon)
        g = np.empty((PER + 1, PER + 1))
        g[:PER, :PER] = f
        south, east, se = fabdem(sources, lat - 1, lon), fabdem(sources, lat, lon + 1), fabdem(sources, lat - 1, lon + 1)
        g[PER, :PER] = south[0, :] if south is not None else f[PER - 1, :]
        g[:PER, PER] = east[:, 0] if east is not None else f[:, PER - 1]
        g[PER, PER] = se[0, 0] if se is not None else g[PER - 1, PER - 1]
        storm = (g[:-1, :-1] + g[1:, :-1] + g[:-1, 1:] + g[1:, 1:]) / 4.0
        l0 = np.round(storm).astype(np.int16)
        write(p0, encode(l0, 0, lat, lon))
        l1 = storm.reshape(1200, 3, 1200, 3).mean(axis=(1, 3))
        write(p1, encode(np.round(l1).astype(np.int16), 1, lat, lon))
        done += 1
    print(f"bare: {done}/{len(cells)} cells", flush=True)
    return 0


def main():
    ap = argparse.ArgumentParser()
    ap.add_argument("sources"); ap.add_argument("out")
    ap.add_argument("--budget", type=float, default=1e9)
    ap.add_argument("--only", choices=["cover", "bare"])
    ap.add_argument("--force-before", type=float, default=0.0,
                    help="rebuild cover cells written before this Unix time (replaces them in place)")
    a = ap.parse_args()
    deadline = time.time() + a.budget
    if a.only != "bare" and cover_cells(a.sources, a.out, deadline, a.force_before) == 3:
        return 3
    if a.only != "cover" and bare_cells(a.sources, a.out, deadline) == 3:
        return 3
    for sub in ("landcover/L0", "bare/L0", "bare/L1"):
        files = glob.glob(os.path.join(a.out, sub, "*.ster"))
        print(f"{sub}: {len(files)} cells, {sum(os.path.getsize(p) for p in files) / 1e6:.0f} MB", flush=True)
    return 0


if __name__ == "__main__":
    sys.exit(main())
