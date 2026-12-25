"""A generated head (image-to-3D from the settei sheet, build/gen3d) made into the game's: placed on the head joint, cut into hair and
skin by its colours, decimated, given calm normals from the dense mesh, the features drawn on it, written into bodies.json as `mesh`
shapes (docs/bevy/DATA_FORMAT.md §5).

  blender -b --factory-startup --python-exit-code 1 -P tools/blender/gen_head.py -- NAME FILE.glb [--bare]"""
import json
import math
import os
import sys

import bpy
import numpy as np
from mathutils import Vector
from mathutils.bvhtree import BVHTree
from mathutils.kdtree import KDTree

sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
from clay import ear  # noqa: E402
from sculpt import BACK, COLS, ROWS, V, Hair, Head, Mesh, curve, dirn, eye, face_front, spline, tube, unit  # noqa: E402

DATA = os.path.join(os.path.dirname(os.path.abspath(__file__)), '../../rs/duel-data/data')
FROM = lambda p: np.stack([-p[:, 0], p[:, 2], -p[:, 1]], 1)  # (Blender's -> the joint frame: x his right, y up, z forward)


def load(path):
    """The dense mesh: points, triangles (counter-clockwise in the mesh frame), a colour a point (sRGB 0..1)."""
    bpy.ops.wm.read_factory_settings(use_empty=True)
    bpy.ops.import_scene.gltf(filepath=path)
    ob = next(o for o in bpy.context.scene.objects if o.type == 'MESH')
    bpy.context.view_layer.objects.active = ob
    ob.select_set(True)
    bpy.ops.object.transform_apply(location=True, rotation=True, scale=True)
    return ob


def arr(ob):
    me = ob.data
    me.calc_loop_triangles()
    v, f = np.empty(len(me.vertices) * 3), np.empty(len(me.loop_triangles) * 3, int)
    me.vertices.foreach_get('co', v)
    me.loop_triangles.foreach_get('vertices', f)
    v, f = v.reshape(-1, 3), f.reshape(-1, 3)
    ca = me.color_attributes[0]
    c = np.empty(len(ca.data) * 4)
    ca.data.foreach_get('color_srgb', c)
    c = c.reshape(-1, 4)[:, :3]
    if ca.domain == 'CORNER':
        li = np.empty(len(me.loops), int)
        me.loops.foreach_get('vertex_index', li)
        o = np.zeros((len(v), 3))
        n = np.bincount(li, minlength=len(v))
        for k in range(3):
            o[:, k] = np.bincount(li, c[:, k], len(v)) / np.maximum(n, 1)
        c = o
    return FROM(v), f, c


def edges(f):
    return np.unique(np.sort(np.concatenate([f[:, [0, 1]], f[:, [1, 2]], f[:, [2, 0]]]), axis=1), axis=0)


def relax(x, e, deg, times, k=.5):
    for _ in range(times):
        s = np.zeros_like(x)
        np.add.at(s, e[:, 0], x[e[:, 1]])
        np.add.at(s, e[:, 1], x[e[:, 0]])
        x = x + k * (s / deg - x)
    return x


def normals(v, f):
    a, b, c = (v[f[:, i]] * [1, 1, -1] for i in range(3))
    fn = np.cross(b - a, c - a)
    n = np.zeros_like(v)
    for i in range(3):
        np.add.at(n, f[:, i], fn)
    return n / np.maximum(1e-12, np.linalg.norm(n, axis=1))[:, None] * [1, 1, -1]


class Surface(Head):
    """Head's drawing (front, strip, line) on any mesh."""

    def __init__(self, v, f):
        self.bvh = BVHTree.FromPolygons([Vector(p) for p in v], [list(map(int, t)) for t in f])


class Dense:
    """The generated head on the joint: its points (V raw, S smoothed a little, M smoothed until only the masses are left), how much each
    is hair (X), and the rays into it."""

    def __init__(self, path, place, hair_p):
        v, self.f, c = arr(load(path))
        self.v = v = place(v)
        self.e = e = edges(self.f)
        self.deg = deg = np.maximum(1, np.bincount(e.ravel(), minlength=len(v)))[:, None]
        h = hair_p(c, v)
        sure = ~np.isnan(h)
        x = np.where(sure, h, .5)[:, None]
        for _ in range(60):  # (the sure points hold, the rest take their neighbours')
            x = np.where(sure[:, None], np.where(sure, h, 0)[:, None], relax(x, e, deg, 1, 1.0))
        self.x = relax(x, e, deg, 6)[:, 0]
        self.s = relax(v, e, deg, 14)
        self.m = relax(v, e, deg, 170)
        tree = lambda q: BVHTree.FromPolygons([Vector(p) for p in q], self.f.tolist())
        self.ts, self.tm = tree(self.s), tree(self.m)

    def hit(self, tree, o, d):
        """The outermost surface from O along D: (radius, how much hair)."""
        h = tree.ray_cast(Vector(o + .4 * d), Vector(-d))
        return (np.linalg.norm(V(h[0]) - o), self.x[self.f[h[2]]].mean()) if h[0] is not None else (np.nan, 1.0)


C = V([0, .112, -.012])


def skin(g, h, ears, top=.216, lift=.004):
    """A clean face: H's own quads (a Head's grid) laid on the generated face by rays from C; where hair or an ear is in the way the
    surface is spanned from its surroundings. Returns the Mesh with calm normals."""
    v = V(h.mesh.v)
    d = v - C
    base = np.linalg.norm(d, axis=1)
    d = d / base[:, None]
    r, known = base.copy(), np.zeros(len(v), bool)
    for i, q in enumerate(d):
        a, hair = g.hit(g.ts, C, q)
        p = C + a * q
        ear_ = abs(p[0]) > .044 and ears[0] < p[2] < ears[1] and ears[2] < p[1] < ears[3]
        known[i] = hair < .25 and not ear_ and np.isfinite(a) and p[1] < .150 and q[2] > -.75
        if known[i]:
            r[i] = a
    e = edges(V(h.mesh.f, int))
    deg = np.maximum(1, np.bincount(e.ravel(), minlength=len(v)))[:, None]
    # what is hidden: the base head's radius, corrected by what the seen part needed
    k = np.where(known, r / base, 1.0)[:, None]
    k0 = k.copy()
    for _ in range(300):
        k = np.where(known[:, None], k0, relax(k, e, deg, 1, 1.0))
    r = base * k[:, 0] - np.where(known, 0, .0015)
    v = C + d * r[:, None]
    sm = relax(v, e, deg, 2, .5)
    front = np.clip((d[:, 2] - .55) / .2, 0, 1)[:, None]  # (keep the nose and the lips, ease the cheeks and the jaw)
    v = front * v + (1 - front) * sm
    v = .5 * (v + 0) + .5 * v
    f = V(h.mesh.f, int)
    n = normals(relax(v, e, deg, 1), f)
    ball = v - V([0, .115, -.045])
    ball /= np.linalg.norm(ball, axis=1)[:, None]
    nose = np.clip(1 - np.linalg.norm((v - [0, .085, .062]) / [.020, .022, .03], axis=1), 0, 1)[:, None]
    n = n + (.62 * (1 - nose)) * (ball - n)
    return Mesh(v, f, n / np.linalg.norm(n, axis=1)[:, None])


def cap(g, line, scalp, off=.002, over=.0065, n=44, rows=11, c=V([0, .150, -.016])):
    """The hair's mass: rays into the smoothed head from the crown down to LINE(az) (an elevation from C'), closed to the scalp there."""
    grid = []
    for i in range(rows + 1):
        t = i / rows
        row = []
        for j in range(n):
            az = 360 * j / n
            e0 = line(az if az <= 180 else 360 - az)
            d = dirn(az, 89.5 - (89.5 - e0) * t ** .92)
            a, _ = g.hit(g.tm, c, d)
            q = scalp.ray_cast(Vector(c + .4 * d), Vector(-d))[0]  # (always outside the skin, thin at its edge)
            row.append(max(a, np.linalg.norm(V(q) - c) + over * (1 - .6 * t ** 4)) if q is not None else a)
        grid.append(row)
    a = V(grid)
    for _ in range(3):  # (a ray through a gap: its neighbours' radius)
        m = np.nanmedian(np.stack([np.roll(a, 1, 1), np.roll(a, -1, 1), a]), axis=0)
        a = np.where(np.isfinite(a), .5 * a + .5 * m, m)
    out = []
    for i in range(rows + 1):
        t = i / rows
        out.append([c + (a[i, j] + off * (1 - t)) * dirn(360 * j / n, 89.5 - (89.5 - line(min(360 * j / n, 360 - 360 * j / n))) * t ** .92) for j in range(n)])
    out.append([c + .93 * (p - c) for p in out[-1]])  # (turned in under its edge)
    return Mesh().grid(out, close=True).outward(c), out


def tips(g, least=.007, apart=.011, where=lambda p: True):
    """The generated hair's points: where the raw surface stands farthest off the smoothed one: [(root, tip, root normal, mid)]."""
    d = np.linalg.norm(g.v - g.m, axis=1) * (g.x > .6)
    n = normals(g.m, g.f)
    out = []
    for i in np.argsort(-d):
        if d[i] < least:
            break
        p = g.v[i]
        if any(np.linalg.norm(p - q[1]) < apart for q in out) or not where(p):
            continue
        k = (np.linalg.norm(g.v - .5 * (g.v[i] + g.m[i]), axis=1) < .006) & (d > .3 * d[i])
        out.append((g.m[i], p, n[i], g.v[k].mean(0) if k.any() else .5 * (g.m[i] + p)))
    return out


def lock(root, mid, tip, up, w, n=6, thick=.6, full=1.0):
    """One clean lock from inside the mass at ROOT through MID to TIP: a wedge, broad at its root, tapering straight to a point (FULL > 1
    keeps it broad longer)."""
    t = np.linspace(0, 1, n)
    wide = w * (1 - t ** (1.15 * full))
    return tube(list(spline(V([root, mid, tip]), t)), list(wide), list(thick * wide), lambda i, p: up)


def soften(m, c=V([0, .150, -.020]), k=.82):
    """Hair's normals: a ball's, a little of the lock's own, so the mass shades as one."""
    v, f = V(m.v), V(m.f, int)
    n = normals(v, f)
    b = v - c
    b /= np.linalg.norm(b, axis=1)[:, None]
    n = n + k * (b - n)
    return Mesh(v, f, n / np.linalg.norm(n, axis=1)[:, None])


def write(bodies, tags, extra):
    """TAGS: {tag or '-': [(colour, Mesh, ink)]}; every other shape of the old head with a tag in it stays when its tag is not given."""
    fn = os.path.join(DATA, 'bodies.json')
    d = json.load(open(fn))
    tag = lambda s: s[s.index('tag') + 1] if 'tag' in s else '-'
    for b in bodies:
        spec = d[b]['spec']
        i = next(i for i, q in enumerate(spec) if q[0] == 'head')
        old = spec[i][1:]
        order = ['-'] + [t for k, t in enumerate(map(tag, old)) if t not in list(map(tag, old))[k + 1:] and t != '-']
        out, n = ['head'], 0
        for t in order:
            one = {}
            for col, m, ink in tags.get(t, []):
                key = (col, ink, m.n is not None)
                one[key] = one[key].add(m) if key in one else Mesh(m.v, m.f, m.n)
            for (col, ink, _), m in one.items():
                v, f, nr, k = m.pack()
                n += k
                out.append(['mesh', 'v', v, 'f', f] + (['n', nr] if nr else []) + ['c', col] + (['tag', t] if t != '-' else []) + (['ink', ink] if ink is not None else []))
            out += [s for s in old if tag(s) == t and (t not in tags or s[s.index('c') + 1] in extra['keep'])]
        spec[i] = out
        have = {p[0]: p for p in d[b]['palette']}
        for k, c in extra['palette'].items():
            if k in have:
                have[k][1] = c
            else:
                d[b]['palette'].append([k, c])
        print(b, n, 'triangles')
    s = '{\n' + ',\n'.join(json.dumps(k) + ':' + json.dumps(x, separators=(',', ':'), sort_keys=True) for k, x in d.items()) + '\n}\n'
    open(fn, 'w').write(s)


def hsv(c):
    mx, mn = c.max(1), c.min(1)
    d = np.maximum(mx - mn, 1e-9)
    h = np.where(mx == c[:, 0], ((c[:, 1] - c[:, 2]) / d) % 6, np.where(mx == c[:, 1], (c[:, 2] - c[:, 0]) / d + 2, (c[:, 0] - c[:, 1]) / d + 4)) * 60
    return h, d / np.maximum(mx, 1e-9), mx


# ---------------------------------------------------------------- Ichigo

def frame(path, eye, eye_y=.119, chin_y=.034, lip=(.065, .0555)):
    """Put a neckless head on the joint: its lowest point the chin, EYE of its height the eye line; LIP: (y, z) of the face's front there."""
    v, f, c = arr(load(path))
    lo, hi = v[:, 1].min(), v[:, 1].max()
    k = (eye_y - chin_y) / (eye * (hi - lo))
    q = (v - [0, lo, 0]) * k + [0, chin_y, 0]
    m = (np.abs(q[:, 0]) < .010) & (np.abs(q[:, 1] - lip[0]) < .004)
    dz = lip[1] - q[m][:, 2].max()
    print('scale %.4f' % k, 'box', (q + [0, 0, dz]).min(0).round(3), (q + [0, 0, dz]).max(0).round(3))
    return lambda v: (v - [0, lo, 0]) * k + [0, chin_y, dz]


def neck(r=.0365, z=-.014, y0=.078, y1=.012, rz=1.05):
    """The top of the neck inside the jaw (the generated heads have none), its normals down: the shadow the chin throws on it."""
    a = np.linspace(0, 2 * math.pi, 16, endpoint=False)
    g = [[V([k * r * math.sin(t), y - (.012 * max(0, math.cos(t)) if y == y1 else 0), z + k * rz * r * math.cos(t)]) for t in a] for y, k in ((y1, .98), (.036, 1.0), (y0, .98))]
    m = Mesh().grid(g, close=True).outward(V([0, .04, z]))
    m.n = [V([0, -1, 0])] * len(m.v)
    return m


def ichigo(path):
    def hair(c, v):
        h, s, val = hsv(c)
        o = np.full(len(c), np.nan)
        o[(s > .62) & (val > .45) & (h < 60)] = 1
        o[(s < .50) & (s > .12) & (val > .55) & (v[:, 1] < .150)] = 0
        o[v[:, 1] > .175] = 1
        o[(v[:, 1] < .090) & (v[:, 2] > -.040)] = 0
        return o
    g = Dense(path, frame(path, .385), hair)
    h = Head(HEAD)
    h.mesh = skin(g, h, (-.055, .012, .080, .150))
    h.bvh = h.skull = BVHTree.FromPolygons([Vector(p) for p in h.mesh.v], h.mesh.f)
    # the mass: over the brow, above the ears, down the nape
    line = curve([(0, 3), (25, 1), (45, -8), (60, -18), (80, -19), (92, -5), (104, 0), (118, -22), (140, -44), (180, -50)])
    m, _ = cap(g, line, h.skull)
    locks = []
    for root, tip, up, mid in tips(g, .0060, .0200, lambda p: not (p[1] < .150 and p[2] > -.030) and p[1] > .085 and not (p[2] > .040 and p[1] < .218)):
        L = np.linalg.norm(tip - root)
        o = unit(root - V([0, .150, -.015]))
        d = unit(.55 * unit(tip - root) + o)  # (the sheet's points stand out from the middle, straight)
        L = min(.042, 1.2 * L + .015)
        a = root - .012 * o
        locks.append(lock(a, a + .5 * (root + L * d - a), root + L * d, unit(np.cross(d, np.cross([0, 0, 1], d)) + .01), .0085 + .12 * L, 5, .55))
    print('tips', len(locks))
    # the fringe and the sides, after the sheet: (root azimuth, root elevation, tip x, tip y, width)
    on = lambda x, y, off: h.front(x, y, off)
    for x0, x, y, w in ((.049, .0530, .101, .0120), (.037, .0415, .113, .0115), (.026, .0300, .104, .0120), (.015, .0170, .117, .0110), (.005, .0080, .104, .0120), (-.006, -.0050, .119, .0110),
                        (-.016, -.0145, .107, .0120), (-.027, -.0280, .117, .0110), (-.038, -.0405, .106, .0120), (-.049, -.0530, .099, .0120)):
        p0, p1, p2 = on(x0 * .85, .176, .009), on(.5 * (x0 + x), .146, .0120), on(x, y, .0055)
        locks.append(lock(p0, p1, p2, V([.35 * np.sign(x) * abs(x) / .05, .2, 1]), w, 7, .34, 1.7))
    side = lambda s, y, z, off: V([s * (h.bvh.ray_cast(Vector((s * .3, y, z)), Vector((-s, 0, 0)))[0] or Vector((s * .055, y, z)))[0] * s, y, z]) + V([s * off, 0, 0])
    for s in (1, -1):
        for z0, z, y, w in ((.040, .043, .100, .0120), (.029, .031, .110, .0110), (.018, .019, .096, .0115), (.007, .006, .105, .0110), (-.003, -.004, .088, .0090)):  # (between the eye and the ear)
            locks.append(lock(side(s, .166, z0 - .006, .009), side(s, .136, .5 * (z0 + z), .0110), side(s, y, z, .0035), V([s, .1, .15 + 8 * z0]), w, 7, .34, 1.7))
    for az, y, w in ((112, .072, .0150), (128, .062, .0160), (144, .052, .0160), (160, .050, .0165), (180, .045, .0170), (-160, .050, .0165), (-144, .052, .0160), (-128, .062, .0160), (-112, .072, .0150)):
        o = dirn(az, 0)  # (the nape: one mass, its edge in points)
        at = lambda yy, k: V([0, yy, -.012]) + k * o * [.95, 0, 1]
        locks.append(lock(at(.140, .066), at(.098, .074), at(y, .066), o, w, 7, .45, 1.9))
    er = ear(h, z=-.020, y=.112, size=.036, out=.011, tilt=14)
    return h, m, locks, er


HEAD = dict(  # (the hidden part's rough form; the face itself comes from the generated head)
    eye_y=.119, top=.216, neck=(0, .046, -.006),
    front=[(.034, .0500), (.041, .0550), (.048, .0555), (.056, .0520), (.0605, .0548), (.065, .0538), (.070, .0555), (.078, .0540), (.095, .0550), (.119, .0535), (.130, .0570), (.140, .0600), (.155, .0605),
           (.175, .0550), (.195, .0400), (.208, .0170), (.216, .0)],
    back=[(.034, -.030), (.08, -.052), (.11, -.070), (.14, -.078), (.17, -.074), (.195, -.052), (.209, -.030), (.216, -.012)],
    width=[(.034, .0340), (.045, .0360), (.055, .0385), (.065, .0425), (.080, .0475), (.099, .0505), (.119, .0525), (.145, .0560), (.165, .0555), (.185, .0490), (.203, .0320), (.216, .0)],
    side=[(.034, -.008), (.216, -.012)], square=[(.034, 1.9), (.070, 2.0), (.119, 2.35), (.216, 2.1)],
    jaw=[(0, .0340), (.20, .0345), (.30, .0360), (.58, .0450), (.80, .0550), (.94, .0650), (1.0, .0720), (1.3, .083), (2.0, .086)],
    nose_h=[(.0765, 0), (.080, .0035), (.0835, .0105), (.087, .0130), (.096, .0095), (.108, .0055), (.122, .0018), (.130, 0)],
    nose_w=[(.0765, .0070), (.0835, .0095), (.087, .0085), (.096, .0068), (.122, .0045), (.130, .004)], brush=[])


def mouth(h, w, y, bow=0.0, width=.0016):
    return h.line([(-w, y - bow), (-.35 * w, y), (.35 * w, y), (w, y - bow)], [.3 * width, width, .3 * width], .0010, 11)


def shout(h, w, up, lo, teeth):
    t = lambda q: 1 - (q / w) ** 2
    out = [('mouth', h.strip(np.linspace(-w, w, 11), lambda q: lo + (up - lo) * .5 * (1 - t(q) ** .6), lambda q: up - .0025 * (1 - t(q)), 2, .0010))]
    out.append(('eye', h.strip(np.linspace(-.8 * w, .8 * w, 9), lambda q: up - teeth * (1 - .3 * (q / w) ** 2), lambda q: up - .0012, 1, .0016)))
    return out


def ichigo_tags(h, mass, locks, er):
    """The sheet's features at their measured places (docs: DEVLOG 965): narrow scowling eyes, a wide low mouth; KESSA's black half."""
    t = {k: [] for k in ('-', 'face-neutral', 'face-shout', 'face-hurt', 'shikai', 'kessa', 'mark')}
    add = lambda k, col, m, ink=0: t[k].append((col, m, ink))
    cut = lambda m, f: Mesh(m.v, [q for q in m.f if f(np.mean([m.v[i] for i in q], axis=0))], m.n)
    skin = h.mesh
    mass = soften(mass)
    left = lambda p: p[0] < 0
    add('-', 'hair', cut(mass, lambda p: not left(p)), .6)
    for k, col in (('shikai', 'hair'), ('kessa', 'hair-k')):
        add(k, col, cut(mass, left), .6)
    for q in locks:
        a = np.mean(V(q.v), axis=0)
        q = soften(q)
        if a[0] >= 0:
            add('-', 'hair', q, .5)
        else:
            add('shikai', 'hair', q, .5)
            add('kessa', 'hair-k', q, .5)
    add('-', 'skin', skin, 1.1)
    add('-', 'skin', er, .8)
    add('-', 'skin', er.mirror(), .8)
    add('-', 'skin', neck())
    for s in (1, -1):
        up, lo = [(0, .1152), (.3, .1186), (.7, .1212), (1, .1226)], [(0, .1144), (.35, .1128), (.7, .1132), (1, .1180)]
        for q in eye(h, s, .0118, .0385, up, lo, (.47, .1190, .0056, .0066), .0042, .0040, crease=0):
            add('face-neutral', *q)
        add('face-neutral', 'brow', h.line([(s * .0056, .1208), (s * .0210, .1272), (s * .0440, .1330)], [.0040, .0046, .0008], .0018, 12))
        for q in eye(h, s, .0118, .0385, [(a, b + .0012) for a, b in up], [(a, b - .0012) for a, b in lo], (.47, .1180, .0050, .0056), .0042, .0040, crease=0):
            add('face-shout', *q)
        add('face-shout', 'brow', h.line([(s * .0055, .1222), (s * .0210, .1312), (s * .0440, .1378)], [.0052, .0056, .0010], .0018, 12))
        add('face-hurt', 'lid', h.line([(s * .011, .1130), (s * .023, .1172), (s * .040, .1160)], [.0014, .0040, .0010], .0018))
        add('face-hurt', 'lid', h.line([(s * .013, .1238), (s * .023, .1182), (s * .033, .1172)], [.0008, .0020, .0006], .0020))
        add('face-hurt', 'brow', h.line([(s * .0060, .1262), (s * .0220, .1318), (s * .0430, .1322)], [.0050, .0054, .0010], .0018, 12))
    add('face-neutral', 'mouth', mouth(h, .0185, .0650, .0004))
    for q in shout(h, .0170, .0700, .0500, .0046):
        add('face-shout', *q)
    for q in shout(h, .0175, .0690, .0580, .0050):
        add('face-hurt', *q)
    add('face-hurt', 'clench', h.line([(-.0155, .0637), (.0155, .0637)], [.0004, .0010, .0004], .0021))
    half = cut(Mesh([p + .0007 * n for p, n in zip(skin.v, skin.n)], skin.f, skin.n), lambda p: p[0] < 0 and p[2] > .010 and .036 < p[1] < .155)
    add('kessa', 'mask', half)
    add('kessa', 'blood', h.strip(np.linspace(-.0305, -.0195, 5), lambda q: .1142, lambda q: .1208, 1, .0026))
    for x, a, b in ((-.021, .150, .090), (-.034, .152, .078)):
        add('mark', 'mark', h.line([(x, a), (x - .001, .127), (x - .002, .108), (x - .004, b)], [.0070, .0060, .0010], .0024, 12))
    return t


def main():
    av = sys.argv[sys.argv.index('--') + 1:]
    name, path = av[:2]
    write(['ichigo', 'ichigo-kessa'], ichigo_tags(*ichigo(path)), {'keep': ('horn', 'horn-d'), 'palette': {'hair': 0xD48A36, 'skin': 0xE0BDA2, 'fold-s': 0xA97A58}})


main()
