#!/usr/bin/env python3
"""STORM lot P2.2: build the merged land + sea elevation grids of a theatre.

Usage: prepare_theatre.py SOURCES OUT [--theatre NAME] [--only 90|30|450|manifest] [--budget SECONDS]

SOURCES is the folder filled by storm-geo-download.ps1 (dem30/, dem90/, bathy/, vector/).
OUT receives:
  cells90/N{lat}_E{lon}.tif  3 arc-second cells (about 90 m), one per degree, whole theatre
  cells30/N{lat}_E{lon}.tif  1 arc-second cells (about 30 m), one per degree, combat zone
  elevation-90m.vrt, elevation-30m.vrt  mosaics of the cells (GDAL virtual rasters)
  elevation-450m.tif         15 arc-second grid, 5 x 5 mean of the 90 m cells
  manifest.json              grids, sources (name, size, md5), merge rule, outputs (md5)

The run is resumable: cells already written are skipped, source hashes are cached, and
--budget stops cleanly after that many seconds (exit code 3 = run again to continue).

All grids: EPSG:4326, int16 metres, heights above the geoid (EGM2008) on land and depths
below mean sea level at sea (negative). No nodata value: every cell is defined.

Merge rule (per cell, after bilinear resampling of each source onto the target grid):
  - land DEM present and not sea  -> DEM (Copernicus DSM, sea is flattened to exactly 0)
  - otherwise bathymetry defined   -> min(bathymetry, 0) (EMODnet DTM mean depth)
  - otherwise                      -> 0
A DEM cell counts as sea when |h| < 0.05 m, which only happens on the flattened sea surface.

Processing is done one degree cell at a time, so memory stays below a few hundred MB.
"""
import argparse, datetime, glob, hashlib, json, os, sys, time

import numpy as np
import rasterio
from rasterio.transform import from_origin
from rasterio.warp import reproject, Resampling
from rasterio.windows import Window

VERSION = 1
import theatres

NAME = "baltique"
THEATRE = dict(theatres.THEATRES[NAME]["theatre"])   # whole theatre (E8)
COMBAT = dict(theatres.THEATRES[NAME]["combat"])     # combat zone (decision of P, 17/11/2026)
GRIDS = {
    "90": dict(box=THEATRE, per_degree=1200, dem="dem90", file="elevation-90m.tif", block=400),
    "30": dict(box=COMBAT, per_degree=3600, dem="dem30", file="elevation-30m.tif", block=400),
}
SEA_EPS = 0.05


def index(folder):
    """Bounds of every GeoTIFF in a folder, sorted by name."""
    out = []
    for path in sorted(glob.glob(os.path.join(folder, "*.tif"))):
        with rasterio.open(path) as src:
            b = src.bounds
            out.append((path, b.left, b.bottom, b.right, b.top))
    return out


def resample(sources, lon0, lat1, n, res, pad=0.02):
    """Bilinear mosaic of the sources intersecting the cell, NaN where none covers it."""
    dst = np.full((n, n), np.nan, dtype=np.float32)
    lon1, lat0 = lon0 + n * res, lat1 - n * res
    transform = from_origin(lon0, lat1, res, res)
    for path, w, s, e, nn in sources:
        if e < lon0 - pad or w > lon1 + pad or nn < lat0 - pad or s > lat1 + pad:
            continue
        with rasterio.open(path) as src:
            part = np.full((n, n), np.nan, dtype=np.float32)
            reproject(rasterio.band(src, 1), part, src_nodata=np.nan, dst_transform=transform,
                      dst_crs="EPSG:4326", dst_nodata=np.nan, resampling=Resampling.bilinear,
                      num_threads=2)
            # Tiles only overlap by half a cell at their edges: first come, first kept.
            fill = np.isnan(dst) & ~np.isnan(part)
            dst[fill] = part[fill]
    return dst


def merge(dem, bathy):
    out = np.zeros(dem.shape, dtype=np.float32)
    land = ~np.isnan(dem) & (np.abs(dem) >= SEA_EPS)
    out[land] = dem[land]
    sea = ~land & ~np.isnan(bathy)
    out[sea] = np.minimum(bathy[sea], 0.0)
    return np.clip(np.rint(out), -32768, 32767).astype(np.int16)


def profile(width, height, west, north, res, block):
    return dict(driver="GTiff", width=width, height=height, count=1, dtype="int16",
                crs="EPSG:4326", transform=from_origin(west, north, res, res), tiled=True,
                blockxsize=block, blockysize=block, compress="deflate", predictor=2, zlevel=6)


class OutOfTime(Exception):
    pass


def cell_name(lat, lon):
    return f"N{lat:02d}_E{lon:03d}.tif"


def cells(key):
    box = GRIDS[key]["box"]
    for lat in range(box["north"] - 1, box["south"] - 1, -1):
        for lon in range(box["west"], box["east"]):
            yield lat, lon


def build(key, src_dir, out_dir, bathy, log, deadline):
    g = GRIDS[key]
    n = g["per_degree"]
    res = 1.0 / n
    folder = os.path.join(out_dir, f"cells{key}")
    os.makedirs(folder, exist_ok=True)
    dem = index(os.path.join(src_dir, g["dem"]))
    todo = [(lat, lon) for lat, lon in cells(key) if not os.path.exists(os.path.join(folder, cell_name(lat, lon)))]
    total = len(list(cells(key)))
    for k, (lat, lon) in enumerate(todo):
        if time.time() > deadline:
            log(f"cells{key}: {total - len(todo) + k}/{total} done, out of time")
            raise OutOfTime
        cell = merge(resample(dem, lon, lat + 1, n, res), resample(bathy, lon, lat + 1, n, res))
        path = os.path.join(folder, cell_name(lat, lon))
        with rasterio.open(path + ".part", "w", **profile(n, n, lon, lat + 1, res, g["block"])) as dst:
            dst.write(cell, 1)
        os.replace(path + ".part", path)
    log(f"cells{key}: {total}/{total} done")
    write_vrt(key, out_dir)


def write_vrt(key, out_dir):
    """Hand-written GDAL VRT mosaic: every cell is n x n pixels at a whole-degree offset."""
    g = GRIDS[key]
    box, n = g["box"], g["per_degree"]
    w, h = (box["east"] - box["west"]) * n, (box["north"] - box["south"]) * n
    res = 1.0 / n
    parts = [f'<VRTDataset rasterXSize="{w}" rasterYSize="{h}">',
             '  <SRS>EPSG:4326</SRS>',
             f'  <GeoTransform>{box["west"]}, {res!r}, 0, {box["north"]}, 0, {-res!r}</GeoTransform>',
             '  <VRTRasterBand dataType="Int16" band="1">']
    for lat, lon in cells(key):
        x, y = (lon - box["west"]) * n, (box["north"] - 1 - lat) * n
        parts.append(f'    <SimpleSource><SourceFilename relativeToVRT="1">cells{key}/{cell_name(lat, lon)}</SourceFilename>'
                     f'<SourceBand>1</SourceBand><SrcRect xOff="0" yOff="0" xSize="{n}" ySize="{n}"/>'
                     f'<DstRect xOff="{x}" yOff="{y}" xSize="{n}" ySize="{n}"/></SimpleSource>')
    parts += ['  </VRTRasterBand>', '</VRTDataset>', '']
    with open(os.path.join(out_dir, f"elevation-{key}m.vrt"), "w", encoding="utf-8") as f:
        f.write("\n".join(parts))


def build_450(out_dir, log):
    box = THEATRE
    n = GRIDS["90"]["per_degree"] // 5
    path = os.path.join(out_dir, "elevation-450m.tif")
    w, h = (box["east"] - box["west"]) * n, (box["north"] - box["south"]) * n
    with rasterio.open(path + ".part", "w", **profile(w, h, box["west"], box["north"], 5.0 / GRIDS["90"]["per_degree"], 240)) as dst:
        for lat, lon in cells("90"):
            with rasterio.open(os.path.join(out_dir, "cells90", cell_name(lat, lon))) as src:
                a = src.read(1).astype(np.float32)
            m = a.reshape(n, 5, n, 5).mean(axis=(1, 3))
            dst.write(np.rint(m).astype(np.int16), 1,
                      window=Window((lon - box["west"]) * n, (box["north"] - 1 - lat) * n, n, n))
    os.replace(path + ".part", path)
    log("elevation-450m.tif: done")


def md5(path):
    h = hashlib.md5()
    with open(path, "rb") as f:
        for chunk in iter(lambda: f.read(1 << 22), b""):
            h.update(chunk)
    return h.hexdigest()


def stats(paths):
    lo, hi, sea, total = 32767, -32768, 0, 0
    for p in paths:
        with rasterio.open(p) as src:
            a = src.read(1)
        lo, hi = min(lo, int(a.min())), max(hi, int(a.max()))
        sea += int((a < 0).sum()); total += a.size
    return dict(min_m=lo, max_m=hi, sea_fraction=round(sea / total, 4))


def manifest(src_dir, out_dir, log, deadline):
    cache_path = os.path.join(out_dir, "md5-cache.json")
    cache = json.load(open(cache_path, encoding="utf-8")) if os.path.exists(cache_path) else {}

    def hashed(p, rel):
        st = os.stat(p)
        key = f"{rel}|{st.st_size}|{int(st.st_mtime)}"
        if key not in cache:
            if time.time() > deadline:
                json.dump(cache, open(cache_path, "w", encoding="utf-8"))
                log(f"manifest: {len(cache)} files hashed, out of time")
                raise OutOfTime
            cache[key] = md5(p)
        return cache[key]

    sources = []
    for sub in ("dem90", "dem30", "bathy", "vector"):
        for p in sorted(glob.glob(os.path.join(src_dir, sub, "*"))):
            rel = f"{sub}/{os.path.basename(p)}"
            # The vector extracts (several GB) are identified by their Protomaps build date and size.
            digest = None if p.endswith(".pmtiles") else hashed(p, "src/" + rel)
            sources.append(dict(file=rel, bytes=os.path.getsize(p), md5=digest))
    outputs = {}
    for key in ("90", "30"):
        paths = [os.path.join(out_dir, f"cells{key}", cell_name(lat, lon)) for lat, lon in cells(key)]
        outputs[f"elevation-{key}m"] = dict(
            cells={os.path.basename(p): hashed(p, f"out/cells{key}/{os.path.basename(p)}") for p in paths},
            bytes=sum(os.path.getsize(p) for p in paths), **stats(paths))
    p450 = os.path.join(out_dir, "elevation-450m.tif")
    outputs["elevation-450m"] = dict(md5=md5(p450), bytes=os.path.getsize(p450), **stats([p450]))
    json.dump(cache, open(cache_path, "w", encoding="utf-8"))
    m = dict(
        theatre=NAME, format=VERSION,
        created=datetime.datetime.now(datetime.timezone.utc).isoformat(timespec="seconds"),
        tool=f"tools/geo/prepare_theatre.py v{VERSION}",
        grids=dict(theatre=THEATRE, combat=COMBAT, crs="EPSG:4326", unit="m (int16)",
                   cell="1 x 1 degree, file N{lat}_E{lon}.tif named after its south-west corner",
                   resolution={"90": "3 arc-seconds", "30": "1 arc-second", "450": "15 arc-seconds"},
                   vertical="land: EGM2008 geoid (Copernicus DEM); sea: EMODnet DTM, mean sea level"),
        merge_rule=__doc__.split("Merge rule")[1].split("Processing")[0].strip(" :\n"),
        attribution={
            "dem": "Copernicus DEM GLO-30 / GLO-90, (c) DLR e.V. 2010-2014 and (c) Airbus Defence and Space GmbH 2014-2018, provided under COPERNICUS by the European Union and ESA",
            "bathy": "EMODnet Bathymetry Consortium, EMODnet Digital Bathymetry (DTM), WCS coverage emodnet:mean",
            "vector": "Protomaps basemap, (c) OpenStreetMap contributors, ODbL",
        },
        sources=sources, outputs=outputs)
    with open(os.path.join(out_dir, "manifest.json"), "w", encoding="utf-8") as f:
        json.dump(m, f, indent=1, ensure_ascii=False)
    for k, v in outputs.items():
        log(f"{k}: {v['min_m']}..{v['max_m']} m, sea {v['sea_fraction']:.1%}, {v['bytes'] / 1e6:.0f} MB")


def main():
    ap = argparse.ArgumentParser()
    ap.add_argument("sources"); ap.add_argument("out")
    ap.add_argument("--only", choices=["90", "30", "450", "manifest"])
    ap.add_argument("--theatre", default="baltique", help="theatre name in theatres.py (default baltique)")
    ap.add_argument("--budget", type=float, default=1e9, help="seconds before a clean stop")
    a = ap.parse_args()
    global NAME
    NAME = a.theatre
    t = theatres.get(NAME)
    THEATRE.clear(); THEATRE.update(t["theatre"])
    COMBAT.clear(); COMBAT.update(t["combat"])
    deadline = time.time() + a.budget
    os.makedirs(a.out, exist_ok=True)
    logf = open(os.path.join(a.out, "prepare.log"), "a", encoding="utf-8")

    def log(msg):
        line = f"{datetime.datetime.now():%Y-%m-%d %H:%M:%S}  {msg}"
        print(line, flush=True); logf.write(line + "\n"); logf.flush()

    bathy = index(os.path.join(a.sources, "bathy"))
    steps = [a.only] if a.only else ["90", "30", "450", "manifest"]
    try:
        for s in steps:
            if s in GRIDS:
                build(s, a.sources, a.out, bathy, log, deadline)
            elif s == "450":
                if not os.path.exists(os.path.join(a.out, "elevation-450m.tif")) or a.only:
                    build_450(a.out, log)
            else:
                manifest(a.sources, a.out, log, deadline)
    except OutOfTime:
        return 3
    log("complete")
    return 0


if __name__ == "__main__":
    sys.exit(main())
