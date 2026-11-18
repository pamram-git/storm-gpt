#!/usr/bin/env python3
"""STORM lot P3.8: monthly climatology of temperature, salinity and sound speed of the Baltic.

Usage: build_ocean_grid.py OCEAN_DIR OUT.stoc [--budget SECONDS]

OCEAN_DIR holds the Copernicus Marine Baltic reanalysis (cmems_mod_bal_phy_my_P1M-m), one
file per year bal_phy_my_P1M_TS_YYYY.nc (netCDF-4: thetao, so; 12 months, 56 levels, 1' x 100").
For each calendar month, temperature and salinity are averaged over the years present, on a grid
of 3' x 200" (about 5.6 x 3.4 km) and 25 of the model levels (0.5 to 449 m). Sound speed comes
from Medwin's formula (valid 0-35 degC, 0-45 psu, 0-1000 m, about 0.2 m/s from the UNESCO equation
in Baltic conditions).

Partial sums go to --work (default OUT.work/; one compressed file per year, resumable; --budget
stops cleanly, exit code 3).

Output (little-endian):
  magic "STORMOCN" | version u32 = 1 | months u32 | nlat u32 | nlon u32 | nlev u32
  lat0 f64 | dlat f64 | lon0 f64 | dlon f64 | depths f32[nlev] | years u32 | first_year u32
  index: 3 x months x { offset u64 | len u32 }, then one zlib block per (field, month):
  int16 [nlat][nlon][nlev]; fields: sound speed (c - 1400) * 20, temperature * 100, salinity * 100;
  -32768 = no water (land or below the sea floor). Blocks decode one month at a time.
Rows run northwards from lat0, columns eastwards from lon0 (cell centres).
"""
import argparse, glob, os, struct, sys, time, zlib

import h5py
import numpy as np

LEVELS = [0, 2, 5, 8, 11, 14, 16, 18, 20, 22, 23, 24, 25, 26, 27, 28, 29, 30, 31, 32, 33, 35, 37, 39, 44]
STRIDE = (3, 2)
NODATA = -32768


def medwin(t, s, z):
    return 1449.2 + 4.6 * t - 0.055 * t ** 2 + 0.00029 * t ** 3 + (1.34 - 0.010 * t) * (s - 35.0) + 0.016 * z


def year_sums(path):
    with h5py.File(path, "r") as f:
        T, S = f["thetao"], f["so"]
        fill = T.attrs.get("_FillValue", np.array([-999.0]))[0]
        out = []
        for m in range(T.shape[0]):
            t = T[m][LEVELS, ::STRIDE[0], ::STRIDE[1]].astype(np.float64)
            s = S[m][LEVELS, ::STRIDE[0], ::STRIDE[1]].astype(np.float64)
            ok = (t != fill) & (s != fill) & np.isfinite(t) & np.isfinite(s) & (s >= 0)
            out.append((np.where(ok, t, 0.0).astype(np.float32), np.where(ok, s, 0.0).astype(np.float32), ok.astype(np.uint8)))
        lat, lon, depth = f["latitude"][::STRIDE[0]], f["longitude"][::STRIDE[1]], f["depth"][LEVELS]
    return out, lat, lon, depth


def main():
    ap = argparse.ArgumentParser()
    ap.add_argument("ocean"); ap.add_argument("out")
    ap.add_argument("--budget", type=float, default=1e9)
    ap.add_argument("--work")
    a = ap.parse_args()
    deadline = time.time() + a.budget
    work = a.work or a.out + ".work"
    os.makedirs(work, exist_ok=True)
    files = sorted(glob.glob(os.path.join(a.ocean, "bal_phy_my_P1M_TS_*.nc")))
    for p in files:
        year = os.path.basename(p)[-7:-3]
        part = os.path.join(work, f"{year}.npz")
        if os.path.exists(part):
            continue
        if time.time() > deadline:
            print("out of time", flush=True)
            return 3
        sums, lat, lon, depth = year_sums(p)
        np.savez_compressed(part + ".tmp.npz", t=np.stack([x[0] for x in sums]), s=np.stack([x[1] for x in sums]),
                 n=np.stack([x[2] for x in sums]), lat=lat, lon=lon, depth=depth)
        os.replace(part + ".tmp.npz", part)
        print(f"{year}: done", flush=True)
    parts = sorted(glob.glob(os.path.join(work, "*.npz")))
    t = s = n = None
    for p in parts:
        d = np.load(p)
        if t is None:
            t, s, n = d["t"].astype(np.float64), d["s"].astype(np.float64), d["n"].astype(np.int32)
            lat, lon, depth = d["lat"], d["lon"], d["depth"]
        else:
            t += d["t"]; s += d["s"]; n += d["n"].astype(np.int32)
    # Water only where every year of the month has a value (the sea floor is the same each year).
    full = n == len(parts)
    tm, sm = np.where(full, t / np.maximum(n, 1), np.nan), np.where(full, s / np.maximum(n, 1), np.nan)
    z = depth.astype(np.float64)[None, :, None, None]
    c = medwin(tm, sm, z)
    def enc(x, scale, off=0.0):
        v = np.round((x - off) * scale)
        return np.where(np.isfinite(v), np.clip(v, -32767, 32767), NODATA).astype("<i2")
    # [month][lev][lat][lon] -> [month][lat][lon][lev]
    arrays = [enc(c, 20.0, 1400.0), enc(tm, 100.0), enc(sm, 100.0)]
    data = np.stack([np.transpose(x, (0, 2, 3, 1)) for x in arrays])
    months, nlev, nlat, nlon = tm.shape
    head = b"STORMOCN" + struct.pack("<IIIII", 1, months, nlat, nlon, nlev)
    head += struct.pack("<dddd", float(lat[0]), float(lat[1] - lat[0]), float(lon[0]), float(lon[1] - lon[0]))
    head += depth.astype("<f4").tobytes() + struct.pack("<II", len(parts), int(os.path.basename(parts[0])[:4]))
    blocks = [zlib.compress(np.ascontiguousarray(data[k, m]).tobytes(), 6) for k in range(3) for m in range(months)]
    at = len(head) + len(blocks) * 12
    index = b""
    for b in blocks:
        index += struct.pack("<QI", at, len(b))
        at += len(b)
    blob = head + index + b"".join(blocks)
    with open(a.out + ".part", "wb") as f:
        f.write(blob)
    os.replace(a.out + ".part", a.out)
    wet = np.isfinite(c[0, 0]).sum()
    print(f"done: {len(parts)} years, {months} months, {nlat} x {nlon} cells ({wet} wet at the surface), {nlev} levels, "
          f"{len(blob) / 1e6:.0f} MB -> {a.out}", flush=True)
    # Quick look: Gotland Deep (57.3 N, 20.1 E), February and August.
    i = int(round((57.3 - lat[0]) / (lat[1] - lat[0]))); j = int(round((20.1 - lon[0]) / (lon[1] - lon[0])))
    for m in (1, 7):
        prof = [f"{depth[k]:.0f}:{c[m, k, i, j]:.1f}" for k in range(nlev) if np.isfinite(c[m, k, i, j])]
        print(f"Gotland Deep month {m + 1}: " + " ".join(prof), flush=True)
    return 0


if __name__ == "__main__":
    sys.exit(main())
