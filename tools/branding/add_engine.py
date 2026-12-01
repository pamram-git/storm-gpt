"""Add the small "ENGINE" lettering above the M of the STORM logo (01/12/2026).

SVG logos: the glyphs of "ENGINE" (Michroma, SIL Open Font License) are turned into
outlines and appended to the letter path (and to the clip path of the textured
variants), so they take the same fill as STORM; the viewBox grows upwards.
Font: Michroma 400 (npm @fontsource/michroma, converted to TTF with fontTools).
Raster images (loading screen, About banner) were lettered with the same font and the
same proportions: cap height 0.21 of STORM, gap 0.18, tracking 0.45 em, right-aligned on the M.
Usage: python add_engine.py FONT.ttf IN.svg OUT.svg
"""
import re
import sys

from fontTools.pens.svgPathPen import SVGPathPen
from fontTools.pens.transformPen import TransformPen
from fontTools.ttLib import TTFont

CAP = 48.0       # cap height of ENGINE in logo units (STORM: 232)
GAP = 42.0       # space between ENGINE and the top of STORM
TRACK = 0.45     # letter spacing, in ems of the scaled font


def engine_path(font_file, right, baseline):
    f = TTFont(font_file)
    gs = f.getGlyphSet()
    cmap = f.getBestCmap()
    upm = f['head'].unitsPerEm
    cap = getattr(f['OS/2'], 'sCapHeight', 0) or upm * 0.7
    s = CAP / cap
    names = [cmap[ord(c)] for c in 'ENGINE']
    adv = [f['hmtx'][n][0] * s for n in names]
    track = TRACK * upm * s
    # ink extent of the last glyph, to right-align on the ink, not the advance
    from fontTools.pens.boundsPen import BoundsPen
    bp = BoundsPen(gs)
    gs[names[-1]].draw(bp)
    last_ink = bp.bounds[2] * s
    width = sum(adv[:-1]) + track * (len(names) - 1) + last_ink
    x = right - width
    pen = SVGPathPen(gs)
    for n, a in zip(names, adv):
        tp = TransformPen(pen, (s, 0, 0, -s, x, baseline))
        gs[n].draw(tp)
        x += a + track
    return pen.getCommands()


def main(font_file, src, dst):
    svg = open(src, encoding='utf-8').read()
    vb = re.search(r'viewBox="([-\d.]+) ([-\d.]+) ([-\d.]+) ([-\d.]+)"', svg)
    x0, y0, w, h = map(float, vb.groups())
    # the first long path is the STORM letters (clip path or filled path)
    m = re.search(r'<path d="(M[^"]{500,})"', svg)
    nums = [float(v) for v in re.findall(r'-?\d+(?:\.\d+)?', m.group(1))]
    xs, ys = nums[0::2], nums[1::2]
    right, top = max(xs), min(ys)
    eng = engine_path(font_file, right, top - GAP)
    extra = CAP + GAP + 10
    svg = svg.replace(m.group(1), m.group(1) + ' ' + eng, 1)
    svg = svg.replace(vb.group(0), f'viewBox="{x0:g} {y0 - extra:g} {w:g} {h + extra:g}"', 1)
    # textured variants: the fill rectangles must cover the new area
    svg = re.sub(r'<rect x="([-\d.]+)" y="([-\d.]+)" width="([-\d.]+)" height="([-\d.]+)"',
                 lambda r: f'<rect x="{r.group(1)}" y="{float(r.group(2)) - extra:g}" width="{r.group(3)}" height="{float(r.group(4)) + extra:g}"', svg)
    svg = svg.replace('aria-label="STORM"', 'aria-label="STORM ENGINE"').replace('<title>STORM</title>', '<title>STORM ENGINE</title>')
    # the provenance manifest no longer matches the file: drop it
    svg = re.sub(r'<metadata>.*?</metadata>', '', svg, flags=re.S)
    open(dst, 'w', encoding='utf-8').write(svg)


if __name__ == '__main__':
    main(*sys.argv[1:4])
