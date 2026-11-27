#!/usr/bin/env python3
"""Independent check of the passes computed by STORM (lot P11.2, acceptance: ±10 s).

Usage:
  storm passes <base.bin> <scenario.toml> 24 orbits > orbits.txt
  storm passes <base.bin> <scenario.toml> 24 csv    > passes.csv
  python3 storm-passages-reference.py orbits.txt passes.csv

Reference: the `sgp4` Python package (Vallado's C++ code, WGS-72, mode 'i'), Earth rotation by
the same Greenwich mean sidereal time, elevation from the WGS-84 site, sampled every second.
Every pass of STORM must match a reference pass within 10 s at entry and exit, and the other
way round (passes with a peak above 10.5° only, to avoid grazing ones at the threshold).
"""
import math, sys
from sgp4.api import Satrec, WGS72
from sgp4.functions import jday

MIN_EL = math.radians(10.0)
A, F = 6378.137, 1 / 298.257223563
E2 = F * (2 - F)

def gmst(jd):
    t = (jd - 2451545.0) / 36525.0
    x = -6.2e-6 * t**3 + 0.093104 * t * t + (876600.0 * 3600 + 8640184.812866) * t + 67310.54841
    return math.fmod(math.radians(x) / 240.0, 2 * math.pi) % (2 * math.pi)

def site(lat, lon):
    n = A / math.sqrt(1 - E2 * math.sin(lat) ** 2)
    return (n * math.cos(lat) * math.cos(lon), n * math.cos(lat) * math.sin(lon), n * (1 - E2) * math.sin(lat))

def main(orbits_path, csv_path):
    sats = []
    for line in open(orbits_path, encoding='utf-8'):
        f = line.rstrip('\n').split(';')
        if f[0] == '#point':
            lat, lon, t0, t1 = map(float, f[1:5]); continue
        name, kind = f[0], f[1]
        if kind == 'TLE':
            s = Satrec.twoline2rv(f[2], f[3], WGS72)
        else:
            ep, ecc, inc, raan, argp, ma, n = map(float, f[2:9])
            s = Satrec()
            jd = ep / 86400.0 + 2440587.5
            s.sgp4init(WGS72, 'i', 0, jd - 2433281.5, 0.0, 0.0, 0.0, ecc, argp, inc, ma, n, raan)
        sats.append((name, s))
    st = site(lat, lon)
    up = (math.cos(lat) * math.cos(lon), math.cos(lat) * math.sin(lon), math.sin(lat))
    def elev(s, t):
        days = t / 86400.0; whole = math.floor(days)
        jd, fr = whole + 2440587.5, days - whole
        e, r, _ = s.sgp4(jd, fr)
        if e != 0: return -math.pi / 2
        g = gmst(jd + fr); c, sn = math.cos(g), math.sin(g)
        p = (c * r[0] + sn * r[1], -sn * r[0] + c * r[1], r[2])
        d = (p[0] - st[0], p[1] - st[1], p[2] - st[2])
        rr = math.sqrt(sum(x * x for x in d))
        return math.asin(sum(a * b for a, b in zip(d, up)) / rr)
    ref = {}
    for name, s in sats:
        out, cur, t = [], None, t0
        while t <= t1:
            el = elev(s, t)
            if el >= MIN_EL:
                if cur is None: cur = [t, None, el]
                cur[2] = max(cur[2], el)
            elif cur is not None:
                cur[1] = t; out.append(cur); cur = None
            t += 1.0
        if cur is not None: cur[1] = t1; out.append(cur)
        ref[name] = out
    mine = {}
    for i, line in enumerate(open(csv_path, encoding='utf-8')):
        if i == 0: continue
        f = line.rstrip('\n').split(';')
        mine.setdefault(f[0], []).append((float(f[3]), float(f[4]), math.radians(float(f[5]))))
    worst, n, bad = 0.0, 0, []
    for name, _ in sats:
        a = [p for p in mine.get(name, []) if p[2] >= math.radians(10.5)]
        b = [p for p in ref[name] if p[2] >= math.radians(10.5)]
        for p in a:
            q = min(b, key=lambda q: abs(q[0] - p[0]) + abs(q[1] - p[1]), default=None)
            if q is None: bad.append((name, 'absent from reference', p)); continue
            d = max(abs(q[0] - p[0]) if p[0] > t0 else 0, abs(q[1] - p[1]) if p[1] < t1 else 0)
            worst = max(worst, d); n += 1
            if d > 10: bad.append((name, d, p, q))
        for q in b:
            if not any(abs(q[0] - p[0]) <= 10 or abs(q[1] - p[1]) <= 10 for p in mine.get(name, [])): bad.append((name, 'missed by STORM', q))
    print(f'{len(sats)} satellites, {n} passes compared, worst {worst:.2f} s, {len(bad)} discrepancies')
    for x in bad[:20]: print('  ', x)
    return 1 if bad else 0

if __name__ == '__main__':
    sys.exit(main(sys.argv[1], sys.argv[2]))
