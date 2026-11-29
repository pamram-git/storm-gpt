#!/usr/bin/env python3
"""Country borders for the geopolitics (lot P12.1): Natural Earth 1:10m Admin 0 countries.

Usage:
  curl -L -o ne10.geojson https://raw.githubusercontent.com/nvkelso/natural-earth-vector/master/geojson/ne_10m_admin_0_countries.geojson
  python3 build_borders.py ne10.geojson ../../data/geo/borders-ne10m.bin

Natural Earth is in the public domain (https://www.naturalearthdata.com/about/terms-of-use/).
The default ("de facto") view is kept: each area goes to the country that controls it.

Output (read by storm-scenario, `borders.rs`): "STORMBRD", format u32 = 1, then the zlib-compressed
payload: number of countries u32; per country its ISO 3166-1 alpha-2 code (2 bytes, ISO_A2_EH),
number of rings u32; per ring the number of points u32, then the points as zigzag varints of the
deltas of longitude and latitude in units of 1e-4 degree (about 11 m). Rings are kept as they are
(outer rings and holes): a point is inside a country when an odd number of its rings surround it.
Areas without an ISO code (-99: disputed areas) are left out.
"""
import json, struct, sys, zlib

FORMAT = 1
SCALE = 10_000


def varint(n, out):
    n = (n << 1) ^ (n >> 63)  # zigzag
    while True:
        b = n & 0x7F
        n >>= 7
        if n:
            out.append(b | 0x80)
        else:
            out.append(b)
            return


def main(src, dst):
    feats = json.load(open(src, encoding="utf-8"))["features"]
    countries = {}
    for f in feats:
        code = f["properties"].get("ISO_A2_EH") or "-99"
        if len(code) != 2 or not code.isalpha():
            continue
        g = f["geometry"]
        polys = [g["coordinates"]] if g["type"] == "Polygon" else g["coordinates"]
        for p in polys:
            for ring in p:
                pts = [(round(x * SCALE), round(y * SCALE)) for x, y, *_ in ring]
                if len(pts) > 1 and pts[0] == pts[-1]:
                    pts.pop()
                if len(pts) >= 3:
                    countries.setdefault(code, []).append(pts)
    body = bytearray()
    body += struct.pack("<I", len(countries))
    npts = 0
    for code in sorted(countries):
        rings = countries[code]
        body += code.encode("ascii")
        body += struct.pack("<I", len(rings))
        for pts in rings:
            body += struct.pack("<I", len(pts))
            px = py = 0
            for x, y in pts:
                varint(x - px, body)
                varint(y - py, body)
                px, py = x, y
            npts += len(pts)
    out = b"STORMBRD" + struct.pack("<I", FORMAT) + zlib.compress(bytes(body), 9)
    open(dst, "wb").write(out)
    print(f"{len(countries)} countries, {npts} points, {len(out)} bytes -> {dst}")


if __name__ == "__main__":
    main(sys.argv[1], sys.argv[2])
