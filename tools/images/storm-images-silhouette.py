#!/usr/bin/env python3
"""STORM — neutral "NOT AVAILABLE" silhouette for a platform without a free photo.

Same look as the A26 Blekinge placeholder: dark background, thin frame, grey silhouette,
"NOT AVAILABLE" and the platform name. Writes images/<folder>/<key>.webp (480 x 270, WebP q72)
and the [image] block (author STORM, CC0) of the platform file.

Usage: storm-images-silhouette.py <storm-dbs> <shape> dbs:<domain>:<key> "<reason>"
Shapes: mast (fixed antenna mast with panel antennas and equipment shelter), satcom
(communications satellite: body, solar wings, two dish antennas), truck (electronic warfare
truck with a shelter and a dish antenna), uav (fixed-wing drone seen from above: long straight wing,
two engine nacelles, slender fuselage, V tail).
"""
import os, re, sys
from PIL import Image, ImageDraw, ImageFont

BG = (29, 33, 37); FRAME = (53, 57, 60); HORIZON = (40, 44, 48)
SHAPE = (74, 80, 87); TITLE = (169, 173, 176); NAME = (110, 113, 119)
FOLDER = {'aircraft': 'air', 'surface': 'surface', 'subsurface': 'subsurface', 'ground': 'ground', 'facility': 'facility', 'satellite': 'space'}
SS = 4  # supersampling for smooth edges

def mast(d, s):
    def r(x0, y0, x1, y1): d.rectangle([x0 * s, y0 * s, x1 * s, y1 * s], fill=SHAPE)
    def l(x0, y0, x1, y1, w): d.line([x0 * s, y0 * s, x1 * s, y1 * s], fill=SHAPE, width=w * s)
    ground = 158
    # lattice tower, tapering from base to top
    l(222, ground, 234, 40, 3); l(258, ground, 246, 40, 3)
    y = ground
    while y > 48:
        t = (ground - y) / (ground - 40); t2 = (ground - y + 18) / (ground - 40)
        xa, xb = 222 + 12 * t, 258 - 12 * t
        xc, xd = 222 + 12 * min(t2, 1), 258 - 12 * min(t2, 1)
        l(xa, y, xd, y - 18, 1); l(xb, y, xc, y - 18, 1); l(xa, y, xb, y, 1)
        y -= 18
    r(232, 30, 248, 40)
    l(240, 30, 240, 14, 2)
    # panel antennas around the top (jammer modules)
    for x in (214, 252):
        r(x, 44, x + 14, 80)
    r(236, 46, 244, 78)
    l(228, 62, 252, 62, 2)
    # equipment shelter and fence posts at the foot
    r(276, 130, 324, 158); r(272, 126, 328, 131)
    r(150, 152, 210, 158)
    for x in range(152, 212, 12):
        l(x, 158, x, 140, 1)
    l(150, 142, 210, 142, 1)

def satcom(d, s):
    def r(x0, y0, x1, y1): d.rectangle([x0 * s, y0 * s, x1 * s, y1 * s], fill=SHAPE)
    def l(x0, y0, x1, y1, w): d.line([x0 * s, y0 * s, x1 * s, y1 * s], fill=SHAPE, width=w * s)
    # Body, solar wings of 4 panels on each side, dish antennas on both faces.
    r(216, 78, 264, 142)
    l(196, 110, 216, 110, 2); l(264, 110, 284, 110, 2)
    for i in range(4):
        r(100 + 24 * i, 96, 120 + 24 * i, 124); r(286 + 24 * i, 96, 306 + 24 * i, 124)
    d.chord([196 * s, 50 * s, 236 * s, 90 * s], 200, 340, fill=SHAPE)
    d.chord([244 * s, 50 * s, 284 * s, 90 * s], 200, 340, fill=SHAPE)
    l(216, 72, 222, 80, 2); l(264, 72, 258, 80, 2)
    r(236, 142, 244, 152); r(226, 152, 254, 158)

def truck(d, s):
    def r(x0, y0, x1, y1): d.rectangle([x0 * s, y0 * s, x1 * s, y1 * s], fill=SHAPE)
    def l(x0, y0, x1, y1, w): d.line([x0 * s, y0 * s, x1 * s, y1 * s], fill=SHAPE, width=w * s)
    # Cab, shelter, three axles, dish antenna on a short mast pointing at the sky.
    r(140, 112, 178, 146); r(178, 120, 186, 146)
    r(190, 96, 330, 146)
    r(136, 146, 334, 150)
    for x in (160, 268, 306):
        d.ellipse([(x - 12) * s, 146 * s, (x + 12) * s, 170 * s], fill=SHAPE)
    l(262, 96, 262, 70, 3)
    d.chord([228 * s, 34 * s, 300 * s, 106 * s], 160, 340, fill=SHAPE)
    l(262, 70, 282, 54, 2)

def uav(d, s):
    def p(pts): d.polygon([(x * s, y * s) for x, y in pts], fill=SHAPE)
    # Fuselage (nose to the left), long straight wing, two nacelles, V tail.
    d.ellipse([110 * s, 92 * s, 380 * s, 120 * s], fill=SHAPE)
    p([(110, 106), (96, 104), (96, 108)])
    p([(214, 100), (250, 100), (246, 22), (226, 22)])
    p([(214, 112), (250, 112), (246, 190), (226, 190)])
    for y in (62, 150):
        d.rounded_rectangle([196 * s, (y - 7) * s, 262 * s, (y + 7) * s], radius=6 * s, fill=SHAPE)
    p([(352, 102), (372, 102), (396, 72), (386, 70)])
    p([(352, 110), (372, 110), (396, 140), (386, 142)])

def tank(d, s):
    def r(x0, y0, x1, y1): d.rectangle([x0 * s, y0 * s, x1 * s, y1 * s], fill=SHAPE)
    def p(pts): d.polygon([(x * s, y * s) for x, y in pts], fill=SHAPE)
    # Tracked tank in side view: hull with a sloped front, tracks with road wheels, turret, long gun.
    p([(120, 132), (330, 132), (346, 146), (124, 146)])
    d.rounded_rectangle([118 * s, 144 * s, 348 * s, 166 * s], radius=10 * s, fill=SHAPE)
    for x in range(136, 344, 26):
        d.ellipse([(x - 6) * s, 150 * s, (x + 6) * s, 162 * s], fill=HORIZON)
    d.chord([196 * s, 92 * s, 276 * s, 150 * s], 180, 360, fill=SHAPE)
    r(192, 128, 280, 134)
    r(276, 108, 346, 114)
    r(342, 104, 350, 118)

SHAPES = {'mast': mast, 'satcom': satcom, 'truck': truck, 'uav': uav, 'tank': tank}
GROUND = {'mast', 'truck', 'tank'}
HORIZON_Y = {'truck': 170, 'tank': 168}

def main():
    dbs, shape, key, reason = sys.argv[1:5]
    _, dom, name = key.split(':')
    folder = FOLDER[dom]
    W, H = 480 * SS, 270 * SS
    im = Image.new('RGB', (W, H), BG)
    d = ImageDraw.Draw(im)
    d.rectangle([6 * SS, 6 * SS, W - 7 * SS, H - 7 * SS], outline=FRAME, width=SS)
    if shape in GROUND:
        hz = HORIZON_Y.get(shape, 158)
        d.line([30 * SS, hz * SS, 450 * SS, hz * SS], fill=HORIZON, width=SS)
    SHAPES[shape](d, SS)
    bold = '/usr/share/fonts/truetype/dejavu/DejaVuSans-Bold.ttf'
    ft = ImageFont.truetype(bold, 19 * SS); fn = ImageFont.truetype(bold, 10 * SS)
    for text, font, y, col in (('NOT AVAILABLE', ft, 214, TITLE), (name.upper().replace('-', '-'), fn, 242, NAME)):
        w = d.textlength(text, font=font)
        d.text(((W - w) / 2, y * SS), text, font=font, fill=col, anchor='lm')
    im = im.resize((480, 270), Image.LANCZOS)
    rel = f'images/{folder}/{name}.webp'
    os.makedirs(os.path.join(dbs, 'images', folder), exist_ok=True)
    im.save(os.path.join(dbs, rel), 'WEBP', quality=72, method=6)
    block = (f'[image]\nfile = "{rel}"\ntitle = "Silhouette neutre STORM ({reason})"\nauthor = "STORM"\n'
             'license = "CC0"\npage = "https://github.com/pamram-git/storm-dbs"\n')
    fp = os.path.join(dbs, 'platforms', folder, name + '.toml')
    s = open(fp, encoding='utf-8').read()
    s = re.sub(r'\n\[image\]\n(?:(?!\n\[)[\s\S])*?(?=\n\[|\Z)', '', s).rstrip('\n') + '\n\n' + block
    open(fp, 'w', encoding='utf-8').write(s)
    print(key, os.path.getsize(os.path.join(dbs, rel)), 'octets')

if __name__ == '__main__':
    main()
