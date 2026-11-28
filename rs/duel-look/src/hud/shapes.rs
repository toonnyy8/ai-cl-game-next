//! port: engine/lisp/paint-shapes.lisp — the paint stream's shapes and drawing state: polygons cut to a rectangle and the scissor
//! with analytic antialiasing (a fan whose triangles carry the distance to their outer edge, hud.frag.wgsl mode 0), linear
//! gradients, radial fans, dots / stripes patterns, rounded boxes (mode 2), ellipses / rings / arcs (mode 3), strokes, the
//! transform / scissor / pattern / opacity stack, and SVG path flattening (PATH-POINTS, at init). Every emitter draws into the
//! current stream through the current transform and opacity. ponytail (the Lisp's): opacity multiplies each primitive; the
//! scissor cuts polygons, boxes, ellipses and glyphs, not strokes or radial fans; strokes overlap at joints.
use super::paint::{hvtx, Paint, DEPTH, FRAME, MAX_PTS, RADIAL_SEGS};
use crate::draw::frame::FrameOut;
use duel_sim::math::{f_abs, f_cos, f_hypot, f_max, f_min, f_sin, f_sqrt};

/// port: paint-shapes.lisp F-CLAMP `(f-min (f-max x lo) hi)`.
#[inline]
fn f_clamp(x: f32, lo: f32, hi: f32) -> f32 {
    f_min(f_max(x, lo), hi)
}

/// PAINT-TRANSFORM!'s keywords (CSS order about the origin: translate DX DY, rotate ROT (radians, clockwise on screen), scale SX
/// SY, skewX SKEW).
#[derive(Clone, Copy, Debug)]
pub struct Xf {
    pub sx: f32,
    pub sy: f32,
    pub rot: f32,
    pub skew: f32,
    pub dx: f32,
    pub dy: f32,
}

impl Default for Xf {
    fn default() -> Self {
        Xf { sx: 1.0, sy: 1.0, rot: 0.0, skew: 0.0, dx: 0.0, dy: 0.0 }
    }
}

/// PAINT-ELLIPSE!'s keywords: a ring THICK wide (0 filled), FEATHER screen px, FRAC of it clockwise from the top (CCW: the other way).
#[derive(Clone, Copy, Debug)]
pub struct Ell {
    pub thick: f32,
    pub feather: f32,
    pub frac: f32,
    pub ccw: bool,
}

impl Default for Ell {
    fn default() -> Self {
        Ell { thick: 0.0, feather: 1.0, frac: 1.0, ccw: false }
    }
}

impl Paint {
    // ---------------------------------------------------------------- state: transform, opacity, scissor, pattern, the stack

    /// port: paint-shapes.lisp PAINT-RESET — identity, opacity 1, the scissor open, no pattern, an empty stack.
    pub fn reset(&mut self) {
        self.xf = [1.0, 0.0, 0.0, 1.0, 0.0, 0.0, 1.0];
        self.sc = [-1e6, -1e6, 1e6, 1e6];
        (self.pat[0], self.pat[1]) = (0.0, 0.0);
        self.sp = 0;
    }

    /// port: paint-shapes.lisp PAINT-PUSH — save the transform, opacity, scissor, pattern (8 levels; deeper pushes are counted only).
    pub fn push(&mut self) {
        let d = self.sp;
        if d < DEPTH {
            let o = d * FRAME;
            self.stack[o..o + 7].copy_from_slice(&self.xf);
            self.stack[o + 7..o + 11].copy_from_slice(&self.sc);
            self.stack[o + 11..o + 17].copy_from_slice(&self.pat);
        }
        self.sp = d + 1;
    }

    /// port: paint-shapes.lisp PAINT-POP — restore what the matching PAINT-PUSH saved.
    pub fn pop(&mut self) {
        if self.sp == 0 {
            return;
        }
        let d = self.sp - 1;
        self.sp = d;
        if d < DEPTH {
            let o = d * FRAME;
            self.xf.copy_from_slice(&self.stack[o..o + 7]);
            self.sc.copy_from_slice(&self.stack[o + 7..o + 11]);
            self.pat.copy_from_slice(&self.stack[o + 11..o + 17]);
        }
    }

    /// port: paint-shapes.lisp PAINT-XFORM! — the transform, absolute: scale SX SY and rotate ROT about (OX OY), then translate by
    /// (DX DY); the opacity OP.
    #[allow(clippy::too_many_arguments)]
    pub fn xform(&mut self, ox: f32, oy: f32, sx: f32, sy: f32, rot: f32, dx: f32, dy: f32, op: f32) {
        let (cs, sn) = (f_cos(rot), f_sin(rot));
        let m = &mut self.xf;
        (m[0], m[1], m[2], m[3]) = (cs * sx, sn * sx, -(sn * sy), cs * sy);
        m[4] = ox + dx + -(m[0] * ox + m[2] * oy);
        m[5] = oy + dy + -(m[1] * ox + m[3] * oy);
        m[6] = op;
    }

    /// port: paint-shapes.lisp PAINT-TRANSFORM! / %PAINT-COMPOSE — compose onto the transform about the origin (OX OY).
    pub fn transform(&mut self, ox: f32, oy: f32, l: Xf) {
        let (sx, sy, k) = (l.sx, l.sy, l.skew);
        let (cs, sn) = (f_cos(l.rot), f_sin(l.rot));
        let (la, lb) = (cs * sx, sn * sx);
        let lc = cs * sx * k - sn * sy;
        let ld = sn * sx * k + cs * sy;
        let le = (ox + l.dx) - (la * ox + lc * oy);
        let lf = (oy + l.dy) - (lb * ox + ld * oy);
        let m = &mut self.xf;
        let [ma, mb, mc, md, me, mf, _] = *m;
        (m[0], m[1]) = (ma * la + mc * lb, mb * la + md * lb);
        (m[2], m[3]) = (ma * lc + mc * ld, mb * lc + md * ld);
        (m[4], m[5]) = (ma * le + mc * lf + me, mb * le + md * lf + mf);
    }

    /// port: paint-shapes.lisp PAINT-OPACITY! — multiply the opacity by A.
    pub fn opacity(&mut self, a: f32) {
        self.xf[6] *= a;
    }
    /// port: paint-shapes.lisp PAINT-SCISSOR! — the scissor (replaced, not intersected), local coordinates.
    pub fn scissor(&mut self, x0: f32, y0: f32, x1: f32, y1: f32) {
        self.sc = [x0, y0, x1, y1];
    }
    /// port: paint-shapes.lisp PAINT-DOTS! — a halftone: dots of RADIUS on a PITCH grid (screen px).
    pub fn dots(&mut self, pitch: f32, radius: f32) {
        (self.pat[0], self.pat[1]) = (radius, pitch);
    }
    /// port: paint-shapes.lisp PAINT-STRIPES! — lines WIDTH wide every PITCH across the unit axis (DX DY) from (OX OY), local units.
    pub fn stripes(&mut self, ox: f32, oy: f32, dx: f32, dy: f32, pitch: f32, width: f32) {
        self.pat = [width, -pitch, ox, oy, dx, dy];
    }
    /// port: paint-shapes.lisp PAINT-PATTERN-OFF!.
    pub fn pattern_off(&mut self) {
        self.pat[1] = 0.0;
    }

    // ---------------------------------------------------------------- polygons

    /// port: paint-shapes.lisp %PAINT-PX — one screen pixel in local units (C: `1 / sqrtf(fmaxf(fabsf(a d - b c), 1e-12f))`).
    pub(crate) fn px(&self) -> f32 {
        let m = &self.xf;
        1.0 / f_sqrt(f_max(f_abs(m[0] * m[3] - m[1] * m[2]), 1e-12)) // (f_sqrt's own fmaxf(x, 0) changes nothing here)
    }

    /// port: paint-shapes.lisp PAINT-CLIP! — PAINT-POLY's cut rectangle, its vertical gradient GY0 (C0) -> GY1 (C1) and the cut's AA
    /// mask (bits 1 x0, 2 y0, 4 x1, 8 y1). Resets PAINT-GRAD! and PAINT-CENTRE!.
    #[allow(clippy::too_many_arguments)]
    pub fn clip(&mut self, x0: f32, y0: f32, x1: f32, y1: f32, gy0: f32, gy1: f32, aa: i32) {
        self.clip = [x0, y0, x1, y1];
        self.opt[..6].copy_from_slice(&[0.0, gy0, 0.0, gy1, aa as f32, 0.0]);
    }
    /// port: paint-shapes.lisp PAINT-GRAD! — the gradient axis (X0 Y0) -> (X1 Y1).
    pub fn grad(&mut self, x0: f32, y0: f32, x1: f32, y1: f32) {
        self.opt[..4].copy_from_slice(&[x0, y0, x1, y1]);
    }
    /// port: paint-shapes.lisp PAINT-CENTRE! — fan from (X Y) (a star-shaped polygon; aliased) until PAINT-CLIP!.
    pub fn centre(&mut self, x: f32, y: f32) {
        self.opt[5..8].copy_from_slice(&[1.0, x, y]);
    }

    /// port: paint-shapes.lisp PAINT-RECT — an axis-aligned rect, C0 at the top, C1 (None: C0) at the bottom (it sets the cut).
    #[allow(clippy::too_many_arguments)]
    pub fn rect(&mut self, out: &mut FrameOut, x: f32, y: f32, w: f32, h: f32, c0: [f32; 4], c1: Option<[f32; 4]>) {
        let (x0, y0) = (x, y);
        let (x1, y1) = (x0 + w, y0 + h);
        self.clip(x0, y0, x1, y1, y0, y1, 0);
        self.poly(out, &[x0, y0, x1, y0, x1, y1, x0, y1], c0, c1.unwrap_or(c0));
    }

    /// port: paint-shapes.lisp %PAINT-CUT — Sutherland-Hodgman of the K points in `sa` (edge flags `fa`) against the cut rectangle
    /// and the scissor, in place; an edge the cut makes takes its side's AA bit (the scissor's never). The count left.
    fn cut(&mut self, mut k: usize) -> usize {
        let mask = duel_sim::cl::floor_f32(self.opt[4]) as i32; // (f->i: (int)floorf)
        for side in 0..4 {
            let hi = side >= 2;
            let (lc, ls) = (self.clip[side], self.sc[side]);
            let lim = if hi { f_min(lc, ls) } else { f_max(lc, ls) };
            let axis = side & 1;
            let cf = if mask >> side & 1 != 0 && if hi { lc <= ls } else { lc >= ls } { 1.0 } else { 0.0 };
            let (a, af) = (&self.sa, &self.fa);
            let (b, bf) = (&mut self.sb, &mut self.fb);
            let inside = |i: usize| {
                let v = a[2 * i + axis];
                if hi { v <= lim } else { v >= lim }
            };
            let mut m = 0;
            let mut put = |x: f32, y: f32, f: f32| {
                if m < MAX_PTS {
                    (b[2 * m], b[2 * m + 1], bf[m]) = (x, y, f);
                    m += 1;
                }
            };
            for i in 0..k {
                let j = if i + 1 == k { 0 } else { i + 1 };
                let (ii, ij) = (inside(i), inside(j));
                if ii {
                    put(a[2 * i], a[2 * i + 1], af[i]);
                }
                if ii != ij {
                    // the edge crosses the line: its crossing point
                    let (pi0, pj0) = (a[2 * i + axis], a[2 * j + axis]);
                    let dd = pj0 - pi0;
                    let u = (lim - pi0) / if dd == 0.0 { 1.0 } else { dd };
                    put(a[2 * i] + u * (a[2 * j] - a[2 * i]), a[2 * i + 1] + u * (a[2 * j + 1] - a[2 * i + 1]), if ii { cf } else { af[i] });
                }
            }
            std::mem::swap(&mut self.sa, &mut self.sb);
            std::mem::swap(&mut self.fa, &mut self.fb);
            k = m;
        }
        k // (four passes: the result is back in sa / fa)
    }

    /// port: paint-shapes.lisp PAINT-POLY — a convex polygon (PTS x y ..., local; star-shaped about PAINT-CENTRE!) cut to the clip
    /// rectangle and the scissor, coloured C0 -> C1 along the gradient axis, antialiased, patterned. 3 x the points left.
    pub fn poly(&mut self, out: &mut FrameOut, pts: &[f32], c0: [f32; 4], c1: [f32; 4]) {
        let k = (pts.len() / 2).min(MAX_PTS);
        self.sa[..2 * k].copy_from_slice(&pts[..2 * k]);
        let f = if self.opt[5] > 0.5 { 0.0 } else { 1.0 }; // (a star: aliased, see PAINT-CENTRE!)
        self.fa[..k].fill(f);
        let k = self.cut(k);
        self.fan(out, k, c0, c1);
    }

    /// port: paint-shapes.lisp %PAINT-FAN — the K points in `sa` as a fan from their centre. A triangle's outer edge, when its
    /// flag is set, carries the signed distance to its line in uv.x (> 0 inside), and the outline is pushed out one screen pixel
    /// along the miters (an edge without AA is not moved; miters capped at 3 px).
    fn fan(&mut self, out: &mut FrameOut, k: usize, c0: [f32; 4], c1: [f32; 4]) {
        if k < 3 {
            return;
        }
        let off = self.px();
        let o = self.opt;
        let (g0x, g0y) = (o[0], o[1]);
        let (gdx, gdy) = (o[2] - g0x, o[3] - g0y);
        let gl = gdx * gdx + gdy * gdy;
        let ginv = if gl > 1e-12 { 1.0 / gl } else { 0.0 };
        let [pq, pw, pox, poy, pdx, pdy] = self.pat;
        let (a, af, nv, mv) = (&self.sa, &mut self.fa, &mut self.nv, &mut self.mv);
        let nx = |i: usize| if i + 1 == k { 0 } else { i + 1 };
        let (mut area, mut cx, mut cy) = (0.0f32, 0.0f32, 0.0f32);
        for i in 0..k {
            let j = nx(i);
            area += a[2 * i] * a[2 * j + 1] - a[2 * j] * a[2 * i + 1];
            cx += a[2 * i];
            cy += a[2 * i + 1];
        }
        let sgn = if area >= 0.0 { 1.0 } else { -1.0 };
        (cx, cy) = (cx / k as f32, cy / k as f32);
        if o[5] > 0.5 {
            (cx, cy) = (o[6], o[7]);
        }
        for i in 0..k {
            // outward unit normals (0 0 for a degenerate edge: no AA)
            let j = nx(i);
            let (ex, ey) = (a[2 * j] - a[2 * i], a[2 * j + 1] - a[2 * i + 1]);
            let len = f_sqrt(ex * ex + ey * ey);
            if len > 1e-6 {
                (nv[2 * i], nv[2 * i + 1]) = ((sgn * ey) / len, (sgn * -ex) / len);
            } else {
                (nv[2 * i], nv[2 * i + 1], af[i]) = (0.0, 0.0, 0.0);
            }
        }
        for j in 0..k {
            // miter points: n_a . d = o_a, n_b . d = o_b
            let i = if j == 0 { k - 1 } else { j - 1 };
            let (nax, nay, nbx, nby) = (nv[2 * i], nv[2 * i + 1], nv[2 * j], nv[2 * j + 1]);
            let oa = if af[i] > 0.5 { off } else { 0.0 };
            let ob = if af[j] > 0.5 { off } else { 0.0 };
            let den = nax * nby - nay * nbx;
            let (mut dx, mut dy);
            if f_abs(den) > 1e-3 {
                (dx, dy) = ((oa * nby - ob * nay) / den, (nax * ob - nbx * oa) / den);
            } else if oa >= ob {
                (dx, dy) = (oa * nax, oa * nay);
            } else {
                (dx, dy) = (ob * nbx, ob * nby);
            }
            let (dl, cap) = (f_sqrt(dx * dx + dy * dy), 3.0 * off);
            if dl > cap {
                (dx, dy) = (dx * (cap / dl), dy * (cap / dl));
            }
            (mv[2 * j], mv[2 * j + 1]) = (a[2 * j] + dx, a[2 * j + 1] + dy);
        }
        let (a, af, nv, mv, m) = (&self.sa, &self.fa, &self.nv, &self.mv, &self.xf);
        let Some(s) = self.verts(out, 3 * k) else { return };
        let mut v = |x: f32, y: f32, dist: f32, dp: f32, dn: f32, aa: f32| {
            let u = f_clamp(((x - g0x) * gdx + (y - g0y) * gdy) * ginv, 0.0, 1.0);
            let w = 1.0 - u;
            let c = [w * c0[0] + u * c1[0], w * c0[1] + u * c1[1], w * c0[2] + u * c1[2], w * c0[3] + u * c1[3]];
            hvtx(s, m, x, y, dist, (x - pox) * pdx + (y - poy) * pdy, c, [0.0, aa, dp, dn], [pq, 0.0, 0.0, pw]);
        };
        for i in 0..k {
            // the outer edge's distance, and the two neighbours' at convex corners (the fan triangle reaches past them there);
            // 1e4 = no edge
            let (j, ip) = (nx(i), if i == 0 { k - 1 } else { i - 1 });
            let (vx, vy, wx, wy) = (a[2 * i], a[2 * i + 1], a[2 * j], a[2 * j + 1]);
            let (nox, noy, npx, npy, nnx, nny) = (nv[2 * i], nv[2 * i + 1], nv[2 * ip], nv[2 * ip + 1], nv[2 * j], nv[2 * j + 1]);
            let dc = -(nox * (cx - vx) + noy * (cy - vy));
            let own = af[i] > 0.5 && dc > 0.0; // (a centre behind the edge: a sliver outside the kernel)
            let pre = af[ip] > 0.5 && sgn * (npx * noy - npy * nox) > 0.0;
            let nxt = af[j] > 0.5 && sgn * (nox * nny - noy * nnx) > 0.0;
            let aa = if own || pre || nxt { 1.0 } else { 0.0 };
            let dist = |x: f32, y: f32| if own { -(nox * (x - vx) + noy * (y - vy)) } else { 1e4 };
            let dpre = |x: f32, y: f32| if pre { -(npx * (x - vx) + npy * (y - vy)) } else { 1e4 };
            let dnxt = |x: f32, y: f32| if nxt { -(nnx * (x - wx) + nny * (y - wy)) } else { 1e4 };
            for (x, y) in [(cx, cy), (mv[2 * i], mv[2 * i + 1]), (mv[2 * j], mv[2 * j + 1])] {
                v(x, y, dist(x, y), dpre(x, y), dnxt(x, y), aa);
            }
        }
    }

    // ---------------------------------------------------------------- boxes, ellipses, strokes, radial fans

    /// port: paint-shapes.lisp %CUT-QUAD — the quad (CX CY) +- (EX EY) cut to the scissor, or None when nothing is left.
    fn cut_quad(&self, cx: f32, cy: f32, ex: f32, ey: f32) -> Option<[f32; 4]> {
        let s = &self.sc;
        let (x0, y0, x1, y1) = (f_max(cx - ex, s[0]), f_max(cy - ey, s[1]), f_min(cx + ex, s[2]), f_min(cy + ey, s[3]));
        (x0 < x1 && y0 < y1).then_some([x0, y0, x1, y1])
    }

    /// The 6 vertices of a cut quad, P and Q fixed, uv = the offset from (CX CY).
    #[allow(clippy::too_many_arguments)]
    fn quad6(&self, out: &mut FrameOut, q: [f32; 4], cx: f32, cy: f32, col: [f32; 4], pp: [f32; 4], qq: [f32; 4]) {
        let [x0, y0, x1, y1] = q;
        let m = &self.xf;
        let Some(s) = self.verts(out, 6) else { return };
        for (x, y) in [(x0, y0), (x1, y0), (x1, y1), (x0, y0), (x1, y1), (x0, y1)] {
            hvtx(s, m, x, y, x - cx, y - cy, col, pp, qq);
        }
    }

    /// port: paint-shapes.lisp PAINT-BOX! / %PAINT-BOX — a rounded box (mode 2) centred at (CX CY), half size HW HH, RADIUS, BORDER
    /// (0 filled), local units; FEATHER screen px. 6 vertices; cut by the scissor.
    #[allow(clippy::too_many_arguments)]
    pub fn rbox(&mut self, out: &mut FrameOut, cx: f32, cy: f32, hw: f32, hh: f32, radius: f32, feather: f32, border: f32, col: [f32; 4]) {
        let f = feather;
        let (ex, ey) = (hw + f * self.px(), hh + f * self.px());
        if let Some(q) = self.cut_quad(cx, cy, ex, ey) {
            self.quad6(out, q, cx, cy, col, [2.0, hw, hh, radius], [f, border, 0.0, 0.0]);
        }
    }

    /// port: paint-shapes.lisp PAINT-ELLIPSE! / %PAINT-ELLIPSE — an ellipse (mode 3) centred at (CX CY), radii RX RY, filled or a
    /// ring. 6 vertices; cut by the scissor.
    #[allow(clippy::too_many_arguments)]
    pub fn ellipse(&mut self, out: &mut FrameOut, cx: f32, cy: f32, rx: f32, ry: f32, col: [f32; 4], e: Ell) {
        let (f, dir) = (e.feather, if e.ccw { -1.0 } else { 1.0 });
        let (ex, ey) = (rx + f * self.px(), ry + f * self.px());
        if let Some(q) = self.cut_quad(cx, cy, ex, ey) {
            self.quad6(out, q, cx, cy, col, [3.0, rx, ry, e.thick], [f, e.frac, dir, 0.0]);
        }
    }

    /// port: paint-shapes.lisp PAINT-STROKE! / %PAINT-STROKE — an open polyline through PTS, WIDTH wide, antialiased: ROUND ends
    /// and joints, or butt ends with square joints; only the first FRAC of its length. Each segment one mode-2 box in its own
    /// frame: 6 vertices a segment; not scissored.
    pub fn stroke(&mut self, out: &mut FrameOut, pts: &[f32], width: f32, col: [f32; 4], frac: f32, round: bool) {
        let n = pts.len() / 2;
        let (hw, px) = (0.5 * width, self.px());
        let rad = if round { hw } else { 0.0 };
        let mut total = 0.0f32;
        for i in 0..n.saturating_sub(1) {
            total += f_hypot(pts[2 * (i + 1)] - pts[2 * i], pts[2 * (i + 1) + 1] - pts[2 * i + 1]);
        }
        let lim = total * f_clamp(frac, 0.0, 1.0);
        let mut acc = 0.0f32;
        for i in 0..n.saturating_sub(1) {
            let (x0, y0) = (pts[2 * i], pts[2 * i + 1]);
            let (dx, dy) = (pts[2 * (i + 1)] - x0, pts[2 * (i + 1) + 1] - y0);
            let li = f_hypot(dx, dy);
            let l = f_min(li, lim - acc);
            if li > 1e-6 && l > 0.0 {
                let (ux, uy) = (dx / li, dy / li);
                let lst = i == n - 2 || acc + li >= lim;
                let e0 = if round || i == 0 { 0.0 } else { hw };
                let e1 = if round || lst { 0.0 } else { hw };
                let hl = 0.5 * (l + e0 + e1) + rad;
                let mid = 0.5 * ((l + e1) - e0);
                let (cx, cy) = (x0 + ux * mid, y0 + uy * mid);
                let (ex, ey) = (hl + px, hw + px);
                let m = &self.xf;
                if let Some(s) = self.verts(out, 6) {
                    for (sx, sy) in [(-1.0f32, -1.0f32), (1.0, -1.0), (1.0, 1.0), (-1.0, -1.0), (1.0, 1.0), (-1.0, 1.0)] {
                        let (lu, lv) = (sx * ex, sy * ey);
                        let (x, y) = (cx + ux * lu + -(uy * lv), cy + uy * lu + ux * lv);
                        hvtx(s, m, x, y, lu, lv, col, [2.0, hl, hw, rad], [1.0, 0.0, 0.0, 0.0]);
                    }
                }
            }
            acc += li;
        }
    }

    /// port: paint-shapes.lisp PAINT-RADIAL! / %PAINT-RADIAL — a radial gradient centred at (CX CY), radii RX RY: STOPS (t r g b a)
    /// with t increasing from 0 (the centre) to 1; a ring of quads (a fan at t = 0) between each two stops; not scissored.
    pub fn radial(&mut self, out: &mut FrameOut, cx: f32, cy: f32, rx: f32, ry: f32, st: &[f32]) {
        let ns = st.len() / 5;
        let (cs, m) = (&self.cs, &self.xf);
        for si in 0..ns.saturating_sub(1) {
            let (o0, o1) = (5 * si, 5 * si + 5);
            let (t0, t1) = (st[o0], st[o1]);
            let v = |s: &mut Vec<f32>, tt: f32, k: usize, j: usize| {
                let (c, sn) = (cs[2 * j], cs[2 * j + 1]);
                let col = [st[k + 1], st[k + 2], st[k + 3], st[k + 4]];
                hvtx(s, m, cx + rx * tt * c, cy + ry * tt * sn, 0.0, 0.0, col, [0.0; 4], [0.0; 4]);
            };
            if t0 <= 0.0 {
                if let Some(s) = self.verts(out, 3 * RADIAL_SEGS) {
                    for j in 0..RADIAL_SEGS {
                        v(s, 0.0, o0, j);
                        v(s, t1, o1, j);
                        v(s, t1, o1, j + 1);
                    }
                }
            } else if let Some(s) = self.verts(out, 6 * RADIAL_SEGS) {
                for j in 0..RADIAL_SEGS {
                    v(s, t0, o0, j);
                    v(s, t1, o1, j);
                    v(s, t1, o1, j + 1);
                    v(s, t0, o0, j);
                    v(s, t1, o1, j + 1);
                    v(s, t0, o0, j + 1);
                }
            }
        }
    }
}

// ---------------------------------------------------------------- SVG paths, flattened once (init time: it allocates)

/// port: paint-shapes.lisp PATH-POINTS — the first subpath of the SVG path data D (M L H V C S A Z, absolute and relative) as
/// points x y ... (a closing point equal to the first dropped), each curve and arc in SEGS pieces. Numbers are read as doubles and
/// narrowed (`(float x 1.0)`); lines and cubics are single-float, an arc double (contagion from `pi`); the points narrowed last.
pub fn path_points(d: &str, segs: usize) -> Vec<f32> {
    let b = d.as_bytes();
    let n = b.len();
    let mut pos = 0;
    let mut out: Vec<(f64, f64)> = Vec::new();
    let (mut cmd, mut x, mut y, mut sx, mut sy, mut cx2, mut cy2, mut done) = (b'M', 0.0f32, 0.0f32, 0.0f32, 0.0f32, 0.0f32, 0.0f32, false);
    let skip = |pos: &mut usize| {
        while *pos < n && matches!(b[*pos], b' ' | b',' | b'\t' | b'\n' | b'\r') {
            *pos += 1;
        }
    };
    let num = |pos: &mut usize| -> f32 {
        skip(pos);
        let start = *pos;
        let (mut dot, mut ex) = (false, false);
        if *pos < n && matches!(b[*pos], b'+' | b'-') {
            *pos += 1;
        }
        while *pos < n {
            let c = b[*pos];
            if c.is_ascii_digit() {
                *pos += 1;
            } else if c == b'.' && !dot && !ex {
                dot = true;
                *pos += 1;
            } else if (c == b'e' || c == b'E') && !ex {
                ex = true;
                *pos += 1;
                if *pos < n && matches!(b[*pos], b'+' | b'-') {
                    *pos += 1;
                }
            } else {
                break;
            }
        }
        d[start..*pos].parse::<f64>().unwrap_or_else(|_| panic!("path-points: bad number in {d:?}")) as f32
    };
    let segf = segs as f32;
    loop {
        skip(&mut pos);
        if done || pos >= n {
            break;
        }
        let c = b[pos];
        if c.is_ascii_alphabetic() {
            cmd = c;
            pos += 1;
        }
        let rel = cmd.is_ascii_lowercase();
        let (bx, by) = (x, y);
        let ax = |v: f32| if rel { bx + v } else { v };
        let ay = |v: f32| if rel { by + v } else { v };
        match cmd.to_ascii_uppercase() {
            b'M' => {
                if !out.is_empty() {
                    done = true;
                } else {
                    x = ax(num(&mut pos));
                    y = ay(num(&mut pos));
                    (sx, sy, cx2, cy2) = (x, y, x, y);
                    out.push((x as f64, y as f64));
                    cmd = if rel { b'l' } else { b'L' };
                }
            }
            b'L' => {
                x = ax(num(&mut pos));
                y = ay(num(&mut pos));
                (cx2, cy2) = (x, y);
                out.push((x as f64, y as f64));
            }
            b'H' => {
                x = ax(num(&mut pos));
                (cx2, cy2) = (x, y);
                out.push((x as f64, y as f64));
            }
            b'V' => {
                y = ay(num(&mut pos));
                (cx2, cy2) = (x, y);
                out.push((x as f64, y as f64));
            }
            b'C' | b'S' => {
                let (x1, y1) = if cmd.eq_ignore_ascii_case(&b'C') {
                    let x1 = ax(num(&mut pos));
                    (x1, ay(num(&mut pos)))
                } else {
                    (2.0 * x - cx2, 2.0 * y - cy2)
                };
                let x2 = ax(num(&mut pos));
                let y2 = ay(num(&mut pos));
                let x3 = ax(num(&mut pos));
                let y3 = ay(num(&mut pos));
                for i in 1..=segs {
                    let u = i as f32 / segf;
                    let mu = 1.0 - u;
                    out.push((
                        (mu * mu * mu * x + 3.0 * mu * mu * u * x1 + 3.0 * mu * u * u * x2 + u * u * u * x3) as f64,
                        (mu * mu * mu * y + 3.0 * mu * mu * u * y1 + 3.0 * mu * u * u * y2 + u * u * u * y3) as f64,
                    ));
                }
                (cx2, cy2, x, y) = (x2, y2, x3, y3);
            }
            b'A' => {
                let (rx, ry) = (num(&mut pos), num(&mut pos));
                let phi = num(&mut pos) as f64 * (std::f64::consts::PI / 180.0);
                let large = num(&mut pos) != 0.0;
                let sweep = num(&mut pos) != 0.0;
                let x2 = ax(num(&mut pos));
                let y2 = ay(num(&mut pos));
                arc(&mut out, x, y, rx, ry, phi, large, sweep, x2, y2, segs);
                // (setf x x2 y y2 cx2 x cy2 y): cx2 / cy2 take the new point
                (x, y) = (x2, y2);
                (cx2, cy2) = (x, y);
            }
            b'Z' => {
                (x, y, done) = (sx, sy, true);
            }
            _ => panic!("path-points: unsupported command {} in {d:?}", cmd as char),
        }
    }
    if out.len() > 1 {
        let (f, l) = (out[0], out[out.len() - 1]);
        if (f.0 - l.0).abs() + (f.1 - l.1).abs() < 1e-6 {
            out.pop();
        }
    }
    out.iter().flat_map(|&(px, py)| [px as f32, py as f32]).collect()
}

/// port: paint-shapes.lisp PATH-POINTS' ARC (SVG 1.1 F.6.5: endpoint -> centre). RX RY stay single-float until the radii are
/// scaled up (then double, as the Lisp's `(* rx (sqrt lam))`); the rest is double by contagion from `pi`.
#[allow(clippy::too_many_arguments)]
fn arc(out: &mut Vec<(f64, f64)>, x: f32, y: f32, rx: f32, ry: f32, phi: f64, large: bool, sweep: bool, x2: f32, y2: f32, segs: usize) {
    use duel_sim::math::{atan2_d, cos_d, sin_d};
    let (cp, sp) = (cos_d(phi), sin_d(phi));
    let (dx, dy) = ((x - x2) / 2.0, (y - y2) / 2.0);
    let x1p = cp * dx as f64 + sp * dy as f64;
    let y1p = -sp * dx as f64 + cp * dy as f64;
    let (rx, ry) = (rx.abs(), ry.abs());
    let lam = (x1p * x1p) / (rx * rx) as f64 + (y1p * y1p) / (ry * ry) as f64;
    // (* rx rx ...): the radii's square in single-float while they are singles, in double once scaled
    let (rx, ry, sq_rx, sq_ry, rxry2): (f64, f64, f64, f64, f64) = if lam > 1.0 {
        let (rx, ry) = (rx as f64 * lam.sqrt(), ry as f64 * lam.sqrt());
        (rx, ry, rx * rx, ry * ry, rx * rx * ry * ry)
    } else {
        (rx as f64, ry as f64, (rx * rx) as f64, (ry * ry) as f64, (rx * rx * ry * ry) as f64)
    };
    let num = rxry2 - sq_rx * y1p * y1p - sq_ry * x1p * x1p;
    let den = sq_rx * y1p * y1p + sq_ry * x1p * x1p;
    let r = num / den;
    let co = (if large == sweep { -1.0 } else { 1.0 }) * if r > 0.0 { r.sqrt() } else { 0.0 };
    let cxp = co * ((rx * y1p) / ry);
    let cyp = co * -((ry * x1p) / rx);
    let ccx = (cp * cxp - sp * cyp) + ((x + x2) / 2.0) as f64;
    let ccy = sp * cxp + cp * cyp + ((y + y2) / 2.0) as f64;
    let a1 = atan2_d((y1p - cyp) / ry, (x1p - cxp) / rx);
    let mut da = atan2_d((-y1p - cyp) / ry, (-x1p - cxp) / rx) - a1;
    if sweep && da < 0.0 {
        da += 2.0 * std::f64::consts::PI;
    }
    if !sweep && da > 0.0 {
        da -= 2.0 * std::f64::consts::PI;
    }
    for i in 1..=segs {
        let a = a1 + da * (i as f32 / segs as f32) as f64;
        out.push((ccx + cp * rx * cos_d(a) + -(sp * ry * sin_d(a)), ccy + sp * rx * cos_d(a) + cp * ry * sin_d(a)));
    }
}
