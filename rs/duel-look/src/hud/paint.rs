//! port: engine/lisp/paint.lisp — the paint stream (`*hud-batch*` = `FrameOut.hb`, `*hud-back*` = `FrameOut.hk`): its vertex
//! (16 floats: position xy, uv, colour (sRGB, straight alpha), p, q; framebuffer px, origin top-left, y down), the text pen, the
//! baked SDF atlas's glyph table (metrics.bin), the glyph quad and the single-line runs (plain and integer). The Lisp's f32vec
//! lanes (`*paint-box*`, `*paint-ell*`, ...) existed to keep floats unboxed; here the floats are arguments. The drawing state (the
//! transform, scissor, pattern, stack: paint-shapes.lisp) is in `Paint` too; the shapes are `shapes.rs`, the text layout `text.rs`.
use super::layout::Kinsoku;
use crate::draw::frame::{stream_room, FrameOut};
use duel_data::tuning::knob;
use duel_sim::math::{f_max, f_min};

/// paint.lisp `(make-stream-buffer 16 32768)` and paint-shapes.lisp `(make-stream-buffer 16 8192)`: STREAM-ROOM-P's caps (floats).
pub const HB_FLOATS: usize = 16 * 32768;
pub const HK_FLOATS: usize = 16 * 8192;
/// The vertex's floats.
pub const HV_STRIDE: usize = 16;
/// port: paint.lisp +BIG-PX+ — glyphs drawn larger than this (px per em) use the display tier when it has them.
pub const BIG_PX: f32 = 40.0;
/// port: paint-shapes.lisp +PAINT-MAX-PTS+, +PAINT-DEPTH+, +PAINT-FRAME+, +RADIAL-SEGS+.
pub const MAX_PTS: usize = 72;
pub const DEPTH: usize = 8;
pub const FRAME: usize = 17;
pub const RADIAL_SEGS: usize = 32;

/// port: paint.lisp RGBA — #xRRGGBB and alpha -> (r g b a), sRGB 0..1.
pub fn rgba(rgb: u32, a: f32) -> [f32; 4] {
    [((rgb >> 16) & 0xff) as f32 / 255.0, ((rgb >> 8) & 0xff) as f32 / 255.0, (rgb & 0xff) as f32 / 255.0, a]
}

/// port: paint.lisp `*paint-pen*` (PAINT-PEN!): x, the baseline y, size (px per em), letter spacing (em), the SDF edge (0.5 = the
/// baked weight), the softness, the skew (x per px of height), `width` (what a measure found: [7]), the outline band ([8]).
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Pen {
    pub x: f32,
    pub y: f32,
    pub size: f32,
    pub spacing: f32,
    pub edge: f32,
    pub soft: f32,
    pub skew: f32,
    pub width: f32,
    pub outline: f32,
}

impl Pen {
    pub fn spacing(&mut self, v: f32) -> &mut Pen {
        self.spacing = v;
        self
    }
    pub fn edge(&mut self, v: f32) -> &mut Pen {
        self.edge = v;
        self
    }
    pub fn soft(&mut self, v: f32) -> &mut Pen {
        self.soft = v;
        self
    }
    pub fn skew(&mut self, v: f32) -> &mut Pen {
        self.skew = v;
        self
    }
    pub fn outline(&mut self, v: f32) -> &mut Pen {
        self.outline = v;
        self
    }
}

/// The baked atlas's glyph table (paint.lisp `*glyph-keys*`, `*glyph-f*`, `*face-m*`, `*glyph-dscale*`; text.lisp `*tab-adv*`).
#[derive(Clone, Debug, Default)]
pub struct Font {
    /// Sorted (tier * 4 + face) * 65536 + code of every baked glyph.
    pub keys: Vec<i64>,
    /// Per glyph 9 floats: atlas u0 v0 u1 v1, cell left, cell top (above the baseline), w, h, advance (em).
    pub gf: Vec<f32>,
    /// Per face: ascent, descent (em).
    pub face_m: [f32; 8],
    /// Per tier (body, display): SDF units per em.
    pub dscale: [f32; 2],
    /// Per face and tier (tier * 4 + face): the widest digit's advance (em), the tabular cell (text.lisp %TAB-FILL, filled at load:
    /// the Lisp fills it on first use from the same fixed table, so the values are the same).
    pub tab_adv: [f32; 8],
    /// The atlas's width and height (texels).
    pub aw: u32,
    pub ah: u32,
}

impl Font {
    /// port: paint.lisp PAINT-FONT-INIT — metrics.bin (tools/sdf-bake.py's format: little-endian u16 words) into the glyph table.
    pub fn new(bytes: &[u8]) -> Font {
        let u16 = |i: usize| bytes[2 * i] as i64 | (bytes[2 * i + 1] as i64) << 8;
        let s16 = |v: i64| if v >= 32768 { v - 65536 } else { v };
        let (n, aw, ah, ems, nf) = (u16(2) as usize, u16(3), u16(4), [u16(5), u16(6)], u16(8) as usize);
        let g0 = 16 + 4 * nf;
        let mut f = Font { aw: aw as u32, ah: ah as u32, ..Font::default() };
        for i in 0..nf.min(4) {
            f.face_m[2 * i] = s16(u16(16 + 4 * i)) as f32 / 1000.0;
            f.face_m[2 * i + 1] = s16(u16(17 + 4 * i)) as f32 / 1000.0;
        }
        for i in 0..n {
            let w = g0 + 9 * i;
            let (code, ft) = (u16(w), u16(w + 1));
            let em = ems[(ft / 4) as usize] as f32;
            let (x, y, gw, gh) = (u16(w + 2), u16(w + 3), u16(w + 4), u16(w + 5));
            f.keys.push(ft * 65536 + code);
            f.gf.extend_from_slice(&[
                x as f32 / aw as f32,
                y as f32 / ah as f32,
                (x + gw) as f32 / aw as f32,
                (y + gh) as f32 / ah as f32,
                s16(u16(w + 6)) as f32 / em,
                s16(u16(w + 7)) as f32 / em,
                gw as f32 / em,
                gh as f32 / em,
                s16(u16(w + 8)) as f32 / (64.0 * em),
            ]);
        }
        assert!(f.keys.windows(2).all(|k| k[0] < k[1]), "metrics.bin: glyph keys sorted and unique (GLYPH-FIND's binary search)");
        let spread = u16(7).max(1);
        f.dscale = [ems[0] as f32 / (2 * spread) as f32, ems[1] as f32 / (2 * spread) as f32];
        for big in [false, true] {
            for face in 0..4 {
                let mut w = 0.0f32;
                for d in 0..10 {
                    let gi = f.find(face, 48 + d, big);
                    if gi >= 0 && f.gf[8 + 9 * gi as usize] > w {
                        w = f.gf[8 + 9 * gi as usize];
                    }
                }
                f.tab_adv[face as usize + if big { 4 } else { 0 }] = w;
            }
        }
        f
    }

    /// port: paint.lisp GLYPH-FIND — the glyph of CODE in FACE (0 display, 1 mono, 2 kanji, 3 sans): the display tier first when BIG
    /// (the display face's display tier is upper case: a-z draw as A-Z there), else the body tier; a missing glyph comes from the
    /// sans, then the Mincho, then the sans's □; -1 when none.
    pub fn find(&self, face: i32, code: u32, big: bool) -> i32 {
        let look = |key: i64| self.keys.binary_search(&key).map_or(-1, |i| i as i32);
        let (face, code) = (face as i64, code as i64);
        let mut g = -1;
        if big {
            g = look((4 + face) * 65536 + if face == 0 && (97..=122).contains(&code) { code - 32 } else { code });
        }
        for key in [face * 65536 + code, 3 * 65536 + code, 2 * 65536 + code, 3 * 65536 + 0x25A1] {
            if g < 0 {
                g = look(key);
            }
        }
        g
    }

    /// paint.lisp FACE-ASCENT / FACE-DESCENT.
    pub fn ascent(&self, face: i32) -> f32 {
        self.face_m[2 * face as usize]
    }
    pub fn descent(&self, face: i32) -> f32 {
        self.face_m[2 * face as usize + 1]
    }

    /// port: paint.lisp GLYPH-EDGE — the SDF edge of glyph GI: EDGE moved out by GROW em in its tier's units.
    pub(crate) fn glyph_edge(&self, edge: f32, grow: f32, gi: usize) -> f32 {
        edge - grow * self.dscale[if self.keys[gi] >= 0x40000 { 1 } else { 0 }]
    }
}

/// The drawing state of the paint stream: paint.lisp's pen and font, paint-shapes.lisp's transform / opacity / scissor / pattern
/// / stack and the polygon scratch, text.lisp's line-break scratch, the UI clock. Every buffer is sized once; nothing grows in
/// steady state (the line-break scratch grows only past the longest paragraph seen).
pub struct Paint {
    /// `*paint-xf*`: a b c d e f (X = a x + c y + e, Y = b x + d y + f), [6] the opacity.
    pub xf: [f32; 7],
    /// `*paint-clip*`: PAINT-POLY's cut rectangle x0 y0 x1 y1.
    pub clip: [f32; 4],
    pub pen: Pen,
    /// `*paint-sc*`: the scissor x0 y0 x1 y1 in the emitters' local coordinates.
    pub sc: [f32; 4],
    /// `*paint-pat*`: [0] the dot radius / line width, [1] 0 none, > 0 the dot pitch, < 0 minus the stripe pitch, [2] [3] the stripes'
    /// origin, [4] [5] their axis.
    pub pat: [f32; 6],
    /// `*paint-opt*`: [0..3] the gradient axis, [4] the cut's AA mask, [5] 1 = fan from [6] [7].
    pub opt: [f32; 8],
    /// WITH-PAINT-BACK: the emitters draw into `hk` (the back layer) instead of `hb`; set only inside `with_back`.
    back: bool,
    /// `pf_density()`: the device pixel ratio (the small-text weight is in device px). The caller sets it each frame.
    pub density: f32,
    /// paint.lisp `*ui-clock*`: seconds of real frame time (PAINT-CLOCK-ADVANCE).
    pub ui_clock: f32,
    pub font: Font,
    pub kinsoku: Kinsoku,
    /// `*text-small-css*`, `*text-small-bold*`, `*text-small-soft*` (tuning.json).
    pub small: [f32; 3],
    pub(crate) stack: [f32; DEPTH * FRAME],
    pub(crate) sp: usize,
    pub(crate) sa: [f32; 2 * MAX_PTS],
    pub(crate) sb: [f32; 2 * MAX_PTS],
    pub(crate) fa: [f32; MAX_PTS],
    pub(crate) fb: [f32; MAX_PTS],
    pub(crate) nv: [f32; 2 * MAX_PTS],
    pub(crate) mv: [f32; 2 * MAX_PTS],
    pub(crate) cs: [f32; 2 * (RADIAL_SEGS + 1)],
    pub(crate) codes: Vec<u32>,
    pub(crate) adv: Vec<f32>,
    pub(crate) br: Vec<u32>,
    pub(crate) ws: Vec<f32>,
}

/// The digits' one-character strings (paint.lisp `*digit-strs*`).
pub(crate) const DIGITS: [&str; 10] = ["0", "1", "2", "3", "4", "5", "6", "7", "8", "9"];

impl Paint {
    /// The state at load: paint.lisp's defvars, PAINT-FONT-INIT on duel-data's metrics.bin, paint-shapes.lisp `*paint-cs*` and
    /// PAINT-SHAPES-INIT's PAINT-RESET. (The pipelines of PAINT-INIT / PAINT-SHAPES-INIT are the renderer's.)
    pub fn new(d: &duel_data::Data) -> Paint {
        let k = |name: &str| knob::<f32>(&d.tuning, name).unwrap_or_else(|e| panic!("{e}"));
        let mut cs = [0.0f32; 2 * (RADIAL_SEGS + 1)];
        for j in 0..=RADIAL_SEGS {
            let a = (2.0 * std::f64::consts::PI * j as f64) / RADIAL_SEGS as f64; // ((* 2 pi j) / 32): a double
            (cs[2 * j], cs[2 * j + 1]) = (duel_sim::math::cos_d(a) as f32, duel_sim::math::sin_d(a) as f32);
        }
        let mut p = Paint {
            xf: [0.0; 7],
            clip: [0.0; 4],
            pen: Pen::default(),
            sc: [0.0; 4],
            pat: [0.0; 6],
            opt: [0.0; 8],
            back: false,
            density: 1.0,
            ui_clock: 0.0,
            font: Font::new(duel_data::HUD_METRICS),
            kinsoku: Kinsoku::new(d),
            small: [k("*TEXT-SMALL-CSS*"), k("*TEXT-SMALL-BOLD*"), k("*TEXT-SMALL-SOFT*")],
            stack: [0.0; DEPTH * FRAME],
            sp: 0,
            sa: [0.0; 2 * MAX_PTS],
            sb: [0.0; 2 * MAX_PTS],
            fa: [0.0; MAX_PTS],
            fb: [0.0; MAX_PTS],
            nv: [0.0; 2 * MAX_PTS],
            mv: [0.0; 2 * MAX_PTS],
            cs,
            codes: Vec::with_capacity(1024),
            adv: Vec::with_capacity(1024),
            br: Vec::with_capacity(256),
            ws: Vec::with_capacity(128),
        };
        p.reset();
        p
    }

    /// port: paint-shapes.lisp WITH-PAINT-BACK — F's emitters draw into `hk` (the back layer); the stream is put back after,
    /// whatever F did (a scope, as the Lisp's, so a forgotten reset cannot send the rest of a frame to `hk`).
    pub fn with_back<R>(&mut self, f: impl FnOnce(&mut Paint) -> R) -> R {
        let was = self.back;
        self.back = true;
        let r = f(self);
        self.back = was;
        r
    }

    /// WITH-PAINT-BACK's flag set to ON for a caller whose scope spans its own methods (SELECT's back layer, menu_select.rs); the
    /// flag before, which the caller puts back at the scope's end.
    pub(crate) fn set_back(&mut self, on: bool) -> bool {
        std::mem::replace(&mut self.back, on)
    }

    /// port: paint.lisp PAINT-CLOCK-ADVANCE — the UI clock by this frame's unclamped dt (`*input*` [11]).
    pub fn clock_advance(&mut self, dt: f32) {
        self.ui_clock += dt;
    }

    /// port: paint.lisp PAINT-PEN! — the pen at (X Y) (Y the baseline), SIZE px per em; spacing 0, edge 0.5, soft 1, skew 0, outline
    /// 0 (set others on the result). The measured width stays.
    pub fn pen(&mut self, x: f32, y: f32, size: f32) -> &mut Pen {
        let w = self.pen.width;
        self.pen = Pen { x, y, size, spacing: 0.0, edge: 0.5, soft: 1.0, skew: 0.0, width: w, outline: 0.0 };
        &mut self.pen
    }

    /// port: paint.lisp WITH-HUD-VERTS' reservation — the current stream (`hb`, or `hk` under WITH-PAINT-BACK) when NV vertices fit
    /// (STREAM-ROOM-P), else nothing (the shape is skipped; no count).
    pub(crate) fn verts<'a>(&self, out: &'a mut FrameOut, nv: usize) -> Option<&'a mut Vec<f32>> {
        let (s, cap) = if self.back { (&mut out.hk, HK_FLOATS) } else { (&mut out.hb, HB_FLOATS) };
        stream_room(s.len(), nv, HV_STRIDE, cap).then_some(s)
    }

    /// port: paint.lisp WITH-SMALL-TEXT — (grow, soft) for text of SIZE device px per em: GROW em added per side of a stroke, SOFT
    /// = SOFT0 times the small-text ramp.
    pub(crate) fn small_text(&self, size: f32, soft0: f32) -> (f32, f32) {
        let [css, bold, ssoft] = self.small;
        let small = f_min(f_max(((css + 4.0) - size / self.density) / 4.0, 0.0), 1.0);
        let grow = if size > 0.0 { (small * bold) / size } else { 0.0 };
        (grow, soft0 * (1.0 + small * (ssoft - 1.0)))
    }

    /// port: paint.lisp %GLYPH-QUAD — one glyph cell in mode 1: the local rectangle X0 Y0 X1 Y1 cut to the scissor, its atlas uv
    /// (u0 v0 u1 v1) following the cut. SIDE false: u along x, v along y, the top edge shifted right by K0 and the bottom by K1 (the
    /// oblique); SIDE true: turned 90 degrees clockwise. The pen's outline band to p.w, the dots pattern to q.x / q.w.
    /// ponytail: with a skew the cut is made on the upright cell, as the Lisp.
    #[allow(clippy::too_many_arguments)]
    pub(crate) fn glyph_quad(&self, out: &mut FrameOut, x0: f32, y0: f32, x1: f32, y1: f32, uv: [f32; 4], k0: f32, k1: f32, side: bool, col: [f32; 4], edge: f32, soft: f32) {
        let s = &self.sc;
        let (cx0, cy0, cx1, cy1) = (f_max(x0, s[0]), f_max(y0, s[1]), f_min(x1, s[2]), f_min(y1, s[3]));
        if !(cx0 < cx1 && cy0 < cy1) {
            return;
        }
        let ix = 1.0 / f_max(x1 - x0, 1e-6);
        let iy = 1.0 / f_max(y1 - y0, 1e-6);
        let (fx0, fx1, fy0, fy1) = ((cx0 - x0) * ix, (cx1 - x0) * ix, (cy0 - y0) * iy, (cy1 - y0) * iy);
        let [u0, v0, u1, v1] = uv;
        let ka = k0 + fy0 * (k1 - k0);
        let kb = k0 + fy1 * (k1 - k0);
        let (p, q) = ([1.0, edge, soft, self.pen.outline], [self.pat[0], 0.0, 0.0, f_max(self.pat[1], 0.0)]);
        let m = &self.xf;
        let Some(v) = self.verts(out, 6) else { return };
        let mut gv = |x: f32, y: f32, u: f32, vv: f32| hvtx(v, m, x, y, u, vv, col, p, q);
        if side {
            let (ua, ub) = (u0 + fy0 * (u1 - u0), u0 + fy1 * (u1 - u0));
            let (va, vb) = (v1 + fx0 * (v0 - v1), v1 + fx1 * (v0 - v1));
            gv(cx0, cy0, ua, va);
            gv(cx1, cy0, ua, vb);
            gv(cx1, cy1, ub, vb);
            gv(cx0, cy0, ua, va);
            gv(cx1, cy1, ub, vb);
            gv(cx0, cy1, ub, va);
        } else {
            let (ua, ub) = (u0 + fx0 * (u1 - u0), u0 + fx1 * (u1 - u0));
            let (va, vb) = (v0 + fy0 * (v1 - v0), v0 + fy1 * (v1 - v0));
            gv(cx0 + ka, cy0, ua, va);
            gv(cx1 + ka, cy0, ub, va);
            gv(cx1 + kb, cy1, ub, vb);
            gv(cx0 + ka, cy0, ua, va);
            gv(cx1 + kb, cy1, ub, vb);
            gv(cx0 + kb, cy1, ua, vb);
        }
    }

    /// port: paint.lisp %PAINT-RUN — characters START .. END (None: to the end) of S in FACE at the pen; OUT None (DRAW nil) only
    /// measures (into pen.width), Some draws and advances pen.x.
    pub(crate) fn run(&mut self, mut out: Option<&mut FrameOut>, s: &str, face: i32, col: [f32; 4], start: usize, end: Option<usize>) {
        let draw = out.is_some();
        let Pen { mut x, y, size, edge, soft: soft0, skew, .. } = self.pen;
        let ls = size * self.pen.spacing;
        let (big, x0) = (size > BIG_PX, x);
        let (grow, soft) = self.small_text(size, soft0);
        for c in s.chars().skip(start).take(end.map_or(usize::MAX, |e| e.saturating_sub(start))) {
            let gi = self.font.find(face, c as u32, big);
            if gi < 0 {
                continue;
            }
            let (gi, gf) = (gi as usize, &self.font.gf);
            let o = 9 * gi;
            let edge = self.font.glyph_edge(edge, grow, gi);
            if let Some(out) = out.as_deref_mut().filter(|_| gf[o + 6] > 0.0) {
                let gx0 = x + size * gf[o + 4];
                let gy0 = y - size * gf[o + 5];
                let gx1 = gx0 + size * gf[o + 6];
                let gy1 = gy0 + size * gf[o + 7];
                let (k0, k1) = (skew * (y - gy0), skew * (y - gy1));
                let uv = [gf[o], gf[o + 1], gf[o + 2], gf[o + 3]];
                self.glyph_quad(out, gx0, gy0, gx1, gy1, uv, k0, k1, false, col, edge, soft);
            }
            x = x + size * self.font.gf[o + 8] + ls;
        }
        if draw {
            self.pen.x = x;
        } else {
            self.pen.width = x - x0;
        }
    }

    /// port: paint.lisp PAINT-TEXT — draw S in FACE at the pen (it advances).
    pub fn text(&mut self, out: &mut FrameOut, s: &str, face: i32, col: [f32; 4]) {
        self.run(Some(out), s, face, col, 0, None);
    }
    /// port: paint.lisp PAINT-MEASURE — the advance of S in FACE, into pen.width.
    pub fn measure(&mut self, s: &str, face: i32) {
        self.run(None, s, face, [0.0; 4], 0, None);
    }

    /// port: paint.lisp %PAINT-INT — the decimal digits of N (no string made).
    fn int_run(&mut self, mut out: Option<&mut FrameOut>, n: i64, face: i32, col: [f32; 4]) {
        let (x0, m, draw) = (self.pen.x, n.abs(), out.is_some());
        let (mut div, mut w) = (1i64, 0.0f32);
        while m >= div * 10 {
            div *= 10;
        }
        while div >= 1 {
            let s = DIGITS[((m / div) % 10) as usize];
            self.run(out.as_deref_mut(), s, face, col, 0, None);
            if !draw {
                w += self.pen.width;
            }
            div /= 10;
        }
        if !draw {
            (self.pen.width, self.pen.x) = (w, x0);
        }
    }
    /// port: paint.lisp PAINT-INT — draw the integer N in FACE at the pen (it advances).
    pub fn int(&mut self, out: &mut FrameOut, n: i64, face: i32, col: [f32; 4]) {
        self.int_run(Some(out), n, face, col);
    }
    /// port: paint.lisp PAINT-MEASURE-INT — the advance of N, into pen.width.
    pub fn measure_int(&mut self, n: i64, face: i32) {
        self.int_run(None, n, face, [0.0; 4]);
    }
}

/// port: paint.lisp WITH-HUD-VERTS' HVTX — one vertex: X Y through the transform M, A times its opacity.
#[inline]
#[allow(clippy::too_many_arguments)]
pub(crate) fn hvtx(v: &mut Vec<f32>, m: &[f32; 7], x: f32, y: f32, u: f32, vv: f32, c: [f32; 4], p: [f32; 4], q: [f32; 4]) {
    v.extend_from_slice(&[
        m[0] * x + m[2] * y + m[4],
        m[1] * x + m[3] * y + m[5],
        u,
        vv,
        c[0],
        c[1],
        c[2],
        m[6] * c[3],
        p[0],
        p[1],
        p[2],
        p[3],
        q[0],
        q[1],
        q[2],
        q[3],
    ]);
}
