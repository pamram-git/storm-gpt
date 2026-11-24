#!/usr/bin/env python3
"""STORM lot P3.5: land-cover display tiles (palette PNG) for MapLibre, packed as PMTiles.

Usage: build_cover_tiles.py SOURCES OUT.pmtiles [--maxzoom 11] [--budget SECONDS] [--pack-to PATH]

SOURCES holds worldcover/ (ESA WorldCover 2021 v200, 3x3 degree tiles, 10 m). Web Mercator tiles
of 256 px over the WorldCover extent, majority ("mode") resampling, one colour per class; water
and no data are transparent (the base map draws water). Resumable like build_display_tiles.py:
tiles go first to OUT.work-png/z/x/y.png, --budget stops cleanly (exit code 3), the archive is
written once every tile exists.
"""
import argparse, glob, io, math, multiprocessing as mp, os, sys, time

import numpy as np
import rasterio
from PIL import Image
from rasterio.transform import from_bounds
from rasterio.warp import reproject, Resampling

from build_display_tiles import tile_x, tile_y, tile_bounds, SIZE

# WorldCover class -> RGB (water 80 and no data 0 transparent).
COLOURS = {10: (45, 106, 45), 20: (140, 154, 60), 30: (184, 201, 106), 40: (227, 208, 122), 50: (154, 90, 90),
           60: (200, 184, 154), 70: (240, 240, 240), 90: (79, 158, 160), 95: (47, 143, 111), 100: (168, 176, 144)}
PALETTE = [0, 0, 0] + [c for k in sorted(COLOURS) for c in COLOURS[k]]
INDEX = np.zeros(256, dtype=np.uint8)
for n, k in enumerate(sorted(COLOURS), start=1):
    INDEX[k] = n

SRC = []
BOX = [None]


def init(sources):
    for p in sorted(glob.glob(os.path.join(sources, "worldcover", "ESA_WorldCover_10m_2021_v200_N*E*_Map.tif"))):
        SRC.append(rasterio.open(p))


def extent(sources):
    w = s = 1e9
    e = n = -1e9
    for p in glob.glob(os.path.join(sources, "worldcover", "ESA_WorldCover_10m_2021_v200_N*E*_Map.tif")):
        b = os.path.basename(p).split("_")[5]
        lat, lon = int(b[1:3]), int(b[4:7])
        w, s, e, n = min(w, lon), min(s, lat), max(e, lon + 3), max(n, lat + 3)
    return w, s, e, n


def tiles(box, maxzoom, minzoom=5):
    w, s, e, n = box
    for z in range(minzoom, maxzoom + 1):
        for x in range(tile_x(w, z), tile_x(e - 1e-9, z) + 1):
            for y in range(tile_y(n, z), tile_y(s + 1e-9, z) + 1):
                yield z, x, y


def render(job):
    z, x, y = job
    out = np.zeros((SIZE, SIZE), dtype=np.uint8)
    tr = from_bounds(*tile_bounds(z, x, y), SIZE, SIZE)
    lon0, lon1 = x / (1 << z) * 360.0 - 180.0, (x + 1) / (1 << z) * 360.0 - 180.0
    lat = lambda t: math.degrees(math.atan(math.sinh(math.pi * (1 - 2 * t / (1 << z)))))
    lat0, lat1 = lat(y + 1), lat(y)
    for src in SRC:
        b = src.bounds
        if b.right <= lon0 or b.left >= lon1 or b.top <= lat0 or b.bottom >= lat1:
            continue
        part = np.zeros((SIZE, SIZE), dtype=np.uint8)
        reproject(rasterio.band(src, 1), part, src_nodata=0, dst_transform=tr, dst_crs="EPSG:3857", dst_nodata=0,
                  resampling=Resampling.mode)
        out[out == 0] = part[out == 0]
    img = Image.fromarray(INDEX[out], "P")
    img.putpalette(PALETTE)
    buf = io.BytesIO()
    img.save(buf, format="PNG", transparency=0, optimize=True)
    return z, x, y, buf.getvalue()


def work_path(work, z, x, y):
    return os.path.join(work, str(z), str(x), f"{y}.png")


def pack(work, out, box, maxzoom, name="baltique"):
    from pmtiles.tile import zxy_to_tileid, TileType, Compression
    from pmtiles.writer import Writer
    rows = sorted((zxy_to_tileid(z, x, y), work_path(work, z, x, y)) for z, x, y in tiles(box, maxzoom))
    w, s, e, n = box
    with open(out + ".part", "wb") as f:
        wr = Writer(f)
        for tid, path in rows:
            with open(path, "rb") as t:
                wr.write_tile(tid, t.read())
        wr.finalize(
            {"tile_type": TileType.PNG, "tile_compression": Compression.NONE, "min_zoom": 5, "max_zoom": maxzoom,
             "min_lon_e7": int(w * 1e7), "min_lat_e7": int(s * 1e7), "max_lon_e7": int(e * 1e7), "max_lat_e7": int(n * 1e7),
             "center_zoom": 7, "center_lon_e7": int((w + e) / 2 * 1e7), "center_lat_e7": int((s + n) / 2 * 1e7)},
            {"name": f"STORM {name} land cover", "format": "png",
             "attribution": "ESA WorldCover 2021 v200 (CC BY 4.0)",
             "description": "WorldCover classes, built by tools/geo/build_cover_tiles.py"})
    os.replace(out + ".part", out)
    return len(rows)


def main():
    ap = argparse.ArgumentParser()
    ap.add_argument("sources"); ap.add_argument("out")
    ap.add_argument("--maxzoom", type=int, default=11)
    ap.add_argument("--budget", type=float, default=1e9)
    ap.add_argument("--pack-to")
    a = ap.parse_args()
    deadline = time.time() + a.budget
    box = extent(a.sources)
    work = a.out + ".work-png"
    todo = [t for t in tiles(box, a.maxzoom) if not os.path.exists(work_path(work, *t))]
    total = sum(1 for _ in tiles(box, a.maxzoom))
    print(f"tiles: {total} in all, {total - len(todo)} done, {len(todo)} to do", flush=True)
    if todo:
        n = 0
        with mp.Pool(os.cpu_count() or 2, initializer=init, initargs=(a.sources,)) as pool:
            for z, x, y, data in pool.imap_unordered(render, todo, chunksize=4):
                path = work_path(work, z, x, y)
                os.makedirs(os.path.dirname(path), exist_ok=True)
                with open(path + ".part", "wb") as f:
                    f.write(data)
                os.replace(path + ".part", path)
                n += 1
                if n % 20 == 0 and time.time() > deadline:
                    pool.terminate()
                    break
        left = len(todo) - n
        if left:
            print(f"out of time: {n} tiles written, {left} left", flush=True)
            return 3
    target = a.pack_to or a.out
    count = pack(work, target, box, a.maxzoom, os.path.basename(a.out).split("-landcover")[0])
    print(f"done: {count} tiles, {os.path.getsize(target) / 1e6:.0f} MB -> {target}", flush=True)
    return 0


if __name__ == "__main__":
    sys.exit(main())
