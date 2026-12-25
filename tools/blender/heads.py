"""Every fighter's head, sculpted by script in Blender and written into the data (DUEL request 2026-12-25: 「你能用 blender幫我為每個角色製作
更精緻的頭雕嗎」, DEVLOG 965).

  blender -b --factory-startup --python-exit-code 1 -P tools/blender/heads.py -- [--render DIR] [--blend FILE] NAME... | all

NAME: ichigo kenpachi hisagi rukia yamamoto lille. It replaces the `head` entry of that fighter's bodies in rs/duel-data/data (bodies.json,
art-barro.json) with `mesh` shapes (docs/bevy/DATA_FORMAT.md §5), keeping the entry's tags in their old order; then run `duel-tools
repin-data`. The shapes stay split by palette colour and tag, so forms recolour them and the faces switch as before."""
import json
import math
import os
import random
import sys

import bpy
import numpy as np

sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
from sculpt import V, Hair, Head, Mesh, curve, dirn, ear, eye, face_front, plate, spline, unit  # noqa: E402

DATA = os.path.join(os.path.dirname(os.path.abspath(__file__)), '../../rs/duel-data/data')


def base(**k):
    """The common head (an adult man's, Ichigo's proportions); K replaces or adds curve points."""
    p = dict(
        eye_y=.119, top=.222, neck=(0, .046, -.006),
        front=[(.034, .0500), (.042, .0535), (.050, .0545), (.060, .0520), (.0665, .0555), (.0715, .0545), (.077, .0560), (.086, .0545), (.100, .0555),
               (.119, .0545), (.130, .0575), (.140, .0605), (.155, .0610), (.175, .0560), (.195, .0410), (.212, .0170), (.222, .0)],
        back=[(.034, -.030), (.08, -.052), (.11, -.070), (.14, -.080), (.17, -.077), (.20, -.056), (.215, -.032), (.222, -.012)],
        width=[(.034, .0360), (.050, .0420), (.065, .0465), (.080, .0505), (.095, .0540), (.110, .0565), (.125, .0580), (.145, .0605), (.165, .0600), (.185, .0530), (.205, .0350), (.215, .0200), (.222, .0)],
        side=[(.034, -.008), (.222, -.012)],
        square=[(.034, 1.9), (.070, 2.0), (.119, 2.35), (.222, 2.1)],
        jaw=[(0, .0340), (.15, .0342), (.36, .0385), (.62, .0480), (.87, .0610), (1.0, .0700), (1.3, .083), (2.0, .086)],
        nose_h=[(.083, 0), (.0875, .0030), (.0915, .0085), (.0955, .0115), (.103, .0085), (.113, .0045), (.124, .0015), (.132, 0)],
        nose_w=[(.083, .0070), (.0915, .0095), (.0955, .0085), (.103, .0068), (.124, .0045), (.132, .004)],
        brush=[((.029, .1185), (.015, .0095), (0, 0, -.0042)), ((.026, .1375), (.019, .0055), (0, 0, .0016)), ((.043, .1030), (.013, .011), (.0012, 0, .0014)),
               ((.036, .0770), (.013, .013), (-.0014, 0, -.0022)), ((0, .0560), (.013, .0050), (0, 0, .0016))])
    p.update(k)
    return p


class Sheet:
    """The shapes of one head entry by tag, in order."""

    def __init__(self, tags, scale=1.0, dy=0.0, cols=None, keep=()):
        self.t = {t: [] for t in tags}
        self.scale, self.dy, self.cols, self.keep = scale, dy, cols or {}, keep

    def add(self, tag, col, mesh, ink=None, crease=50, round_=None):
        k, o = self.scale, V([0, self.dy, 0])
        if round_:
            round_ = tuple(k * V(round_[:3]) + o) + (round_[3],)
        self.t[tag].append((self.cols.get(col, col), Mesh([k * p + o for p in mesh.v], mesh.f), ink, crease, round_))

    def copy(self):
        o = Sheet(self.t, self.scale, self.dy, self.cols, self.keep)
        o.t = {t: list(v) for t, v in self.t.items()}
        return o

    def feats(self, tag, items):
        for col, m in items:
            self.add(tag, col, m, 0)

    def entry(self):
        out, tris = ['head'], 0
        for tag, items in self.t.items():
            done = []
            for col, m, ink, crease, rd in items:  # (one shape a colour: fewer rows)
                key = (col, ink, crease, tuple(rd or ()))
                hit = next((d for d in done if d[0] == key), None)
                if hit:
                    hit[1].add(m)
                else:
                    done.append((key, Mesh(m.v, m.f)))
            for (col, ink, crease, rd), m in done:
                v, f, n = m.pack()
                tris += n
                s = ['mesh', 'v', v, 'f', f, 'c', col]
                s += ['tag', tag] if tag != '-' else []
                s += ['ink', ink] if ink is not None else []
                s += ['crease', crease] if crease != 50 else []
                s += ['round', [round(float(x), 4) for x in rd]] if rd else []
                out.append(s)
        return out, tris


CALM = (0, .115, -.045, .68)


def neck(r=.036, z=-.014, y0=.070, y1=-.030, rz=1.05):
    """The top of the neck, inside the jaw, so no gap opens as the head turns."""
    a = np.linspace(0, 2 * math.pi, 14, endpoint=False)
    g = [[V([k * r * math.sin(t), y, z + k * rz * r * math.cos(t)]) for t in a] for y, k in ((y1, 1.04), (.02, 1.0), (y0, 1.05))]
    return Mesh().grid(g, close=True).outward(V([0, .02, z]))


def mouth(h, w, y, bow=0.0, width=.0016, side=0.0):
    return h.line([(-w, y - bow), (-.35 * w, y + .3 * side), (.35 * w, y - .3 * side), (w, y - bow + side)], [.3 * width, width, .3 * width], .0010, 11)


def open_mouth(h, w, up, lo, teeth=.0045, tongue=False):
    """A shout: the hole, the upper teeth."""
    t = lambda q: 1 - (q / w) ** 2
    hole = h.strip(np.linspace(-w, w, 11), lambda q: lo + (up - lo) * .5 * (1 - t(q) ** .6), lambda q: up - .0025 * (1 - t(q)), 2, .0010)
    out = [('mouth', hole)]
    if teeth:
        out.append(('eye', h.strip(np.linspace(-.8 * w, .8 * w, 9), lambda q: up - teeth * (1 - .3 * (q / w) ** 2), lambda q: up - .0012, 1, .0016)))
    return out


# ---------------------------------------------------------------- Ichigo

def horn(side):
    """The half-Hollow's horn (TYBW, Rebirth of Souls): a flat plate from the temple BACK past the ear, folded square, forward again over
    it, a kink by the brow, then the long spike ahead (the user: 「是一個 ㄇ__ 的造型」). On his left (SIDE -1)."""
    p = [(.054, .163, .004), (.106, .176, -.092), (.117, .228, -.104), (.090, .187, .072), (.034, .232, .400)]
    path = [V(q) * [side, 1, 1] for q in p]
    nrm = lambda i: V([side * 1.0, .10, .28])
    m = plate(path, [.0125, .0155, .0165, .0125, 0], [.0050, .0056, .0056, .0046, 0], nrm)
    # the groove along the fold: a line inset on its outer face
    g = []
    for k, t in ((0, .35), (1, 0), (2, 0), (3, 0), (3, .45)):
        a = path[k] if not t else path[k] + t * (path[k + 1] - path[k])
        g.append(a + V([side * .0062, .0006, .0018]))
    lines = Mesh()
    for a, b in zip(g, g[1:]):
        up = unit(np.cross(nrm(0), b - a)) * .0011
        s = Mesh([a - up, b - up, b + up, a + up], [(0, 1, 2), (0, 2, 3)])
        lines.add(s).add(Mesh(s.v, s.f).flip())
    return m, lines


FAR = lambda k: lambda a: abs(a) > k


def rings(hr, r, clumps):
    """A maker of rings of clumps round the head, appended to CLUMPS as (azimuth, colour, mesh)."""
    def ring(el, n, off, L, w, lift, col='hair', where=lambda a: True, base=.006, droop=0.0, tipw=.3, light=0.0):
        for i in range(n):
            az = ((i + off) * 360 / n + 180) % 360 - 180
            if not where(az):
                continue
            k = dict(base=base, lift=lift * r.uniform(.6, 1.45), turn=r.uniform(-18, 18), droop=droop, curl=r.uniform(-26, 26), tipw=tipw, n=5, thick=.62)
            l1, w1, e1 = L * r.uniform(.84, 1.2), w * r.uniform(.85, 1.1), el + r.uniform(-4, 4)
            clumps.append((az, col, hr.clump(az, e1, l1, w1, **k)))
            if r.random() < light:
                clumps.append((az, 'hair-l', hr.glint()))
    return ring


def ichigo():
    h = Head(base())
    sh = Sheet(['face-neutral', 'face-shout', 'face-hurt', 'shikai', '-', 'kessa', 'mark'])
    up = [(0, .1155), (.25, .1205), (.6, .1232), (1, .1212)]
    lo = [(0, .1145), (.3, .1125), (.7, .1125), (1, .1175)]
    for s in (1, -1):
        sh.feats('face-neutral', eye(h, s, .0135, .0405, up, lo, (.45, .1178, .0058, .0064), .0040))
        sh.add('face-neutral', 'brow', h.line([(s * .0085, .1262), (s * .025, .1345), (s * .047, .1382)], [.0042, .0056, .0010], .0016), 0)
        sh.feats('face-shout', eye(h, s, .0135, .0405, [(0, .1160), (.25, .1225), (.6, .1250), (1, .1215)], [(0, .1140), (.3, .1105), (.7, .1100), (1, .1155)], (.45, .1172, .0052, .0058)))
        sh.add('face-shout', 'brow', h.line([(s * .0095, .1265), (s * .024, .1360), (s * .046, .1420)], [.0050, .0056, .0010], .0014), 0)
        sh.add('face-hurt', 'lid', h.line([(s * .012, .1120), (s * .024, .1165), (s * .042, .1150)], [.0014, .0040, .0010], .0014), 0)
        sh.add('face-hurt', 'lid', h.line([(s * .014, .1235), (s * .024, .1175), (s * .034, .1165)], [.0008, .0020, .0006], .0016), 0)
        sh.add('face-hurt', 'brow', h.line([(s * .0085, .1300), (s * .024, .1345), (s * .045, .1330)], [.0050, .0054, .0010], .0014), 0)
        sh.add('-', 'skin', ear(h) if s > 0 else ear(h).mirror())
    sh.add('face-neutral', 'mouth', mouth(h, .0135, .0712, .0006), 0)
    sh.feats('face-shout', open_mouth(h, .0135, .0755, .0560))
    sh.feats('face-hurt', open_mouth(h, .0140, .0745, .0635, .0050))
    sh.add('face-hurt', 'clench', h.line([(-.0125, .0695), (.0125, .0695)], [.0004, .0010, .0004], .0021), 0)
    sh.add('-', 'skin', h.mesh, None, 60, CALM)

    hl = curve([(0, 35), (22, 36), (45, 29), (62, 15), (78, 0), (92, -8), (110, -22), (140, -36), (180, -42)])
    hr = Hair(h, (180, 76))
    r = random.Random(15)
    clumps = []  # (centre azimuth, colour, mesh)

    ring = rings(hr, r, clumps)
    ring(-16, 14, .5, .064, .0150, .010, 'hair-d', FAR(100), droop=.006)
    ring(4, 16, 0, .074, .0160, .016, 'hair-d', FAR(70), droop=.004)
    ring(22, 15, .5, .078, .0165, .026, 'hair', FAR(62), base=.010, light=.35)
    ring(44, 13, 0, .078, .0170, .034, 'hair', FAR(48), base=.013, light=.5)
    ring(64, 10, .5, .070, .0170, .040, 'hair', base=.013, light=.4)
    ring(80, 5, 0, .056, .0150, .046, 'hair', base=.012)
    # the fringe: long points over the brow, the longest between the eyes
    for i, (az, el, L, w, tn, lf) in enumerate(((-44, 44, .064, .0115, 8, .012), (-32, 47, .072, .0125, 12, .012), (-19, 49, .073, .0125, 6, .013), (-7, 50, .090, .0110, -8, .012), (5, 50, .074, .0125, -16, .014),
                                                (18, 48, .071, .0125, -9, .013), (31, 46, .069, .0125, -10, .012), (44, 43, .064, .0120, -6, .012), (57, 36, .070, .0115, -4, .010), (-56, 36, .070, .0115, 4, .010),
                                                (69, 24, .062, .0100, 0, .008), (-69, 24, .062, .0100, 0, .008))):
        k = dict(lift=lf, turn=tn, head=(az * 1.12, -40), n=6, tipw=.26)
        clumps.append((az, 'hair', hr.clump(az, el, L, w, base=.0085, thick=.55, **k)))
        if i in (1, 3, 5, 7):
            clumps.append((az, 'hair-l', hr.glint(.30)))
        clumps.append((az + 6, 'hair-d', hr.clump(az + 6, el - 2, L * .93, w * .8, base=.0045, thick=.4, **(k | dict(lift=.6 * lf)))))
    cap = hr.cap(lambda az: hl(abs(az)), .0065, tooth=5)
    left = lambda m: Mesh(m.v, [f for f in m.f if sum(m.v[i][0] for i in f) < -1e-4])
    right = lambda m: Mesh(m.v, [f for f in m.f if sum(m.v[i][0] for i in f) >= -1e-4])
    hull = lambda c: .55 if c == 'hair' else 0
    sh.add('-', 'hair-d', right(cap), 0)
    dark = {'hair': 'hair-k', 'hair-d': 'hair-k', 'hair-l': 'fold'}
    for tag in ('shikai', 'kessa'):  # (KESSA: his left half is black)
        c = lambda k: k if tag == 'shikai' else dark[k]
        sh.add(tag, c('hair-d'), left(cap), 0)
        for az, col, m in clumps:
            if az < 0:
                sh.add(tag, c(col), m, hull(col), 40)
    for az, col, m in clumps:
        if az >= 0:
            sh.add('-', col, m, hull(col), 40)
    sh.add('-', 'skin', neck(), 0)
    for s, tag in ((-1, '-'), (1, 'kessa')):
        m, g = horn(s)
        sh.add(tag, 'horn', m, .8, 25)
        sh.add(tag, 'horn-d', g, 0)
    # KESSA: the left of the face black from the brow to the jaw, that pupil red
    half = Mesh([p + .0007 * unit(p - V([0, .1, -.02])) for p in h.mesh.v], [f for f in h.mesh.f if all(h.mesh.v[i][0] < -.0005 or abs(h.mesh.v[i][0]) < .0006 for i in f) and np.mean([h.mesh.v[i][2] for i in f]) > .012 and .036 < np.mean([h.mesh.v[i][1] for i in f]) < .150])
    sh.add('kessa', 'mask', half, 0, 60, CALM)
    sh.add('kessa', 'blood', h.strip(np.linspace(-.0305, -.0215, 5), lambda q: .1140, lambda q: .1205, 1, .0024), 0)
    # the half-Hollow's marking (the awakening's first beat)
    for x, a, b in ((-.021, .150, .090), (-.034, .152, .078)):
        sh.add('mark', 'mark', h.line([(x, a), (x - .001, .127), (x - .002, .108), (x - .004, b)], [.0070, .0060, .0010], .0024, 12), 0)
    return {('bodies.json', b): sh for b in ('ichigo', 'ichigo-kessa')}, {'horn-d': 0x8E8B95, 'fold-s': 0xA97A58, 'hair-d': 0x8A4A18}


# ---------------------------------------------------------------- Kenpachi

def spike(h, az, el, length, w, to, n=6, thick=.6, tipw=.34, wmid=1.0, base=.004, glint=None):
    """A big straight-ish lock out of the scalp toward the direction TO."""
    d = dirn(az, el)
    p0 = h.scalp(d, base)
    t = unit(V(to))
    hr = Hair(h)
    m = hr.lock(list(spline(V([p0 - .010 * d, p0 + .30 * length * unit(.75 * d + .55 * t), p0 + .66 * length * unit(.32 * d + t), p0 + length * unit(.14 * d + t)]), np.linspace(0, 1, n))), w, thick, tipw, wmid)
    if glint is not None:  # (cold light on its ridge)
        glint.append(('hair-l', hr.glint(.24, .25, .8)))
    return m


def kenpachi():
    # the long face: a square jutting chin, hollow cheeks, a long nose, heavy brows
    h = Head(base(
        top=.218,
        front=[(.020, .0500), (.027, .0570), (.036, .0585), (.045, .0550), (.0530, .0575), (.0575, .0560), (.063, .0580), (.078, .0560), (.095, .0560), (.119, .0535),
               (.130, .0580), (.140, .0625), (.155, .0615), (.175, .0550), (.195, .0400), (.210, .0160), (.218, .0)],
        back=[(.020, -.030), (.08, -.052), (.11, -.070), (.14, -.080), (.17, -.076), (.20, -.052), (.212, -.028), (.218, -.012)],
        width=[(.020, .0400), (.045, .0455), (.065, .0490), (.085, .0540), (.100, .0580), (.115, .0580), (.130, .0580), (.150, .0590), (.170, .0560), (.190, .0460), (.205, .0290), (.218, .0)],
        side=[(.020, -.006), (.218, -.012)],
        square=[(.020, 2.5), (.060, 2.3), (.119, 2.45), (.218, 2.1)],
        jaw=[(0, .0215), (.24, .0215), (.36, .0230), (.49, .0290), (.62, .0375), (.87, .0560), (1.0, .0660), (1.3, .082), (2.0, .086)],
        neck=(0, .036, -.008),
        nose_h=[(.077, 0), (.081, .0040), (.0855, .0120), (.090, .0160), (.099, .0125), (.112, .0080), (.124, .0040), (.133, .0010)],
        nose_w=[(.077, .0080), (.0855, .0115), (.090, .0098), (.099, .0075), (.124, .0056), (.133, .005)],
        brush=[((.029, .1180), (.016, .0085), (0, 0, -.0060)), ((.026, .1345), (.022, .0050), (0, 0, .0036)), ((.044, .1020), (.013, .009), (.0020, 0, .0028)),
               ((.038, .0720), (.012, .016), (-.0030, 0, -.0044)), ((.018, .0280), (.010, .008), (0, 0, .0022))]))
    sh = Sheet(['face-neutral', 'face-shout', 'face-hurt', '-'], 1.2, -.022, {'eye': 'teeth', 'lid': 'eye', 'core': 'pupil', 'brow': 'eye', 'mouth': 'eye', 'shine': 'teeth'})
    def grin(tag, w, y, lift, gap, teeth):
        """The crescent grin: a black hole, the row of teeth, a line a tooth."""
        lo = lambda q: y + lift * (abs(q) / w) ** 1.8 - gap * (1 - (q / w) ** 2)
        hi = lambda q: y + lift * (abs(q) / w) ** 1.8 + .0012
        xs = np.linspace(-w, w, 15)
        sh.add(tag, 'mouth', h.strip(xs, lo, hi, 2, .0010), 0)
        k = .90
        t0 = lambda q: hi(q) - .0012 - teeth * (1 - (q / w) ** 4)
        sh.add(tag, 'eye', h.strip(np.linspace(-k * w, k * w, 13), t0, lambda q: hi(q) - .0012, 1, .0016), 0)
        for q in np.linspace(-.75 * w, .75 * w, 9):
            sh.add(tag, 'mouth', h.line([(q, hi(q) - .0012), (q, t0(q))], [.0005, .0005], .0021, 2), 0)
        for s in (1, -1):  # (the crease at each corner)
            sh.add(tag, 'mouth', h.line([(s * w * .98, y + lift - .004), (s * w * 1.08, y + lift + .002), (s * w * 1.02, y + lift + .008)], [.0004, .0015, .0003], .0012, 6), 0)
    for s in (1, -1):
        up, lo = [(0, .1150), (.35, .1192), (1, .1205)], [(0, .1140), (.5, .1125), (1, .1165)]
        sh.feats('face-neutral', eye(h, s, .0145, .0410, up, lo, (.44, .1163, .0030, .0032), .0036, .003, crease=0))
        sh.feats('face-shout', eye(h, s, .0145, .0410, [(0, .1160), (.35, .1230), (1, .1235)], [(0, .1130), (.5, .1100), (1, .1150)], (.44, .1168, .0022, .0024), .0032, .003, crease=0))
        sh.add('face-hurt', 'lid', h.line([(s * .013, .1120), (s * .026, .1165), (s * .042, .1150)], [.0014, .0042, .0010], .0014), 0)
        sh.add('face-hurt', 'eye', h.line([(s * .018, .1118), (s * .028, .1138), (s * .038, .1130)], [.0004, .0022, .0004], .0010), 0)
        for tag, a, b, c in (('face-neutral', .1245, .1325, .1365), ('face-shout', .1255, .1370, .1440), ('face-hurt', .1230, .1300, .1310)):
            sh.add(tag, 'brow', h.line([(s * .0085, a), (s * .026, b), (s * .049, c)], [.0052, .0066, .0014], .0016), 0)
        sh.add('-', 'fold-s', h.line([(s * .0110, .0850), (s * .0200, .0760), (s * .0265, .0600)], [.0004, .0015, .0004], .0008, 7), 0)
        sh.add('-', 'fold-s', h.line([(s * .0420, .1010), (s * .0400, .0840), (s * .0340, .0700)], [.0004, .0014, .0004], .0008, 7), 0)
        sh.add('-', 'fold-s', h.line([(s * .0040, .1420), (s * .0055, .1340), (s * .0050, .1260)], [.0003, .0012, .0003], .0008, 5), 0)
        sh.add('-', 'skin', ear(h, size=.034) if s > 0 else ear(h, size=.034).mirror())
        sh.add('face-hurt', 'crease', h.line([(s * .016, .1060), (s * .028, .1040), (s * .040, .1080)], [.0004, .0014, .0004], .0010, 6), 0)
        sh.add('face-shout', 'crease', h.line([(s * .012, .1070), (s * .020, .1045), (s * .034, .1075)], [.0004, .0014, .0004], .0010, 6), 0)
    grin('face-neutral', .0270, .0560, .0085, .0030, .0052)
    grin('face-shout', .0275, .0600, .0070, .0170, .0062)
    grin('face-hurt', .0240, .0565, .0030, .0040, .0052)
    # the scar: from the brow over his left eye to the jaw
    sh.add('-', 'scar', h.line([(-.0290, .1700), (-.0305, .1400), (-.0310, .1000), (-.0300, .0600), (-.0265, .0300)], [.0008, .0026, .0022, .0008], .0024, 22), 0)
    sh.add('-', 'skin', h.mesh, None, 60, CALM)
    sh.add('-', 'skin', neck(.040, -.012, .062, -.012), 0)
    # the mane: the front swept up and back, the crown bristling, the back a long torn mass
    r, L = random.Random(11), []
    j = lambda k: r.uniform(1 - k, 1 + k)
    for i in range(9):
        az = -52 + 13 * i
        L.append(('hair', spike(h, az, 46 - .10 * abs(az), .125 * j(.16), .0180 * j(.12), (.70 * math.sin(math.radians(az)) + r.uniform(-.1, .1), .95, -.28))))
    for i in range(9):
        az = -100 + 25 * i
        L.append(('hair', spike(h, az, 60 + r.uniform(-4, 4), .150 * j(.16), .0215 * j(.1), (.95 * math.sin(math.radians(az)), .80, -.42 + .30 * math.cos(math.radians(az))), glint=L)))
    for i in range(6):
        az = 100 + 32 * i
        L.append(('hair', spike(h, az, 62, .150 * j(.15), .0220, (.75 * math.sin(math.radians(az)), .52, -.80))))
    for i in range(11):
        az = 82 + 19.6 * i
        L.append(('hair', spike(h, az, 34 + r.uniform(-4, 4), .175 * j(.15), .0230, (.85 * math.sin(math.radians(az)), .02 + r.uniform(-.12, .12), -.62), glint=L)))
    for i in range(11):
        az = 78 + 20.4 * i
        L.append(('hair', spike(h, az, 14 + r.uniform(-4, 4), .200 * j(.15), .0235, (.72 * math.sin(math.radians(az)), -.62 + r.uniform(-.1, .1), -.42))))
    for i in range(10):
        az = 88 + 20.4 * i
        L.append((('hair', 'hair-d')[i % 2], spike(h, az, -4, .285 * j(.16), .0240, (.38 * math.sin(math.radians(az)), -1, -.26 + r.uniform(-.06, .06)), n=7)))
    hl = curve([(0, 38), (30, 37), (52, 27), (66, 12), (80, 0), (95, -10), (120, -26), (180, -40)])
    sh.add('-', 'hair', Hair(h).cap(lambda a: hl(abs(a)), .0060, tooth=6), 0)
    for col, m in L:
        sh.add('-', col, m, .6 if col == 'hair' else 0, 40)
    oni = sh.copy()
    for s in (1, -1):
        m = Hair(h).lock(list(spline(V([(s * .026, .172, .045), (s * .032, .196, .062), (s * .036, .222, .066), (s * .034, .246, .060)]), np.linspace(0, 1, 6))), .0105, .85, .25, 1.0, up=lambda i, p: V([0, .2, 1]))
        oni.add('-', 'horn', m, .6, 35)
        k = lambda p, w, o=.0022, n=9: oni.add('-', 'mark', h.line([(s * x, y) for x, y in p], w, o, n), 0)
        oni.add('-', 'mark', h.strip([s * x for x in np.linspace(.0105, .0480, 14)], lambda q: .1085 + .10 * (abs(q) - .010), lambda q: .1262 + .16 * (abs(q) - .010), 5, .0009), 0)
        k([(.034, .1080), (.0355, .0960), (.0320, .0800)], [.0060, .0050, .0006])
        k([(.0560, .0940), (.0440, .0800), (.0330, .0720)], [.0050, .0046, .0006])
        k([(.0500, .0700), (.0420, .0590), (.0330, .0530)], [.0046, .0040, .0006])
        k([(.0080, .1520), (.0220, .1580), (.0360, .1700)], [.0006, .0050, .0008])
    oni.add('-', 'mark', h.line([(0, .1780), (0, .1600), (0, .1440)], [.0070, .0044, .0006], .0014, 8), 0)
    dark = {'hair-d': 0x08080B, 'hair-l': 0x363B50, 'fold-s': 0x9A6A50}
    return {('bodies.json', 'kenpachi'): sh, ('bodies.json', 'kenpachi-nomi'): sh, ('bodies.json', 'kenpachi-oni'): oni}, {'kenpachi': dark, 'kenpachi-nomi': dark, 'kenpachi-oni': dark | {'fold-s': 0x5A1420}}


# ---------------------------------------------------------------- Hisagi

def digit(h, x, y, w, t, pts, off=.0016):
    """A block figure on the cheek: PTS in its cell (0..1 right, 0..1 up), read from in front of him."""
    out = Mesh()
    q = [(x - w * a, y + 1.7 * w * b) for a, b in pts]
    for a, b in zip(q, q[1:]):
        d = .35 * t * unit(V([b[0] - a[0], b[1] - a[1]]))
        out.add(h.line([(a[0] - d[0], a[1] - d[1]), (b[0] + d[0], b[1] + d[1])], [t, t], off, 3))
    return out


def hisagi():
    # the narrowest face: straight jaw lines to a sharp forward chin, half-lidded eyes
    h = Head(base(
        front=[(.030, .0520), (.038, .0570), (.047, .0570), (.057, .0530), (.0665, .0560), (.0710, .0548), (.077, .0562), (.086, .0545), (.100, .0555),
               (.119, .0540), (.130, .0572), (.140, .0600), (.155, .0605), (.175, .0560), (.195, .0410), (.212, .0170), (.222, .0)],
        width=[(.030, .0340), (.050, .0405), (.065, .0455), (.080, .0498), (.095, .0535), (.110, .0560), (.125, .0575), (.145, .0600), (.165, .0595), (.185, .0530), (.205, .0350), (.215, .0200), (.222, .0)],
        jaw=[(0, .0300), (.10, .0302), (.24, .0335), (.49, .0420), (.75, .0545), (1.0, .0700), (1.3, .083), (2.0, .086)],
        nose_h=[(.082, 0), (.0865, .0032), (.0905, .0095), (.0950, .0130), (.103, .0095), (.113, .0056), (.124, .0024), (.132, 0)]))
    sh = Sheet(['-'], cols={'core': 'mark', 'shine': 'white'})
    for s in (1, -1):
        sh.feats('-', eye(h, s, .0135, .0405, [(0, .1160), (.3, .1192), (.65, .1206), (1, .1196)], [(0, .1150), (.3, .1128), (.7, .1124), (1, .1165)], (.44, .1172, .0050, .0056), .0040))
        sh.add('-', 'brow', h.line([(s * .0085, .1262 if s > 0 else .1280), (s * .025, .1325 if s > 0 else .1352), (s * .047, .1350 if s > 0 else .1372)], [.0040, .0052, .0008], .0016), 0)
        sh.add('-', 'skin', ear(h) if s > 0 else ear(h).mirror())
    sh.add('-', 'mouth', mouth(h, .0135, .0710, .0010), 0)
    for x, a, b in ((.0170, .1560, .0830), (.0265, .1590, .0760), (.0360, .1560, .0790)):  # (the three scars down his right eye)
        sh.add('-', 'scar', h.line([(x, a), (x + .0012, .1200), (x + .0004, b)], [.0008, .0020, .0004], .0026, 16), 0)
    # the blue band over the bridge of the nose and his left cheek, the 69 under it
    sh.add('-', 'stripe', h.strip(np.linspace(.0135, -.0530, 20), lambda q: .0985 + .06 * max(0, -q - .012), lambda q: .1085 + .06 * max(0, -q - .012), 2, .0011), 0)
    six = [(1, 1), (0, 1), (0, 0), (1, 0), (1, .5), (0, .5)]
    sh.add('-', 'mark', digit(h, -.0265, .0820, .0066, .0016, six), 0)
    sh.add('-', 'mark', digit(h, -.0365, .0826, .0062, .0016, [(1 - a, 1 - b) for a, b in six]), 0)
    sh.add('-', 'skin', h.mesh, None, 60, CALM)
    sh.add('-', 'skin', neck(.033, y1=.016), 0)
    hl = curve([(0, 36), (22, 36), (45, 28), (62, 14), (78, 0), (92, -8), (110, -24), (140, -40), (180, -48)])
    hr, r, clumps = Hair(h, (180, 76)), random.Random(69), []
    ring = rings(hr, r, clumps)
    ring(-22, 14, .5, .078, .0140, .016, 'hair', FAR(96), droop=.010, base=.005)
    ring(2, 15, 0, .088, .0160, .026, 'hair-d', FAR(70), droop=.006)
    ring(20, 14, .5, .092, .0165, .040, 'hair', FAR(60), base=.010, light=.4)
    ring(42, 13, 0, .084, .0170, .044, 'hair', FAR(40), base=.013, light=.5)
    ring(60, 11, .5, .066, .0170, .034, 'hair', base=.016, light=.5)
    ring(76, 7, 0, .046, .0160, .022, 'hair', base=.018)
    for az, el, x, z in ((30, 66, .55, .35), (-50, 62, -.75, .30), (105, 60, .95, -.20), (165, 56, .30, -.95), (-150, 60, -.35, -.90), (-105, 60, -.95, -.15), (0, 80, -.25, .10)):  # (the crown stands up)
        clumps.append((az, 'hair', spike(h, az, el, .058 + .012 * abs(x), .0145, (1.2 * x, .42, 1.2 * z), n=5, base=.012)))
    # the fringe falls from the left of the crown across to his right eye
    for i, (az, el, L, w, to, lf) in enumerate(((-52, 40, .072, .0110, (-62, -30), .010), (-38, 48, .070, .0115, (-52, -20), .012), (-24, 52, .070, .0115, (-34, -30), .012), (-12, 54, .088, .0110, (-8, -40), .013),
                                                (0, 54, .094, .0120, (12, -40), .014), (12, 52, .096, .0125, (24, -40), .014), (24, 50, .098, .0125, (36, -40), .013), (36, 46, .094, .0120, (46, -40), .012),
                                                (50, 38, .088, .0115, (58, -40), .010), (66, 26, .078, .0105, (70, -50), .008), (-68, 24, .070, .0100, (-72, -50), .008))):
        k = dict(lift=lf, head=to, n=6, tipw=.26)
        clumps.append((az, 'hair', hr.clump(az, el, L, w, base=.0085, thick=.55, **k)))
        if i in (2, 5, 7):
            clumps.append((az, 'hair-l', hr.glint(.30, .1, .6)))
    sh.add('-', 'hair', hr.cap(lambda az: hl(abs(az)), .0065, tooth=5), 0)
    for _, col, m in clumps:
        sh.add('-', col, m, .55 if col == 'hair' else 0, 40)
    return {('bodies.json', b): sh for b in ('hisagi', 'hisagi-bankai')}, {'fold-s': 0xA97A58, 'hair-d': 0x0D0D13, 'hair-l': 0x3C4157}


# ---------------------------------------------------------------- Rukia

def rukia():
    # small nose and chin, large eyes, the chin-length bob and the one strand between the eyes
    h = Head(base(
        front=[(.042, .0475), (.048, .0512), (.055, .0522), (.062, .0514), (.0675, .0538), (.0712, .0528), (.076, .0540), (.086, .0535), (.100, .0550),
               (.117, .0545), (.130, .0580), (.140, .0600), (.155, .0605), (.175, .0555), (.195, .0410), (.212, .0170), (.222, .0)],
        width=[(.042, .0390), (.052, .0430), (.065, .0478), (.080, .0520), (.095, .0545), (.110, .0565), (.125, .0575), (.145, .0600), (.165, .0595), (.185, .0525), (.205, .0350), (.215, .0200), (.222, .0)],
        jaw=[(0, .0420), (.15, .0424), (.36, .0462), (.62, .0540), (.87, .0650), (1.0, .0735), (1.3, .084), (2.0, .087)], eye_y=.117, neck=(0, .054, -.006),
        nose_h=[(.085, 0), (.0885, .0020), (.0915, .0055), (.0950, .0072), (.102, .0045), (.112, .0020), (.122, .0005), (.130, 0)],
        nose_w=[(.085, .0050), (.0915, .0068), (.0950, .0062), (.102, .0050), (.130, .004)],
        brush=[((.029, .1165), (.016, .0110), (0, 0, -.0034)), ((.040, .0930), (.014, .012), (.0008, 0, .0016)), ((0, .0560), (.012, .0045), (0, 0, .0010))]))
    sh = Sheet(['face-neutral', 'face-closed', 'face-shout', 'face-hurt', '-'], keep={'ice': ('sphere', 'cone', 'box')})
    up = [(0, .1138), (.2, .1208), (.5, .1246), (.8, .1236), (1, .1188)]
    lo = [(0, .1120), (.3, .1060), (.65, .1048), (.9, .1085), (1, .1135)]
    for s in (1, -1):
        k = dict(lash=.0040, wing=.0050, crease=.0050, low_lash=.0012)
        sh.feats('face-neutral', eye(h, s, .0125, .0425, up, lo, (.46, .1150, .0088, .0108), **k))
        sh.feats('face-shout', eye(h, s, .0125, .0425, [(a, b + .0012) for a, b in up], [(a, b - .0010) for a, b in lo], (.46, .1150, .0078, .0096), **k))
        for tag, y in (('face-closed', .1100), ('face-hurt', .1125)):
            b = .0035 if tag == 'face-hurt' else -.0040
            sh.add(tag, 'lid', h.line([(s * .0125, y), (s * .0270, y + b), (s * .0455, y + .0010)], [.0012, .0036, .0010], .0014), 0)
            sh.add(tag, 'lid', h.line([(s * .0420, y + .0004), (s * .0480, y - .0020)], [.0016, .0004], .0016, 4), 0)
        for tag, a, b, c in (('face-neutral', .1330, .1375, .1385), ('face-closed', .1340, .1372, .1370), ('face-shout', .1310, .1385, .1420), ('face-hurt', .1345, .1360, .1335)):
            sh.add(tag, 'brow', h.line([(s * .0120, a), (s * .0270, b), (s * .0430, c)], [.0020, .0032, .0006], .0014), 0)
        sh.add('-', 'skin', ear(h, size=.026) if s > 0 else ear(h, size=.026).mirror())
    for tag in ('face-neutral', 'face-closed'):
        sh.add(tag, 'mouth', mouth(h, .0095, .0705, .0003, .0014), 0)
    sh.feats('face-shout', open_mouth(h, .0100, .0745, .0590, .0034))
    sh.feats('face-hurt', open_mouth(h, .0110, .0735, .0650, .0040))
    sh.add('face-hurt', 'clench', h.line([(-.0095, .0694), (.0095, .0694)], [.0004, .0008, .0004], .0021), 0)
    sh.add('-', 'skin', h.mesh, None, 70, CALM)
    sh.add('-', 'skin', neck(.026, y1=.0), 0)
    hr, r = Hair(h, (0, 86)), random.Random(6)
    L = []
    hl = curve([(0, 44), (30, 40), (50, 30), (66, 14), (80, 0), (100, -12), (140, -26), (180, -34)])
    # the bob: panels from the crown over the ears and the nape to the jaw, their ends flicked
    def panel(az, w, y1, flick, col='hair', off=.017, n=8, light=False):
        o = unit(V([math.sin(math.radians(az)), 0, math.cos(math.radians(az))]))
        at = lambda k, y: V([0, y, -.012]) + k * o * [.0830, 0, .0860]
        top = hr.h.scalp(dirn(az, 72), off * .75)
        k = off / .017
        p = [top, at(.80 * k ** .3, .200), at(1.03 * k ** .3, .160), at(1.09 * k ** .3, .110), at(1.02 * k ** .3, .062), at((.93 + flick) * k ** .3, y1)]
        L.append((col, hr.smooth_lock(p, w, n, thick=.42, tipw=.46, wmid=1.05)))
        if light:  # (the ring of light round the crown)
            L.append(('hair-l', hr.glint(.55, .20, .40)))
    for i in range(17):
        az = 62 + 236 * i / 16
        k = i % 2
        panel(az, .0185, .032 + .012 * k + r.uniform(-.004, .004), .02 + .22 * k, light=True)
    for i in range(12):
        az = 74 + 212 * i / 11
        panel(az, .0185, .020 + r.uniform(-.004, .006), .10, 'hair-d', off=.009)
    for s in (1, -1):  # (the long lock before each ear)
        panel(s * 54, .0125, .018, .02, light=True)
        panel(s * 66, .0130, .024, .14)
    # the fringe parted at the crown: swept off the brow to each side, and the strand down between the eyes
    for s in (1, -1):
        for x, y, z, w in ((.066, .112, .046, .0150), (.053, .124, .062, .0150), (.037, .132, .072, .0140), (.021, .142, .078, .0115)):
            L.append(('hair', hr.smooth_lock([(s * .003, .236, .000), (s * .62 * x, .226, .036), (s * .98 * x, .184, .58 * z + .026), (s * x, y, z)], w, 7, thick=.42, tipw=.28)))
            L.append(('hair-l', hr.glint(.55, .34, .52)))
    L.append(('hair', hr.smooth_lock([(-.004, .232, .010), (-.002, .214, .056), (.003, .172, .076), (.006, .132, .0765), (.017, .090, .0700)], .0088, 9, thick=.45, tipw=.30)))
    L.append(('hair', hr.smooth_lock([(0, .226, -.020), (-.004, .240, -.026), (-.016, .246, -.040)], .0100, 5)))
    sh.add('-', 'hair', hr.cap(lambda a: hl(abs(a)), .0130, rows=8), 0)
    for col, m in L:
        sh.add('-', col, m, .5 if col == 'hair' else 0, 45)
    dark = {'fold-s': 0xB98A72, 'hair-d': 0x08080D, 'hair-l': 0x484F72}
    pale = {'fold-s': 0xA9B4C4, 'hair-d': 0xB4C0D0, 'hair-l': 0xFFFFFF}
    return {('bodies.json', b): sh for b in ('rukia', 'rukia-core', 'rukia-zero', 'rukia-bankai')}, {'rukia': dark, 'rukia-core': dark, 'rukia-zero': pale, 'rukia-bankai': pale}


# ---------------------------------------------------------------- Yamamoto

def yamamoto():
    # the tall bald dome, its wrinkles and the crossed scar; closed eyes under long white brows, the big nose, the beard's locks
    h = Head(base(
        top=.217,
        front=[(.034, .0480), (.050, .0530), (.0715, .0540), (.086, .0545), (.100, .0560), (.119, .0530), (.130, .0585), (.138, .0625), (.150, .0610), (.170, .0560), (.190, .0420), (.207, .0180), (.217, .0)],
        back=[(.034, -.030), (.08, -.050), (.11, -.066), (.14, -.076), (.17, -.073), (.195, -.054), (.210, -.030), (.217, -.012)],
        width=[(.034, .0430), (.050, .0480), (.065, .0520), (.080, .0550), (.095, .0570), (.110, .0580), (.125, .0580), (.145, .0600), (.165, .0580), (.185, .0490), (.203, .0310), (.217, .0)],
        nose_h=[(.080, 0), (.084, .0060), (.088, .0145), (.0935, .0185), (.102, .0140), (.112, .0090), (.124, .0040), (.133, .0010)],
        nose_w=[(.080, .0120), (.088, .0160), (.0935, .0145), (.102, .0095), (.124, .0060), (.133, .006)],
        brush=[((.029, .1165), (.016, .0085), (0, 0, -.0062)), ((.027, .1335), (.022, .0055), (0, 0, .0048)), ((.040, .1000), (.014, .010), (.0010, 0, .0036)), ((.036, .0800), (.012, .012), (-.0010, 0, -.0030))]))
    sh = Sheet(['face-neutral', 'face-shout', 'face-hurt', '-'], 1.24, -.021, {'eye': 'white', 'pupil': 'lid', 'core': 'lid', 'shine': 'white'}, {'beard': ('loft',), 'cord': ('box',)})
    hr = Hair(h)
    for s in (1, -1):
        for tag, y, b in (('face-neutral', .1140, .0022), ('face-hurt', .1130, .0040)):
            sh.add(tag, 'lid', h.line([(s * .0130, y), (s * .0270, y + b), (s * .0430, y - .0012)], [.0010, .0032, .0008], .0014), 0)
            sh.add(tag, 'scar', h.line([(s * .0170, y - .0060), (s * .0290, y - .0072), (s * .0410, y - .0062)], [.0003, .0013, .0003], .0010, 7), 0)
        sh.feats('face-shout', eye(h, s, .0140, .0410, [(0, .1145), (.35, .1190), (1, .1185)], [(0, .1130), (.5, .1100), (1, .1140)], (.45, .1147, .0030, .0032), .0036, crease=0))
        sh.add('face-shout', 'lid', h.line([(s * .0060, .1240), (s * .0085, .1300), (s * .0070, .1360)], [.0003, .0016, .0003], .0010, 5), 0)
        for tag, dy, tl in (('face-neutral', 0, 0), ('face-shout', .0030, .006), ('face-hurt', -.0015, -.003)):  # (the long brows, down the temples)
            for i, (y0, w, out, end) in enumerate(((.1330, .0080, .068, .066), (.1375, .0070, .064, .084), (.1290, .0058, .070, .048))):
                p = [(s * .0080, y0 - .004 - tl * .5, .0665), (s * .0250, y0 + .0045 + dy, .0665), (s * .0470, y0 + .001 + dy + tl, .0480), (s * .0640, y0 - .018 + dy, .0330), (s * out, end, .0350)]
                sh.add(tag, 'beard', hr.smooth_lock(p, w, 8, thick=.6, tipw=.40, up=lambda i, q: q - V([0, .11, -.01])), 0, 40)
        e = ear(h, z=-.016, y=.108, size=.040, out=.013, tilt=10)
        sh.add('-', 'skin', e if s > 0 else e.mirror())
        sh.add('-', 'scar', h.line([(s * .0110, .0900), (s * .0220, .0830), (s * .0300, .0740)], [.0004, .0018, .0004], .0010, 6), 0)
        sh.add('-', 'scar', h.line([(s * .0440, .1060), (s * .0420, .0960), (s * .0360, .0880)], [.0004, .0013, .0004], .0010, 6), 0)
        # (the big nose's wing, drawn round)
        sh.add('-', 'scar', h.line([(s * .0070, .1080), (s * .0125, .0980), (s * .0160, .0920), (s * .0130, .0868), (s * .0080, .0862)], [.0003, .0017, .0010], .0012, 11), 0)
        for k in range(3):  # (crow's feet)
            sh.add('-', 'scar', h.line([(s * .0450, .1130 - .0030 * k), (s * .0520, .1160 - .0070 * k)], [.0010, .0002], .0010, 4), 0)
    for i, (y, w) in enumerate(((.1480, .034), (.1570, .040), (.1660, .038), (.1745, .030))):
        sh.add('-', 'scar', h.line([(-w, y - .003), (-.4 * w, y + .0012), (0, y - .0006), (.4 * w, y + .0012), (w, y - .003)], [.0003, .0013, .0003], .0009, 16), 0)
    # the crossed scar on the dome, lying on the curve of it
    for s in (1, -1):
        g = [[h.scalp(dirn(s * (-30 + 60 * t) + 4, 33 + 30 * t), .0010 + 0.0) + V([0, .0011 * k * math.sin(math.pi * min(1, .15 + t)), 0]) for t in np.linspace(0, 1, 14)] for k in (-1, 1)]
        sh.add('-', 'lid', face_front(Mesh().grid(g)), 0)
    sh.feats('face-shout', [('mouth', h.strip(np.linspace(-.0130, .0130, 7), lambda q: .0560, lambda q: .0700, 1, .0100))])
    sh.feats('face-hurt', [('white', h.strip(np.linspace(-.0120, .0120, 7), lambda q: .0640, lambda q: .0700, 1, .0100)), ('mouth', h.strip(np.linspace(-.0130, .0130, 7), lambda q: .0600, lambda q: .0720, 1, .0092))])
    sh.add('-', 'skin', h.mesh, None, 60, CALM)
    sh.add('-', 'skin', neck(.042), 0)
    # the beard's locks over its core, in the core's own frame (metres before the sheet's transform)
    raw = lambda p: (V(p) - [0, sh.dy, 0]) / sh.scale
    r = random.Random(1)
    cx = curve([(-.46, .014), (-.36, .056), (-.22, .072), (-.08, .080), (.03, .078), (.072, .056)])
    cz = curve([(-.46, .156), (-.36, .147), (-.22, .123), (-.08, .101), (.03, .085), (.072, .075)])
    ct = curve([(-.46, .010), (-.36, .032), (-.22, .040), (-.08, .046), (.03, .045), (.072, .034)])
    for i in range(13):
        a = math.radians(-96 + 16 * i)
        y0, y1 = .058 - .022 * abs(math.sin(a)), (-.30 - .15 * math.cos(a) ** 2) * r.uniform(.88, 1.04)
        ys = np.linspace(y0, y1, 7)
        k = [.98, .98, .96, .96, .96, 1.0, .96]
        p = [raw([k[j] * cx(y) * math.sin(a) + r.uniform(-.003, .003), y, cz(y) + k[j] * ct(y) * math.cos(a)]) for j, y in enumerate(ys)]
        m = hr.lock(p, .0125 * r.uniform(.85, 1.1), .42, .42, 1.1, up=lambda i, q, a=a: V([math.sin(a), 0, math.cos(a)]))
        sh.add('-', ('beard', 'beard', 'beard-d')[i % 3], m, .45, 40)
    for s in (1, -1):  # (the moustache: two heavy locks a side, falling outside the beard)
        for w, p in ((.0135, [(.003, .070, .098), (.021, .055, .115), (.048, .012, .122), (.074, -.06, .124), (.084, -.17, .136), (.088, -.25, .142)]),
                     (.0100, [(.006, .060, .104), (.024, .046, .122), (.040, .004, .134), (.048, -.08, .146), (.050, -.16, .156)]),
                     (.0110, [(.050, .066, .072), (.070, .020, .086), (.088, -.05, .094), (.098, -.15, .106), (.102, -.24, .116)])):
            m = hr.smooth_lock([raw([s * q[0], q[1], q[2]]) for q in p], w, 9, thick=.62, tipw=.40, up=lambda i, q, s=s: V([.4 * s, .15, 1]))
            sh.add('-', 'beard', m, .55, 40)
    return {('bodies.json', b): sh for b in ('yamamoto', 'yamamoto-bare', 'yamamoto-tybw')}, {'beard-d': 0xB9BECB}


# ---------------------------------------------------------------- Lille

def lille():
    # the dark, calm face with full lips; his left eye shut under the sight's mark; the fur hat with its white cleft
    h = Head(base(
        front=[(.030, .0500), (.038, .0550), (.047, .0560), (.056, .0540), (.0640, .0590), (.0690, .0565), (.0755, .0600), (.086, .0550), (.100, .0560),
               (.119, .0535), (.130, .0580), (.140, .0605), (.155, .0605), (.175, .0560), (.195, .0410), (.212, .0170), (.222, .0)],
        width=[(.030, .0370), (.050, .0435), (.065, .0485), (.080, .0525), (.095, .0555), (.110, .0565), (.125, .0575), (.145, .0600), (.165, .0595), (.185, .0530), (.205, .0350), (.215, .0200), (.222, .0)],
        jaw=[(0, .0300), (.24, .0303), (.36, .0335), (.62, .0450), (.87, .0600), (1.0, .0690), (1.3, .083), (2.0, .086)],
        nose_h=[(.082, 0), (.0865, .0040), (.0905, .0100), (.0950, .0125), (.103, .0090), (.113, .0055), (.124, .0022), (.132, 0)],
        nose_w=[(.082, .0095), (.0905, .0130), (.0950, .0110), (.103, .0074), (.124, .0050), (.132, .005)],
        brush=[((.029, .1185), (.015, .0095), (0, 0, -.0048)), ((.026, .1360), (.020, .0050), (0, 0, .0026)), ((.043, .1020), (.013, .010), (.0016, 0, .0026)), ((.036, .0760), (.012, .013), (-.0016, 0, -.0030))]))
    sh = Sheet(['-'], cols={'core': 'black', 'shine': 'white'})
    sh.feats('-', eye(h, 1, .0135, .0405, [(0, .1160), (.3, .1200), (.65, .1212), (1, .1190)], [(0, .1148), (.3, .1132), (.7, .1130), (1, .1160)], (.44, .1172, .0048, .0052), .0038))
    sh.add('-', 'lid', h.line([(-.0130, .1140), (-.0270, .1118), (-.0420, .1150)], [.0010, .0030, .0010], .0014), 0)
    for s in (1, -1):
        sh.add('-', 'brow', h.line([(s * .0095, .1285), (s * .026, .1355), (s * .046, .1345)], [.0030, .0044, .0008], .0016), 0)
        sh.add('-', 'fold-s', h.line([(s * .0130, .0880), (s * .0200, .0800), (s * .0240, .0700)], [.0003, .0014, .0003], .0008, 6), 0)
        sh.add('-', 'skin', ear(h, size=.032) if s > 0 else ear(h, size=.032).mirror())
    # full lips
    sh.add('-', 'fold-s', h.strip(np.linspace(-.0150, .0150, 11), lambda q: .0622 + .030 * abs(q) + 12 * q * q, lambda q: .0690, 1, .0007), 0)
    sh.add('-', 'fold-s', h.strip(np.linspace(-.0150, .0150, 11), lambda q: .0690, lambda q: .0752 - 24 * q * q - (.0012 if abs(q) < .002 else 0), 1, .0007), 0)
    sh.add('-', 'mouth', mouth(h, .0160, .0690, .0006, .0018), 0)
    # the sight on his shut eye: a ring, a cross through it, four hooks
    c = (-.0275, .1170)
    at = lambda a, k: (c[0] + k * math.cos(math.radians(a)), c[1] + k * math.sin(math.radians(a)))
    for k, t in ((.0165, .0015), (.0112, .0010)):
        for a in range(0, 360, 60):
            sh.add('-', 'black', h.line([at(a, k), at(a + 30, k * 1.0), at(a + 61, k)], [t, t], .0024, 5), 0)
    for a in range(45, 360, 90):
        sh.add('-', 'black', h.line([at(a, .0040), at(a, .0205)], [.0006, .0020, .0012], .0024, 5), 0)
        sh.add('-', 'black', h.line([at(a + 26, .0150), at(a + 45, .0126), at(a + 64, .0150)], [.0004, .0016, .0004], .0024, 5), 0)
    sh.add('-', 'skin', h.mesh, None, 60, CALM)
    sh.add('-', 'skin', neck(.038), 0)
    # the pale cropped sides
    hl = curve([(0, 34), (45, 28), (62, 8), (72, -8), (82, 2), (96, -12), (130, -26), (180, -30)])
    sh.add('-', 'hair', Hair(h).cap(lambda a: hl(abs(a)), .0040), 0)
    # the hat: a tall fur roll in two lobes, split from the brow over the crown
    hc = V([0, .205, -.012])
    def hat(d):
        d = unit(d)
        r = 1 / math.sqrt((d[0] / .094) ** 2 + (d[1] / (.092 if d[1] > 0 else .040)) ** 2 + (d[2] / .104) ** 2)
        for s in (1, -1):
            r += .022 * math.exp(-np.sum((d - unit(V([.55 * s, .80, .05]))) ** 2) / .28)
        cleft = math.exp(-(d[0] / .20) ** 2) * min(1, max(0, (d[1] + .15) / .35)) * min(1, max(0, (d[2] + .55) / .5))
        return r - .026 * cleft, cleft
    N, K = 36, 14
    g = [[hc + hat(dirn(360 * j / N, 88 - (88 + 34) * i / K))[0] * dirn(360 * j / N, 88 - (88 + 34) * i / K) for j in range(N)] for i in range(K + 1)]
    m = Mesh().grid(g, close=True).outward(hc)
    cl = [hat(p - hc)[1] for p in m.v]
    part = lambda f: Mesh(m.v, [t for t in m.f if (np.mean([cl[i] for i in t]) > .50 and np.mean([m.v[i][1] for i in t]) > .182) == f])
    sh.add('-', 'green', part(False), .8, 60)
    sh.add('-', 'white', part(True), 0, 60)
    r = random.Random(9)
    tufts = Mesh(), Mesh()
    for i in range(190):  # (tufts by a golden spiral, lying down and back, longer at the brim)
        e = 1 - 1.52 * (i + .5) / 190
        d = V([math.sin(2.39996 * i) * math.sqrt(1 - e * e), e, math.cos(2.39996 * i) * math.sqrt(1 - e * e)])
        q, k = hat(d)
        if k > .36 or e < -.50:
            continue
        p = hc + (q - .006) * d
        t = unit(V([.5 * d[0], -.55 + r.uniform(-.3, .3), .25 * d[2] - .15]) + V([r.uniform(-.4, .4), 0, r.uniform(-.4, .4)]))
        t = unit(t - d * np.dot(t, d) * .8)
        L = r.uniform(.030, .044) * (1.1 if e < -.1 else 1)
        w = .0078 * r.uniform(.8, 1.2)
        lock = Hair(h).lock([p, p + .5 * L * unit(t + .50 * d), p + L * unit(t + .30 * d)], w, .6, .5, 1.1, up=lambda i, x, d=d: d)
        tufts[i % 3 == 0].add(lock)
    sh.add('-', 'green', tufts[0], .5, 35)
    sh.add('-', 'green-d', tufts[1], .5, 35)
    for s in (1, -1):  # (the badge on each side)
        d = unit(V([s, .28, .10]))
        c0, a, b = hc + (hat(d)[0] + .012) * d, unit(np.cross(d, [0, 1, 0])), None
        b = np.cross(d, a)
        o = lambda k, u: [c0 + u * d + k * (math.cos(t) * a + math.sin(t) * b) for t in np.linspace(0, 2 * math.pi, 14, endpoint=False)]
        sh.add('-', 'button', Mesh().grid([o(.017, -.010), o(.017, 0), o(.014, .003), o(.001, .003)], close=True).outward(c0), .5, 30)
        for t in range(3):
            x = math.cos(t * math.pi / 3) * a + math.sin(t * math.pi / 3) * b
            y = .0010 * np.cross(d, x)
            z = c0 + .0036 * d
            bar = Mesh([z - .012 * x - y, z + .012 * x - y, z + .012 * x + y, z - .012 * x + y], [(0, 1, 2), (0, 2, 3)])
            sh.add('-', 'black', Mesh(bar.v, bar.f).add(Mesh(bar.v, bar.f).flip()), 0)
    return {('art-barro.json', 'lille'): sh}, {'fold-s': 0x563830}


HEADS = {'ichigo': ichigo, 'kenpachi': kenpachi, 'hisagi': hisagi, 'rukia': rukia, 'yamamoto': yamamoto, 'lille': lille}


# ---------------------------------------------------------------- writing and pictures

def reorder(entry, order):
    """The shapes with their tags' last occurrences in ORDER (it fixes the mesh ids)."""
    tag = lambda s: s[s.index('tag') + 1] if 'tag' in s else '-'
    out = [entry[0]] + [s for s in entry[1:] if tag(s) == '-']
    for t in order:
        these = [s for s in entry[1:] if tag(s) == t]
        assert these, f'no shape for the tag {t}'
        out += these
    assert len(out) == len(entry), {tag(s) for s in entry[1:]} - set(order)
    return out


def store(sheets, extra):
    files = {}
    for (fn, body), sh in sheets.items():
        for f in (fn, 'bodies.json'):
            if f not in files:
                files[f] = json.load(open(os.path.join(DATA, f)))
        d, row = files[fn], files['bodies.json'][body]
        spec = row['spec'] if fn == 'bodies.json' else d['specs'][body]
        entry, tris = sh.entry()
        i = next(i for i, e in enumerate(spec) if e[0] == 'head')
        old = [s[s.index('tag') + 1] if 'tag' in s else '-' for s in spec[i][1:]]
        order = [t for k, t in enumerate(old) if t not in old[k + 1:] and t != '-']
        # (the shapes no sculpt replaces: the ice, the beard's core and cords)
        entry[1:1] = [s for s in spec[i][1:] if s[0] != 'mesh' and s[s.index('c') + 1] in sh.keep and s[0] in sh.keep[s[s.index('c') + 1]]]
        spec[i] = reorder(entry, order)
        more = extra.get(body, extra)
        have = {p[0]: p for p in row['palette']}
        for k, c in more.items():
            if k in have:
                have[k][1] = c
            else:
                row['palette'].append([k, c])
        print(f'{body}: {tris} triangles')
    for fn, d in files.items():
        if fn == 'bodies.json':
            s = '{\n' + ',\n'.join(json.dumps(k) + ':' + json.dumps(v, separators=(',', ':'), sort_keys=True) for k, v in d.items()) + '\n}\n'
        else:
            s = json.dumps(d, separators=(',', ':'))
        open(os.path.join(DATA, fn), 'w').write(s)


def scene(sh, pal, hide=()):
    """The head in Blender's scene: an object a colour and tag, for the .blend and the pictures."""
    bpy.ops.wm.read_factory_settings(use_empty=True)
    for tag, items in sh.t.items():
        if tag in hide:
            continue
        for k, (col, m, *_r) in enumerate(items):
            me = bpy.data.meshes.new(f'{tag}.{col}.{k}')
            me.from_pydata([(-p[0], -p[2], p[1]) for p in m.v], [], [list(f) for f in m.f])
            ob = bpy.data.objects.new(me.name, me)
            bpy.context.scene.collection.objects.link(ob)
            c = pal.get(col, 0x808080)
            name = f'c{c:06x}'
            mt = bpy.data.materials.get(name) or bpy.data.materials.new(name)
            rgb = [((c >> s & 255) / 255) ** 2.2 for s in (16, 8, 0)]
            mt.diffuse_color = (*rgb, 1)
            me.materials.append(mt)


def main():
    av = sys.argv[sys.argv.index('--') + 1:] if '--' in sys.argv else []
    opt = lambda k: av.pop(av.index(k) + 1) if k in av else None
    blend = opt('--blend')
    names = [a for a in av if not a.startswith('--')]
    for n in (HEADS if names == ['all'] else names):
        sheets, extra = HEADS[n]()
        store(sheets, extra)
        if blend:
            (fn, body), sh = next(iter(sheets.items()))
            pal = dict(reversed([tuple(p) for p in json.load(open(os.path.join(DATA, 'bodies.json')))[body]['palette']]))
            scene(sh, pal, ('face-shout', 'face-hurt', 'face-closed', 'kessa', 'mark'))
            bpy.ops.wm.save_as_mainfile(filepath=os.path.abspath(blend.replace('NAME', n)))


main()
