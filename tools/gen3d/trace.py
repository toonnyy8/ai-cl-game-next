"""trace.py FRONT.png OUT.json REGION=POLYGONS ... [--line V] [--shade LO HI] : the front picture's ink, shade and white areas as contours,
for cast_heads.py to lay on the face: {region: {line, shade, white}}. POLYGONS are px ("x,y x,y ...;x,y ..."); a pixel belongs to the last
region that has it, so the eyes and the mouth (which change with the expression) come out of the face. Needs opencv (uv run --with opencv-python-headless)."""
import argparse
import json

import cv2
import numpy as np

ap = argparse.ArgumentParser()
ap.add_argument('src')
ap.add_argument('out')
ap.add_argument('regions', nargs='+')
ap.add_argument('--line', type=float, default=.40)
ap.add_argument('--shade', type=float, nargs=2, default=(.42, .70))
ap.add_argument('--least', type=float, default=25)
a = ap.parse_args()
S = 4  # (traced at four times the size: smooth contours)
im = cv2.imread(a.src, cv2.IMREAD_UNCHANGED)
im = cv2.resize(im, None, fx=S, fy=S, interpolation=cv2.INTER_CUBIC)
bgr = cv2.bilateralFilter(im[..., :3], 9, 30, 9).astype(np.float32) / 255
v, m = bgr.max(2), bgr.min(2)
s = (v - m) / np.maximum(v, 1e-6)
own = np.zeros(v.shape, np.uint8)
names = [r.split('=')[0] for r in a.regions]
for i, r in enumerate(a.regions):
    for poly in r.split('=')[1].split(';'):
        cv2.fillPoly(own, [np.int32([[float(q) * S for q in p.split(',')] for p in poly.split()])], i + 1)
own[im[..., 3] <= 128] = 0
line = v < a.line
shade = (v >= a.line) & (v > a.shade[0]) & (v < a.shade[1]) & (bgr[..., 2] > bgr[..., 0] + .04)
white = (s < .14) & (v > .72)
out = {r: {} for r in names}
for name, k in (('line', line), ('shade', shade), ('white', white)):
    k = (k & (own > 0)).astype(np.uint8)
    if name == 'shade':  # (under the lines too: no gap between a shadow and its line)
        k = cv2.dilate(k, np.ones((S + 1, S + 1), np.uint8)) & ((own > 0) & ~white).astype(np.uint8)
        k = cv2.morphologyEx(k, cv2.MORPH_OPEN, np.ones((2 * S, 2 * S), np.uint8))
    else:  # (the whites go on under the lines too)
        k = cv2.morphologyEx(k, cv2.MORPH_CLOSE, cv2.getStructuringElement(cv2.MORPH_ELLIPSE, (3, 3) if name == 'line' else (9 * S, 9 * S)))
    n, lab, st, _ = cv2.connectedComponentsWithStats(k)
    for i in range(1, n):
        if st[i, 4] < (a.least if own[lab == i][0] == 1 else 5) * S * S:  # (the first region's crumbs go, an eye's dot stays)
            k[lab == i] = 0
    for j, r in enumerate(names):
        cs, _ = cv2.findContours(k * (own == j + 1), cv2.RETR_CCOMP, cv2.CHAIN_APPROX_NONE)
        out[r][name] = [(cv2.approxPolyDP(c, (.35 if j else .6) * S, True)[:, 0] / S).round(2).tolist() for c in cs if cv2.contourArea(c) > 3 * S * S]
        print(r, name, len(out[r][name]), 'contours', sum(map(len, out[r][name])), 'points')
json.dump(out, open(a.out, 'w'))
# a look at what was taken
if out:
    o = np.full((*v.shape, 3), 200, np.uint8)
    for name, col in (('shade', (110, 130, 170)), ('white', (255, 255, 255)), ('line', (0, 0, 0))):
        cv2.fillPoly(o, [np.int32(np.array(c) * S) for r in names for c in out[r][name]], col)
    cv2.imwrite(a.out.replace('.json', '-look.png'), cv2.resize(o, None, fx=.5, fy=.5, interpolation=cv2.INTER_AREA))
