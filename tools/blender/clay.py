"""A high-poly sculpt and its retopology (run inside Blender). `Clay` takes rough forms, voxel-remeshes them into one dense surface and
is worked with strokes (clay, crease, pinch, smooth: each a path on the surface, mirrored); `retopo` cuts away what the hair hides, lets
QuadriFlow lay a light quad mesh over one half, mirrors it, sets it back on the sculpt and hands it the sculpt's normals, so the toon
shading keeps the forms the light mesh is too coarse for. Coordinates as in sculpt.py: x, y up, z forward."""
import bmesh
import bpy
import numpy as np
from mathutils import Vector
from mathutils.bvhtree import BVHTree
from mathutils.kdtree import KDTree

from sculpt import Mesh, V, face_front, spline, unit  # noqa: F401

TO = lambda p: np.stack([-p[:, 0], -p[:, 2], p[:, 1]], 1)  # (the joint frame -> Blender's, a rotation of the mesh frame)
FROM = lambda p: np.stack([-p[:, 0], p[:, 2], -p[:, 1]], 1)


def obj(v, f, name='o'):
    me = bpy.data.meshes.new(name)
    me.from_pydata(TO(np.asarray(v, float)).tolist(), [], [list(map(int, t)) for t in f])
    me.update()
    ob = bpy.data.objects.new(name, me)
    bpy.context.scene.collection.objects.link(ob)
    bpy.context.view_layer.objects.active = ob
    for o in bpy.context.selected_objects:
        o.select_set(False)
    ob.select_set(True)
    return ob


def arrays(ob):
    """The evaluated object's points and triangles."""
    dg = bpy.context.evaluated_depsgraph_get()
    me = ob.evaluated_get(dg).to_mesh()
    me.calc_loop_triangles()
    v = np.empty(len(me.vertices) * 3)
    me.vertices.foreach_get('co', v)
    f = np.empty(len(me.loop_triangles) * 3, int)
    me.loop_triangles.foreach_get('vertices', f)
    return FROM(v.reshape(-1, 3)), f.reshape(-1, 3)


class Clay:
    def __init__(self, forms, voxel=.0009):
        """FORMS: closed Meshes that may overlap; one skin of VOXEL m squares."""
        m = Mesh()
        for q in forms:
            m.add(q)
        ob = obj(m.v, m.f, 'form')
        md = ob.modifiers.new('r', 'REMESH')
        md.mode, md.voxel_size, md.adaptivity = 'VOXEL', voxel, 0
        self.v, self.f = arrays(ob)
        bpy.data.objects.remove(ob)
        e = np.sort(np.concatenate([self.f[:, [0, 1]], self.f[:, [1, 2]], self.f[:, [2, 0]]]), axis=1)
        self.e = np.unique(e, axis=0)
        self.deg = np.bincount(self.e.ravel(), minlength=len(self.v))[:, None]
        self.fresh()

    def fresh(self):
        """The normals and the ray tree of the surface as it is now."""
        a, b, c = (self.v[self.f[:, i]] * [1, 1, -1] for i in range(3))
        fn = np.cross(b - a, c - a)
        n = np.zeros_like(self.v)
        for i in range(3):
            np.add.at(n, self.f[:, i], fn)
        self.n = n / np.maximum(1e-12, np.linalg.norm(n, axis=1))[:, None] * [1, 1, -1]
        self.bvh = BVHTree.FromPolygons([Vector(p) for p in self.v], self.f.tolist())
        return self

    def on(self, p):
        """P on the surface: (x, y) from the front, (x, y, z) the nearest point."""
        if len(p) == 2:
            h = self.bvh.ray_cast(Vector((p[0], p[1], .4)), Vector((0, 0, -1)))
            if h[0] is not None:
                return V(h[0])
            p = (p[0], p[1], .02)
        return V(self.bvh.find_nearest(Vector(p))[0])

    def smooth(self, w=None, times=3, k=.5):
        """Relax the surface, by the weights W a point."""
        w = np.ones(len(self.v)) if w is None else w
        for _ in range(times):
            s = np.zeros_like(self.v)
            np.add.at(s, self.e[:, 0], self.v[self.e[:, 1]])
            np.add.at(s, self.e[:, 1], self.v[self.e[:, 0]])
            self.v += (s / self.deg - self.v) * (k * w)[:, None]
        return self

    def near(self, p, r):
        """1 at P .. 0 at R from it, smooth (both sides)."""
        d = np.minimum(np.linalg.norm(self.v - V(p), axis=1), np.linalg.norm(self.v - V(p) * [-1, 1, 1], axis=1)) / r
        return np.where(d < 1, (1 - np.minimum(d, 1) ** 2) ** 2, 0)

    def stroke(self, pts, r, h, pinch=0.0, sharp=False, ends=.25, both=True, grain=9):
        """Along PTS on the surface: raise by H (cut when negative) within R, drawing the sides in by PINCH; ENDS: how much of the
        stroke fades in and out."""
        q = V([self.on(p) for p in pts]) if len(pts) > 1 else V([self.on(pts[0])] * 2)
        path = spline(q, np.linspace(0, 1, grain)) if len(pts) > 1 else q
        for s in (1, -1) if both else (1,):
            c = path * [s, 1, 1]
            lo, hi = c.min(0) - r, c.max(0) + r
            i = np.where(np.all((self.v > lo) & (self.v < hi), axis=1))[0]
            if not len(i):
                continue
            p, best, near, at = self.v[i], np.full(len(i), 1e9), np.zeros((len(i), 3)), np.zeros(len(i))
            for k in range(len(c) - 1):
                a, d = c[k], c[k + 1] - c[k]
                t = np.clip(((p - a) @ d) / max(1e-12, d @ d), 0, 1)
                g = a + t[:, None] * d
                dist = np.linalg.norm(p - g, axis=1)
                m = dist < best
                best[m], near[m], at[m] = dist[m], g[m], (k + t[m]) / (len(c) - 1)
            x = np.clip(best / r, 0, 1)
            w = (1 - x) ** 2 if sharp else (1 - x * x) ** 2
            if ends and len(pts) > 1:
                w = w * np.clip(np.minimum(at, 1 - at) / ends + .15, 0, 1)
            # (one direction a stroke's width: the normals smoothed by the falloff would swell the edges)
            self.v[i] += self.n[i] * (h * w)[:, None]
            if pinch:
                g = near - p
                g -= self.n[i] * np.sum(g * self.n[i], axis=1)[:, None]
                self.v[i] += g * (pinch * w)[:, None]
        return self

    def retopo(self, faces, keep=lambda p: np.ones(len(p), bool), blur=.0022, half=True, relax=4):
        """About FACES quads (a side, mirrored, when HALF) over the points KEEP leaves, on the sculpt, with its normals."""
        ob = obj(self.v, self.f, 'half')
        bm = bmesh.new()
        bm.from_mesh(ob.data)
        # (his right half, x > 0, is Blender's -x)
        if half:
            bmesh.ops.bisect_plane(bm, geom=bm.verts[:] + bm.edges[:] + bm.faces[:], plane_co=(0, 0, 0), plane_no=(1, 0, 0), dist=1e-6, clear_outer=True)
        bmesh.ops.remove_doubles(bm, verts=bm.verts[:], dist=1e-4)
        ok = keep(FROM(V([p.co for p in bm.verts])))
        bmesh.ops.delete(bm, geom=[p for p, k in zip(bm.verts[:], ok) if not k], context='VERTS')
        while True:  # (the largest piece, a clean rim: no point where two rims touch)
            bad = [p for p in bm.verts if not p.link_faces or not (p.is_manifold or (p.is_boundary and sum(e.is_boundary for e in p.link_edges) == 2))]
            if not bad:
                break
            bmesh.ops.delete(bm, geom=bad, context='VERTS')
        left, best = set(bm.verts), []
        while left:
            go, piece = [left.pop()], []
            while go:
                p = go.pop()
                piece.append(p)
                for e in p.link_edges:
                    q = e.other_vert(p)
                    if q in left:
                        left.remove(q)
                        go.append(q)
            best = max(best, piece, key=len)
        best = set(best)
        bmesh.ops.delete(bm, geom=[p for p in bm.verts if p not in best], context='VERTS')
        bmesh.ops.recalc_face_normals(bm, faces=bm.faces[:])
        # (QuadriFlow refuses an edge under 0.1 mm as having no length: it works at 100 to 1)
        for p in bm.verts:
            p.co *= 100
        bm.to_mesh(ob.data)
        bm.free()
        bpy.ops.object.quadriflow_remesh(mode='FACES', target_faces=faces, use_mesh_symmetry=False, use_preserve_boundary=True, use_preserve_sharp=False, smooth_normals=False, seed=3)
        v, f = arrays(ob)
        v /= 100
        bpy.data.objects.remove(ob)
        # back onto the sculpt, the seam on the middle
        rim = (v[:, 0] < .0011) & half
        # (relax the quads along the surface first: an even edge under the jaw)
        e = np.unique(np.sort(np.concatenate([f[:, [0, 1]], f[:, [1, 2]], f[:, [2, 0]]]), axis=1), axis=0)
        count = np.zeros(len(v))
        fe = np.sort(np.concatenate([f[:, [0, 1]], f[:, [1, 2]], f[:, [2, 0]]]), axis=1)
        u, c = np.unique(fe, axis=0, return_counts=True)
        count[np.unique(u[c == 1])] = 1
        free = (count == 0) & ~rim
        for _ in range(relax):
            s, d = np.zeros_like(v), np.bincount(e.ravel(), minlength=len(v))[:, None]
            np.add.at(s, e[:, 0], v[e[:, 1]])
            np.add.at(s, e[:, 1], v[e[:, 0]])
            v[free] += .5 * (s / d - v)[free]
            for k in np.where(free)[0]:
                v[k] = self.bvh.find_nearest(Vector(v[k]))[0]
        for k, p in enumerate(v):
            h = self.bvh.find_nearest(Vector(p))
            if h[0] is not None:
                v[k] = h[0]
        v[rim, 0] = 0
        kd = KDTree(len(self.v))
        for k, p in enumerate(self.v):
            kd.insert(Vector(p), k)
        kd.balance()
        n = V([unit(self.n[[j for _, j, _ in kd.find_range(Vector(p), blur)] or [kd.find(Vector(p))[1]]].sum(0)) for p in v])
        n[rim, 0] = 0
        if not half:
            return Mesh(v, f, n)
        m = Mesh(v, f)
        nv = len(v)
        m.v += [p * [-1, 1, 1] for p in v]
        m.f += [(a + nv, c + nv, b + nv) for a, b, c in m.f]
        # (weld the seam)
        to = {k + nv: k for k in np.where(rim)[0]}
        m.f = [tuple(to.get(i, i) for i in t) for t in m.f]
        m.n = list(np.concatenate([n, n * [-1, 1, 1]]))
        return m


def carve(h, eye, hair=None, faces=950, extra=(), **k):
    """Sculpt head H (its curves are the rough form) and retopologise it: H's mesh and feature surface become the result. EYE: (x0, x1,
    upper, lower lid curves as (t, y)); HAIR(az): the hairline's elevation, the skull above it is cut away; EXTRA: more strokes
    (points, radius, height, pinch); K: how strong each form is, 1 the common head's."""
    from sculpt import curve
    g = lambda n: k.get(n, 1.0)
    c = Clay([h.mesh]).smooth(times=6).fresh()
    x0, x1, up, lo = eye
    fu, fl = curve(up), curve(lo)
    T = (0, .2, .45, .7, 1)
    line = lambda f, d, t=T: [(x0 + (x1 - x0) * q, f(q) + d) for q in t]
    m = h.p.get('mouth_y', .0712)
    n = h.p.get('nose_y', .0905)
    # the big forms
    c.stroke([(.010, h.p['eye_y'] + .0115), (.026, h.p['eye_y'] + .0185), (.046, h.p['eye_y'] + .0180)], .0068, .0011 * g('brow'))
    c.stroke([(.024, .1030), (.038, .1060), (.0500, .1110)], .0085, .0013 * g('cheek'))
    c.stroke([(.030, .0850), (.040, .0885), (.049, .0970)], .0090, -.0013 * g('hollow'))
    c.stroke([(.052, .1400, .028)], .0130, -.0014 * g('temple'))
    c.stroke([(0, m - .0205)], .0100, .0011 * g('chin'))
    jaw = [h.point(u, h.cf['jaw'](u)) for u in (.24, .49, .75, .96)] + [h.point(.93, h.cf['jaw'](1.07), True)]
    c.stroke(jaw, .0050, .0011 * g('jaw'), .18)
    c.fresh()
    # the eyes: the ball under the lids, the fold, the rims
    xm = .5 * (x0 + x1)
    c.stroke([(xm, .5 * (fu(.5) + fl(.5)))], .0145, .0022 * g('ball'))
    c.fresh()
    c.stroke(line(fu, .0052), .0028, -.0013 * g('fold'), .15, True)
    c.stroke(line(fu, .0018), .0024, .0007 * g('lid'))
    c.stroke(line(fl, -.0014), .0026, .0007 * g('lid'))
    c.stroke(line(fl, -.0066, (.05, .35, .7, .95)), .0036, -.0006 * g('bag'))
    c.stroke([(x0 - .0012, .5 * (fu(0) + fl(0)))], .0032, -.0010)
    # the nose
    c.stroke([(.0058, h.p['eye_y'] - .003), (.0064, n + .0125)], .0042, -.0008 * g('bridge'))
    c.stroke([(0, n + .0045)], .0056, .0009 * g('tip'), both=False)
    w = .0080 * g('wing')
    c.stroke([(w, n)], .0050, .0018 * g('nose'))
    c.fresh()
    c.stroke([(1.16 * w, n + .0052), (1.46 * w, n), (1.22 * w, n - .0045)], .0026, -.0013 * g('nose'), .1, True)
    c.stroke([(.38 * w, n - .0040), (.78 * w, n - .0034)], .0021, -.0018 * g('nose'))
    # the mouth
    c.stroke([(0, n - .0060), (0, m + .0066)], .0028, -.0007 * g('lips'), both=False)
    c.stroke([(.0027, n - .0060), (.0034, m + .0064)], .0019, .0004 * g('lips'))
    for d, rr, hh in ((.0033, .0034, .0007), (-.0038, .0042, .0010)):
        c.stroke([(-.0110, m + .6 * d), (0, m + d), (.0110, m + .6 * d)], rr, hh * g('lips'), both=False)
    c.fresh()
    c.stroke([(-.0145, m - .0004), (-.0060, m + .0003), (0, m), (.0060, m + .0003), (.0145, m - .0004)], .0024, -.0012 * g('lips'), .22, True, .12, False)
    c.stroke([(-.0085, m - .0092), (0, m - .0104), (.0085, m - .0092)], .0038, -.0009 * g('lips'), both=False)
    c.stroke([(.0152, m - .0004)], .0032, -.0009 * g('lips'))
    # the lines of the face
    c.stroke([(.0045, h.p['eye_y'] + .0215), (.0040, h.p['eye_y'] + .0105)], .0026, -.0008 * g('frown'), .1, True)
    c.stroke([(1.6 * w, n + .0005), (.0190, .5 * (n + m) + .0005), (.0220, m + .0002)], .0032, -.0009 * g('naso'), .12, True)
    for q in extra:
        c.stroke(q[0], q[1], q[2], q[3] if len(q) > 3 else 0, len(q) > 4 and q[4])
    c.smooth(times=1, k=.35).fresh()

    def keep(p):
        d = p - h.c
        el = np.degrees(np.arcsin(d[:, 1] / np.linalg.norm(d, axis=1)))
        az = np.abs(np.degrees(np.arctan2(d[:, 0], d[:, 2])))
        line = np.interp(az, np.arange(0, 181, 5), [hair(a) + 11 for a in range(0, 181, 5)]) if hair else 99
        return el < line
    t = c.retopo(faces, keep)
    # the toon's two tones want calm planes: the normals eased toward a ball's on the brow, the cheeks and the jaw, kept at the features
    v, nr = V(t.v), V(t.n)
    ball = v - V([0, .115, -.045])
    ball /= np.linalg.norm(ball, axis=1)[:, None]
    a = lambda q, rr: np.clip(1 - np.minimum(np.linalg.norm(v - c.on(q), axis=1), np.linalg.norm(v - c.on(q) * [-1, 1, 1], axis=1)) / rr, 0, 1)
    keepn = np.maximum.reduce([.95 * a((0, n), .019), .5 * a((0, m), .017), .5 * a((xm, h.p['eye_y']), .018)] + [.8 * a(q[0][len(q[0]) // 2], .014) for q in extra])
    b = (k.get('calm', .72) * (1 - np.minimum(1, 1.35 * keepn)))[:, None] * (v[:, 1] > .030)[:, None]
    nr = nr + b * (ball - nr)
    t.n = list(nr / np.linalg.norm(nr, axis=1)[:, None])
    h.sculpt, h.mesh = c, t
    h.bvh = BVHTree.FromPolygons([Vector(q) for q in t.v], t.f)
    return h


def ear(h, z=-.018, y=.107, size=.032, out=.010, tilt=12, faces=230, deep=1.0):
    """His right ear (mirror it): a slab worked into the rim, the fold inside it, the hollow and the lobe; retopologised."""
    import math
    x = h.cf['width'](y) * .985
    t = math.radians(tilt)

    def at(a, b, dx=0.0):  # (A back, B up, in half heights; DX off the head)
        a, b = a * math.cos(t) - b * math.sin(t) * -1, b * math.cos(t) - a * math.sin(t)
        return V([x + dx + out * (a + .35), y + .5 * size * b, z - .5 * size * a])
    o = [(-.10, 1.0), (.25, .98), (.50, .80), (.62, .45), (.60, .05), (.48, -.35), (.30, -.70), (.08, -.98), (-.14, -.95), (-.26, -.65), (-.28, -.25), (-.32, .10), (-.34, .50), (-.28, .82)]
    rows = [[at(.70 * a, .72 * b, -.012) for a, b in o], [at(.96 * a, .96 * b, -.0015) for a, b in o], [at(a, b, .0012) for a, b in o], [at(.92 * a, .92 * b, .0034) for a, b in o]]
    m = Mesh().grid(rows, close=True)
    for r, q in ((0, at(0, 0, -.012)), (3, at(0, 0, .0034))):
        m.v.append(q)
        for j in range(len(o)):
            e = (r * len(o) + j, r * len(o) + (j + 1) % len(o), len(m.v) - 1)
            m.f.append(e if r else e[::-1])
    m.outward(at(0, 0, -.004))
    c = Clay([m], .0006).smooth(times=5).fresh()
    s = size / .032 * deep
    p = lambda q: [at(a, b, .006) for a, b in q]
    go = lambda q, r, hh, *a: c.stroke(p(q), r * size / .032, hh * s, *a, both=False)
    go([(-.08, -.05), (.02, -.28)], .0046, -.0052)
    c.fresh()
    go([(-.10, .60), (.16, .64), (.31, .42), (.29, 0), (.18, -.35)], .0024, -.0020)
    go([(-.02, -.02), (-.25, .35), (-.16, .87), (.22, .87), (.48, .55), (.47, .05), (.34, -.36), (.18, -.62)], .0027, .0019)
    go([(.0, .40), (.16, .22), (.16, -.10), (.06, -.42)], .0026, .0015)
    go([(-.25, -.16)], .0028, .0020)
    go([(.0, -.80)], .0044, .0009)
    c.smooth(times=1, k=.35).fresh()
    return c.retopo(faces, lambda q: q[:, 0] > x - .0075, .0014, half=False)
