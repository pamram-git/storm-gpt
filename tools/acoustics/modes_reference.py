#!/usr/bin/env python3
"""Independent reference for STORM's sonar transmission loss (lot P4.6).

Normal modes of a range-independent ocean (Jensen, Kuperman, Porter & Schmidt, Computational
Ocean Acoustics, ch. 5): finite differences in depth over the water column and a sediment
layer standing for the half-space of `BOTTOM` (silty sand, the same as storm_core::acoustic),
whose lower part is made strongly absorbing so that nothing comes back from the false floor.
Pressure-release surface. Incoherent mode sum, so that it compares with STORM's incoherent
ray sum:

    |p|^2 = (2 pi / r) * sum_m |psi_m(zs)|^2 |psi_m(zr)|^2 exp(-2 Im(k_m) r) / |k_m|

with modes normalised by  integral psi^2 / rho dz = 1, and  TL = -10 log10 |p|^2 (re 1 m).
Thorp absorption is added along the range, as in STORM.

Usage: storm tl <stoc> <month> <lat> <lon> <zs> <zr> <f> | python3 modes_reference.py <zs> <zr> <f>
It prints STORM's TL, the reference and the difference every 2 km, smoothed over +/- 1 km.
Environment: MODES_PPW (points per wavelength, 15), MODES_SED (sediment layer in wavelengths,
40), MODES_KMIN (lowest kept k as a share of omega/c_bottom, 0.98), MODES_ALPHA (dB/wavelength).
Note: with zs = zr the incoherent mode sum is ~1.8 dB above an incoherent ray sum (depth
correlation of |psi|^4); compare at distinct depths.
"""
import math
import os
import sys

import numpy as np
import scipy.linalg

BOTTOM = (1600.0, 1.6, float(os.environ.get("MODES_ALPHA", "0.5")))  # sound speed m/s, density ratio, attenuation dB/wavelength


def thorp(f):
    k = (f / 1000.0) ** 2
    return 0.11 * k / (1 + k) + 44 * k / (4100 + k) + 2.75e-4 * k + 0.003


def modes_tl(profile, zs, zr, f, ranges):
    depths = np.array([p[0] for p in profile])
    speeds = np.array([p[1] for p in profile])
    floor = depths[-1] + 0.5 * max(depths[-1] - depths[-2], 1.0)
    cb, rho_b, alpha = BOTTOM
    lam = 1450.0 / f
    h = lam / float(os.environ.get('MODES_PPW', '15'))
    sed = max(float(os.environ.get('MODES_SED', '40')) * lam, 60.0)
    z = np.arange(h, floor + sed, h)
    n = len(z)
    w = 2 * math.pi * f
    c = np.where(z <= floor, np.interp(np.minimum(z, floor), depths, speeds), cb).astype(complex)
    rho = np.where(z <= floor, 1.0, rho_b)
    # Sediment attenuation, then a sponge in the lower half of the layer.
    delta = alpha / (40 * math.pi * math.log10(math.e))
    sponge = np.clip((z - floor - 0.5 * sed) / (0.5 * sed), 0, 1) * 0.5
    # e^{i k r} convention: losses give Im k > 0.
    k2 = (w / c) ** 2 * np.where(z > floor, (1 + 1j * (delta + sponge)) ** 2, 1.0)
    # rho d/dz (1/rho dpsi/dz) with densities at half points; psi = 0 at z = 0 and at the end.
    rho_half_up = np.concatenate(([1.0], 0.5 * (rho[1:] + rho[:-1])))
    rho_half_dn = np.concatenate((0.5 * (rho[1:] + rho[:-1]), [rho[-1]]))
    main = -rho * (1 / rho_half_up + 1 / rho_half_dn) / h**2 + k2
    lower = rho[1:] / rho_half_up[1:] / h**2
    upper = rho[:-1] / rho_half_dn[:-1] / h**2
    # Dense eigen-solution of the tridiagonal matrix: every mode, no iterative solver to miss one.
    A = np.diag(main) + np.diag(lower, -1) + np.diag(upper, 1)
    kmax = w / speeds.min()
    kmin = w / cb  # trapped and leaky modes down to the bottom sound speed
    vals, vecs = scipy.linalg.eig(A)
    kr = np.sqrt(vals.astype(complex))
    # Principal root: Re k >= 0. Modes that never touch the floor have Im k ~ 1e-15 of either
    # sign: decaying by convention, never flipped (that would drop them).
    kr = kr.real + 1j * np.abs(kr.imag)
    keep = (kr.real > kmin * float(os.environ.get('MODES_KMIN', '0.98'))) & (kr.real < kmax * 1.01)
    kr, vecs = kr[keep], vecs[:, keep]
    out = []
    iz_s = int(round(zs / h)) - 1
    iz_r = int(round(zr / h)) - 1
    norms = np.sqrt(np.sum(vecs**2 / rho[:, None], axis=0) * h)
    psi = vecs / norms
    a = thorp(f) / 1000.0
    for r in ranges:
        p2 = (2 * math.pi / r) * np.sum(np.abs(psi[iz_s]) ** 2 * np.abs(psi[iz_r]) ** 2 * np.exp(-2 * kr.imag * r) / np.abs(kr))
        out.append(-10 * math.log10(max(p2, 1e-30)) + a * r)
    return out


def smooth(tl, half=1):
    out = []
    for i in range(len(tl)):
        win = tl[max(0, i - half): i + half + 1]
        out.append(-10 * math.log10(sum(10 ** (-x / 10) for x in win) / len(win)))
    return out


def main():
    zs, zr, f = float(sys.argv[1]), float(sys.argv[2]), float(sys.argv[3])
    lines = sys.stdin.read().splitlines()
    prof = [tuple(map(float, t.split(":"))) for t in lines[0].split()[1:]]
    storm = [float(x) for x in lines[1].split()[1:]]
    ranges = [1000.0 * (k + 1) for k in range(len(storm))]
    ref = modes_tl(prof, zs, zr, f, ranges)
    s1, r1 = smooth(storm), smooth(ref)
    worst = 0.0
    print("km  STORM  modes  diff")
    for k, (a, b) in enumerate(zip(s1, r1)):
        d = a - b
        if ranges[k] <= 20000:
            worst = max(worst, abs(d))
        if (k + 1) % 2 == 0 or k == 0:
            print(f"{k + 1:3d} {a:6.1f} {b:6.1f} {d:+5.1f}")
    print(f"max |diff| up to 20 km (smoothed +/-1 km): {worst:.1f} dB")


if __name__ == "__main__":
    main()
