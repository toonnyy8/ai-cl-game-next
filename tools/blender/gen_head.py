"""The shared parts of the generated heads (cast_heads.py): a generated GLB as points, triangles and colours in the head joint's frame,
smoothing, normals, a surface to draw on."""
import os
import sys

import bpy
import numpy as np
from mathutils import Vector
from mathutils.bvhtree import BVHTree

sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))

from sculpt import Head  # noqa: E402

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
    a, b, n = e[:, 0], e[:, 1], len(x)
    for _ in range(times):
        s = np.stack([np.bincount(a, x[b, i], n) + np.bincount(b, x[a, i], n) for i in range(x.shape[1])], 1)
        x = x + k * (s / deg - x)
    return x


def normals(v, f):
    a, b, c = (v[f[:, i]] * [1, 1, -1] for i in range(3))
    fn = np.cross(b - a, c - a)
    n = np.zeros_like(v)
    for i in range(3):
        np.add.at(n, f[:, i], fn)
    return n / np.maximum(1e-12, np.linalg.norm(n, axis=1))[:, None] * [1, 1, -1]


def unit_rows(a):
    return a / np.maximum(1e-9, np.linalg.norm(a, axis=1))[:, None]


def hsv(c):
    mx, mn = c.max(1), c.min(1)
    d = np.maximum(mx - mn, 1e-9)
    h = np.where(mx == c[:, 0], ((c[:, 1] - c[:, 2]) / d) % 6, np.where(mx == c[:, 1], (c[:, 2] - c[:, 0]) / d + 2, (c[:, 0] - c[:, 1]) / d + 4)) * 60
    return h, d / np.maximum(mx, 1e-9), mx


class Surface(Head):
    """Head's drawing (front, strip, line) on any mesh."""

    def __init__(self, v, f):
        self.bvh = BVHTree.FromPolygons([Vector(p) for p in v], [list(map(int, t)) for t in f])
