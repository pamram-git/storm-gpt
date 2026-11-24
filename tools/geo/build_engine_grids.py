#!/usr/bin/env python3
"""STORM lot P2.3: convert prepared theatre cells into engine terrain cells (.ster).

Usage: build_engine_grids.py PREPARED OUT [--budget SECONDS] [--checks N]

PREPARED is the output of prepare_theatre.py (cells30/, cells90/, elevation-450m.tif).
OUT receives L0/ (30 m, from cells30), L1/ (90 m, from cells90), L2/ (450 m, cut per degree
from elevation-450m.tif) and checkpoints.csv: N random points per level with the bilinear
height computed here directly from the GeoTIFF cells, to cross-check the Rust reader
(`storm terrain OUT check OUT/checkpoints.csv`).

File layout: see crates/storm-geo/src/terrain.rs (format 1). Resumable: existing cells are
skipped; --budget stops cleanly (exit code 3 = run again).
"""
import argparse, glob, os, random, struct, sys, time, zlib

import numpy as np
import rasterio

MAGIC = b"STORMTER"
FORMAT = 1
TILE = 240
PER_DEGREE = {0: 3600, 1: 1200, 2: 240}
SOURCE = {0: "cells30", 1: "cells90"}


def ster_name(lat, lon):
    return f"N{lat:02d}_E{lon:03d}.ster"


def encode(values, level, lat, lon):
    per = PER_DEGREE[level]
    assert values.shape == (per, per) and values.dtype == np.int16
    side = per // TILE
    base = 8 + 4 * 7 + side * side * 16
    index, payload = [], []
    at = base
    for tr in range(side):
        for tc in range(side):
            t = values[tr * TILE:(tr + 1) * TILE, tc * TILE:(tc + 1) * TILE]
            first = int(t[0, 0])
            if (t == first).all():
                index.append(struct.pack("<QIhH", 0, 0, first, 0))
                continue
            d = t.copy()
            d[:, 1:] = t[:, 1:] - t[:, :-1]          # int16 arithmetic wraps, as in Rust
            z = zlib.compress(d.astype("<i2").tobytes(), 6)
            index.append(struct.pack("<QIhH", at, len(z), 0, 0))
            payload.append(z)
            at += len(z)
    head = MAGIC + struct.pack("<IIiiIII", FORMAT, level, lat, lon, per, TILE, side * side)
    return head + b"".join(index) + b"".join(payload)


def write(path, data):
    with open(path + ".part", "wb") as f:
        f.write(data)
    os.replace(path + ".part", path)


def bilinear(read, per, lat, lon):
    """Height at (lat, lon) from pixel-centre samples; read(j, i) -> value or None."""
    y, x = lat * per - 0.5, lon * per - 0.5
    j0, i0 = int(np.floor(y)), int(np.floor(x))
    fy, fx = y - j0, x - i0
    s = [read(j0, i0), read(j0, i0 + 1), read(j0 + 1, i0), read(j0 + 1, i0 + 1)]
    if any(v is None for v in s):
        return None
    south = s[0] + (s[1] - s[0]) * fx
    north = s[2] + (s[3] - s[2]) * fx
    return south + (north - south) * fy


def main():
    ap = argparse.ArgumentParser()
    ap.add_argument("prepared"); ap.add_argument("out")
    ap.add_argument("--budget", type=float, default=1e9)
    ap.add_argument("--checks", type=int, default=300)
    ap.add_argument("--checkpoints", default="checkpoints.csv", help="name of the check file written in OUT")
    a = ap.parse_args()
    deadline = time.time() + a.budget
    for l in PER_DEGREE:
        os.makedirs(os.path.join(a.out, f"L{l}"), exist_ok=True)

    # Levels 0 and 1: one GeoTIFF cell -> one .ster cell.
    for level, folder in SOURCE.items():
        tifs = sorted(glob.glob(os.path.join(a.prepared, folder, "N*_E*.tif")))
        for k, tif in enumerate(tifs):
            name = os.path.basename(tif)
            lat, lon = int(name[1:3]), int(name[5:8])
            out = os.path.join(a.out, f"L{level}", ster_name(lat, lon))
            if os.path.exists(out):
                continue
            if time.time() > deadline:
                print(f"L{level}: {k}/{len(tifs)} cells, out of time", flush=True)
                return 3
            with rasterio.open(tif) as src:
                write(out, encode(src.read(1), level, lat, lon))
        print(f"L{level}: {len(tifs)} cells", flush=True)

    # Level 2: cut the 450 m theatre grid per degree.
    with rasterio.open(os.path.join(a.prepared, "elevation-450m.tif")) as src:
        g = src.read(1)
        west, north = round(src.bounds.left), round(src.bounds.top)
    n = PER_DEGREE[2]
    count = 0
    for r in range(g.shape[0] // n):
        for c in range(g.shape[1] // n):
            lat, lon = north - 1 - r, west + c
            out = os.path.join(a.out, "L2", ster_name(lat, lon))
            if not os.path.exists(out):
                write(out, encode(np.ascontiguousarray(g[r * n:(r + 1) * n, c * n:(c + 1) * n]), 2, lat, lon))
            count += 1
    print(f"L2: {count} cells", flush=True)

    # Cross-check points, computed from the GeoTIFF sources (not from the .ster files).
    rng = random.Random(20261118)
    lines = ["level,lat,lon,expected_m"]
    cache = {}

    def reader(level):
        per = PER_DEGREE[level]

        def read(j, i):
            lat, lon = j // per, i // per
            key = (level, lat, lon)
            if key not in cache:
                if level == 2:
                    r0, c0 = (north - 1 - lat) * n, (lon - west) * n
                    ok = 0 <= r0 < g.shape[0] and 0 <= c0 < g.shape[1]
                    cache[key] = g[r0:r0 + n, c0:c0 + n] if ok else None
                else:
                    p = os.path.join(a.prepared, SOURCE[level], f"N{lat:02d}_E{lon:03d}.tif")
                    cache[key] = rasterio.open(p).read(1) if os.path.exists(p) else None
            cell = cache[key]
            if cell is None:
                return None
            return float(cell[per - 1 - (j % per), i % per])
        return read

    # Check boxes (south, north, west, east): the combat zone (30 m cells) and the theatre.
    c30 = [os.path.basename(p) for p in glob.glob(os.path.join(a.prepared, "cells30", "N*_E*.tif"))]
    la, lo = [int(x[1:3]) for x in c30], [int(x[5:8]) for x in c30]
    south = north - g.shape[0] // n
    full = (south, north, west, west + g.shape[1] // n)
    boxes = {0: (min(la), max(la) + 1, min(lo), max(lo) + 1) if c30 else full, 1: full, 2: full}
    for level, (s, nn, w, e) in boxes.items():
        read, done = reader(level), 0
        while done < a.checks // 3:
            lat, lon = rng.uniform(s, nn), rng.uniform(w, e)
            if level == 0 and done % 5 == 0:
                # Every fifth point sits on a cell or tile edge, where the reader crosses files.
                lon = round(lon) + rng.choice([-1, 1]) * 0.2 / 3600
            h = bilinear(read, PER_DEGREE[level], lat, lon)
            if h is None:
                continue
            lines.append(f"{level},{lat:.9f},{lon:.9f},{h:.6f}")
            done += 1
            if len(cache) > 12:
                cache.clear()
    with open(os.path.join(a.out, a.checkpoints), "w") as f:
        f.write("\n".join(lines) + "\n")
    print(f"checkpoints: {len(lines) - 1}", flush=True)
    sizes = {l: sum(os.path.getsize(p) for p in glob.glob(os.path.join(a.out, f"L{l}", "*.ster"))) for l in PER_DEGREE}
    print("sizes MB: " + ", ".join(f"L{l} {v / 1e6:.0f}" for l, v in sizes.items()), flush=True)
    return 0


if __name__ == "__main__":
    sys.exit(main())
