//! port: duel/lisp/lhud-menu-front.lisp — TITLE, MODE and RESULTS (menu.css #s-title, #s-mode, #s-results). Each screen: a system (its
//! rows' focus transitions, its animation starts, from the model V k and the UI clock) and a view. The rows (.row: the brush, the
//! label, the seal) are shared by MODE and RESULTS (`row`).
use super::battle::Hud;
use super::menu::{lm_dw, lm_text, ED8, EK6, EM4, ES4, WD8};
use super::menu_geom::{self as geom, narrow_p};
use super::model::{alpha, col_mix, ffl, F_DISPLAY, F_KANJI, F_MONO, F_SANS};
use super::shapes::{Ell, Xf};
use super::text::Align;
use super::tween::{EASE, EASE_OUT};
use crate::draw::frame::FrameOut;
use duel_sim::math::{f_max, f_min};

/// A row's box and its layout (LM-ROW-BOX's lane): the box, the .en size, the seal's size, the paddings, the right hand's narrow row
/// (the seal first, the brush from the right), the padding-top (device px).
#[derive(Clone, Copy)]
pub(crate) struct RowBox {
    b: [f32; 4],
    ez: f32,
    ss: f32,
    pl: f32,
    pr: f32,
    flip: bool,
    pt: f32,
}

/// Whose rows' transitions (`*lm-mode-tr*` / `*lm-res-tr*`).
#[derive(Clone, Copy, PartialEq, Eq)]
pub(crate) enum Rows {
    Mode,
    Results,
}

impl<'d> Hud<'d> {
    fn rows_tr(&mut self, r: Rows) -> &mut super::tween::Transitions {
        match r {
            Rows::Mode => &mut self.mn.mode_tr,
            Rows::Results => &mut self.mn.res_tr,
        }
    }

    /// LM-ROW-TRANS — retarget a row's three transitions to FOCUS (the brush .34s ease-out, the seal .3s ease-out after .08s on
    /// focusing, the colour .18s ease); snap when the screen just came up.
    fn row_trans(&mut self, r: Rows, base: usize, focus: bool) {
        let (now, rm, snap) = (self.p.ui_clock, self.reduced, self.entered_p());
        let f = if focus { 1.0 } else { 0.0 };
        let tr = self.rows_tr(r);
        tr.to(base, f, now, if snap { 0.0 } else { 0.34 }, EASE_OUT, 0.0, rm);
        tr.to(base + 1, f, now, if snap { 0.0 } else { 0.3 }, EASE_OUT, if focus && !snap { 0.08 } else { 0.0 }, rm);
        tr.to(base + 2, f, now, if snap { 0.0 } else { 0.18 }, EASE, 0.0, rm);
    }

    /// port: LM-ROW-BOX — a row's box at X0 / Y0 (CSS px), ROWH tall: desktop the list's width (`*lm-g*` [13]), the seal at the right;
    /// narrow: the right hand's full-width row with its seal first, or with V41 = 1 the row as wide as its content.
    fn row_box(&mut self, x0: f32, y0: f32, rowh: f32, en: &str, zh: &str) -> RowBox {
        let d = self.lay.dpr();
        let narrow = narrow_p(self.lm_cw());
        let ez = d * self.mn.g[15];
        let ss = self.css(if narrow { 28.0 } else { 34.0 });
        let pl = self.css(if narrow { 16.0 } else { 22.0 });
        let pr = self.css(if narrow { 20.0 } else { 28.0 });
        let left = self.uv(41) == 1;
        let flip = narrow && !left;
        let x = d * x0;
        let mut w = d * self.mn.g[13];
        if narrow && left {
            let c12 = self.css(12.0);
            w = pl + lm_dw(&mut self.p, en, ez, 0.01, WD8) + c12 + self.p.text_w(zh, F_SANS, c12, 0.24) + self.css(18.0) + ss + pr;
        }
        RowBox { b: [x, d * y0, x + w, d * (y0 + rowh)], ez, ss, pl, pr, flip, pt: self.css(if narrow { 9.0 } else { 12.0 }) }
    }

    /// port: LM-ROW — one .row: the hot box (KIND, I), the brush, the label EN (800 display) and ZH (500 12px sans at .7), the seal SEAL,
    /// the colour steel -> ink, from the rows' transitions at BASE.
    #[allow(clippy::too_many_arguments)]
    fn row(&mut self, out: &mut FrameOut, en: &str, zh: &str, seal: &str, r: Rows, base: usize, kind: i32, i: i64, rb: RowBox) {
        let (now, rm) = (self.p.ui_clock, self.reduced);
        let tr = self.rows_tr(r);
        let (kb, ks, kc) = (tr.value(base, now, rm), tr.value(base + 1, now, rm), tr.value(base + 2, now, rm));
        let [x0, y0, x1, y1] = rb.b;
        let zz = self.css(12.0);
        let ex = if rb.flip { x0 + rb.pl + rb.ss + self.css(18.0) } else { x0 + rb.pl };
        let ew = lm_dw(&mut self.p, en, rb.ez, 0.01, WD8);
        let cy = 0.5 * (y0 + y1);
        self.lm_hot(kind, i, x0, y0, x1, y1);
        let bb = if rb.flip {
            [x0 - self.css(10.0), y0 - self.css(4.0), x1 + self.css(14.0), y1 + self.css(2.0)]
        } else {
            [x0 - self.css(14.0), y0 - self.css(4.0), x1 + self.css(10.0), y1 + self.css(2.0)]
        };
        self.brush(out, bb, kb, rb.flip);
        let c = col_mix(self.c.steel, self.c.ink, kc);
        let c12 = self.css(12.0);
        let p = &mut self.p;
        let eb = y0 + rb.pt + p.line_baseline(F_DISPLAY, rb.ez, 0.92);
        lm_text(p, out, en, F_DISPLAY, c, ffl(ex), ffl(eb), rb.ez, 0.01, ED8, Align::Start);
        let zb = y0 + rb.pt + 0.35 * zz + p.line_baseline(F_SANS, zz, 1.3);
        lm_text(p, out, zh, F_SANS, alpha(c, 0.7 * c[3]), ffl(ex + ew + c12), ffl(zb), zz, 0.24, 0.5, Align::Start);
        let sx = if rb.flip { x0 + rb.pl + 0.5 * rb.ss } else { (x1 - rb.pr) - 0.5 * rb.ss };
        self.lm_seal(out, seal, sx, cy, rb.ss, rb.ss * 0.5, ks, -14.0 + 8.0 * ks);
    }

    // ---------------------------------------------------------------- TITLE

    /// port: LM-PRESS-FRAME — menu.css .press at X / Y: the 8 px blood dot pulsing, S 800 22px display .3em paper, the skewed frame;
    /// its width.
    pub(crate) fn press_frame(&mut self, out: &mut FrameOut, s: &str, x: f32, y: f32) -> f32 {
        let fz = self.css(22.0);
        let tw = lm_dw(&mut self.p, s, fz, 0.3, WD8);
        let w = self.css(20.0) + self.css(8.0) + self.css(14.0) + tw + self.css(26.0);
        let h = self.css(54.0);
        let sk = 0.2126 * 0.5 * h;
        let st = self.mn.t[1];
        let (op, sc) = (self.twv(&self.md.pulse, st, 0), self.twv(&self.md.pulse, st, 1));
        let (c24, c4, c42, c16) = (self.css(24.0), self.css(4.0), self.css(42.0), self.css(16.0));
        let (pl, blood, paper, dpr) = (self.md.c.press_line, self.c.blood, self.c.paper, self.lay.dpr());
        let p = &mut self.p;
        p.stroke(out, &[x + sk, y, x + w + sk, y, (x + w) - sk, y + h, x - sk, y + h, x + sk, y], dpr, pl, 1.0, false);
        p.ellipse(out, x + c24, y + 0.5 * h, sc * c4, sc * c4, alpha(blood, op), Ell::default());
        let base = y + c16 + p.line_baseline(F_DISPLAY, fz, 1.0);
        lm_text(p, out, s, F_DISPLAY, paper, ffl(x + c42), ffl(base), fz, 0.3, ED8, Align::Start);
        w
    }

    /// port: LM-TITLE — the wordmark (SOUL, DUEL outlined, NEXT in blood, each rising out of its clip; the blood slash), the two sub
    /// lines, PRESS (shown once V11 says ready), the halftone 魂 and the vertical line (desktop).
    pub(crate) fn title(&mut self, out: &mut FrameOut) {
        self.begin_geom();
        let (cw, ch) = (self.lm_cw(), self.lm_ch());
        geom::title(&mut self.mn.g, cw, ch);
        let (now, st, d, narrow) = (self.p.ui_clock, self.mn.t[1], self.lay.dpr(), narrow_p(cw));
        let x0 = self.lmg(0);
        let wf = self.lmg(4);
        let top = self.lmg(5);
        let lh = 0.76 * wf;
        let colw = (self.lmg(2) - x0) - if narrow { 0.0 } else { self.lmg(6) };
        let nz = 0.26 * wf;
        let wmh = 2.0 * lh + nz + 0.3 * nz;
        let ds = self.p.font.dscale[1];
        let _ = now;
        self.p.reset();
        // 魂: slate under a 6 px steel halftone, .9 (narrow .55); then the vertical line
        {
            let (kz, kx, ky) = (self.lmg(6), self.lmg(7), self.lmg(8));
            let op = if narrow { 0.55 } else { 0.9 };
            let (dots, rad, slate, kdot) = (self.css(6.0), self.css(1.35), self.md.c.slate, self.md.c.kanji_dot);
            let p = &mut self.p;
            p.push();
            p.opacity(op);
            let b = ky + p.line_baseline(F_KANJI, kz, 0.9);
            lm_text(p, out, "魂", F_KANJI, slate, kx, b, kz, 0.0, 0.5, Align::Start);
            p.dots(dots, rad);
            lm_text(p, out, "魂", F_KANJI, kdot, kx, b, kz, 0.0, 0.5, Align::Start);
            p.pop();
            if self.mn.g[9] >= 0.0 {
                let (vx, vy, vz, stone, vert) = (ffl(self.lmg(9)), self.lmg(10), self.css(13.0), self.c.stone, self.md.title_vert);
                self.p.pen(vx, vy, vz).spacing(0.6).edge(EK6);
                self.p.vertical(out, vert, F_KANJI, stone);
            }
        }
        // the wordmark's lines: rise from their clip (delay 0 / .12 / .24 s), DUEL outlined, NEXT spaced .5em
        #[allow(clippy::too_many_arguments)]
        let line = |h: &mut Self, out: &mut FrameOut, s: &str, ty: f32, hh: f32, fz: f32, x: f32, delay: f32, col: [f32; 4], edge: f32, outline: f32, spacing: f32| {
            let pr = h.twv(&h.md.rise, st + delay, 0);
            if pr > 0.001 {
                let p = &mut h.p;
                p.push();
                p.transform(0.0, 0.0, Xf { dy: 0.2 * fz * (1.0 - pr), ..Xf::default() });
                p.scissor(-1e5, ty + hh * (1.0 - pr), 1e5, ty + hh);
                let b = ty + p.line_baseline(F_DISPLAY, fz, hh / fz);
                p.pen(x, b, fz).spacing(spacing).edge(edge).outline(outline);
                p.text(out, s, F_DISPLAY, col);
                p.pop();
            }
        };
        let (paper, blood) = (self.c.paper, self.c.blood);
        line(self, out, "DUEL", top + lh, lh, wf, x0 + 0.62 * wf, 0.12, paper, 0.5 - d * (ds / wf), 2.0 * d * (ds / wf), -0.012);
        line(self, out, "NEXT", top + 2.0 * lh + 0.3 * nz, nz, nz, x0 + 2.4 * nz, 0.24, blood, 0.5, 0.0, 0.5);
        // the slash: (left -3 %, top 47 %, 175 % x .085em) of the wordmark, rotate(-5deg) scaleX(k) about its left middle
        let k = self.twv(&self.md.slash, st, 0);
        if k > 0.002 {
            let sx = x0 - 0.03 * colw;
            let sy = top + 0.47 * wmh;
            let sw = 1.75 * colw;
            let sh = 0.085 * wf;
            let fr = &self.md.slash_pts;
            let mut q = [0.0f32; 10];
            for i in 0..5 {
                (q[2 * i], q[2 * i + 1]) = (sx + sw * fr[2 * i], sy + sh * fr[2 * i + 1]);
            }
            let p = &mut self.p;
            p.push();
            p.transform(sx, sy + 0.5 * sh, Xf { rot: -0.08727, sx: k, ..Xf::default() });
            p.clip(-1e6, -1e6, 1e6, 1e6, 0.0, 1.0, 0);
            p.poly(out, &q, blood, blood);
            p.pop();
        }
        line(self, out, "SOUL", top, lh, wf, x0, 0.0, paper, 0.5, 0.0, -0.012);
        // the sub lines: 500 13px / 1.6 sans .14em steel, 22 px apart
        {
            let sz = self.css(13.0);
            let sy = ffl(self.lmg(11) + self.p.line_baseline(F_SANS, sz, 1.6));
            let (s0, s1, steel, c22) = (self.md.title_sub[0], self.md.title_sub[1], self.c.steel, self.css(22.0));
            lm_text(&mut self.p, out, s0, F_SANS, steel, ffl(x0), sy, sz, 0.14, 0.5, Align::Start);
            let x1 = ffl(x0 + self.p.text_w(s0, F_SANS, sz, 0.14) + c22);
            lm_text(&mut self.p, out, s1, F_SANS, steel, x1, sy, sz, 0.14, 0.5, Align::Start);
        }
        // PRESS: gated by V11 (opacity .35s)
        let op = self.mn.ft_tr.value(0, self.p.ui_clock, self.reduced);
        if op > 0.002 {
            self.p.push();
            self.p.opacity(op);
            let label = match self.mn.i[1] {
                2 => "TAP TO BEGIN",
                1 => "PRESS A",
                _ => "PRESS J",
            };
            let y = self.lmg(12);
            self.press_frame(out, label, x0, y);
            self.p.pop();
        }
    }

    // ---------------------------------------------------------------- MODE

    /// port: LM-MODE-UPDATE — the rows' focus (V1), the kanji's swap (a new mode, or the screen coming up).
    pub(crate) fn mode_update(&mut self) {
        if self.uv(0) != 2 {
            return;
        }
        let (now, cur) = (self.p.ui_clock, self.uv(1));
        for i in 0..7 {
            self.row_trans(Rows::Mode, 3 * i, i as i64 == cur);
        }
        if cur != self.mn.mode_i || self.entered_p() {
            (self.mn.mode_i, self.mn.mode_t) = (cur, now);
        }
    }

    /// port: LM-MODE — the vertical kanji (inkin on a swap), the torn paper card (MODE 0n / 07, the heading, the paragraph, the tags),
    /// the seven rows with the brush and the seal on the cursor.
    pub(crate) fn mode(&mut self, out: &mut FrameOut) {
        self.begin_geom();
        let d = self.lay.dpr();
        let cur = self.uv(1).clamp(0, 6) as usize;
        let md = self.md.clone();
        let m = &md.modes[cur];
        let (cw, ch) = (self.lm_cw(), self.lm_ch());
        let narrow = narrow_p(cw);
        let pz: f32 = if narrow { 13.0 } else { 15.0 };
        // the card's width first, then its paragraph's lines and the tags' rows
        geom::mode(&mut self.mn.g, cw, ch, 2, 1);
        let cwp = self.mn.g[9] - 48.0;
        self.p.pen(0.0, 0.0, d * pz);
        let lines = self.p.measure_paragraph(m.text, F_SANS, d * cwp) as i64;
        let mut tagrows = 1;
        {
            let (mut x, tz) = (0.0f32, self.css(10.0));
            for tg in &m.meta {
                let tw = self.p.text_w(tg, F_MONO, tz, 0.12) + self.css(18.0);
                if x > 0.0 && x + tw > d * cwp {
                    tagrows += 1;
                    x = 0.0;
                }
                x = x + tw + self.css(8.0);
            }
        }
        geom::mode(&mut self.mn.g, cw, ch, lines, tagrows);
        self.p.reset();
        // the kanji: vertical, letter-spacing -.04em, paper; inkin
        {
            let kz = self.lmg(4);
            let t0 = self.mn.mode_t;
            let (op, bl, dy) = (self.twv(&md.inkin, t0, 0), self.twv(&md.inkin, t0, 1), self.twv(&md.inkin, t0, 2));
            let (kx, ky, paper) = (ffl(self.lmg(5) + 0.5 * kz), self.lmg(6) + d * dy, self.c.paper);
            self.p.pen(kx, ky, kz).spacing(-0.04).soft(1.0 + 16.0 * bl);
            self.p.vertical(out, m.kanji, F_KANJI, alpha(paper, op));
        }
        // the card: torn paper, its text 22 24 24 in
        {
            let (cx, cy, cwd, chh) = (self.lmg(7), self.lmg(8), self.lmg(9), self.lmg(10));
            let tx = ffl(cx + self.css(24.0));
            let mut y = cy + self.css(22.0);
            let ez = self.css(10.0);
            let (paper, eye, ink, desc, tagl, dim) = (self.c.paper, md.c.paper_eye, self.c.ink, md.c.desc, md.c.tag_line, md.c.lm_dim);
            self.torn(out, [cx, cy, cx + cwd, cy + chh], self.css(3.0), paper, true, 4);
            let b = ffl(y + self.p.line_baseline(F_MONO, ez, 1.0));
            lm_text(&mut self.p, out, "MODE 0", F_MONO, eye, tx, b, ez, 0.2, EM4, Align::Start);
            self.p.int(out, cur as i64 + 1, F_MONO, eye);
            self.p.text(out, " / 07", F_MONO, eye);
            y += ez;
            if self.mn.g[18] > 0.5 {
                let hz = self.css(f_max(26.0, f_min(0.03 * cw, 38.0)));
                let c10 = self.css(10.0);
                let hb = ffl((y + c10) + self.p.line_baseline(F_DISPLAY, hz, 1.0));
                lm_text(&mut self.p, out, m.en, F_DISPLAY, ink, tx, hb, hz, 0.02, ED8, Align::Start);
                y = y + c10 + hz + self.css(12.0);
            }
            self.p.pen(tx, ffl(y), d * pz).edge(ES4);
            let lh = self.mn.g[17] / pz;
            self.p.paragraph(out, m.text, F_SANS, desc, d * cwp, lh, Align::Start);
            y = y + lines as f32 * (d * self.mn.g[17]) + self.css(16.0);
            let (mut x, tz, th) = (tx, self.css(10.0), self.css(24.0));
            for tg in &m.meta {
                let tw = self.p.text_w(tg, F_MONO, tz, 0.12) + self.css(18.0);
                if x > tx && (x - tx) + tw > d * cwp {
                    x = tx;
                    y = y + th + self.css(8.0);
                }
                self.p.rbox(out, x + 0.5 * tw, y + 0.5 * th, 0.5 * tw, 0.5 * th, 0.0, 1.0, d, tagl);
                let (tx2, tb) = (ffl(x + self.css(9.0)), ffl(y + 0.5 * th + 0.36 * tz));
                lm_text(&mut self.p, out, tg, F_MONO, dim, tx2, tb, tz, 0.12, EM4, Align::Start);
                x = x + tw + self.css(8.0);
            }
        }
        // the rows
        let (rowh, lx, ly) = (self.mn.g[14], self.mn.g[11], self.mn.g[12]);
        for (i, r) in md.modes.iter().enumerate().take(7) {
            self.p.reset();
            let rb = self.row_box(lx, ly + i as f32 * (rowh + 2.0), rowh, r.en, r.zh);
            self.row(out, r.en, r.zh, r.seal, Rows::Mode, 3 * i, 1, i as i64, rb);
        }
    }

    // ---------------------------------------------------------------- RESULTS

    /// port: LM-RESULTS-UPDATE — the rows' focus (V1), the menu's gate (V11, .35s); TITLE's PRESS gate rides here too.
    pub(crate) fn results_update(&mut self) {
        let (now, scr, rm) = (self.p.ui_clock, self.uv(0), self.reduced);
        let ready = if self.uv(11) == 1 { 1.0 } else { 0.0 };
        let snap = self.entered_p();
        if scr == 1 || scr == 6 {
            self.mn.ft_tr.to(if scr == 1 { 0 } else { 1 }, ready, now, if snap { 0.0 } else { 0.35 }, EASE, 0.0, rm);
        }
        if scr == 6 {
            let cur = self.uv(1);
            for i in 0..3 {
                self.row_trans(Rows::Results, 3 * i, i as i64 == cur);
            }
        }
    }

    /// port: LM-RESULTS — WINNER · Pn · K.O. (DRAW · TIME UP), the winner's name, DEFEATED + the loser, the 勝 hanko stamping in, the
    /// nine soul eggs, the four stats, the three rows (gated).
    pub(crate) fn results(&mut self, out: &mut FrameOut) {
        self.begin_geom();
        let (d, cw) = (self.lay.dpr(), self.lm_cw());
        let narrow = narrow_p(cw);
        let w = self.uv(20);
        let draw = w == 2;
        let (win, lose, o) = if w == 1 { (self.uv(4), self.uv(3), 27) } else { (self.uv(3), self.uv(4), 22) };
        let [x0, y0, x1, y1] = [self.mn.g[0], self.mn.g[1], self.mn.g[2], self.mn.g[3]];
        let colw = if narrow { x1 - x0 } else { ((x1 - x0) - 0.05 * cw) * (1.2 / 2.2) };
        let nz = f_max(70.0, f_min(0.12 * cw, 190.0));
        let en = if narrow { 32.0 } else { f_max(30.0, f_min(0.044 * cw, 54.0)) };
        let rowh = 0.92 * en + if narrow { 18.0 } else { 24.0 };
        let hgt = 11.0 + 14.0 + 0.8 * nz + 14.0 + 21.5 + 14.0 + 22.0 + 14.0 + 10.0 + 157.0 + 14.0 + 22.0 + 3.0 * rowh + 4.0;
        let top = if narrow { f_max(y0, (y1 - hgt) - 18.0) } else { y0 + f_max(0.0, 0.5 * ((y1 - y0) - hgt)) };
        let x = d * x0;
        let mut y = d * top;
        (self.mn.g[13], self.mn.g[15], self.mn.g[31]) = (colw, en, if narrow { 1.14 * hgt + 18.0 } else { hgt });
        let md = self.md.clone();
        let c = &md.c;
        let (stone, paper, blood, ink, rule) = (self.c.stone, self.c.paper, self.c.blood, self.c.ink, c.rule);
        self.p.reset();
        // who, the name, DEFEATED …
        {
            let wz = self.css(11.0);
            let s = if draw { "DRAW · TIME UP" } else if w == 1 { "WINNER · P2 · K.O." } else { "WINNER · P1 · K.O." };
            let b = ffl(y + self.p.line_baseline(F_MONO, wz, 1.0));
            lm_text(&mut self.p, out, s, F_MONO, stone, ffl(x), b, wz, 0.24, EM4, Align::Start);
            y = y + wz + self.css(14.0);
            let z = d * nz;
            let b = ffl(y + self.p.line_baseline(F_DISPLAY, z, 0.8));
            lm_text(&mut self.p, out, if draw { "DRAW" } else { md.card_name(win) }, F_DISPLAY, paper, ffl(x), b, z, -0.01, 0.5, Align::Start);
            y = y + 0.8 * z + self.css(10.0);
            let rz = self.css(13.0);
            if !draw {
                let b = ffl(y + self.p.line_baseline(F_MONO, rz, 1.5));
                lm_text(&mut self.p, out, "DEFEATED ", F_MONO, stone, ffl(x), b, rz, 0.08, EM4, Align::Start);
                self.p.text(out, md.card_name(lose), F_MONO, paper);
            }
            y = y + 1.5 * rz + self.css(20.0);
        }
        // the hanko: right 2 % (narrow 0), top 0 (narrow -14 %) of the block
        if !draw {
            let hs = self.css(f_max(96.0, f_min(0.13 * cw, 176.0)));
            let kz = self.css(f_max(62.0, f_min(0.084 * cw, 116.0)));
            let hx = (d * (x0 + colw) - if narrow { 0.0 } else { 0.02 * d * colw }) - 0.5 * hs;
            let hy = d * top + (if narrow { -0.14 * d * hgt } else { 0.0 }) + 0.5 * hs;
            let st = self.mn.t[1];
            let (sc, rot, op) = (self.twv(&md.hanko, st, 0), self.twv(&md.hanko, st, 1), self.twv(&md.hanko, st, 2));
            if op > 0.002 {
                let (c12, c6) = (self.css(12.0), self.css(6.0));
                let p = &mut self.p;
                p.push();
                p.transform(hx, hy, Xf { sx: sc, sy: sc, rot: 0.017453 * rot, ..Xf::default() });
                p.opacity(op);
                p.rbox(out, hx, hy, 0.5 * hs, 0.5 * hs, c12, 1.0, c6, blood);
                lm_text(p, out, "勝", F_KANJI, blood, ffl(hx), hy + 0.36 * kz, kz, 0.0, 0.5, Align::Center);
                p.pop();
            }
        }
        // the souls: KONPAKU 魂魄 then nine 18 x 22 eggs, 10 apart (lost: a 1.5 px ring)
        {
            let ez = self.css(10.0);
            let cy = y + self.css(11.0);
            let sx = x + self.p.text_w("KONPAKU 魂魄", F_MONO, ez, 0.2) + self.css(16.0);
            let kon = self.uv(o + 4);
            lm_text(&mut self.p, out, "KONPAKU 魂魄", F_MONO, stone, ffl(x), ffl(cy + 0.36 * ez), ez, 0.2, EM4, Align::Start);
            let (c9, c11, c28, c15, lost) = (self.css(9.0), self.css(11.0), self.css(28.0), self.css(1.5), c.soul_lost);
            for i in 0..9 {
                let ex = sx + c9 + i as f32 * c28;
                if i < kon {
                    self.p.ellipse(out, ex, cy, c9, c11, paper, Ell::default());
                } else {
                    self.p.ellipse(out, ex, cy, c9, c11, lost, Ell { thick: c15, ..Ell::default() });
                }
            }
            y = y + self.css(22.0) + self.css(14.0) + self.css(10.0);
        }
        // the stats: a 2 x 2 grid (gap 1 on #23262f, max 520), each 14 16 padded: the eyebrow, the number 800 34px tabular, its unit
        {
            let gw = d * f_min(520.0, colw);
            let cwd = 0.5 * (gw - d);
            let (chh, ez, bz, uz) = (self.css(78.0), self.css(10.0), self.css(34.0), self.css(12.0));
            self.p.rect(out, x, y, gw, 2.0 * chh + d, rule, None);
            for k in 0..4 {
                let cx = x + (k % 2) as f32 * (cwd + d);
                let cy = y + (k / 2) as f32 * (chh + d);
                let (c14, c16, c6, c4) = (self.css(14.0), self.css(16.0), self.css(6.0), self.css(4.0));
                let p = &mut self.p;
                let tx = ffl(cx + c16);
                let base = ffl(cy + c14 + ez + c6 + p.line_baseline(F_DISPLAY, bz, 1.0));
                p.rect(out, cx, cy, cwd, chh, ink, None);
                let label = ["TIME", "BEST COMBO", "KIKON 毀魂技", "PERFECT HOHO"][k];
                let lb = ffl(cy + c14 + p.line_baseline(F_MONO, ez, 1.0));
                lm_text(p, out, label, F_MONO, stone, tx, lb, ez, 0.2, EM4, Align::Start);
                p.push();
                p.transform(tx, 0.0, Xf { sx: WD8, ..Xf::default() });
                p.pen(tx, base, bz).spacing(0.02).edge(ED8);
                let v = &self.ui.v;
                match k {
                    0 => {
                        p.int_tab(out, v[21].div_euclid(60), F_DISPLAY, paper, 1);
                        p.text(out, ":", F_DISPLAY, paper);
                        p.int_tab(out, v[21].rem_euclid(60), F_DISPLAY, paper, 2);
                    }
                    1 => p.int_tab(out, 0.max(v[o + 3]), F_DISPLAY, paper, 1),
                    2 => p.int_tab(out, 0.max(v[o + 1]), F_DISPLAY, paper, 1),
                    _ => p.int_tab(out, 0.max(v[o + 2]), F_DISPLAY, paper, 1),
                }
                p.pop();
                let ux = tx + WD8 * (p.pen.x - tx) + c4;
                match k {
                    0 => lm_text(p, out, "/ 5:00", F_MONO, stone, ux, base, uz, 0.0, EM4, Align::Start),
                    1 => lm_text(p, out, "HITS", F_MONO, stone, ux, base, uz, 0.0, EM4, Align::Start),
                    _ => {}
                }
            }
            y = y + 2.0 * chh + d + self.css(14.0) + self.css(22.0);
        }
        // the rows (gated by V11)
        let op = self.mn.ft_tr.value(1, self.p.ui_clock, self.reduced);
        if op > 0.002 {
            for (i, r) in md.rmenu.iter().enumerate() {
                self.p.reset();
                self.p.opacity(op);
                let rb = self.row_box(x0, y / d + i as f32 * (rowh + 2.0), rowh, r.0, r.1);
                self.row(out, r.0, r.1, r.2, Rows::Results, 3 * i, 2, i as i64, rb);
            }
        }
    }
}
