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
from sculpt import V, Head, Mesh, curve, eye, face_front, spline, unit  # noqa: E402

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


def build(path, place, hair_p, tris=4600, neck=None, calm=(.7, .6), soft=(5, 20)):
    """PLACE(v) -> v on the joint; HAIR_P(rgb, v): 1 hair, 0 skin, nan unsure a point. Returns (hair Mesh, skin Mesh, Surface)."""
    ob = load(path)
    v, f, c = arr(ob)
    v = place(v)
    e = edges(f)
    deg = np.maximum(1, np.bincount(e.ravel(), minlength=len(v)))[:, None]
    # hair or skin: the sure points hold, the rest take their neighbours'
    h = hair_p(c, v)
    sure = ~np.isnan(h)
    x = np.where(sure, h, .5)[:, None]
    for _ in range(60):
        x = np.where(sure[:, None], np.where(sure, h, 0)[:, None], relax(x, e, deg, 1, 1.0))
    x = relax(x, e, deg, 6)[:, 0]
    # one clean mass of hair, a face without the drawing's engraved lines: SOFT rounds of smoothing, then the small loose tufts are gone
    def taubin(q, n):  # (smooth, then swell back: the points of the hair, the nose and the chin keep their length)
        for _ in range(n):
            q = relax(relax(q, e, deg, 1, .5), e, deg, 1, -.52)
        return q
    v = np.where(x[:, None] > .5, taubin(v, soft[0]), taubin(v, soft[1]))
    co = np.stack([-v[:, 0], -v[:, 2], v[:, 1]], 1)
    ob.data.vertices.foreach_set('co', co.ravel())
    ob.data.update()
    # calm normals: of the surface smoothed, turned toward a ball's
    vs = relax(v, e, deg, 25)
    n = normals(vs, f)
    # the light mesh: collapse the dense one (Blender's own points moved to the joint frame's numbers do not matter to it)
    md = ob.modifiers.new('d', 'DECIMATE')
    md.ratio = tris / len(f)
    dg = bpy.context.evaluated_depsgraph_get()
    me = ob.evaluated_get(dg).to_mesh()
    me.calc_loop_triangles()
    lv, lf = np.empty(len(me.vertices) * 3), np.empty(len(me.loop_triangles) * 3, int)
    me.vertices.foreach_get('co', lv)
    me.loop_triangles.foreach_get('vertices', lf)
    lv, lf = FROM(lv.reshape(-1, 3)), lf.reshape(-1, 3)
    if neck is not None:
        lf = lf[~np.all(lv[lf][:, :, 1] < neck, axis=1)]
    kd = KDTree(len(v))
    for i, p in enumerate(v):
        kd.insert(Vector(p), i)
    kd.balance()
    near = [[j for _, j, _ in kd.find_n(Vector(p), 8)] for p in lv]
    ln = V([unit(n[q].sum(0)) for q in near])
    lx = V([x[q].mean() for q in near])
    # a triangle is hair when most of what lies under it is
    mid = [kd.find_n(Vector(lv[t].mean(0)), 5) for t in lf]
    fx = V([.5 * lx[t].mean() + .5 * np.mean([x[j] for _, j, _ in m]) for t, m in zip(lf, mid)])
    out = []
    for hair, k in ((True, calm[0]), (False, calm[1])):
        t = lf[(fx > .5) == hair]
        ball = lv - V([0, .15, -.02] if hair else [0, .115, -.045])
        ball /= np.linalg.norm(ball, axis=1)[:, None]
        nn = ln + k * (ball - ln)
        nn /= np.linalg.norm(nn, axis=1)[:, None]
        ids = np.unique(t)
        to = np.full(len(lv), -1)
        to[ids] = np.arange(len(ids))
        out.append(Mesh(lv[ids], to[t], nn[ids]))
    print('dense', len(f), 'hair', len(out[0].f), 'skin', len(out[1].f))
    return out[0], out[1], Surface(vs, f)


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
            for col, m, ink in tags.get(t, []):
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
    return build(path, frame(path, .385), hair)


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
    add('-', 'hair', cut(hair, lambda p: p[0] >= 0), .45)
    add('shikai', 'hair', left, .45)
    add('kessa', 'hair-k', left, .45)
    add('-', 'skin', skin, 1.1)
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
    hair, skin, s = ichigo(path)
    write(['ichigo', 'ichigo-kessa'], ichigo_tags(hair, skin, s), {'keep': ('horn', 'horn-d'), 'palette': {'hair': 0xD48A36, 'skin': 0xE0BDA2, 'fold-s': 0xA97A58}})


main()
