//! port: duel/lisp/lhud-menu.lisp's shared devices, which every screen draws: the key cap (LM-KEY-CAP), the shape glyphs no face carries
//! (LM-SHAPE-GLYPH), the brush behind a focused row (LM-BRUSH), the red seal (LM-SEAL), the torn paper (LM-TORN) and the option slab
//! (LM-SLAB). Split from menu.rs (the frame, the systems, the rails) by job.
use super::battle::Hud;
use super::menu::{lm_text, shape_char_p};
use super::model::{ffl, F_KANJI};
use super::shapes::{Ell, Xf};
use super::text::Align;
use crate::draw::frame::FrameOut;
use duel_sim::math::f_max;

impl<'d> Hud<'d> {
    /// port: LM-KEY-CAP — menu.css .key at X / TOP: min 22 wide, 22 tall, the label 10px mono paper (a shape label drawn as shapes);
    /// its width.
    pub(crate) fn key_cap(&mut self, out: &mut FrameOut, s: &str, face: i32, x: f32, y: f32) -> f32 {
        let dpr = self.lay.dpr();
        let fz = self.css(10.0);
        let tw = self.p.text_w(s, face, fz, 0.0);
        let shape = shape_char_p(s);
        let nch = s.chars().count();
        let w = f_max(self.css(22.0), (if shape { nch as f32 * self.css(10.0) } else { tw }) + self.css(12.0));
        let (h, r) = (self.css(22.0), self.css(3.0));
        let (cl, cb, paper) = (self.md.c.cap_line, self.md.c.cap_bg, self.c.paper);
        self.p.rbox(out, x + 0.5 * w, y + 0.5 * h, 0.5 * w, 0.5 * h, r, 1.0, 0.0, cl);
        self.p.rbox(out, x + 0.5 * w, y + 0.5 * (h - dpr), 0.5 * w - dpr, 0.5 * (h - dpr) - dpr, f_max(0.0, r - dpr), 1.0, 0.0, cb);
        if shape {
            for (i, c) in s.chars().enumerate() {
                let cx = x + 0.5 * w + (i as f32 - 0.5 * (nch as f32 - 1.0)) * self.css(10.0);
                self.shape_glyph(out, c, cx, y + 0.5 * (h - dpr), self.css(10.0), paper);
            }
        } else {
            lm_text(&mut self.p, out, s, face, paper, ffl(x + 0.5 * w), ffl(y + 0.5 * (h - dpr) + 0.36 * fz), fz, 0.0, 0.5, Align::Center);
        }
        w
    }

    /// port: LM-SHAPE-GLYPH — C (⇧ ␣ ▶ ◀ ✚ ↺) as strokes / a polygon centred at CX CY, its em E.
    pub(crate) fn shape_glyph(&mut self, out: &mut FrameOut, c: char, cx: f32, cy: f32, e: f32, col: [f32; 4]) {
        let h = 0.5 * e;
        let lw = f_max(self.lay.dpr(), 0.11 * e);
        let p = &mut self.p;
        match c {
            '⇧' => {
                let q = [cx, cy - h, cx + h, cy, cx + 0.25 * e, cy, cx + 0.25 * e, cy + h, cx - 0.25 * e, cy + h, cx - 0.25 * e, cy, cx - h, cy, cx - 0.0, cy - h];
                p.stroke(out, &q, lw, col, 1.0, true);
            }
            '␣' => {
                let q = [cx - h, cy - 0.15 * e, cx - h, cy + 0.2 * e, cx + h, cy + 0.2 * e, cx + h, cy - 0.15 * e];
                p.stroke(out, &q, lw, col, 1.0, false);
            }
            '▶' | '◀' => {
                let d = if c == '▶' { 1.0 } else { -1.0 };
                let q = [cx - d * 0.32 * e, cy - 0.4 * e, cx + d * 0.4 * e, cy, cx - d * 0.32 * e, cy + 0.4 * e];
                p.clip(-1e6, -1e6, 1e6, 1e6, 0.0, 1.0, 0);
                p.poly(out, &q, col, col);
            }
            '✚' => {
                p.stroke(out, &[cx - h, cy, cx + h, cy], 1.6 * lw, col, 1.0, false);
                p.stroke(out, &[cx, cy - h, cx, cy + h], 1.6 * lw, col, 1.0, false);
            }
            '↺' => {
                p.ellipse(out, cx, cy, 0.38 * e, 0.38 * e, col, Ell { thick: lw, frac: 0.8, ..Ell::default() });
                let q = [cx - 0.05 * e, cy - 0.62 * e, cx + 0.18 * e, cy - 0.38 * e, cx - 0.05 * e, cy - 0.14 * e];
                p.clip(-1e6, -1e6, 1e6, 1e6, 0.0, 1.0, 0);
                p.poly(out, &q, col, col);
            }
            _ => {}
        }
    }

    /// port: LM-BRUSH — the brush behind a focused row: the box B (x0 y0 x1 y1), scaleX K from the left (FLIP: from the right,
    /// mirrored).
    pub(crate) fn brush(&mut self, out: &mut FrameOut, b: [f32; 4], k: f32, flip: bool) {
        if k <= 0.002 {
            return;
        }
        let [x0, y0, x1, y1] = b;
        let (sx, sy) = ((x1 - x0) / 600.0, (y1 - y0) / 60.0);
        let (paper, paper0, s1, s2) = (self.c.paper, self.md.c.paper0, self.md.c.streak1, self.md.c.streak2);
        let p = &mut self.p;
        p.push();
        p.transform(if flip { x1 } else { x0 }, 0.0, Xf { sx: k, ..Xf::default() });
        let md = &self.md;
        let pts = &mut self.mn.pts;
        for (src, c0, c1, tail) in [(&md.brush, paper, paper0, true), (&md.streak1, s1, s1, false), (&md.streak2, s2, s2, false)] {
            let n = src.len() / 2;
            for i in 0..n {
                let ux = src[2 * i];
                pts[2 * i] = if flip { x1 - sx * ux } else { x0 + sx * ux };
                pts[2 * i + 1] = y0 + sy * src[2 * i + 1];
            }
            if tail {
                // (the gradient is per vertex: the solid part and the tail are cut apart at 86 %, the split not antialiased)
                let xs = if flip { x1 - sx * 516.0 } else { x0 + sx * 516.0 };
                let xe = if flip { x1 - sx * 600.0 } else { x0 + sx * 600.0 };
                if flip { p.clip(xs, -1e6, 1e6, 1e6, 0.0, 1.0, 0) } else { p.clip(-1e6, -1e6, xs, 1e6, 0.0, 1.0, 0) }
                p.poly(out, &pts[..2 * n], c0, c0);
                if flip { p.clip(-1e6, -1e6, xs, 1e6, 0.0, 1.0, 0) } else { p.clip(xs, -1e6, 1e6, 1e6, 0.0, 1.0, 0) }
                p.grad(xs, 0.0, xe, 0.0);
                p.poly(out, &pts[..2 * n], c0, c1);
            } else {
                p.clip(-1e6, -1e6, 1e6, 1e6, 0.0, 1.0, 0);
                p.poly(out, &pts[..2 * n], c0, c1);
            }
        }
        p.pop();
    }

    /// port: LM-SEAL — a blood square at CX CY, SIZE, the kanji S (Mincho, FZ px) paper; scaled SC and turned ROT degrees.
    #[allow(clippy::too_many_arguments)]
    pub(crate) fn lm_seal(&mut self, out: &mut FrameOut, s: &str, cx: f32, cy: f32, size: f32, fz: f32, sc: f32, rot: f32) {
        if sc <= 0.002 {
            return;
        }
        let (hs, dpr) = (0.5 * size, self.lay.dpr());
        let (r3, r2) = (self.css(3.0), self.css(2.0));
        let (blood, hi, paper) = (self.c.blood, self.md.c.seal_hi, self.c.paper);
        let p = &mut self.p;
        p.push();
        p.transform(cx, cy, Xf { sx: sc, sy: sc, rot: 0.017453 * rot, ..Xf::default() });
        p.rbox(out, cx, cy, hs, hs, r3, 1.0, 0.0, blood);
        p.rbox(out, cx, cy, hs - dpr, hs - dpr, r2, 1.0, 2.0 * dpr, hi);
        lm_text(p, out, s, F_KANJI, paper, ffl(cx), cy + 0.36 * fz, fz, 0.0, 0.5, Align::Center);
        p.pop();
    }

    /// port: LM-TORN — torn paper: the box B as a polygon whose edges are jittered by a fixed hash (±J device px), filled COL, then
    /// DOTS (a 5 px halftone).
    pub(crate) fn torn(&mut self, out: &mut FrameOut, b: [f32; 4], j: f32, col: [f32; 4], dots: bool, seed: i64) {
        let [x0, y0, x1, y1] = b;
        let hash = |a: i64, b: i64| ((a * 131 + b * 977 + 7) * 1103).rem_euclid(1021) as f32 / 1020.0;
        let side = 8;
        let pts = &mut self.mn.pts;
        let mut n = 0;
        let mut pt = |x: f32, y: f32| {
            (pts[2 * n], pts[2 * n + 1]) = (x, y);
            n += 1;
        };
        for i in 0..side {
            let u = i as f32 / side as f32;
            pt(x0 + u * (x1 - x0), y0 + j * (2.0 * hash(seed, i) - 1.0));
        }
        for i in 0..side {
            let u = i as f32 / side as f32;
            pt(x1 + j * (2.0 * hash(seed, 20 + i) - 1.0), y0 + u * (y1 - y0));
        }
        for i in 0..side {
            let u = i as f32 / side as f32;
            pt(x1 - u * (x1 - x0), y1 + j * (2.0 * hash(seed, 40 + i) - 1.0));
        }
        for i in 0..side {
            let u = i as f32 / side as f32;
            pt(x0 + j * (2.0 * hash(seed, 60 + i) - 1.0), y1 - u * (y1 - y0));
        }
        let (dp, dr, dot) = (self.css(5.0), self.css(0.9), self.md.c.paper_dot);
        let p = &mut self.p;
        p.clip(-1e6, -1e6, 1e6, 1e6, 0.0, 1.0, 0);
        p.centre(0.5 * (x0 + x1), 0.5 * (y0 + y1));
        p.poly(out, &self.mn.pts[..2 * n], col, col);
        if dots {
            p.clip(-1e6, -1e6, 1e6, 1e6, 0.0, 1.0, 0);
            p.centre(0.5 * (x0 + x1), 0.5 * (y0 + y1));
            p.dots(dp, dr);
            p.poly(out, &self.mn.pts[..2 * n], dot, dot);
            p.pattern_off();
        }
    }

    /// port: LM-SLAB — the skewed paper slab behind a current option: the box B inset 2px -4px, skewX(-14deg), scaleX K, COL.
    pub(crate) fn slab(&mut self, out: &mut FrameOut, b: [f32; 4], k: f32, col: [f32; 4]) {
        if k <= 0.002 {
            return;
        }
        let x0 = b[0] - self.css(4.0);
        let y0 = b[1] + self.css(2.0);
        let x1 = b[2] + self.css(4.0);
        let y1 = b[3] - self.css(2.0);
        let sk = 0.2493 * 0.5 * (y1 - y0);
        let xr = x0 + k * (x1 - x0);
        let q = [x0 + sk, y0, xr + sk, y0, xr - sk, y1, x0 - sk, y1];
        self.p.clip(-1e6, -1e6, 1e6, 1e6, 0.0, 1.0, 0);
        self.p.poly(out, &q, col, col);
    }
}
