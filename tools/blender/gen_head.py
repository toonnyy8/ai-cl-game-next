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
        # (the user: the neck too thick or the head too small: extra GIRTH, the body's neck slimmed to the sheet's 0.63 of the face)
        if 'girth' in extra:
            for q in spec[i][1:]:  # (DOWN: the whole head sits lower in the collar)
                q += ['at', [0, -extra['down'], 0]] if 'at' not in q else []
            next(g for g in d[b]['girth'] if g[0] == 'head')[1:] = [extra['girth']] * 3
            next(q for q in spec if q[0] == 'neck')[1][2] = extra['neck']
        print(b, n, 'triangles')
    s = '{\n' + ',\n'.join(json.dumps(k) + ':' + json.dumps(x, separators=(',', ':'), sort_keys=True) for k, x in d.items()) + '\n}\n'
    open(fn, 'w').write(s)


def hsv(c):
    mx, mn = c.max(1), c.min(1)
    d = np.maximum(mx - mn, 1e-9)
    h = np.where(mx == c[:, 0], ((c[:, 1] - c[:, 2]) / d) % 6, np.where(mx == c[:, 1], (c[:, 2] - c[:, 0]) / d + 2, (c[:, 0] - c[:, 1]) / d + 4)) * 60
    return h, d / np.maximum(mx, 1e-9), mx


# ---------------------------------------------------------------- Ichigo

def frame(path, eye, chin=0.0, eye_y=.119, chin_y=.034, lip=(.065, .0555)):
    """Put a neckless head on the joint: its lowest point the chin, EYE of its height the eye line; LIP: (y, z) of the face's front there."""
    v, f, c = arr(load(path))
    lo, hi = v[:, 1].min(), v[:, 1].max()
    k = (eye_y - chin_y) / ((eye - chin) * (hi - lo))
    lo += chin * (hi - lo)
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


def cut_up(path, place, hair_p, tris=6500, soft=(2, 6), calm=(.42, .66), floor=.016, flat=((.028, .119, .021, .011),)):
    """The generated head itself, made light: smoothed a touch, collapsed to TRIS, split into hair and skin by the colours under each
    triangle, its normals from the dense mesh turned CALM of the way toward a ball's. The neck narrows into the body's own."""
    g = Dense(path, place, hair_p)
    v = np.where(g.x[:, None] > .5, relax(relax(g.v, g.e, g.deg, soft[0]), g.e, g.deg, soft[0], -.52), relax(g.v, g.e, g.deg, soft[1]))
    # the sockets made smooth: the eyes are drawn on them
    w = np.zeros(len(v))
    for x, y, rx, ry in flat:
        w = np.maximum(w, np.clip(1.6 - 1.6 * np.hypot((np.abs(v[:, 0]) - x) / rx, (v[:, 1] - y) / ry), 0, 1) * (v[:, 2] > .02) * (g.x < .5))
    for _ in range(60):
        v = v + w[:, None] * (relax(v, g.e, g.deg, 1) - v)
    n = normals(relax(v, g.e, g.deg, 8), g.f)
    me = bpy.data.meshes.new('d')
    me.from_pydata([(-p[0], -p[2], p[1]) for p in v], [], g.f.tolist())
    ob = bpy.data.objects.new('d', me)
    bpy.context.scene.collection.objects.link(ob)
    md = ob.modifiers.new('d', 'DECIMATE')
    md.ratio = tris / len(g.f)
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
    near = lambda p, k: [j for _, j, _ in kd.find_n(Vector(p), k)]
    ln = V([unit(n[near(p, 6)].sum(0)) for p in lv])
    fx = V([g.x[[j for q in (lv[t].mean(0), .5 * (lv[t[0]] + lv[t[1]]), .5 * (lv[t[1]] + lv[t[2]]), .5 * (lv[t[2]] + lv[t[0]])) for j in near(q, 4)]].mean() for t in lf])
    below = np.all(lv[lf][:, :, 1] < floor, axis=1)
    w = np.clip((.050 - lv[:, 1]) / .035, 0, 1)[:, None]
    lv = lv - w * .24 * (lv - [0, 0, -.012]) * [1, 0, 1]
    out = []
    for hair, k in ((True, calm[0]), (False, calm[1])):
        t = lf[((fx > .5) == hair) & ~below]
        c = V([0, .150, -.020]) if hair else V([0, .115, -.045])
        b = unit_rows(lv - c)
        low = np.clip((.150 - lv[:, 1]) / .03, 0, 1) * np.clip((.02 - lv[:, 2]) / .03, 0, 1)  # (the nape's many small points: one plane)
        kk = (k + (.86 - k) * low)[:, None] if hair else k * (1 - .85 * np.clip(1 - np.linalg.norm((lv - [0, .085, .062]) / [.018, .022, .03], axis=1), 0, 1)[:, None])
        nn = unit_rows(ln + kk * (b - ln))
        if not hair:  # (under the jaw the neck is in its shadow)
            u = (np.clip((.052 - lv[:, 1]) / .012, 0, 1) * np.clip((.036 - lv[:, 2]) / .010, 0, 1))[:, None]
            nn = unit_rows(nn + u * (V([0, -1, 0]) - nn))
        ids = np.unique(t)
        to = np.full(len(lv), -1)
        to[ids] = np.arange(len(ids))
        out.append(Mesh(lv[ids], to[t], nn[ids]))
    print('hair', len(out[0].f), 'skin', len(out[1].f))
    return out[0], out[1], Surface(v, g.f)


def unit_rows(a):
    return a / np.maximum(1e-9, np.linalg.norm(a, axis=1))[:, None]


def ichigo(path):
    def hair(c, v):
        h, s, val = hsv(c)
        o = np.full(len(c), np.nan)
        o[(s > .60) & (val > .40) & (h < 60)] = 1
        o[(s < .50) & (s > .10) & (val > .50) & (v[:, 1] < .150)] = 0
        o[v[:, 1] > .180] = 1
        o[(v[:, 1] < .098) & (v[:, 2] > -.020)] = 0
        o[v[:, 1] < .035] = 0
        # (the eyes: an iris is brown, not hair)
        box = (np.abs(v[:, 0]) > .010) & (np.abs(v[:, 0]) < .047) & (v[:, 1] > .1110) & (v[:, 1] < .1275) & (v[:, 2] > .02)
        o[box & ~((s > .60) & (val > .66))] = 0
        return o
    return cut_up(path, frame(path, .496, .163, lip=(.0631, .0555)), hair)


def mouth(h, w, y, bow=0.0, width=.0016):
    return h.line([(-w, y - bow), (-.35 * w, y), (.35 * w, y), (w, y - bow)], [.3 * width, width, .3 * width], .0010, 11)


def shout(h, w, up, lo, teeth):
    t = lambda q: 1 - (q / w) ** 2
    out = [('mouth', h.strip(np.linspace(-w, w, 11), lambda q: lo + (up - lo) * .5 * (1 - t(q) ** .6), lambda q: up - .0025 * (1 - t(q)), 2, .0010))]
    out.append(('eye', h.strip(np.linspace(-.8 * w, .8 * w, 9), lambda q: up - teeth * (1 - .3 * (q / w) ** 2), lambda q: up - .0012, 1, .0016)))
    return out


def ichigo_tags(hair, skin, h):
    """The sheet's features at their measured places (docs: DEVLOG 965): narrow scowling eyes, a wide low mouth; KESSA's black half."""
    t = {k: [] for k in ('-', 'face-neutral', 'face-shout', 'face-hurt', 'shikai', 'kessa', 'mark')}
    add = lambda k, col, m, ink=0: t[k].append((col, m, ink))
    cut = lambda m, f: Mesh(m.v, [q for q in m.f if f(np.mean([m.v[i] for i in q], axis=0))], m.n)
    left = cut(hair, lambda p: p[0] < 0)
    add('-', 'hair', cut(hair, lambda p: p[0] >= 0), .5)
    add('shikai', 'hair', left, .5)
    add('kessa', 'hair-k', left, .5)
    add('-', 'skin', skin, 1.0)
    for s in (1, -1):
        up, lo = [(0, .1164), (.2, .1216), (.45, .1233), (.7, .1236), (1, .1222)], [(0, .1160), (.4, .1152), (.67, .1170), (1, .1214)]
        for q in eye(h, s, .0145, .0425, up, lo, (.46, .1222, .0060, .0062), .0030, .0034, crease=.0030):
            add('face-neutral', *q)
        add('face-neutral', 'brow', h.line([(s * .0066, .1222), (s * .0200, .1262), (s * .0370, .1326)], [.0028, .0034, .0010], .0018, 12))
        add('face-neutral', 'fold-s', h.line([(s * .0104, .1147), (s * .0170, .1118), (s * .0245, .1086)], [.0012, .0010, .0002], .0010, 8))
        for q in eye(h, s, .0145, .0425, [(a, b + .0012) for a, b in up], [(a, b - .0012) for a, b in lo], (.46, .1205, .0050, .0054), .0030, .0034, crease=0):
            add('face-shout', *q)
        add('face-shout', 'brow', h.line([(s * .0055, .1222), (s * .0210, .1312), (s * .0440, .1378)], [.0052, .0056, .0010], .0018, 12))
        add('face-hurt', 'lid', h.line([(s * .011, .1130), (s * .023, .1172), (s * .040, .1160)], [.0014, .0040, .0010], .0018))
        add('face-hurt', 'lid', h.line([(s * .013, .1238), (s * .023, .1182), (s * .033, .1172)], [.0008, .0020, .0006], .0020))
        add('face-hurt', 'brow', h.line([(s * .0060, .1262), (s * .0220, .1318), (s * .0430, .1322)], [.0050, .0054, .0010], .0018, 12))
    add('face-neutral', 'mouth', mouth(h, .0186, .0631, .0008))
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
    write(['ichigo', 'ichigo-kessa'], ichigo_tags(*ichigo(path)), {'keep': ('horn', 'horn-d'), 'girth': 1.38, 'down': .015, 'neck': [[0, -0.03, -0.012, 0.056, 0.05], [0, 0.03, -0.008, 0.0391, 0.0391], [0, 0.12, -0.004, 0.0354, 0.038]], 'palette': {'hair': 0xD9923C, 'skin': 0xE0BDA2, 'fold-s': 0xA97A58, 'brow': 0x9A4E18}})


main()
