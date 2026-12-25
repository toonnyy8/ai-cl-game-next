"""The fighters' heads from their generated ones (gen_head.py: the shared parts). Everything measured on the clean
front picture is given in its pixels: the mesh is registered on that picture first, so the drawn features land where the sheet has them.

  blender -b --factory-startup --python-exit-code 1 -P tools/blender/cast_heads.py -- NAME FILE.glb FRONT.png

Run it on the bodies as they were before these heads (6c664eda): the old shapes that stay (horns, cords, the choker, Lille's opened eye) are
moved to the new head's measure, so a second run on its own output would move them twice."""
import json
import os
import sys

import bpy
import numpy as np
from mathutils import Vector
from mathutils.geometry import delaunay_2d_cdt
from mathutils.bvhtree import BVHTree
from mathutils.kdtree import KDTree

sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))

from gen_head import DATA, FROM, Surface, arr, edges, hsv, load, normals, relax, unit_rows  # noqa: E402
from sculpt import Mesh, V, eye, face_front, unit  # noqa: E402

EYE_Y, CHIN_Y = .119, .034  # (every head is drawn at this measure, then sized)


def inside(poly, x, y):
    r = np.zeros(len(x), bool)
    p = V(poly, float)
    for (x0, y0), (x1, y1) in zip(p, np.roll(p, -1, 0)):
        k = (y0 > y) != (y1 > y)
        r ^= k & (x < (x1 - x0) * (y - y0) / np.where(y1 == y0, 1, y1 - y0) + x0)
    return r


class Sheet:
    """The front picture: its colours, and its pixels <-> the joint frame."""

    def __init__(self, path, eye, chin, cx):
        im = bpy.data.images.load(path)
        w, h = im.size
        self.a = np.array(im.pixels[:]).reshape(h, w, 4)[::-1]
        self.eye, self.cx, self.k = eye, cx, (EYE_Y - CHIN_Y) / (chin - eye)

    def at(self, px, py):
        return -(px - self.cx) * self.k, EYE_Y - (py - self.eye) * self.k

    def px(self, v):
        return self.cx - v[:, 0] / self.k, self.eye + (EYE_Y - v[:, 1]) / self.k

    def register(self, v, f, c):
        """Lay the raw mesh on the picture: the scale and shift under which its front's colours match best."""
        h, w = self.a.shape[:2]
        lo, hi = v.min(0), v.max(0)
        t = BVHTree.FromPolygons([Vector(p) for p in v], f.tolist())
        q, col = [], []
        for y in np.linspace(lo[1], hi[1], 90):
            for x in np.linspace(lo[0], hi[0], 70):
                r = t.ray_cast(Vector((x, y, hi[2] + 1)), Vector((0, 0, -1)))
                if r[0] is not None:
                    q.append((x, y))
                    col.append(c[f[r[2]]].mean(0))
        q, col = V(q), V(col)
        s = h / (hi[1] - lo[1])
        best = (9, s, w / 2 + .5 * (lo[0] + hi[0]) * s, hi[1] * s)

        def score(s, dx, dy):
            px, py = np.rint(dx - q[:, 0] * s).astype(int), np.rint(dy - q[:, 1] * s).astype(int)
            ok = (px >= 0) & (px < w) & (py >= 0) & (py < h)
            p = self.a[np.clip(py, 0, h - 1), np.clip(px, 0, w - 1)]
            return np.where(ok & (p[:, 3] > .5), np.abs(p[:, :3] - col).mean(1), .7).mean()
        ds, dm = .05, .05 * h
        for _ in range(7):
            _, s0, x0, y0 = best
            for i in (-1, -.5, 0, .5, 1):
                s1 = s0 * (1 + i * ds)
                for j in (-1, -.5, 0, .5, 1):
                    for k in (-1, -.5, 0, .5, 1):  # (scaled about the picture's middle)
                        x1, y1 = w / 2 + (x0 - w / 2) * s1 / s0 + j * dm, h / 2 + (y0 - h / 2) * s1 / s0 + k * dm
                        e = score(s1, x1, y1)
                        if e < best[0]:
                            best = (e, s1, x1, y1)
            ds, dm = ds * .6, dm * .6
        print('registered: error %.3f scale %.3f of the height, shift %.1f %.1f px' % (best[0], best[1] * (hi[1] - lo[1]) / h, best[2] - w / 2, best[3] - hi[1] * s))
        return best[1:]


def cut(path, sheet, sure, force=(), tris=6500, lip=(.0655, .0555), flat=(), soft=None, calm=None, balls=None, floor=None, bend=None, clear=(), crumbs=40, ears=None):
    """The generated head made light, cut into the classes SURE names: {class: f(hue, sat, val, v) -> its certain points}. FORCE: (class,
    polygon px) on the front of the face. BEND: the points' last move (a beard laid on the chest). CLEAR: (class,
    polygon px) dropped from in front of the face. A patch under CRUMBS triangles takes its surroundings' class. Returns ({class: Mesh}, Surface)."""
    soft, calm, balls, floor = soft or {}, calm or {}, balls or {}, floor or {}
    v, f, c = arr(load(path))
    s, dx, dy = sheet.register(v, f, c)
    k = sheet.k
    v = np.stack([(v[:, 0] * s - dx + sheet.cx) * k, EYE_Y - (dy - v[:, 1] * s - sheet.eye) * k, v[:, 2] * s * k], 1)
    m = (np.abs(v[:, 0]) < .010) & (np.abs(v[:, 1] - lip[0]) < .004)
    v[:, 2] += lip[1] - v[m][:, 2].max()
    print('box', v.min(0).round(3), v.max(0).round(3))
    e = edges(f)
    deg = np.maximum(1, np.bincount(e.ravel(), minlength=len(v)))[:, None]
    names = list(sure)
    h, sa, va = hsv(c)
    x = np.zeros((len(v), len(names)))
    for i, q in enumerate(names):
        x[:, i] = sure[q](h, sa, va, v)
    n0 = normals(relax(v, e, deg, 4), f)
    px, py = sheet.px(v)
    for q, poly in force:
        k0 = inside(poly, px, py) & (n0[:, 2] > .15) & (v[:, 2] > .0)
        x[k0] = [q == p for p in names]
    known = x.sum(1)[:, None] == 1
    x0 = np.where(known, x, 0)
    x = np.where(known, x, 1 / len(names))
    for _ in range(60):
        x = np.where(known, x0, relax(x, e, deg, 1, 1.0))
    x = relax(x, e, deg, 6)
    top = x.argmax(1)
    w = np.stack([np.minimum(relax(v, e, deg, soft.get(q, 6)), 9) for q in names])  # (each class smoothed its own amount)
    v = w[top, np.arange(len(v))]
    w = np.zeros(len(v))
    for cx, cy, rx, ry in flat:
        w = np.maximum(w, np.clip(1.6 - 1.6 * np.hypot((px - cx) / rx, (py - cy) / ry), 0, 1) * (v[:, 2] > .01) * (top == names.index('skin')))
    for _ in range(60):
        v = v + w[:, None] * (relax(v, e, deg, 1) - v)
    if ears:  # (|x| where they start, how much of their reach stays: laid back against the head, the hair about them with them)
        x0, k = ears
        w = np.clip(1.5 - np.abs(v[:, 1] - .110) / .034, 0, 1) * np.clip(1.5 - np.abs(v[:, 2] + .022) / .024, 0, 1)
        v[:, 0] = np.where(np.abs(v[:, 0]) > x0, np.sign(v[:, 0]) * (x0 + (np.abs(v[:, 0]) - x0) * (1 - (1 - k) * w)), v[:, 0])
    n = normals(relax(v, e, deg, 8), f)
    low = V([floor.get(q, .016 if q == 'skin' else -9) for q in names])[top]  # (each class ends at its floor: cut before the triangles grow)
    f = f[~np.all(v[f][:, :, 1] < low[f], axis=1)]
    me = bpy.data.meshes.new('d')
    me.from_pydata([(-p[0], -p[2], p[1]) for p in v], [], f.tolist())
    ob = bpy.data.objects.new('d', me)
    bpy.context.scene.collection.objects.link(ob)
    ob.modifiers.new('d', 'DECIMATE').ratio = tris / len(f)
    lm = ob.evaluated_get(bpy.context.evaluated_depsgraph_get()).to_mesh()
    lm.calc_loop_triangles()
    lv, lf = np.empty(len(lm.vertices) * 3), np.empty(len(lm.loop_triangles) * 3, int)
    lm.vertices.foreach_get('co', lv)
    lm.loop_triangles.foreach_get('vertices', lf)
    lv, lf = FROM(lv.reshape(-1, 3)), lf.reshape(-1, 3)
    kd = KDTree(len(v))
    for i, p in enumerate(v):
        kd.insert(Vector(p), i)
    kd.balance()
    near = lambda p, m: [j for _, j, _ in kd.find_n(Vector(p), m)]
    ln = V([unit(n[near(p, 6)].sum(0)) for p in lv])
    fx = V([x[[j for q in (lv[t].mean(0), .5 * (lv[t[0]] + lv[t[1]]), .5 * (lv[t[1]] + lv[t[2]]), .5 * (lv[t[2]] + lv[t[0]])) for j in near(q, 4)]].mean(0) for t in lf]).argmax(1)
    fx = whole(lf, fx, crumbs)
    mx, my = sheet.px(lv[lf].mean(1))
    mid = lv[lf].mean(1)
    for q, poly in clear:
        fx[(fx == names.index(q)) & (poly(mid) if callable(poly) else inside(poly, mx, my) & (mid[:, 2] > .02))] = -1
    out = {}
    for i, q in enumerate(names):
        t = lf[fx == i]
        if not len(t):
            continue
        ball = unit_rows(lv - balls.get(q, V([0, .115, -.045]) if q == 'skin' else V([0, .150, -.020])))
        a = np.full((len(lv), 1), calm.get(q, .66 if q == 'skin' else .42))
        if q == 'skin':
            a = a * (1 - .85 * np.clip(1 - np.linalg.norm((lv - [0, .085, .062]) / [.018, .022, .03], axis=1), 0, 1)[:, None])
        nn = unit_rows(ln + a * (ball - ln))
        if q == 'skin':  # (under the jaw the neck is in its shadow)
            u = (np.clip((.052 - lv[:, 1]) / .012, 0, 1) * np.clip((.036 - lv[:, 2]) / .010, 0, 1))[:, None]
            nn = unit_rows(nn + u * (V([0, -1, 0]) - nn))
        p = lv.copy()
        if q == 'skin':  # (the neck narrows into the body's)
            p = p - np.clip((.050 - p[:, 1]) / .035, 0, 1)[:, None] * .24 * (p - [0, 0, -.012]) * [1, 0, 1]
        if bend:
            p = bend(q, p)
        ids = np.unique(t)
        to = np.full(len(lv), -1)
        to[ids] = np.arange(len(ids))
        out[q] = Mesh(p[ids], to[t], nn[ids])
    print({q: len(m.f) for q, m in out.items()})
    return out, Surface(out['skin'].v, out['skin'].f)  # (the skin as it is drawn: a feature never sinks into it)


def whole(f, cls, least):
    """Triangles' classes CLS with every patch of fewer than LEAST given to the class around it."""
    cls = cls.copy()
    e = np.sort(np.concatenate([f[:, [0, 1]], f[:, [1, 2]], f[:, [2, 0]]]), axis=1)
    t = np.tile(np.arange(len(f)), 3)
    o = np.lexsort((e[:, 1], e[:, 0]))
    e, t = e[o], t[o]
    same = np.all(e[1:] == e[:-1], axis=1)
    a, b = t[:-1][same], t[1:][same]
    lab = np.arange(len(f))
    link = cls[a] == cls[b]
    while True:  # (the least label along the links)
        new = lab.copy()
        np.minimum.at(new, a[link], lab[b[link]])
        np.minimum.at(new, b[link], lab[a[link]])
        new = new[new]
        if np.array_equal(new, lab):
            break
        lab = new
    n = np.bincount(lab, minlength=len(f))
    for k in np.flatnonzero((n > 0) & (n < least)):
        m = np.concatenate([b[(lab[a] == k) & (lab[b] != k)], a[(lab[b] == k) & (lab[a] != k)]])
        if len(m):
            cls[lab == k] = np.bincount(cls[m]).argmax()
    return cls


class Draw:
    """Features on the face, given in the picture's pixels."""

    def __init__(self, sheet, h):
        self.s, self.h, self.k = sheet, h, sheet.k

    def line(self, pts, widths, off=.0010, n=12):
        return self.h.line([self.s.at(*p) for p in pts], [w * self.k for w in widths], off, n)

    def area(self, top, bottom, off=.0010):
        """Between two curves of px points, both from left to right."""
        return self.decal([list(top) + list(bottom)[::-1]], off)

    def decal(self, contours, off, step=16, jump=.012):
        """The sheet's own shapes (trace.py's contours, holes among them) laid on the skin: cut into triangles small enough to follow it. Where
        one would hang between the jaw and the neck behind it, it stays on the nearer."""
        pts, seg = [], []
        for c in contours:  # (a long edge follows the skin too)
            c = [p + (q - p) * i / k for p, q in zip(V(c), np.roll(V(c), -1, 0)) for k in [int(np.ceil(np.linalg.norm(q - p) / step)) or 1] for i in range(k)]
            n = len(pts)
            pts += [tuple(p) for p in c]
            seg += [(n + i, n + (i + 1) % len(c)) for i in range(len(c))]
        if not pts:
            return Mesh()
        a = V(pts)
        gx, gy = np.meshgrid(np.arange(a[:, 0].min(), a[:, 0].max(), step), np.arange(a[:, 1].min(), a[:, 1].max(), step))
        gx = gx + (np.arange(gx.shape[0]) % 2)[:, None] * step / 2
        odd = lambda x, y: np.logical_xor.reduce([inside(c, x, y) for c in contours])
        g = np.stack([gx.ravel(), gy.ravel()], 1)
        pts += [tuple(p) for p in g[odd(g[:, 0], g[:, 1])]]
        vs, _, fs = delaunay_2d_cdt([Vector(p) for p in pts], seg, [], 0, 1e-4)[:3]
        vs, fs = V([p[:] for p in vs]), V([f for f in fs if len(f) == 3], int)
        m = vs[fs].mean(1)
        fs = fs[odd(m[:, 0], m[:, 1])]
        q, ok = np.zeros((len(vs), 3)), np.zeros(len(vs), bool)
        for i, p in enumerate(vs):
            x, y = self.s.at(*p)
            r = self.h.bvh.ray_cast(Vector((x, y, .3)), Vector((0, 0, -1)))
            if r[0] is not None and r[0][2] > -.03:
                nr = V(r[1]) * (1 if r[1][2] > 0 else -1)
                q[i], ok[i] = V(r[0]) + off * unit(nr + [0, 0, 1]), True
        out = Mesh()
        for f in fs:
            if ok[f].all():
                p = q[f].copy()
                n = np.abs(unit(np.cross(p[1] - p[0], p[2] - p[0])))
                if n[2] < .30 and n[0] > 1.5 * n[1] and np.ptp(p[:, 2]) <= jump:
                    continue  # (the face turns away here: a drawing from the front would smear)
                if np.ptp(p[:, 2]) > jump:
                    p[:, 2] = np.maximum(p[:, 2], p[:, 2].max() - .002)
                out.add(Mesh(p, [(0, 1, 2)]))
        return face_front(out)

    def sheet(self, traced, colours, regions):
        """Every traced region: [(tag, colour, Mesh)], COLOURS for its line, shade and white, REGIONS {region: tag}."""
        lift = {'shade': .0007, 'white': .0011, 'line': .0016}
        # (the eyes and the mouth: finer, their lines well clear of the whites)
        fine = lambda r, k: (lift[k] + .0008 * (k == 'line'), 10) if r != 'face' else (lift[k], 16)
        return [(tag, colours[k], self.decal(traced[r][k], *fine(r, k))) for r, tag in regions.items() for k in ('shade', 'white', 'line') if traced[r][k] and k in colours]

    def traced(self, png, colours, regions):
        with open(png.replace('-front.png', '.json')) as f:
            return self.sheet(json.load(f), colours, regions)

    def eye(self, inner, outer, up, lo, iris, lash=11, wing=12, names=None, dy=0, **k):
        """sculpt.eye from px: UP / LO from the inner corner to the outer; IRIS (x, y, rx, ry). DY lifts the upper lid (px)."""
        x0, x1 = self.s.at(inner, 0)[0], self.s.at(outer, 0)[0]
        s = 1 if x1 > 0 else -1
        t = lambda p, d: ((p[0] - inner) / (outer - inner), self.s.at(0, p[1] - d)[1])
        names = names or {}
        i = ((iris[0] - inner) / (outer - inner), self.s.at(0, iris[1])[1], iris[2] * self.k, iris[3] * self.k) if iris else None
        out = eye(self.h, s, s * x0, s * x1, [t(p, dy) for p in up], [t(p, -.3 * dy) for p in lo], i, lash * self.k, wing * self.k, **k)
        return [(names.get(c, c), m) for c, m in out if names.get(c, c)]


def mirror(pts, cx):
    return [(2 * cx - p[0], *p[1:]) for p in pts]


def store(place, tags, girth, down=0.0, keep=(), old_girth=1.0, neck=None, palette=None, colours=None, own=None, fixed=lambda s: False, also=None, build=None):
    """TAGS: {tag or '-': [(colour, Mesh, ink)]} into the bodies PLACE ({file: [body]}): the head's new GIRTH (a number, or x, y, z), the whole of it DOWN (before the
    girth; by body if a dict). An old shape stays when its colour is in KEEP or its tag is not given: with the head, or where it was (FIXED). COLOURS replace a
    body's own palette entries, PALETTE adds missing ones (OWN: by body). ALSO(spec): one more change to the body; BUILD(body): to
    its girths."""
    tag = lambda s: s[s.index('tag') + 1] if 'tag' in s else '-'

    def kept(s, down):
        r = old_girth / g3[0]
        s = list(s)
        i = s.index('at') + 1
        if fixed(s):
            s[1:i - 1] = [round(q * r, 5) if isinstance(q, (int, float)) and s[j] != 'seg' else q for j, q in enumerate(s[1:i - 1])]
            s[i] = [round(q * r, 5) for q in s[i]]
        else:
            s[i] = [s[i][0], round(s[i][1] - down, 5), s[i][2]]
        return s
    g3 = girth if isinstance(girth, (list, tuple)) else [girth] * 3
    bodies = json.load(open(os.path.join(DATA, 'bodies.json')))
    for fn, names in place.items():
        d = bodies if fn == 'bodies.json' else json.load(open(os.path.join(DATA, fn)))
        for b in names:
            spec = d['specs'][b] if 'specs' in d else d[b]['spec']
            low = down.get(b, down['']) if isinstance(down, dict) else down
            i = next(i for i, q in enumerate(spec) if q[0] == 'head')
            old = spec[i][1:]
            have = list(map(tag, old))
            out, n = ['head'], 0
            for t in [t for j, t in enumerate(have) if t not in have[:j]]:
                one = {}
                for col, m, ink in tags.get(t, []):
                    m = Mesh([p - [0, low, 0] for p in m.v], m.f, m.n)
                    key = (col, ink, m.n is not None)
                    one[key] = one[key].add(m) if key in one else m
                for (col, ink, _), m in one.items():
                    vv, ff, nr, cnt = m.pack()
                    n += cnt
                    out.append(['mesh', 'v', vv, 'f', ff] + (['n', nr] if nr else []) + ['c', col] + (['tag', t] if t != '-' else []) + (['ink', ink] if ink is not None else []))
                out += [kept(s, low) for s in old if tag(s) == t and (t not in tags or s[s.index('c') + 1] in keep)]
            spec[i] = out
            if neck:
                next(q for q in spec if q[0] == 'neck')[1][2] = neck
            pal = bodies[b]['palette']
            for q, col in {**(palette or {}), **((own or {}).get(b) or {})}.items():
                if all(p[0] != q for p in pal):
                    pal.append([q, col])
            for q, col in ((colours or {}).get(b) or {}).items():
                next(p for p in pal if p[0] == q)[1] = col
            bodies[b]['girth'] = [q for q in bodies[b]['girth'] or [] if q[0] != 'head'] + [['head', *g3]]
            if also:
                also(spec)
            if build:
                build(bodies[b])
            print(b, n, 'triangles')
        if d is not bodies:
            open(os.path.join(DATA, fn), 'w').write(json.dumps(d, separators=(',', ':')))
    open(os.path.join(DATA, 'bodies.json'), 'w').write('{\n' + ',\n'.join(json.dumps(k) + ':' + json.dumps(q, separators=(',', ':'), sort_keys=True) for k, q in bodies.items()) + '\n}\n')


DARK = lambda h, s, v, p: v < .34
SKIN = lambda h, s, v, p: (v > .60) & (h < 45) & (s > .08)


# ---------------------------------------------------------------- the fighters

def rukia(glb, png):
    s = Sheet(png, 478, 785, 350)
    m, h = cut(glb, s, {'skin': SKIN, 'hair': DARK}, tris=4200, lip=(.0635, .0525),
               force=[('skin', [(178, 384), (296, 400), (300, 470), (285, 520), (190, 515), (168, 470)]), ('skin', [(384, 400), (505, 380), (540, 440), (530, 515), (430, 520), (402, 480), (385, 425)]),
                      ('skin', [(230, 540), (338, 540), (400, 620), (425, 670), (350, 772), (270, 700)])],
               flat=((235, 475, 85, 50), (470, 475, 85, 50)), calm={'hair': .55, 'skin': .74})
    d = Draw(s, h)
    t = {q: [] for q in ('-', 'face-neutral', 'face-closed', 'face-shout', 'face-hurt')}
    add = lambda q, col, me, ink=0: t[q].append((col, me, ink))
    add('-', 'hair', m['hair'], .5)
    add('-', 'skin', m['skin'], 1.0)
    side = lambda pts, sg: pts if sg > 0 else mirror(pts, 353)
    for sg in (1, -1):
        X = lambda x: x if sg > 0 else 706 - x
        up, lo = side([(303, 452), (275, 443), (230, 440), (185, 442), (162, 447)], sg), side([(303, 462), (290, 496), (260, 512), (235, 516), (205, 508), (178, 480), (162, 449)], sg)
        look = dict(iris=(X(243), 470, 36, 36), lash=12, wing=6, low_lash=.0009, crease=0)
        for q in d.eye(X(303), X(162), up, lo, **look):
            add('face-neutral', *q)
        add('face-neutral', 'fold-s', d.line(side([(300, 428), (270, 425), (225, 427)], sg), [1, 4, 1]))
        brow = side([(303, 402), (240, 389), (172, 393)], sg)
        add('face-neutral', 'brow', d.line(brow, [10, 8, 2], .0016))
        add('face-closed', 'brow', d.line(brow, [10, 8, 2], .0016))
        add('face-closed', 'lid', d.line(side([(300, 478), (235, 500), (165, 474)], sg), [5, 11, 5], .0016))
        for q in d.eye(X(303), X(162), up, lo, **{**look, 'iris': (X(243), 468, 32, 33)}, dy=-6):
            add('face-shout', *q)
        add('face-shout', 'brow', d.line(side([(306, 425), (245, 392), (172, 376)], sg), [13, 11, 3], .0016))
        add('face-hurt', 'lid', d.line(side([(300, 487), (235, 474), (168, 492)], sg), [6, 13, 5], .0016))
        add('face-hurt', 'lid', d.line(side([(296, 452), (240, 470), (205, 476)], sg), [3, 7, 2], .0018))
        add('face-hurt', 'brow', d.line(side([(300, 410), (240, 398), (175, 412)], sg), [11, 9, 3], .0016))
    for tag, col, me in d.traced(png, {'shade': 'skin-d'}, {'face': '-', 'mouth': 'face-neutral'}):
        add(tag, col, me)
    for q in ('face-neutral', 'face-closed'):
        add(q, 'mouth', d.line([(303, 680), (350, 673), (400, 680)], [2, 5, 2], .0010))
    add('face-shout', 'mouth', d.area([(300, 672), (350, 660), (402, 672)], [(300, 676), (320, 712), (350, 722), (382, 712), (402, 676)], .0010))
    add('face-shout', 'eye', d.area([(316, 671), (350, 664), (386, 671)], [(316, 676), (350, 677), (386, 676)], .0016))
    add('face-hurt', 'mouth', d.area([(300, 676), (350, 664), (402, 676)], [(300, 690), (350, 700), (402, 690)], .0010))
    add('face-hurt', 'eye', d.area([(308, 679), (350, 669), (394, 679)], [(308, 688), (350, 694), (394, 688)], .0016))
    add('face-hurt', 'clench', d.line([(308, 683), (350, 682), (394, 683)], [2, 4, 2], .0021))
    store({'bodies.json': ['rukia', 'rukia-bankai', 'rukia-core', 'rukia-zero']}, t, 1.44, {'': .0207, 'rukia-bankai': .0073}, ('ice',), 1.3, palette={'fold-s': 0xB08A78, 'skin-d': 0xB8957F},
          fixed=lambda s: 'ice-trim' in s, colours={q: {'pupil': 0x4E4470} for q in ('rukia', 'rukia-core')}, own={q: {'skin-d': 0xAAA2A8} for q in ('rukia-bankai', 'rukia-zero')})


def hisagi(glb, png):
    s = Sheet(png, 450, 766, 342)
    m, h = cut(glb, s, {'skin': lambda h, s, v, p: (v > .50) & (h < 50) & (s > .12) | (h > 190) & (h < 260) & (s > .35) & (v > .35), 'hair': DARK}, tris=4900, lip=(.0645, .0555), floor={'skin': .030}, clear=[('hair', [(196, 440), (312, 436), (318, 600), (190, 600)])],
               force=[('skin', [(392, 428), (505, 398), (520, 470), (520, 580), (470, 690), (400, 762), (290, 762), (230, 690), (225, 560), (265, 480), (345, 470)]), ('skin', [(205, 436), (300, 436), (330, 470), (200, 468)])],
               flat=((250, 450, 55, 24), (437, 450, 60, 24)), calm={'hair': .45})
    d = Draw(s, h)
    t = {'-': []}
    add = lambda col, me, ink=0: t['-'].append((col, me, ink))
    add('hair', m['hair'], .5)
    add('skin', m['skin'], 1.0)
    look = dict(lash=8, wing=9, low_lash=.0009, crease=0)
    for q in d.eye(302, 200, [(302, 449), (268, 436), (232, 435), (200, 444)], [(302, 456), (285, 463), (250, 466), (218, 461), (200, 446)], (246, 447, 19, 18), **look):
        if q[0] != 'lid':
            add(*q)
    for q in d.eye(384, 490, [(384, 454), (410, 439), (440, 434), (470, 435), (490, 441)], [(384, 458), (400, 463), (435, 466), (465, 460), (490, 443)], (438, 448, 19, 18), **look):
        if q[0] != 'lid':
            add(*q)
    for tag, col, me in d.traced(png, {'line': 'lid', 'shade': 'skin-d'}, {'face': '-', 'eyes': '-', 'mouth': '-'}):
        add(col, me)
    add('stripe', d.area([(285, 488), (322, 474), (350, 474), (388, 490), (478, 490), (512, 474)], [(285, 517), (325, 502), (350, 503), (388, 518), (480, 518), (512, 505)], .0014))
    for pts in ([(480, 530), (467, 534), (461, 582), (473, 578), (476, 556), (464, 559)], [(500, 541), (487, 545), (490, 524), (503, 520), (495, 566), (484, 571)]):
        for a, b in zip(pts, pts[1:]):
            add('stripe', d.line([a, b], [5, 5, 5], .0014, 3))

    def choker(spec):  # (it lay half inside the chest's skin: up and out)
        for q in next(q for q in spec if q[0] == 'neck')[1:]:
            c, i = q[q.index('c') + 1], q.index('at') + 1 if 'at' in q else 0
            if c == 'band':
                q[1] = .056
            if c in ('band', 'stud'):
                q[i] = [round(q[i][0] * 1.19, 4), .082, round(q[i][2] * 1.19, 4)]
    store({'bodies.json': ['hisagi', 'hisagi-bankai']}, t, 1.518, .0167, (), 1.16, also=choker, palette={'skin-d': 0xA98468, 'fold-s': 0xA97A58, 'core': 0x16161A, 'shine': 0xFFFFFF}, colours={q: {'pupil': 0x85858C} for q in ('hisagi', 'hisagi-bankai')})


def shaded_neck(spec):
    """The body's neck in the jaw's shadow."""
    q = next(q for q in spec if q[0] == 'neck')[1]
    q[q.index('c') + 1] = 'skin-d'


def leaner(b):
    """Kenpachi's trunk and shoulders to the full-body settei's (the shoulders' width 0.55 of the crown to the obi). His body's WIDTH
    (1.18) widens every shape, so the head's own girth below is divided by it: that had made it flat."""
    g = {q[0]: q for q in b['girth']}
    for part, k in (('chest', [.70, 1.0, .86]), ('spine', [.70, 1.0, .86]), ('pelvis', [.75, 1.0, .86]), ('shoulder-r', [.72, .82, .80]), ('shoulder-l', [.72, .82, .80])):
        g[part][1:] = k


def closer(spec):
    """The jaw's shadow on the neck, and the coat's and robe's front edges drawn in: the bare chest a third of the trunk, not half."""
    shaded_neck(spec)
    near = lambda a: round(a * .66, 2) if abs(a) <= 60 else round(360 - (360 - a) * .66, 2) if a >= 300 else a
    for q in spec:
        if q[0] in ('spine', 'chest'):
            for s in q[1:]:
                if 'haori' in s and 'rings' in s:
                    i = s.index('rings') + 1
                    s[i] = [r[:5] + [near(a) for a in r[5:]] for r in s[i]]


def kenpachi(glb, png):
    s = Sheet(png, 485, 787, 393)
    face = [(250, 372), (330, 352), (388, 372), (460, 350), (532, 372), (545, 470), (545, 600), (470, 735), (430, 782), (355, 782), (315, 735), (240, 600), (240, 470)]
    m, h = cut(glb, s, {'skin': lambda h, s, v, p: (v > .45) & (h < 38) & (s > .15) & (s < .62) & (p[:, 2] > -.045), 'hair': lambda h, s, v, p: (v < .34) | (h > 38) & (h < 65) & (s > .62) | (h > 190) & (v < .5) | (p[:, 2] < -.055) & (p[:, 1] > .02)}, tris=6000, lip=(.0697, .0600), crumbs=110, ears=(.047, .5),
               force=[('skin', face)], floor={'skin': -.004}, flat=((310, 485, 50, 22), (472, 485, 50, 22), (393, 660, 95, 30)), calm={'hair': .35, 'skin': .55})
    d = Draw(s, h)
    t = {q: [] for q in ('-', 'face-neutral', 'face-shout', 'face-hurt')}
    add = lambda q, col, me, ink=0: t[q].append((col, me, ink))
    add('-', 'hair', m['hair'], .5)
    add('-', 'skin', m['skin'], 1.0)
    for tag, col, me in d.traced(png, {'line': 'eye', 'shade': 'skin-d', 'white': 'teeth'}, {'face': '-', 'eyes': 'face-neutral', 'mouth': 'face-neutral'}):
        add(tag, col, me)
    names = {'eye': 'teeth', 'pupil': 'eye', 'core': 'teeth', 'shine': '', 'lid': 'eye'}
    side = lambda pts, sg: pts if sg > 0 else mirror(pts, 392)
    for sg in (1, -1):
        X = lambda x: x if sg > 0 else 784 - x
        up, lo = side([(350, 496), (328, 482), (300, 473), (268, 472)], sg), side([(350, 500), (325, 499), (300, 495), (280, 484), (268, 474)], sg)
        for q in d.eye(X(350), X(262), up, lo, (X(313), 484, 7, 7), lash=11, wing=8, low_lash=.0009, crease=0, names=names, dy=-9):
            add('face-shout', *q)
        add('face-shout', 'eye', d.line(side([(374, 486), (325, 456), (245, 424)], sg), [17, 19, 4], .0016))
        add('face-hurt', 'eye', d.line(side([(374, 480), (325, 468), (255, 466)], sg), [16, 17, 4], .0016))
        add('face-hurt', 'eye', d.line(side([(350, 496), (312, 490), (270, 484)], sg), [5, 9, 4], .0016))
    grin = lambda top, bot, gap: (d.area([(302, 640 - top), (345, 650 - top), (393, 654 - top), (441, 650 - top), (484, 640 - top)], [(302, 646), (335, 668 + bot), (393, 684 + bot), (451, 668 + bot), (484, 646)], .0010),
                                  d.area([(312, 645 - top), (345, 655 - top), (393, 659 - top), (441, 655 - top), (474, 645 - top)], [(312, 650), (338, 660 + gap), (393, 668 + gap), (448, 660 + gap), (474, 650)], .0018))
    a, b = grin(12, 52, -6)
    add('face-shout', 'eye', a, .3)  # (the old mouth's hull has a mesh id: it stays filled)
    add('face-shout', 'teeth', b)
    add('face-shout', 'teeth', d.area([(345, 706), (393, 714), (441, 706)], [(345, 710), (393, 728), (441, 710)], .0018))
    a, b = grin(6, 8, 16)
    add('face-hurt', 'eye', a)
    add('face-hurt', 'teeth', b)
    add('face-hurt', 'eye', d.line([(315, 658), (393, 664), (470, 658)], [2, 4, 2], .0024))
    put = lambda bodies, tags, keep: store({'bodies.json': bodies}, tags, (1.24, 1.52, 1.24), .0169, keep, 1.0, build=leaner,
                                            neck=[[0, -.02, -.012, .062, .056], [0, .03, -.018, .050, .036], [0, .1, -.022, .046, .034]], also=closer)
    put(['kenpachi', 'kenpachi-nomi'], t, ())
    # the oni's black marks, painted: the brow's middle, over the brows, round the eyes, down the cheeks and along the jaw
    m2 = [d.line([(392, 352), (392, 400), (392, 462)], [22, 15, 3], .0020)]
    for sg in (1, -1):
        L = lambda pts, w: m2.append(d.line(side(pts, sg), w, .0020))
        m2.append(d.area(side([(232, 446), (262, 442), (320, 454), (378, 478)], sg)[::sg], side([(236, 470), (262, 496), (300, 512), (346, 512), (380, 498)], sg)[::sg], .0009))
        L([(352, 418), (312, 404), (272, 398)], [4, 17, 3])
        L([(318, 505), (306, 552), (312, 612)], [22, 13, 2])
        L([(252, 560), (282, 588), (298, 622)], [16, 12, 2])
        L([(256, 650), (296, 684), (336, 700)], [14, 11, 2])
        L([(290, 735), (330, 752), (364, 752)], [12, 9, 2])
    put(['kenpachi-oni'], {**t, '-': t['-'] + [('mark', q, 0) for q in m2]}, ('horn',))


def yamamoto(glb, png):
    s = Sheet(png, 268, 489, 182)
    g, down = 1.43, .014
    # the beard: under the chin it is drawn out to his belt along the front the old one had (y, z in the head joint's metres after the girth)
    front = [(-.57, .186), (-.47, .188), (-.36, .178), (-.22, .162), (-.08, .146), (.03, .130)]

    def bend(q, p):
        if q != 'beard':
            return p
        y0, y1, end = .036, -.137, (-.55 / g + down)
        t = np.clip((y0 - p[:, 1]) / (y0 - y1), 0, 1.04)
        y = np.where(t > 0, y0 - t * (y0 - end), p[:, 1])
        zf = .066
        want = np.interp((y - down) * g, *zip(*front)) / g
        f = zf + (want - zf) * np.clip(t / .22, 0, 1) ** 1.3
        x = p[:, 0] * np.interp(t, [0, .3, .7, 1, 1.04], [1, 1, .62, .10, .02])
        z = np.where(t > 0, f - (zf - p[:, 2]) * np.interp(t, [0, .25, .7, 1], [1, .75, .45, .10]), p[:, 2])
        return np.stack([x, y, z], 1)
    m, h = cut(glb, s, {'skin': lambda h, s, v, p: (h < 45) & (s > .22) & (v > .35), 'beard': lambda h, s, v, p: (s < .16) & (v > .50) | (p[:, 1] < -.01) & (p[:, 2] > -.005)}, tris=5200, lip=(.0790, .0700),
               force=[('skin', [(66, 30), (300, 30), (300, 205), (240, 212), (182, 235), (125, 212), (66, 205)]), ('skin', [(80, 262), (155, 252), (182, 240), (212, 252), (285, 262), (280, 320), (215, 352), (182, 370), (150, 352), (85, 320)])],
               flat=((120, 272, 44, 24), (236, 272, 44, 24)), calm={'beard': .12, 'skin': .55}, balls={'beard': V([0, .05, -.06])}, bend=bend)
    d = Draw(s, h)
    t = {q: [] for q in ('-', 'face-neutral', 'face-shout', 'face-hurt')}
    add = lambda q, col, me, ink=0: t[q].append((col, me, ink))
    add('-', 'beard', m['beard'], .6)
    add('-', 'skin', m['skin'], 1.0)
    side = lambda pts, sg: pts if sg > 0 else mirror(pts, 182)
    for a in ([(66, 104), (130, 165), (220, 236)], [(268, 52), (150, 160), (72, 226)]):
        add('-', 'scar', d.line(a, [4, 6, 4], .0012, 18))
    for a in ([(82, 168), (105, 163), (130, 168)], [(168, 178), (225, 170), (283, 172)], [(96, 203), (112, 199), (130, 203)], [(172, 203), (222, 197), (275, 192)], [(180, 188), (222, 182), (268, 184)]):
        add('-', 'fold-s', d.line(a, [1, 3, 1], .0010))
    for tag, col, me in d.traced(png, {'line': 'lid', 'shade': 'skin-d'}, {'face': '-', 'eyes': 'face-neutral'}):
        add(tag, col, me)
    for sg in (1, -1):
        add('-', 'fold-s', d.line(side([(96, 285), (120, 291), (146, 284)], sg), [1, 3, 1]))
        add('-', 'fold-s', d.line(side([(150, 318), (138, 330), (118, 346)], sg), [2, 4, 1]))
        up, lo = side([(152, 268), (124, 256), (90, 258)], sg), side([(152, 270), (124, 274), (90, 262)], sg)
        X = lambda x: x if sg > 0 else 364 - x
        for q in d.eye(X(152), X(90), up, lo, (X(124), 266, 5, 5), lash=6, wing=4, low_lash=.0008, crease=0, names={'eye': 'white', 'pupil': 'lid', 'core': '', 'shine': ''}):
            add('face-shout', *q)
        add('face-hurt', 'lid', d.line(side([(152, 276), (122, 264), (88, 270)], sg), [4, 9, 3], .0014))
        add('face-hurt', 'lid', d.line(side([(150, 258), (128, 262), (105, 264)], sg), [2, 5, 1], .0014))
    # (both mouths keep a hull: the old ones' mesh ids stay filled)
    add('face-shout', 'mouth', d.area([(152, 436), (182, 424), (212, 436)], [(152, 440), (182, 478), (212, 440)], .0012), .3)
    add('face-hurt', 'mouth', d.area([(156, 440), (182, 430), (208, 440)], [(156, 444), (182, 456), (208, 444)], .0012), .3)
    store({'bodies.json': ['yamamoto', 'yamamoto-bare', 'yamamoto-tybw']}, t, g, down, ('cord',), 1.0, palette={'fold-s': 0xA9826A, 'skin-d': 0xB08870}, fixed=lambda s: True, colours={q: {'beard': 0xDCDFE4} for q in ('yamamoto', 'yamamoto-bare', 'yamamoto-tybw')})


def disc(h, o, d, r, thick, n=12):
    """A flat button of radius R on the surface where the ray from O along D comes in."""
    q = h.bvh.ray_cast(Vector(o), Vector(d))
    p, nr = V(q[0]), unit(V(q[1]))
    nr = nr if np.dot(nr, d) < 0 else -nr
    a = unit(np.cross(nr, [0, 1, 0]))
    b = np.cross(nr, a)
    ring = lambda k, off: [p + off * nr + k * r * (np.cos(t) * a + np.sin(t) * b) for t in np.linspace(0, 2 * np.pi, n, endpoint=False)]
    m = Mesh().grid([ring(1, -.004), ring(1, .7 * thick), ring(.8, thick), ring(.55, .6 * thick), ring(.001, .7 * thick)], close=True)
    return m.outward(p)


def lille(glb, png):
    s = Sheet(png, 512, 850, 236)
    g, down = 1.562, .0158
    m, h = cut(glb, s, {'skin': lambda h, s, v, p: (h < 40) & (s > .30) & (v > .15) & (v < .75), 'green': lambda h, s, v, p: (h > 60) & (h < 170) & (s > .25), 'hair': lambda h, s, v, p: (h > 25) & (h < 75) & (s > .06) & (s < .40) & (v > .62),
                          'white': lambda h, s, v, p: (s < .08) & (v > .82) & (p[:, 1] > .15) & (p[:, 2] > -.03)}, tris=5300, lip=(.0633, .0600), crumbs=60,
               force=[('skin', [(100, 480), (195, 490), (236, 505), (280, 490), (385, 480), (400, 530), (400, 640), (375, 720), (330, 800), (285, 845), (190, 845), (145, 800), (100, 720), (75, 640), (80, 530)])],
               flat=((145, 512, 58, 24), (340, 512, 58, 24)), soft={'green': 2}, calm={'green': .30, 'hair': .5, 'skin': .55}, balls={'green': V([0, .185, -.02]), 'white': V([0, .185, -.02])})
    d = Draw(s, h)
    t = {'-': []}
    add = lambda col, me, ink=0: t['-'].append((col, me, ink))
    for q, ink in (('green', .8), ('white', .5), ('hair', .5), ('skin', 1.0)):
        add(q, m[q], ink)
    hat = Surface(m['green'].v, m['green'].f)
    for sg in (1, -1):
        add('button', disc(hat, V([sg * .3, .2215, .006]), V([-sg, 0, 0]), .0125, .0035), .5)
    side = lambda pts, sg: pts if sg > 0 else mirror(pts, 243)
    for q in d.eye(192, 96, [(192, 521), (160, 506), (125, 502), (96, 503)], [(192, 524), (170, 528), (138, 527), (112, 518), (96, 505)], (148, 512, 16, 16), lash=8, wing=7, low_lash=.0009, crease=0):
        add(*q)
    add('lid', d.line([(294, 522), (338, 517), (392, 508)], [5, 9, 4], .0016))  # (the left one closed under the sight's mark)
    for sg in (1, -1):
        add('brow', d.line(side([(200, 489), (160, 474), (92, 478)], sg), [11, 11, 3], .0018))
        add('fold-s', d.line(side([(205, 540), (186, 552), (160, 550)], sg), [2, 5, 1]))
    c, r = V([340, 512]), 44
    a = np.linspace(0, 2 * np.pi, 13)
    for u, w in zip(a, a[1:]):
        add('black', d.line([c + r * V([np.cos(q), np.sin(q)]) for q in (u, .5 * (u + w), w)], [6, 6, 6], .0022, 3))
    for u in np.radians([45, 135, 225, 315]):
        e = V([np.cos(u), np.sin(u)])
        add('black', d.line([c + (r + 2) * e, c + .5 * r * e], [6, 6, 6], .0022, 3))
    for tag, col, me in d.traced(png, {'line': 'black', 'shade': 'skin-d'}, {'face': '-', 'mouth': '-'}):
        add(col, me)
    x, y = s.at(*c)
    e = h.front(x, y, .0016)
    e = (e - [0, down, 0]) * g
    print('left eye (weapon frame)', [round(float(q), 4) for q in (e[0], e[1], -e[2])])
    # the opened eye drawn over the mark (weapon lb-eye-open) goes where the eye now is
    fn = os.path.join(DATA, 'art-barro.json')
    a = json.load(open(fn))
    vs = [p for q in a['weapons']['lb-eye-open']['sections'] for p in q['verts']]
    o = V([-.0336, .1488, -.0762])
    k = (392 - 294) * s.k * g / .031
    for p in vs:
        p[:3] = [round(float(q), 5) for q in (V(p[:3]) - o) * [k, k, 1] + [e[0], e[1], -e[2] - .001]]
    open(fn, 'w').write(json.dumps(a, separators=(',', ':')))
    store({'art-barro.json': ['lille']}, t, g, down, (), 1.2, palette={'fold-s': 0x5A3626, 'skin-d': 0x5E3A2A, 'core': 0x101410, 'shine': 0xFFFFFF}, colours={'lille': {'pupil': 0x3F9A5A, 'skin': 0x86583F}})


def ichigo(glb, png):
    """Half-Hollow and KESSA alike: the hair combed back off a bare forehead (the user, 2026-12-25)."""
    s = Sheet(png, 458, 755, 300)
    m, h = cut(glb, s, {'skin': lambda h, s, v, p: (v > .52) & (h < 40) & (s < .50) & (s > .08), 'hair': lambda h, s, v, p: (s > .62) & (h < 45) & (v > .30)}, tris=5200, lip=(.0655, .0555), crumbs=10,
               force=[('skin', [(168, 314), (212, 308), (258, 314), (300, 336), (342, 314), (388, 308), (432, 314), (452, 400), (462, 470), (452, 580), (400, 695), (340, 750), (260, 750), (200, 695), (148, 580), (138, 470), (148, 400)])],
               flat=((205, 460, 66, 30), (395, 460, 66, 30)), calm={'hair': .42, 'skin': .66})
    d = Draw(s, h)
    t = {q: [] for q in ('-', 'face-neutral', 'face-shout', 'face-hurt', 'shikai', 'kessa', 'mark')}
    add = lambda q, col, me, ink=0: t[q].append((col, me, ink))
    part = lambda me, f: Mesh(me.v, [q for q in me.f if f(np.mean([me.v[i] for i in q], axis=0))], me.n)
    left = part(m['hair'], lambda p: p[0] < 0)
    add('-', 'hair', part(m['hair'], lambda p: p[0] >= 0), .5)
    add('shikai', 'hair', left, .5)
    add('kessa', 'hair-k', left, .5)
    add('-', 'skin', m['skin'], 1.0)
    side = lambda pts, sg: pts if sg > 0 else mirror(pts, 300)
    for sg in (1, -1):
        X = lambda x: x if sg > 0 else 600 - x
        up, lo = side([(262, 463), (240, 452), (210, 446), (175, 446), (147, 450)], sg), side([(262, 468), (245, 475), (210, 478), (175, 471), (147, 452)], sg)
        look = dict(iris=(X(203), 459, 17, 17), lash=8, wing=7, low_lash=.0009, crease=0)
        for q in d.eye(X(262), X(147), up, lo, **look):
            if q[0] not in ('lid', 'eye'):  # (its lines and its white are the sheet's)
                add('face-neutral', *q)
        add('face-neutral', 'brow', d.line(side([(280, 456), (215, 433), (152, 412)], sg), [9, 10, 3], .0014))
        for q in d.eye(X(262), X(147), up, lo, **{**look, 'iris': (X(203), 458, 14, 15)}, dy=-5):
            add('face-shout', *q)
        add('face-shout', 'brow', d.line(side([(283, 458), (212, 420), (145, 396)], sg), [15, 15, 3], .0018))
        add('face-hurt', 'lid', d.line(side([(262, 474), (210, 459), (150, 464)], sg), [5, 13, 4], .0018))
        add('face-hurt', 'lid', d.line(side([(258, 438), (215, 456), (185, 460)], sg), [3, 7, 2], .0020))
        add('face-hurt', 'brow', d.line(side([(280, 440), (215, 418), (150, 415)], sg), [14, 14, 3], .0018))
    for tag, col, me in d.traced(png, {'line': 'lid', 'shade': 'skin-d', 'white': 'eye'}, {'face': '-', 'eyes': 'face-neutral', 'mouth': 'face-neutral'}):
        add(tag, col, me)
    add('face-shout', 'mouth', d.area([(243, 626), (300, 614), (357, 626)], [(243, 630), (262, 678), (300, 692), (338, 678), (357, 630)], .0010))
    add('face-shout', 'eye', d.area([(254, 627), (300, 618), (346, 627)], [(256, 634), (300, 633), (344, 634)], .0022))
    add('face-hurt', 'mouth', d.area([(240, 636), (300, 622), (360, 636)], [(240, 640), (262, 660), (300, 666), (338, 660), (360, 640)], .0010))
    add('face-hurt', 'eye', d.area([(248, 638), (300, 627), (352, 638)], [(250, 646), (300, 655), (350, 646)], .0022))
    add('face-hurt', 'clench', d.line([(248, 641), (300, 641), (352, 641)], [1, 4, 1], .0034))
    # KESSA: his left half black, the eye in it red
    skin = m['skin']  # (the front edge drawn, the side by the skin's own triangles as far as the hair and the ear)
    add('kessa', 'mask', d.decal([[(300, 330), (322, 318), (350, 306), (360, 400), (360, 700), (345, 756), (300, 760)]], .0013, 14))
    add('kessa', 'mask', part(Mesh([p + .0011 * n for p, n in zip(skin.v, skin.n)], skin.f, skin.n), lambda p: p[0] < -.010 and p[2] > -.012 and p[1] > .037))
    add('kessa', 'blood', d.area(mirror([(262, 464), (210, 447), (150, 449)], 300)[::1], mirror([(262, 467), (210, 477), (150, 452)], 300), .0044))
    # half-Hollow: two black stripes from the hairline through the left eye, a narrow one to the nose's side, a broad one down to the jaw;
    # the eye in them yellow (ch. 675, Rebirth of Souls). KESSA's own eye lies over it
    for a in ([(318, 318), (335, 310), (352, 304), (349, 350), (356, 392), (353, 420), (364, 438), (374, 452), (361, 478), (349, 512), (338, 562), (333, 520), (327, 488), (334, 462), (323, 440), (331, 400), (325, 360)],
              [(364, 302), (400, 296), (438, 302), (441, 350), (435, 400), (453, 430), (464, 455), (453, 490), (437, 508), (432, 560), (424, 610), (410, 656), (402, 676), (398, 650), (404, 610), (404, 570), (398, 522), (380, 502), (356, 488), (352, 462), (366, 440), (362, 412), (371, 372), (363, 330)]):
        add('shikai', 'lid', d.decal([a], .0027))
    add('mark', 'lid', d.line([(352, 330), (356, 360)], [3, 3, 3], .0012, 3))  # (the old stripes' tag, hidden in both forms: its mesh id stays filled)
    ring = lambda rx, ry, top: [(397 + rx * np.cos(u), max(top, 462 + ry * np.sin(u))) for u in np.linspace(0, 2 * np.pi, 18, endpoint=False)]
    for q in ('face-neutral', 'face-shout'):
        add(q, 'iris-h', d.decal([ring(17, 13, 453)], .0033, 8))
        add(q, 'lid', d.decal([ring(4, 7, 455)], .0038, 8))
    store({'bodies.json': ['ichigo', 'ichigo-kessa']}, t, 1.38, .015, ('horn', 'horn-d'), 1.38, palette={'skin-d': 0xB4917A, 'iris-h': 0xF4C430}, own={'ichigo-kessa': {'skin-d': 0x7C3322}}, fixed=lambda s: True, colours={q: {'brow': 0xB9651F} for q in ('ichigo', 'ichigo-kessa')})


HEADS = {'ichigo': ichigo, 'rukia': rukia, 'hisagi': hisagi, 'kenpachi': kenpachi, 'yamamoto': yamamoto, 'lille': lille}


def main():
    name, glb, png = sys.argv[sys.argv.index('--') + 1:][:3]
    HEADS[name](glb, png)


main()
