#!/usr/bin/env python3
"""STORM lot P2.5: elevation display tiles (Terrarium, lossless WebP) for MapLibre, packed as PMTiles.

Usage: build_display_tiles.py PREPARED OUT.pmtiles [--maxzoom 11] [--budget SECONDS]

PREPARED is the output of prepare_theatre.py. Web Mercator tiles of 256 px over the theatre:
  z0-7   from elevation-450m.tif (average resampling)
  z8-11  from elevation-90m.vrt  (average below z10, bilinear from z10),
         overlaid from z10 by elevation-30m.vrt over the combat zone.
Terrarium encoding (MapLibre `raster-dem`, encoding "terrarium"):
  h = R * 256 + G + B / 256 - 32768   (metres; sea floor negative).
Heights are rounded to the metre (B = 0): enough for display, and lossless WebP tiles are
then about 6 times smaller than with centimetre noise in the blue channel (14 KB vs 82 KB).
Resumable: tiles go first into OUT.work-webp/z/x/y.webp (files, which also suit shared folders); --budget stops cleanly (exit code 3);
the PMTiles archive is written once every tile exists.
"""
import argparse, glob, io, math, multiprocessing as mp, os, sys, time

import numpy as np
import rasterio
from PIL import Image
from rasterio.transform import from_bounds
from rasterio.warp import reproject, Resampling

# Extents of the theatre and of its 30 m combat zone: read from the prepared grids (main, init).
THEATRE = [9.0, 53.0, 31.0, 66.0]
COMBAT = [17.0, 53.0, 29.0, 60.0]
HALF = 20037508.342789244          # half the Web Mercator world width (m)
SIZE = 256


def tile_x(lon, z):
    return int((lon + 180.0) / 360.0 * (1 << z))


def tile_y(lat, z):
    r = math.radians(lat)
    return int((1.0 - math.log(math.tan(r) + 1.0 / math.cos(r)) / math.pi) / 2.0 * (1 << z))


def tiles(maxzoom):
    w, s, e, n = THEATRE
    for z in range(maxzoom + 1):
        for x in range(tile_x(w, z), tile_x(e - 1e-9, z) + 1):
            for y in range(tile_y(n, z), tile_y(s + 1e-9, z) + 1):
                yield z, x, y


def tile_bounds(z, x, y):
    size = 2 * HALF / (1 << z)
    return (-HALF + x * size, HALF - (y + 1) * size, -HALF + (x + 1) * size, HALF - y * size)


def intersects(z, x, y, box):
    lon0 = x / (1 << z) * 360.0 - 180.0
    lon1 = (x + 1) / (1 << z) * 360.0 - 180.0
    lat = lambda t: math.degrees(math.atan(math.sinh(math.pi * (1 - 2 * t / (1 << z)))))
    return lon1 > box[0] and lon0 < box[2] and lat(y) > box[1] and lat(y + 1) < box[3]


SOURCES = {}


def init(prepared):
    SOURCES["450"] = rasterio.open(os.path.join(prepared, "elevation-450m.tif"))
    SOURCES["90"] = rasterio.open(os.path.join(prepared, "elevation-90m.vrt"))
    SOURCES["30"] = rasterio.open(os.path.join(prepared, "elevation-30m.vrt"))
    b = SOURCES["30"].bounds
    COMBAT[:] = [b.left, b.bottom, b.right, b.top]


def warp(src, z, x, y, resampling):
    dst = np.full((SIZE, SIZE), np.nan, dtype=np.float32)
    reproject(rasterio.band(src, 1), dst, src_nodata=None, dst_transform=from_bounds(*tile_bounds(z, x, y), SIZE, SIZE),
              dst_crs="EPSG:3857", dst_nodata=np.nan, resampling=resampling)
    return dst


def render(job):
    z, x, y = job
    if z <= 7:
        h = warp(SOURCES["450"], z, x, y, Resampling.average)
    else:
        h = warp(SOURCES["90"], z, x, y, Resampling.average if z < 10 else Resampling.bilinear)
        if z >= 10 and intersects(z, x, y, COMBAT):
            fine = warp(SOURCES["30"], z, x, y, Resampling.bilinear)
            ok = ~np.isnan(fine)
            h[ok] = fine[ok]
    h = np.nan_to_num(h, nan=0.0)                              # outside the theatre: sea level
    v = np.clip(np.rint(h) + 32768.0, 0, 65535).astype(np.int64)
    rgb = np.dstack([v // 256, v % 256, np.zeros_like(v)]).astype(np.uint8)
    buf = io.BytesIO()
    Image.fromarray(rgb, "RGB").save(buf, format="WEBP", lossless=True, quality=100, method=4)
    return z, x, y, buf.getvalue()


def work_path(work, z, x, y):
    return os.path.join(work, str(z), str(x), f"{y}.webp")


def pack(work, out, maxzoom, name="baltique"):
    from pmtiles.tile import zxy_to_tileid, TileType, Compression
    from pmtiles.writer import Writer
    rows = sorted((zxy_to_tileid(z, x, y), work_path(work, z, x, y)) for z, x, y in tiles(maxzoom))
    w, s, e, n = THEATRE
    with open(out + ".part", "wb") as f:
        wr = Writer(f)
        for tid, path in rows:
            with open(path, "rb") as t:
                wr.write_tile(tid, t.read())
        wr.finalize(
            {"tile_type": TileType.WEBP, "tile_compression": Compression.NONE,
             "min_zoom": 0, "max_zoom": maxzoom,
             "min_lon_e7": int(w * 1e7), "min_lat_e7": int(s * 1e7), "max_lon_e7": int(e * 1e7), "max_lat_e7": int(n * 1e7),
             "center_zoom": 6, "center_lon_e7": int((w + e) / 2 * 1e7), "center_lat_e7": int((s + n) / 2 * 1e7)},
            {"name": f"STORM {name} elevation", "format": "webp", "encoding": "terrarium",
             "attribution": "Copernicus DEM (c) DLR, Airbus, ESA/EU; EMODnet Bathymetry",
             "description": "Land + sea elevation, Terrarium encoding, built by tools/geo/build_display_tiles.py"})
    os.replace(out + ".part", out)
    return len(rows)


def main():
    ap = argparse.ArgumentParser()
    ap.add_argument("prepared"); ap.add_argument("out")
    ap.add_argument("--maxzoom", type=int, default=11)
    ap.add_argument("--budget", type=float, default=1e9)
    ap.add_argument("--pack-to", help="write the archive here first (fast local disk), then copy it to OUT yourself")
    a = ap.parse_args()
    with rasterio.open(os.path.join(a.prepared, "elevation-450m.tif")) as src:
        THEATRE[:] = [round(src.bounds.left), round(src.bounds.bottom), round(src.bounds.right), round(src.bounds.top)]
    # Theatre name from the archive name: display/<theatre>-elevation.pmtiles.
    name = os.path.basename(a.out).split("-elevation")[0]
    deadline = time.time() + a.budget
    work = a.out + ".work-webp"
    todo = [t for t in tiles(a.maxzoom) if not os.path.exists(work_path(work, *t))]
    total = sum(1 for _ in tiles(a.maxzoom))
    print(f"tiles: {total} in all, {total - len(todo)} done, {len(todo)} to do", flush=True)
    if todo:
        n = 0
        with mp.Pool(os.cpu_count() or 2, initializer=init, initargs=(a.prepared,)) as pool:
            for z, x, y, data in pool.imap_unordered(render, todo, chunksize=8):
                path = work_path(work, z, x, y)
                os.makedirs(os.path.dirname(path), exist_ok=True)
                with open(path + ".part", "wb") as f:
                    f.write(data)
                os.replace(path + ".part", path)
                n += 1
                if n % 100 == 0 and time.time() > deadline:
                    pool.terminate()
                    break
        left = len(todo) - n
        if left:
            print(f"out of time: {n} tiles written, {left} left", flush=True)
            return 3
    target = a.pack_to or a.out
    count = pack(work, target, a.maxzoom, name)
    size = os.path.getsize(target)
    print(f"done: {count} tiles, {size / 1e6:.0f} MB -> {target}", flush=True)
    return 0


if __name__ == "__main__":
    sys.exit(main())
