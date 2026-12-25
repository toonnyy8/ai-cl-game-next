"""The head sculptor (run inside Blender: see heads.py). A head is a surface S(column, row) from side / front profile curves, pushed by
brushes; the features (eyes, lashes, brows, mouth, marks) are ribbons ray-cast onto it; the hair is a cap and clumps that follow the scalp.
Coordinates: the game's head joint frame before girth: x (his right +), y up, z forward, metres. Blender shows (-x, -z, y)."""
import base64
import math
import numpy as np
from mathutils import Vector
from mathutils.bvhtree import BVHTree

V = np.array


def unit(v):
    v = np.asarray(v, float)
    n = np.linalg.norm(v)
    return v / n if n > 1e-12 else v * 0


def curve(pts):
    """A monotone cubic through (t, value) points (Fritsch-Carlson): a profile."""
    t, y = V([p[0] for p in pts], float), V([p[1] for p in pts], float)
    d = np.diff(y) / np.diff(t)
    m = np.concatenate([[d[0]], np.where(d[:-1] * d[1:] <= 0, 0, 2 * d[:-1] * d[1:] / np.where(d[:-1] + d[1:] == 0, 1, d[:-1] + d[1:])), [d[-1]]])

    def f(x):
        x = min(max(x, t[0]), t[-1])
        i = min(max(int(np.searchsorted(t, x)) - 1, 0), len(t) - 2)
        h = t[i + 1] - t[i]
        s = (x - t[i]) / h
        return float((1 + 2 * s) * (1 - s) ** 2 * y[i] + s * (1 - s) ** 2 * h * m[i] + s * s * (3 - 2 * s) * y[i + 1] + s * s * (s - 1) * h * m[i + 1])
    return f


class Mesh:
    """Points and triangles (counter-clockwise from outside in the mesh frame (x, y, -z))."""

    def __init__(self, v=(), f=()):
        self.v, self.f = [V(p, float) for p in v], [tuple(t) for t in f]

    def add(self, o):
        n = len(self.v)
        self.v += o.v
        self.f += [tuple(i + n for i in t) for t in o.f]
        return self

    def quad(self, a, b, c, d):
        for t in ((a, b, c), (a, c, d)):
            p = [self.v[i] for i in t]
            if np.linalg.norm(np.cross(p[1] - p[0], p[2] - p[0])) > 1e-10:
                self.f.append(t)

    def grid(self, rows, close=False):
        """Rows of points (each the same length), wound so that ROWS up and columns to his left face forward."""
        n, m = len(self.v), len(rows[0])
        self.v += [V(p, float) for r in rows for p in r]
        for i in range(len(rows) - 1):
            for j in range(m if close else m - 1):
                k = (j + 1) % m
                self.quad(n + i * m + j, n + i * m + k, n + (i + 1) * m + k, n + (i + 1) * m + j)
        return self

    def flip(self):
        self.f = [(a, c, b) for a, b, c in self.f]
        return self

    def mirror(self):
        return Mesh([p * [-1, 1, 1] for p in self.v], [(a, c, b) for a, b, c in self.f])

    def outward(self, centre):
        """Wind every connected closed piece's triangles outward (by its signed volume)."""
        vol = sum(np.dot(gm(self.v[a]) - gm(centre), np.cross(gm(self.v[b]) - gm(centre), gm(self.v[c]) - gm(centre))) for a, b, c in self.f)
        return self if vol > 0 else self.flip()

    def pack(self):
        """The shape's `v` and `f` strings: points merged, 0.05 mm units, little-endian 16 bits in base64."""
        q = np.round(V(self.v) / 5e-5).astype(int)
        ids, vs, at = {}, [], []
        for p in map(tuple, q):
            if p not in ids:
                ids[p] = len(vs)
                vs.append(p)
            at.append(ids[p])
        fs = [t for t in ([at[i] for i in f] for f in self.f) if len(set(t)) == 3]
        b = lambda a, d: base64.b64encode(np.asarray(a, dtype=d).tobytes()).decode()
        return b(vs, '<i2'), b(fs, '<u2'), len(fs)


def gm(p):
    return V([p[0], p[1], -p[2]])


# the face's columns (x over the half width) and rows; dense where the nose, eyes and mouth are
COLS = [0, .07, .15, .24, .36, .49, .62, .75, .87, .96, 1.0]
BACK = [.93, .72, .38, 0]
ROWS = [0, .06, .13, .20, .27, .33, .385, .44, .50, .555, .60, .65, .705, .765, .83, .895, .96]


class Head:
    """P: profile curves by y (front, back, width, side, square), the jaw's edge by column, the nose, the brushes."""

    def __init__(self, p):
        self.p = p
        self.cf = {k: curve(p[k]) for k in ('front', 'back', 'width', 'side', 'square', 'jaw', 'nose_h', 'nose_w')}
        self.mesh = self._skin()
        self.bvh = BVHTree.FromPolygons([Vector(q) for q in self.mesh.v], self.mesh.f)
        self.c = V([0, .135, -.010])

    def point(self, u, y, back=False):
        c, w = self.cf, self.cf['width'](y)
        z0, z1, e = c['side'](y), (c['back'] if back else c['front'])(y), 2.0 if back else c['square'](y)
        x, z = w * u, z0 + (z1 - z0) * (max(0.0, 1 - u ** e)) ** (1 / e)
        q = V([x, y, z])
        if not back:
            q[2] += c['nose_h'](y) * max(0.0, 1 - x / max(1e-4, c['nose_w'](y))) ** 0.9
            for (bx, by), (sx, sy), d in self.p['brush']:
                k = math.exp(-((x - bx) / sx) ** 2 - ((y - by) / sy) ** 2)
                q += k * V(d)
        return q

    def _skin(self):
        eye, top = self.p['eye_y'], self.p['top']
        cols = [(u, False) for u in COLS] + [(u, True) for u in BACK]
        jaw = lambda u, b: self.cf['jaw'](2 - u if b else u)
        half = []
        for t in ROWS:
            half.append([self.point(u, jaw(u, b) + (eye - jaw(u, b)) * t / .83 if t < .83 else eye + (t - .83) * .1 / .1 * .16, b) for u, b in cols])
        y0 = eye + .13 * .16
        for t in (.12, .26, .42, .58, .73, .86, .95):
            half.append([self.point(u, y0 + (top - y0) * t, b) for u, b in cols])
        # the underside: the jaw's edge drawn in to the neck
        nk = V(self.p['neck'])
        half.insert(0, [nk + .55 * (q - nk) * [1, 0, 1] + [0, .012, 0] for q in half[0]])
        rows = [r + [q * [-1, 1, 1] for q in r[-2:0:-1]] for r in half]
        m = Mesh().grid(rows, close=True).flip()
        n = len(m.v)
        m.v += [V([0, top, self.cf['side'](top)]), nk + [0, .014, 0]]
        k, last = len(rows[0]), n - len(rows[0])
        for j in range(k):
            m.f += [(last + j, last + (j + 1) % k, n), ((j + 1) % k, j, n + 1)]
        return m.outward(V([0, .13, 0]))

    # --- on the surface ---
    def front(self, x, y, off=.0008):
        h = self.bvh.ray_cast(Vector((x, y, .3)), Vector((0, 0, -1)))
        if h[0] is None:
            h = self.bvh.find_nearest(Vector((x, y, .02)))
        n = V(h[1]) * (1 if h[1][2] > 0 else -1)
        return V(h[0]) + off * unit(n + [0, 0, 1])

    def scalp(self, d, off=0.0):
        d = unit(d)
        h = self.bvh.ray_cast(Vector(self.c + .5 * d), Vector(-d))
        r = np.linalg.norm(V(h[0]) - self.c) if h[0] is not None else .07
        return self.c + d * (r + off)

    def strip(self, xs, lo, hi, rows=2, off=.0008):
        """A ribbon on the face between the curves LO(x) and HI(x)."""
        g = [[self.front(x, lo(x) + (hi(x) - lo(x)) * i / rows, off) for x in xs] for i in range(rows + 1)]
        m = Mesh().grid(g)
        return face_front(m)

    def line(self, pts, widths, off=.0008, n=10):
        """A tapering stroke on the face through 2-D PTS (x, y); WIDTHS at its start, middle and end."""
        t = np.linspace(0, 1, n)
        px, py = spline(V([(p[0], p[1]) for p in pts], float), t).T
        ws = np.interp(t, np.linspace(0, 1, len(widths)), widths)
        d = np.gradient(np.stack([px, py], 1), axis=0)
        nr = np.stack([-d[:, 1], d[:, 0]], 1) / np.maximum(1e-9, np.linalg.norm(d, axis=1))[:, None]
        g = [[self.front(px[i] + s * ws[i] * nr[i, 0], py[i] + s * ws[i] * nr[i, 1], off) for i in range(n)] for s in (-.5, .5)]
        return face_front(Mesh().grid(g))


def face_front(m):
    """Wind a patch so it faces forward (or outward at the sides)."""
    out = []
    for a, b, c in m.f:
        n = np.cross(gm(m.v[b]) - gm(m.v[a]), gm(m.v[c]) - gm(m.v[a]))
        mid = (m.v[a] + m.v[b] + m.v[c]) / 3 - V([0, .12, -.01])
        out.append((a, b, c) if np.dot(n, gm(mid)) > 0 else (a, c, b))
    m.f = out
    return m


def spline(p, t):
    """Catmull-Rom through points P at parameters T (0..1)."""
    p = V(p, float)
    if len(p) == 2:
        return p[0] + np.outer(t, p[1] - p[0])
    q = np.vstack([2 * p[0] - p[1], p, 2 * p[-1] - p[-2]])
    out = []
    for s in np.atleast_1d(t) * (len(p) - 1):
        i = min(int(s), len(p) - 2)
        f = s - i
        a, b, c, d = q[i:i + 4]
        out.append(.5 * (2 * b + (c - a) * f + (2 * a - 5 * b + 4 * c - d) * f * f + (3 * b - a - 3 * c + d) * f ** 3))
    return V(out)


def tube(path, wide, thick, up, ridge=1.0, low=.45, tip=True):
    """A clump: a flattened, ridged section along PATH; WIDE / THICK half sizes at each point; UP(i, p) its outward direction."""
    n = len(path)
    rows = []
    for i, p in enumerate(path):
        t = unit(path[min(i + 1, n - 1)] - path[max(i - 1, 0)])
        o = V(up(i, p), float)
        o = unit(o - t * np.dot(o, t))
        s = np.cross(t, o)
        w, h = wide[i], thick[i]
        rows.append([p - w * s, p - .45 * w * s + .75 * h * ridge * o, p + .1 * w * s + h * ridge * o, p + w * s, p - low * h * o])
    m = Mesh()
    if tip:
        rows = rows[:-1]
    m.grid(rows, close=True)
    k = 5
    if tip:
        m.v.append(V(path[-1]))
        b = len(m.v) - 1 - k
        for j in range(k):
            m.f.append((b + j, b + (j + 1) % k, len(m.v) - 1))
    m.v.append(V(path[0]))
    for j in range(k):
        m.f.append(((j + 1) % k, j, len(m.v) - 1))
    return m.outward(sum(path) / n)


def dirn(az, el):
    """A direction from the head's centre: AZ 0 the front, 90 his right (+x), 180 the back; EL up."""
    a, e = math.radians(az), math.radians(el)
    return V([math.sin(a) * math.cos(e), math.sin(e), math.cos(a) * math.cos(e)])


class Hair:
    def __init__(self, head, whorl=(180, 68)):
        self.h, self.whorl = head, dirn(*whorl)

    def clump(self, az, el, length, w, base=.006, lift=.012, turn=0.0, head=None, droop=0.0, n=6, thick=.42, tipw=.30, curl=0.0, wmid=1.0):
        """A clump rooted at (AZ, EL), running along the scalp away from the whorl (or toward HEAD (az, el)), TURNed by degrees,
        LENGTH m; it leaves the scalp by LIFT at its tip and falls by DROOP."""
        d = dirn(az, el)
        go = d - self.whorl if head is None else dirn(*head) - d
        t = unit(go - d * np.dot(go, d))
        a = math.radians(turn)
        t = math.cos(a) * t + math.sin(a) * np.cross(d, t)
        path, step = [], length / (n - 1) / .088
        for i in range(n):
            s = i / (n - 1)
            p = self.h.scalp(d, base + lift * s ** 2.2)
            path.append(p - V([0, droop * s ** 2, 0]))
            d2 = unit(d * math.cos(step) + t * math.sin(step))
            t = unit(t * math.cos(step) - d * math.sin(step))
            if curl:
                c = math.radians(curl / (n - 1))
                t = math.cos(c) * t + math.sin(c) * np.cross(d2, t)
            d = d2
        return self.lock(path, w, thick, tipw, wmid)

    def glint(self, k=.34, a=.08, b=.72):
        """A lit strand on the ridge of the last lock, K of its width, from A to B of its length."""
        path, w, thick, tipw, wmid, up = self.last
        t = np.linspace(a, b, 5)
        prof = np.interp(t, [0, .3, .75, 1], [.72, wmid, .30 + tipw, 0])
        up = up or (lambda i, p: p - self.h.c)
        q = list(spline(path, t))
        q = [x + (w * thick * f * .96 + .0004) * unit(up(i, x)) for i, (x, f) in enumerate(zip(q, prof))]
        return tube(q, [w * k * f * g for f, g in zip(prof, (.3, 1, 1, .7, 0))], [.0008] * 5, up)

    def lock(self, path, w, thick=.42, tipw=.30, wmid=1.0, up=None):
        n = len(path)
        self.last = (V(path, float), w, thick, tipw, wmid, up)
        path = [V(p, float) for p in path]
        prof = np.interp(np.linspace(0, 1, n), [0, .3, .75, 1], [.72, wmid, .30 + tipw, 0])
        ws = [w * k for k in prof]
        return tube(path, ws, [thick * x for x in ws], up or (lambda i, p: p - self.h.c))

    def smooth_lock(self, pts, w, n=8, **k):
        return self.lock(list(spline(V(pts, float), np.linspace(0, 1, n))), w, **k)

    def cap(self, line, off=.006, n=32, rows=5, crown=90, tooth=0.0):
        """The hair's own surface: from the crown down to the hairline LINE(az) (an elevation), OFF thick, thinning to it."""
        g = []
        for i in range(rows + 1):
            t = i / rows
            r = []
            for j in range(n):
                az = 360 * j / n
                e = line(az if az <= 180 else az - 360) - (tooth if j % 2 else 0)
                r.append(self.h.scalp(dirn(az, crown - .1 - (crown - e) * t), off * (1 - .85 * t ** 3)))
            g.append(r)
        m = Mesh().grid(g, close=True)
        return m.outward(self.h.c)


def eye(h, s, x0, x1, up, lo, iris=None, lash=.0034, wing=.004, white=True, rows=3, low_lash=.0011, crease=.0055):
    """One eye on side S (+1 his right): the opening from its inner corner X0 to its outer X1 between UP and LO (each [(t, y)...]).
    IRIS: (centre t, y, rx, ry). Returns [(colour, mesh)]."""
    fu, fl = curve(up), curve(lo)
    T = np.linspace(0, 1, 9)
    x = lambda t: s * (x0 + (x1 - x0) * t)
    inv = lambda q: (s * q - x0) / (x1 - x0)
    out = []
    if white:
        out.append(('eye', h.strip([x(t) for t in T], lambda q: fl(inv(q)), lambda q: max(fl(inv(q)), fu(inv(q))), rows, .0012)))
    if iris:
        ct, cy, rx, ry = iris
        cx = x(ct)

        def disc(k, dx, dy, off, col, floor=0.0):
            hx = np.linspace(-1, 1, 9)
            lim = lambda q, sg: cy + dy + sg * ry * k * math.sqrt(max(0, 1 - ((q - cx - dx) / (rx * k)) ** 2))
            a = lambda q: min(max(lim(q, -1), fl(inv(q)) + floor), fu(inv(q)))
            b = lambda q: max(min(lim(q, 1), fu(inv(q))), a(q))
            out.append((col, h.strip([cx + dx + rx * k * q for q in hx], a, b, 2, off)))
        disc(1.0, 0, 0, .0016, 'pupil')
        disc(.52, 0, 0, .0020, 'core')
        if iris[2] > .004:
            disc(.26, .34 * rx, .38 * ry, .0024, 'shine')
    # the upper lash: thin inside, heavy outside, its wing past the corner
    pts = [(x(t), fu(t) + .25 * lash) for t in (0, .25, .5, .75, .95)] + [(x(1) + s * wing, fu(1) + .1 * wing)]
    out.append(('lid', h.line(pts, [.35 * lash, .9 * lash, 1.15 * lash, .25 * lash], .0026, 13)))
    if low_lash:
        out.append(('lid', h.line([(x(t), fl(t) - .3 * low_lash) for t in (.38, .65, .85, 1.0)], [.2 * low_lash, low_lash, .8 * low_lash], .0021, 7)))
    if crease:
        out.append(('fold-s', h.line([(x(t), fu(t) + crease) for t in (.2, .5, .85)], [.0003, .0011, .0003], .0010, 6)))
    return out


def plate(path, half, t, normal, flat=.55):
    """A horn: a flat plate with bevelled edges folded along PATH (mitred corners), HALF its half width in the plane, T its half
    thickness, NORMAL(i) the plate's face; the last point is the tip."""
    n, rows = len(path), []
    path = [V(p, float) for p in path]
    for i, p in enumerate(path[:-1]):
        a = unit(path[i] - path[i - 1]) if i else unit(path[1] - path[0])
        b = unit(path[i + 1] - path[i])
        o = V(normal(i), float)
        d = unit(a + b) if np.linalg.norm(a + b) > .05 else unit(np.cross(o, a))
        o = unit(o - d * np.dot(o, d))
        s = np.cross(d, o)
        k = 1 / max(.5, abs(np.dot(d, b)))
        w, h = half[i] * k, t[i]
        rows.append([p - w * s, p - flat * w * s + h * o, p + flat * w * s + h * o, p + w * s, p + flat * w * s - h * o, p - flat * w * s - h * o])
    m = Mesh().grid(rows, close=True)
    m.v.append(path[-1])
    b = len(m.v) - 7
    for j in range(6):
        m.f.append((b + j, b + (j + 1) % 6, len(m.v) - 1))
    m.quad(3, 2, 1, 0)
    m.quad(5, 4, 3, 0)
    return m.outward(sum(path) / n)


def ear(h, z=-.018, y=.107, size=.030, out=.010, tilt=12):
    """An ear on his right (mirror it): a shell with a rim, its hollow turned in."""
    m = Mesh()
    x = h.cf['width'](y) * .985
    o = [(0, 1), (.42, .93), (.62, .62), (.60, .2), (.40, -.25), (.22, -.75), (-.05, -1), (-.30, -.82), (-.34, -.35), (-.42, .15), (-.40, .62), (-.25, .92)]
    a = math.radians(tilt)
    ring = lambda k, dx, sh=0: [V([x + dx + .22 * out * max(0, -q[0]), y + .5 * size * k * (q[1] * math.cos(a) + q[0] * math.sin(a)) + sh, z - .5 * size * k * (q[0] * math.cos(a) - q[1] * math.sin(a))]) for q in o]
    n = len(o)
    rs = [ring(.8, -.006), ring(1.0, out * .75), ring(.86, out), ring(.62, out * .45)]
    m.grid(rs, close=True)
    m.v.append(sum(rs[-1]) / n + V([-.001, 0, 0]))
    for j in range(n):
        m.f.append((3 * n + j, 3 * n + (j + 1) % n, len(m.v) - 1))
    return m.outward(V([x - .004, y, z]))
