//! port: duel/lisp/lhud-plate.lisp — the plates: the name row, the Reishi bar with its ghost, the nine soul flames, the flash-step and
//! awakening meters, the pointer seals, Kenpachi's kit strip, the phone's ink pool. The system (PLATE-UPDATE: the model's changes
//! into the plates' transitions) and the views. The row drawers take their floats as arguments (the Lisp's `*lhud-a*` lanes).
//! Your plate on the deck's line (LHUD-PLATE-LINE) is the deck's: Task 7. Yamamoto's heat strip (LHUD-HEAT): M4b Task 5.
use super::battle::{Hud, TR_SIDE};
use super::data::seal;
use super::geom::{cell_burn, deck_bottom};
use super::model::{alpha, col_mix, ffl, side_o, F_DISPLAY, F_KANJI, F_MONO, F_SANS};
use super::shapes::{Ell, Xf};
use super::tween::{tween_value, EASE, EASE_CUT, EASE_OUT};
use crate::draw::frame::FrameOut;
use duel_sim::math::{f_cos, f_max, f_min, f_sin};

/// TR: the plates' slot K of SIDE.
#[inline]
fn tr(side: usize, k: usize) -> usize {
    side * TR_SIDE + k
}

/// `*lhud-lv*`: KAIHO's L0..L9.
const LV: [&str; 10] = ["L0", "L1", "L2", "L3", "L4", "L5", "L6", "L7", "L8", "L9"];

impl<'d> Hud<'d> {
    /// port: LHUD-PLATE-UPDATE — retarget side SIDE's plate transitions from the model, at the UI clock.
    pub(crate) fn plate_update(&mut self, side: usize) {
        let (now, rm, o) = (self.now(), self.reduced, side_o(side));
        let hv = |k: usize| self.model.hv(k);
        let r = 0.001 * hv(o + 1).max(0) as f32;
        let kon = hv(o + 3).max(0);
        let low = if hv(o + 2) == 1 { 1 } else { 0 };
        let fs = 0.003 * hv(o + 6).max(0) as f32;
        let b = side * TR_SIDE;
        let n = hv(o + 9);
        let (reserve, ser, ser2) = (hv(o + 26), hv(o + 29), hv(o + 5));
        let (aw, sub, lab) = (hv(o + 7), hv(o + 22), hv(o + 8) == 1 || hv(o + 23) > 0);
        let trs = &mut self.tr;
        let (pl, pli) = (&mut self.pl, &mut self.pli);
        if r < trs.0[6 * b + 1] {
            trs.to(b, r, now, 0.55, EASE_CUT, 0.38, rm);
        } else {
            trs.to(b, r, now, 0.0, EASE_CUT, 0.0, rm);
        }
        trs.to(b + 1, r, now, 0.12, EASE_OUT, 0.0, rm);
        for i in 0..9 {
            let gone = i as i64 >= kon;
            trs.to(b + 2 + i, if gone { 0.0 } else { 1.0 }, now, 0.3, EASE, 0.15, rm);
            trs.to(b + 11 + i, if gone { 0.85 } else { 0.0 }, now, 0.3, EASE, 0.3, rm);
            if gone && pli[2 * side] >= 0 && (i as i64) < pli[2 * side] && !rm {
                pl[12 * side + i] = now;
            }
        }
        if low == 1 && pli[2 * side + 1] != 1 {
            pl[12 * side + 9] = now;
        }
        (pli[2 * side], pli[2 * side + 1]) = (kon, low);
        for i in 0..3 {
            trs.to(b + 20 + i, f_max(0.0, f_min(1.0, fs - i as f32)), now, 0.25, EASE_OUT, 0.0, rm);
        }
        let tot = fs + 0.003 * reserve.max(0) as f32;
        let prev = pli[4 + side];
        for i in 0..3 {
            trs.to(b + 30 + i, f_max(0.0, f_min(1.0, tot - i as f32)), now, 0.35, EASE_OUT, 0.0, rm);
        }
        if prev >= 0 && ser > 0 && ser != prev {
            pl[12 * side + 10] = now;
        }
        pli[4 + side] = ser;
        let prev = pli[6 + side];
        if prev >= 0 && ser2 > 0 && ser2 != prev {
            pl[12 * side + 11] = now;
        }
        pli[6 + side] = ser2;
        trs.to(b + 23, 0.001 * aw.max(0) as f32, now, 0.4, EASE_OUT, 0.0, rm);
        trs.to(b + 24, 0.001 * sub.max(0) as f32, now, 0.4, EASE_OUT, 0.0, rm);
        trs.to(b + 25, if lab { 1.0 } else { 0.0 }, now, 0.3, EASE, 0.0, rm);
        for i in 0..4 {
            trs.to(b + 26 + i, if (i as i64 + 1) == n { 1.0 } else { 0.0 }, now, 0.25, EASE_OUT, 0.0, rm);
        }
    }

    /// The plates' transition K of SIDE now.
    fn trv(&self, side: usize, k: usize) -> f32 {
        self.tr.value(tr(side, k), self.p.ui_clock, self.reduced)
    }

    /// port: LHUD-NAME-ROW — name, kanji and tag on one baseline (X, Y the row's top, W its width, the sizes NM KZ TZ, U); MIR
    /// row-reverse; TAG-AUTO the tag at the far end, else 1.2u after the kanji.
    #[allow(clippy::too_many_arguments)]
    pub(crate) fn name_row(&mut self, out: &mut FrameOut, side: usize, mir: bool, tag_auto: bool, x: f32, y: f32, w: f32, nm: f32, kz: f32, tz: f32, u: f32) {
        let dpr = self.lay.dpr();
        let (_, amax) = self.p.row_h(&[(F_DISPLAY, nm, 0.9), (F_KANJI, kz, 1.0), (F_MONO, tz, 1.0)]);
        let base = y + amax;
        let sd = &self.sides[side];
        let kanji = sd.entry.map(|e| e.kanji);
        let wn = self.p.text_w(&sd.name, F_DISPLAY, nm, 0.06);
        let wk = match kanji {
            Some(k) => self.p.text_w(k, F_KANJI, kz, 0.15),
            None => 0.0,
        };
        let mut wt = 0.0;
        for (s, _) in sd.segs.iter() {
            wt += self.p.text_w(s, F_MONO, tz, 0.16);
        }
        let xn = if mir { (x + w) - wn } else { x };
        let xk = if mir { (xn - 0.9 * u) - wk } else { (xn + wn) + 0.9 * u };
        let xt = if tag_auto && mir {
            x
        } else if tag_auto {
            (x + w) - wt
        } else if mir {
            (xk - 1.2 * u) - wt
        } else {
            (xk + wk) + 1.2 * u
        };
        let by = ffl(base);
        let c = &self.c;
        self.p.pen(ffl(xn), by + 2.0 * dpr, nm).spacing(0.06);
        self.p.text(out, &sd.name, F_DISPLAY, c.shade);
        self.p.pen(ffl(xn), by, nm).spacing(0.06);
        self.p.text(out, &sd.name, F_DISPLAY, c.paper);
        if let Some(k) = kanji {
            self.p.pen(ffl(xk), by, kz).spacing(0.15);
            self.p.text(out, k, F_KANJI, c.steel);
        }
        self.p.pen(ffl(xt), by, tz).spacing(0.16);
        for (s, jade) in sd.segs.iter() {
            self.p.text(out, s, F_MONO, if jade { c.jade } else { c.stone });
        }
    }

    /// port: LHUD-BAR — the Reishi bar (BX BY BW BH, the background's and the line's alphas): the blood ghost beyond the fill, the fill
    /// (low: pulsing blood), the fixed grid, the inset line.
    #[allow(clippy::too_many_arguments)]
    pub(crate) fn bar(&mut self, out: &mut FrameOut, side: usize, mir: bool, bx: f32, by: f32, bw: f32, bh: f32, bga: f32, lna: f32) {
        let (now, dpr, o) = (self.now(), self.lay.dpr(), side_o(side));
        let (gv, r) = (self.trv(side, 0), self.trv(side, 1));
        let low = self.model.hv(o + 2) == 1;
        let pts = &mut self.pts;
        for (i, (x, y)) in [(0.0f32, 0.18f32), (0.03, 0.0), (1.0, 0.0), (0.986, 1.0), (0.012, 1.0), (0.0, 0.78)].into_iter().enumerate() {
            (pts[2 * i], pts[2 * i + 1]) = (bx + bw * if mir { 1.0 - x } else { x }, by + bh * y);
        }
        let pts = &self.pts[..12];
        let (p, c) = (&mut self.p, &self.c);
        let bg = alpha(c.bar_bg, bga);
        p.clip(bx, by, bx + bw, by + bh, 0.0, 1.0, 0);
        p.poly(out, pts, bg, bg);
        let (mut fx0, mut fx1) = if mir { (bx + bw * (1.0 - gv), bx + bw * (1.0 - r)) } else { (bx + bw * r, bx + bw * gv) };
        if gv > r {
            p.clip(fx0, by, fx1, by + bh, 0.0, 1.0, if mir { 1 } else { 4 });
            p.poly(out, pts, c.blood, c.blood);
        }
        // (Lille's white Reishi, DUEL_LILLE_CORE §7.2: what a cancelled line cost him and time gives back, over the ghost)
        let wh = f_min(1.0, r + self.model.hv(o + 20) as f32 / 1000.0);
        if wh > r {
            (fx0, fx1) = if mir { (bx + bw * (1.0 - wh), bx + bw * (1.0 - r)) } else { (bx + bw * r, bx + bw * wh) };
            p.clip(fx0, by, fx1, by + bh, 0.0, 1.0, if mir { 1 } else { 4 });
            let col = col_mix(c.jade, c.white, 0.35 + 0.25 * (0.5 - 0.5 * f_cos(5.712 * now)));
            p.poly(out, pts, alpha(col, 0.75), alpha(col, 0.45));
        }
        (fx0, fx1) = if mir { (bx + bw * (1.0 - r), bx + bw) } else { (bx, bx + bw * r) };
        if r > 0.0 {
            let end = if mir { 1 } else { 4 };
            if low {
                let k = 0.35 * (0.5 - 0.5 * f_cos(5.712 * now));
                p.clip(fx0, by, fx1, by + bh, by, by + bh, end);
                let mut b2 = c.blood;
                for x in b2.iter_mut().take(3) {
                    *x = f_min(1.0, *x * (1.0 + k));
                }
                p.poly(out, pts, col_mix(c.low_hi, c.white, 0.5 * k), b2);
            } else {
                let ym = by + 0.45 * bh;
                p.clip(fx0, by, fx1, ym, by, ym, end);
                p.poly(out, pts, c.white, c.paper);
                p.clip(fx0, ym, fx1, by + bh, ym, by + bh, end);
                p.poly(out, pts, c.paper, c.fill_lo);
            }
            p.clip(fx0, by, fx1, by + bh, 0.0, 1.0, 0);
            p.stripes(if mir { (bx + bw) - 9.0 * dpr } else { bx + 9.0 * dpr }, by, if mir { -1.0 } else { 1.0 }, 0.0, 23.0 * dpr, dpr);
            p.poly(out, pts, c.grid, c.grid);
            p.pattern_off();
        }
        let ln = alpha(c.bar_line, lna);
        for (x0, y0, x1, y1) in [
            (bx, by, bx + bw, by + dpr),
            (bx, (by + bh) - dpr, bx + bw, by + bh),
            (bx, by + dpr, bx + dpr, (by + bh) - dpr),
            ((bx + bw) - dpr, by + dpr, bx + bw, (by + bh) - dpr),
        ] {
            p.clip(x0, y0, x1, y1, 0.0, 1.0, 0);
            p.poly(out, pts, ln, ln);
        }
    }

    /// port: LHUD-SOULS — the nine soul flames from the start edge X0 (MIR: the right, row-reverse), Y0 the row's top: the baked SDF
    /// glyph, paper with an ink outline; at stake a blood outline 2.4 (bobbing while low); spent: faded to a stone dot.
    pub(crate) fn souls(&mut self, out: &mut FrameOut, side: usize, mir: bool, x0: f32, y0: f32, u: f32) {
        let (now, rm, o, dpr) = (self.now(), self.reduced, side_o(side), self.lay.dpr());
        let kon = self.model.hv(o + 3).max(0);
        let stake = self.model.hv(o + 4).max(0);
        let low = self.model.hv(o + 2) == 1;
        let (sw, sh) = (1.05 * u, 1.45 * u);
        let s = f_min(sw / 10.0, sh / 14.0);
        let gz = 14.0 * s;
        let du = self.p.font.dscale[0] / 14.0;
        let glyph = self.d.soul_glyph;
        for i in 0..9usize {
            let fi = i as f32;
            let bx = if mir { (x0 - (fi + 1.0) * sw) - fi * 0.38 * u } else { x0 + fi * (sw + 0.38 * u) };
            let at = (i as i64) < kon && (i as i64) >= kon - stake;
            let op = self.trv(side, 2 + i);
            let dot = self.trv(side, 11 + i);
            let bob = if low && at { u * tween_value(&self.tw.stake, self.pl[12 * side + 9], now, 0, rm) } else { 0.0 };
            let shs = self.pl[12 * side + i];
            let sc = tween_value(&self.tw.shatter, shs, now, 0, rm);
            let rot = 0.017453 * tween_value(&self.tw.shatter, shs, now, 1, rm);
            let glow = tween_value(&self.tw.shatter, shs, now, 2, rm);
            let (cx, cy) = (bx + 0.5 * sw, y0 + 0.5 * sh);
            let (p, c) = (&mut self.p, &self.c);
            if dot > 0.002 {
                p.ellipse(out, cx, (y0 + 0.84 * sh) - 0.19 * u, 0.19 * u, 0.19 * u, alpha(c.dot, dot), Ell::default());
            }
            if op > 0.002 {
                let k = tween_value(&self.flame[i % 3], 0.0, now, 0, rm);
                let sk = 0.017453 * tween_value(&self.flame[i % 3], 0.0, now, 1, rm);
                p.push();
                p.transform(cx, cy, Xf { sx: sc, sy: sc, rot, dy: bob, ..Xf::default() });
                if glow > 0.01 {
                    p.ellipse(out, cx, y0 + 0.6 * sh, 0.55 * sw, 0.45 * sh, alpha(c.glow, 0.7 * glow), Ell { feather: 6.0 * dpr, ..Ell::default() });
                }
                p.transform(cx, y0 + 0.92 * sh, Xf { sy: k, skew: f_sin(sk) / f_cos(sk), ..Xf::default() });
                p.opacity(op);
                let (gx, gy) = (bx + 0.5 * (sw - 10.0 * s), y0 + gz);
                let hw = du * if at { 1.2 } else { 0.6 };
                p.pen(gx, gy, gz);
                p.text(out, glyph, F_SANS, c.paper);
                p.pen(gx, gy, gz).edge(0.5 - hw).outline(2.0 * hw);
                p.text(out, glyph, F_SANS, if at { c.blood } else { c.ink });
                p.pop();
            }
        }
    }

    /// The flash step's cell I's left edge (X FSX FW CW as LHUD-METERS lays them out).
    #[inline]
    fn cell_x(mir: bool, fsx: f32, fw: f32, cw: f32, u: f32, i: usize) -> f32 {
        let fi = i as f32;
        if mir { ((fsx + fw) - (fi + 1.0) * cw) - fi * 0.22 * u } else { fsx + fi * (cw + 0.22 * u) }
    }

    /// port: LHUD-METERS — the flash step's three cells and the awakening bar (X Y W U), the awakening's label beside them.
    #[allow(clippy::too_many_arguments, clippy::approx_constant)] // the Lisp's literals as written (6.2832, 3.1416, ...), not the f32 consts: CL float rules
    fn meters(&mut self, out: &mut FrameOut, side: usize, mir: bool, x: f32, y: f32, w: f32, u: f32) {
        let (now, o, dpr) = (self.now(), side_o(side), self.lay.dpr());
        let hv = |k: usize| self.model.hv(k);
        let h = 0.42 * u;
        let gap = 0.7 * u;
        let free = w - 2.0 * gap;
        let (fw, aw) = (0.6 * free, 0.4 * free);
        let fsx = if mir { (x + w) - fw } else { x };
        let awx = if mir { (fsx - gap) - aw } else { (x + fw) + gap };
        let cw = (fw - 0.44 * u) / 3.0;
        let m = hv(o + 23);
        let full = hv(o + 8) >= 1 || m == 3;
        let lo = if hv(o + 25) > 0 { 0.003 * (hv(o + 6).max(0) - hv(o + 25)) as f32 } else { 3.0 };
        let c27 = 0.003 * hv(o + 27).max(0) as f32;
        let (k3, kt3, k23, sb) = (
            [self.trv(side, 20), self.trv(side, 21), self.trv(side, 22)],
            [self.trv(side, 30), self.trv(side, 31), self.trv(side, 32)],
            self.trv(side, 23),
            self.trv(side, 24),
        );
        let op = self.trv(side, 25);
        let (fl, bk) = (f_max(0.0, 1.0 - (now - self.pl[12 * side + 10]) / 0.4), f_max(0.0, 1.0 - (now - self.pl[12 * side + 11]) / 0.7));
        let (p, c) = (&mut self.p, &self.c);
        for i in 0..3 {
            let k = k3[i];
            let cx = Self::cell_x(mir, fsx, fw, cw, u, i);
            p.rect(out, cx, y, cw, h, c.cell, None);
            let kt = kt3[i];
            if kt - k > 0.002 {
                p.rect(out, if mir { cx + cw * (1.0 - kt) } else { cx + cw * k }, y, cw * (kt - k), h, c.reserve, None);
            }
            if k > 0.001 {
                p.rect(out, if mir { cx + cw * (1.0 - k) } else { cx }, y, cw * k, h, c.steel, None);
            }
            let a = cell_burn(lo, i as i64, k);
            if k - a > 0.001 {
                p.rect(out, if mir { cx + cw * (1.0 - k) } else { cx + cw * a }, y, cw * (k - a), h, c.burst_b, None);
            }
        }
        let ci = if c27 <= 1.0 { 0 } else if c27 <= 2.0 { 1 } else { 2 };
        if c27 > 0.01 {
            let f = c27 - ci as f32;
            let cx = Self::cell_x(mir, fsx, fw, cw, u, ci);
            let tw = 1.5 * dpr;
            let tx = (if mir { cx + cw * (1.0 - f) } else { cx + cw * f }) - 0.5 * tw;
            p.rect(out, tx, y - 0.12 * u, tw, h + 0.24 * u, c.reserve_tick, None);
        }
        if fl > 0.01 {
            let cc = alpha(c.blood, 0.6 * fl);
            for i in 0..3 {
                p.rect(out, Self::cell_x(mir, fsx, fw, cw, u, i), y, cw, h, cc, None);
            }
        }
        if bk > 0.01 {
            let cc = alpha(c.white, 0.85 * bk);
            let e = 0.14 * u;
            for i in 0..3 {
                p.rect(out, Self::cell_x(mir, fsx, fw, cw, u, i) - e, y - e, (cw + e) + e, (h + e) + e, cc, None);
            }
            let wz = 0.6 * u;
            let ww = p.text_w("BREAK", F_MONO, wz, 0.2);
            p.pen(ffl(if mir { (fsx + fw) - ww } else { fsx }), ffl((y + h) + 0.5 * u), wz).spacing(0.2);
            p.text(out, "BREAK", F_MONO, alpha(c.paper, bk));
        }
        p.rect(out, awx, y, aw, h, c.cell, None);
        let pulse = if full { 0.5 - 0.5 * f_cos(6.2832 * now) } else { 0.0 };
        let col = if m >= 2 { c.drive } else { c.reiatsu };
        let k = k23;
        if full && k > 0.02 {
            p.rbox(out, if mir { awx + aw * (1.0 - 0.5 * k) } else { awx + 0.5 * aw * k }, y + 0.5 * h, 0.5 * aw * k, 0.5 * h, 0.0, 0.8 * u, 0.0, alpha(col, 0.55));
        }
        if k > 0.001 {
            p.rect(out, if mir { awx + aw * (1.0 - k) } else { awx }, y, aw * k, h, if full { col_mix(col, c.white, 0.35 * pulse) } else { col }, None);
        }
        if m == 1 && sb > 0.001 {
            p.rect(out, if mir { awx + aw * (1.0 - sb) } else { awx }, y, aw * sb, h, c.pink, None);
        }
        if op > 0.002 {
            let s = match m {
                1 => "SUBLIMATION",
                2 => "SPIRIT DRIVE",
                3 => "DRIVE MAX",
                _ => "覺醒 READY",
            };
            let sz = 0.8 * u;
            let lx = if mir { (awx - gap) - p.text_w(s, F_DISPLAY, sz, 0.2) } else { (x + w) + gap };
            let by = ((y + 0.5 * h) - 0.5 * sz) + p.line_baseline(F_DISPLAY, sz, 1.0);
            let lc = match m {
                1 => c.pink,
                2 | 3 => c.redlab,
                _ => c.reiatsu,
            };
            p.pen(ffl(lx), ffl(by), sz).spacing(0.2).edge(0.47);
            p.text(out, s, F_DISPLAY, alpha(lc, op));
        }
    }

    /// port: LHUD-SEAL — one pointer seal at (CX CY), SZ, on-ness ON; LOCK a sealed pointer (opacity .35, a dashed border); BG a
    /// background colour. The caller sets the transform.
    #[allow(clippy::too_many_arguments)]
    pub(crate) fn seal(&mut self, out: &mut FrameOut, glyph: &str, lock: bool, bg: Option<[f32; 4]>, cx: f32, cy: f32, sz: f32, on: f32) {
        let dpr = self.lay.dpr();
        let (hs, fz) = (0.5 * sz, 0.5909 * sz);
        let (p, c) = (&mut self.p, &self.c);
        p.push();
        if lock {
            p.opacity(0.35);
        }
        if let Some(bg) = bg {
            p.rbox(out, cx, cy, hs, hs, 0.0, 1.0, 0.0, bg);
        }
        if on > 0.001 {
            p.rbox(out, cx, cy, hs, hs, 0.0, 1.0, 0.0, alpha(c.paper, on));
        }
        let col = col_mix(c.seal_line, c.paper, on);
        if lock {
            let (x0, y0, s, dl) = (cx - hs, cy - hs, 2.0 * hs, 3.0 * dpr);
            p.stripes(x0, y0, 1.0, 0.0, 2.0 * dl, dl);
            p.rect(out, x0, y0, s, dpr, col, None);
            p.rect(out, x0, (y0 + s) - dpr, s, dpr, col, None);
            p.stripes(x0, y0, 0.0, 1.0, 2.0 * dl, dl);
            p.rect(out, x0, y0, dpr, s, col, None);
            p.rect(out, (x0 + s) - dpr, y0, dpr, s, col, None);
            p.pattern_off();
        } else {
            p.rbox(out, cx, cy, hs - 0.5 * dpr, hs - 0.5 * dpr, 0.0, 1.0, dpr, col);
        }
        p.pen(0.0, 0.0, fz);
        p.measure(glyph, F_KANJI);
        let gw = p.pen.width;
        let by = (cy - 0.5 * fz) + p.line_baseline(F_KANJI, fz, 1.0);
        p.pen(cx - 0.5 * gw, by, fz);
        p.text(out, glyph, F_KANJI, col_mix(c.stone, c.ink, on));
        p.pop();
    }

    /// port: LHUD-MARKS-AT — Yamamoto's Bankai marks next to the pointer (nothing for any other kit).
    pub(crate) fn marks_at(&mut self, out: &mut FrameOut, side: usize, mut x: f32, cy: f32, u: f32, mir: bool) {
        let (kz, gap, dpr) = (0.8 * u, 0.25 * u, self.lay.dpr());
        let (marks, n) = (self.sides[side].marks, self.sides[side].nmarks);
        if n == 0 {
            return;
        }
        if mir {
            for m in &marks[..n] {
                x = (x - self.p.text_w(m, F_KANJI, kz, 0.0)) - gap;
            }
            x += gap;
        }
        for m in &marks[..n] {
            let kw = self.p.text_w(m, F_KANJI, kz, 0.0);
            let ky = (cy - 0.5 * kz) + self.p.line_baseline(F_KANJI, kz, 1.0);
            let (p, c) = (&mut self.p, &self.c);
            p.pen(ffl(x), ffl(ky) + dpr, kz);
            p.text(out, m, F_KANJI, c.shade);
            p.pen(ffl(x), ffl(ky), kz);
            p.text(out, m, F_KANJI, c.burst_o);
            x = (x + kw) + gap;
        }
    }

    /// port: LHUD-SEAL-ROW — the pointer seals in a row from X0 (MIR: the right) centred on CY, SZ each, and the live one's name.
    #[allow(clippy::too_many_arguments)]
    fn seal_row(&mut self, out: &mut FrameOut, side: usize, mir: bool, x0: f32, cy: f32, sz: f32, u: f32) {
        let o = side_o(side);
        let n = self.model.hv(o + 9);
        let seals = self.sides[side].seals;
        let ns = seals.len().min(4);
        let lock_bits = self.model.hv(o + 24);
        let mut x = x0;
        if n <= 0 {
            return;
        }
        for (i, sl) in seals.iter().take(ns).enumerate() {
            let on = self.trv(side, 26 + i);
            let cx = if mir { x - 0.5 * sz } else { x + 0.5 * sz };
            self.p.push();
            if on > 0.001 {
                self.p.transform(cx, cy, Xf { rot: -0.069813 * on, sx: 1.0 + 0.08 * on, sy: 1.0 + 0.08 * on, ..Xf::default() });
            }
            self.seal(out, seal(sl).0, lock_bits & (1 << i) != 0, None, cx, cy, sz, on);
            self.p.pop();
            x = if mir { (x - sz) - 0.35 * u } else { (x + sz) + 0.35 * u };
        }
        let name = seal(&seals[(n as usize).min(ns) - 1]).1;
        let pz = 0.7 * u;
        let pw = self.p.text_w(name, F_MONO, pz, 0.16);
        let px = if mir { (x - 0.5 * u) - pw } else { x + 0.5 * u };
        let by = (cy - 0.5 * pz) + self.p.line_baseline(F_MONO, pz, 1.0);
        self.p.pen(ffl(px), ffl(by), pz).spacing(0.16);
        self.p.text(out, name, F_MONO, self.c.steel);
        self.marks_at(out, side, if mir { px - 0.5 * u } else { (px + pw) + 0.5 * u }, cy, u, mir);
    }

    /// port: LHUD-HEAT — Yamamoto's heat strip from X (MIR: the right) centred on CY: kind 4 the Shikai's 炎 and the heat bar (0-100,
    /// a tick at each NS segment's 25; pulsing white at the top: 爆炎 at his next neutral), kind 5 爆炎's 爆炎 and the bar white-hot,
    /// then the Reishi drain's word: -2%/s, or MIN 1 pulsing once the drain is held at its floor (V o+21 = 2).
    fn heat(&mut self, out: &mut FrameOut, side: usize, mir: bool, mut x: f32, cy: f32, u: f32) {
        let (now, o, dpr) = (self.now(), side_o(side), self.lay.dpr());
        let blaze = self.sides[side].kind == 5;
        let v = self.model.hv(o + 15).max(0);
        let mx = self.model.hv(o + 16).max(1);
        let held = self.model.hv(o + 21) == 2;
        let k = f_min(1.0, v as f32 / mx as f32);
        let dir = if mir { -1.0 } else { 1.0 };
        let (kz, bw, bh) = (1.15 * u, 6.5 * u, 0.55 * u);
        let by = cy - 0.5 * bh;
        let kn = if blaze { "爆炎" } else { "炎" };
        let kw = self.p.text_w(kn, F_KANJI, kz, 0.0);
        let ky = (cy - 0.5 * kz) + self.p.line_baseline(F_KANJI, kz, 1.0);
        let pulse = 0.5 - 0.5 * f_cos(7.854 * now);
        let (p, c) = (&mut self.p, &self.c);
        p.pen(ffl(if mir { x - kw } else { x }), ffl(ky) + dpr, kz);
        p.text(out, kn, F_KANJI, c.shade);
        p.pen(ffl(if mir { x - kw } else { x }), ffl(ky), kz);
        p.text(out, kn, F_KANJI, if blaze { c.heat_hot } else { c.burst_o });
        x += dir * (kw + 0.7 * u);
        let bx = if mir { x - bw } else { x };
        p.rect(out, bx, by, bw, bh, c.cell, None);
        if k > 0.001 {
            let col = if blaze {
                col_mix(c.burst_o, c.heat_hot, 0.5 + 0.5 * k)
            } else if v >= mx {
                col_mix(c.burst_o, c.white, 0.6 * pulse)
            } else {
                c.burst_o
            };
            p.rect(out, if mir { bx + bw * (1.0 - k) } else { bx }, by, bw * k, bh, col, None);
        }
        if !blaze {
            // the NS segment's price: a tick each 25
            for i in 0..3 {
                p.rect(out, (bx + (bw * 0.25) * (i + 1) as f32) - 0.5 * dpr, by, dpr, bh, c.ink, None);
            }
        } else {
            // the Reishi drain, and its floor
            let s = if held { "MIN 1" } else { "-2%/s" };
            let sz = 0.7 * u;
            let sw = p.text_w(s, F_MONO, sz, 0.12);
            let tx = x + dir * (bw + 0.6 * u);
            let col = alpha(if held { c.redlab } else { c.steel }, if held { 0.55 + 0.45 * pulse } else { 0.85 });
            let ty = (cy - 0.5 * sz) + p.line_baseline(F_MONO, sz, 1.0);
            p.pen(ffl(if mir { tx - sw } else { tx }), ffl(ty), sz).spacing(0.12);
            p.text(out, s, F_MONO, col);
        }
    }

    /// Rukia's cold strip from X (MIR: the right) centred on CY (kind 6 / 7, rukia.rs): the zero form's 冷 and a bar filling with the
    /// cold (0-273, ticks at the rungs 18 / 50 / 150), "-N°C" beside it, the bar pulsing white once it is full (the Bankai is due at
    /// her next neutral); the Bankai's 白霞罸 and a full white bar (the Bankai's time left is not in the model: ponytail, add a
    /// webhud value if wanted).
    fn cold(&mut self, out: &mut FrameOut, side: usize, mir: bool, mut x: f32, cy: f32, u: f32) {
        let (now, o, dpr) = (self.now(), side_o(side), self.lay.dpr());
        let bk = self.sides[side].kind == 7;
        let v = self.model.hv(o + 15).max(0);
        let mx = self.model.hv(o + 16).max(1);
        let k = if bk { 1.0 } else { f_min(1.0, v as f32 / mx as f32) };
        let dir = if mir { -1.0 } else { 1.0 };
        let (kz, bw, bh) = (1.15 * u, 6.5 * u, 0.55 * u);
        let by = cy - 0.5 * bh;
        let kn = if bk { "卍解" } else { "ZERO" };
        let kf = if bk { F_KANJI } else { F_DISPLAY };
        let kw = self.p.text_w(kn, kf, kz, 0.0);
        let ky = (cy - 0.5 * kz) + self.p.line_baseline(kf, kz, 1.0);
        let pulse = 0.5 - 0.5 * f_cos(7.854 * now);
        let (p, c) = (&mut self.p, &self.c);
        p.pen(ffl(if mir { x - kw } else { x }), ffl(ky) + dpr, kz);
        p.text(out, kn, kf, c.shade);
        p.pen(ffl(if mir { x - kw } else { x }), ffl(ky), kz);
        p.text(out, kn, kf, if bk { c.white } else { c.burst_b });
        x += dir * (kw + 0.7 * u);
        let bx = if mir { x - bw } else { x };
        p.rect(out, bx, by, bw, bh, c.cell, None);
        if k > 0.001 {
            let col = if bk { c.white } else if v >= mx { col_mix(c.burst_b, c.white, 0.3 + 0.6 * pulse) } else { col_mix(c.burst_b, c.white, 0.35 * k) };
            p.rect(out, if mir { bx + bw * (1.0 - k) } else { bx }, by, bw * k, bh, col, None);
        }
        if !bk {
            // the rungs
            for r in [18, 50, 150] {
                p.rect(out, (bx + bw * (if mir { 1.0 - r as f32 / mx as f32 } else { r as f32 / mx as f32 })) - 0.5 * dpr, by, dpr, bh, c.ink, None);
            }
            // "-N C" (no ° either): the pieces measured, then laid from the bar's far end
            let sz = 0.7 * u;
            let ty = (cy - 0.5 * sz) + p.line_baseline(F_MONO, sz, 1.0);
            p.pen(0.0, 0.0, sz).spacing(0.12);
            let wm = p.text_w("-", F_MONO, sz, 0.12);
            p.measure_int_tab(v, F_MONO, 1);
            let wn = p.pen.width;
            let wc = p.text_w(" C", F_MONO, sz, 0.12);
            let tw = wm + wn + wc;
            let tx = x + dir * (bw + 0.6 * u);
            let col = col_mix(c.steel, c.white, if v >= mx { 0.5 + 0.5 * pulse } else { 0.0 });
            p.pen(ffl(if mir { tx - tw } else { tx }), ffl(ty), sz).spacing(0.12);
            p.text(out, "-", F_MONO, col);
            p.int_tab(out, v, F_MONO, col, 1);
            p.text(out, " C", F_MONO, col);
        }
    }

    /// Rukia's frost strip in the Shikai (kinds 8-11: 0-3 layers on the opponent, DUEL_RUKIA_CORE §19): FROST and three crystals, a layer
    /// each, all three pulsing white when he carries them all.
    fn frost(&mut self, out: &mut FrameOut, side: usize, mir: bool, x: f32, cy: f32, u: f32) {
        let n = (self.sides[side].kind - 8) as usize;
        let (dir, kz, dpr) = (if mir { -1.0 } else { 1.0 }, 1.15 * u, self.lay.dpr());
        let pulse = 0.5 - 0.5 * f_cos(7.854 * self.now());
        let kw = self.p.text_w("FROST", F_DISPLAY, kz, 0.0);
        let ky = (cy - 0.5 * kz) + self.p.line_baseline(F_DISPLAY, kz, 1.0);
        let (p, c) = (&mut self.p, &self.c);
        let tx = ffl(if mir { x - kw } else { x });
        let lit = if n == 3 { col_mix(c.burst_b, c.white, 0.3 + 0.6 * pulse) } else { c.burst_b };
        p.pen(tx, ffl(ky) + dpr, kz);
        p.text(out, "FROST", F_DISPLAY, c.shade);
        p.pen(tx, ffl(ky), kz);
        p.text(out, "FROST", F_DISPLAY, if n > 0 { lit } else { c.stone });
        for i in 0..3 {
            let px = x + dir * (kw + (1.3 + 1.5 * i as f32) * u);
            let (hw, hh) = (0.42 * u, 0.72 * u);
            p.clip(-1e6, -1e6, 1e6, 1e6, 0.0, 1.0, 0);
            let col = if i < n { lit } else { c.cell };
            p.poly(out, &[px, cy - hh, px + hw, cy - 0.3 * hh, px + hw, cy + 0.3 * hh, px, cy + hh, px - hw, cy + 0.3 * hh, px - hw, cy - 0.3 * hh], col, col);
        }
    }

    /// Lille's strip (hud/barro.rs): the base form's three rounds (a round lit jade a pip) and, past a gap, the left eye's three openings
    /// (shut a line, open a jade eye; all three pulse: he may awaken); awakened, his eight wings as slanted blades.
    fn lille(&mut self, out: &mut FrameOut, side: usize, mir: bool, x: f32, cy: f32, u: f32) {
        let kind = self.sides[side].kind;
        let dir = if mir { -1.0 } else { 1.0 };
        let pulse = 0.5 - 0.5 * f_cos(7.854 * self.now());
        let (p, c) = (&mut self.p, &self.c);
        p.clip(-1e6, -1e6, 1e6, 1e6, 0.0, 1.0, 0);
        if kind >= super::barro::WING_KIND {
            let n = kind - super::barro::WING_KIND;
            for i in 0..8 {
                let px = x + dir * (0.5 + 0.95 * i as f32) * u;
                let col = if i < n { if n == 8 { col_mix(c.jade, c.white, 0.2 + 0.6 * pulse) } else { c.jade } } else { c.cell };
                p.poly(out, &[px, cy + 0.75 * u, px + dir * 0.55 * u, cy - 0.75 * u, px + dir * 0.75 * u, cy - 0.1 * u, px + dir * 0.35 * u, cy + 0.6 * u], col, col);
            }
            return;
        }
        let (pips, eyes) = ((kind - super::barro::BASE_KIND) / 4, (kind - super::barro::BASE_KIND) % 4);
        for i in 0..3 {
            let px = x + dir * (0.5 + 1.1 * i as f32) * u;
            let (hw, col) = (0.3 * u, if i < pips { c.jade } else { c.cell });
            p.poly(out, &[px, cy - 0.8 * u, px + hw, cy - 0.3 * u, px + hw, cy + 0.7 * u, px - hw, cy + 0.7 * u, px - hw, cy - 0.3 * u], col, col);
        }
        for i in 0..3 {
            let px = x + dir * (4.7 + 1.9 * i as f32) * u;
            if i < eyes {
                let col = if eyes == 3 { col_mix(c.jade, c.white, 0.2 + 0.7 * pulse) } else { c.jade };
                p.clip(-1e6, -1e6, 1e6, 1e6, 0.0, 1.0, 0); // (RECT leaves its own)
                p.poly(out, &[px - 0.75 * u, cy, px, cy - 0.45 * u, px + 0.75 * u, cy, px, cy + 0.45 * u], col, col);
                p.rect(out, px - 0.18 * u, cy - 0.24 * u, 0.36 * u, 0.48 * u, c.ink, None);
            } else {
                p.rect(out, px - 0.7 * u, cy - 0.07 * u, 1.4 * u, 0.14 * u, c.stone, None);
            }
        }
    }

    /// port: LHUD-KIT — Kenpachi's kit strip from X0 (MIR: the right) centred on CY: KAIHO (解, three pips, L n / MAX) or UDE (腕, four
    /// claw pips); Yamamoto's heat (kinds 4 / 5: LHUD-HEAT).
    pub fn kit(&mut self, out: &mut FrameOut, side: usize, mir: bool, x0: f32, cy: f32, u: f32) {
        let kind = self.sides[side].kind;
        if kind == 4 || kind == 5 {
            return self.heat(out, side, mir, x0, cy, u);
        }
        if kind == 6 || kind == 7 {
            return self.cold(out, side, mir, x0, cy, u);
        }
        if (8..=11).contains(&kind) {
            return self.frost(out, side, mir, x0, cy, u);
        }
        if kind >= super::barro::BASE_KIND {
            return self.lille(out, side, mir, x0, cy, u);
        }
        if kind != 2 && kind != 3 {
            return;
        }
        let (now, o, dpr) = (self.now(), side_o(side), self.lay.dpr());
        let v = self.model.hv(o + 15).max(0);
        let mx = self.model.hv(o + 16).max(1);
        let top = v >= mx;
        let dir = if mir { -1.0 } else { 1.0 };
        let (kz, pw, ph) = (1.15 * u, 2.4 * u, 1.5 * u);
        let mut x = x0;
        let kai = kind == 3;
        let kn = if kai { "解" } else { "腕" };
        let kw = self.p.text_w(kn, F_KANJI, kz, 0.0);
        let by = (cy - 0.5 * kz) + self.p.line_baseline(F_KANJI, kz, 1.0);
        let pulse = if kai && top { 0.5 - 0.5 * f_cos(7.854 * now) } else { 0.0 };
        let (p, c) = (&mut self.p, &self.c);
        p.pen(ffl(if mir { x - kw } else { x }), ffl(by) + dpr, kz);
        p.text(out, kn, F_KANJI, c.shade);
        p.pen(ffl(if mir { x - kw } else { x }), ffl(by), kz);
        p.text(out, kn, F_KANJI, if kai { c.reiatsu } else { c.blood });
        x += dir * (kw + 0.7 * u);
        let pts = &mut self.pts;
        for i in 0..(if kai { 3 } else { 4 }) {
            let px = if mir { x - pw } else { x };
            let py = cy - 0.5 * ph;
            let lit = i < if kai { v.min(3) } else { v.min(4) };
            pts[..8].copy_from_slice(&[px + 0.24 * pw, py, px + pw, py, px + 0.76 * pw, py + ph, px, py + ph]);
            if lit {
                let (c0, c1, c2) = if kai { (c.kai0, c.reiatsu, c.kai2) } else { (c.ude0, c.blood, c.ude2) };
                let ym = py + 0.6 * ph;
                p.clip(px, py, px + pw, ym, py, ym, 0);
                p.poly(out, &pts[..8], col_mix(c0, c.white, 0.3 * pulse), c1);
                p.clip(px, ym, px + pw, py + ph, ym, py + ph, 0);
                p.poly(out, &pts[..8], c1, c2);
            } else {
                p.clip(px, py, px + pw, py + ph, 0.0, 1.0, 0);
                p.poly(out, &pts[..8], c.pip, c.pip);
                let (lx, ly0, ly1, k) = (px + 0.52 * pw, py + 0.12 * ph, py + 0.9 * ph, 0.4452);
                pts[8..12].copy_from_slice(&[lx + k * (0.39 * ph), ly0, lx - k * (0.39 * ph), ly1]);
                p.stroke(out, &pts[8..12], dpr, c.pip_line, 1.0, false);
            }
            x += dir * (pw + 0.45 * u);
        }
        if kai {
            let s = if top { "MAX" } else { LV[v.min(9) as usize] };
            let vz = 0.8 * u;
            let vw = p.text_w(s, F_MONO, vz, 0.0);
            let bw = f_max(vw, 2.4 * vz);
            let bx = (if mir { (x - 0.7 * u) - bw } else { (x + -0.45 * u) + 0.7 * u }) + 0.5 * (bw - vw);
            let ly = (cy - 0.5 * vz) + p.line_baseline(F_MONO, vz, 1.0);
            p.pen(ffl(bx), ffl(ly), vz);
            p.text(out, s, F_MONO, col_mix(c.reiatsu, c.white, 0.3 * pulse));
        }
    }

    /// port: LHUD-PLATE — side SIDE's plate in its grid: the phone's P2 at the top, the phone's P1 without the deck over the bottom, or
    /// a desktop plate.
    pub(crate) fn plate(&mut self, out: &mut FrameOut, side: usize) {
        let l = self.lay;
        let (u, w, h, st, phone) = (l.u(1.0), l.w(), l.h(), l.inset(0), l.portrait());
        let deck = self.model.deck_p();
        let o = side_o(side);
        let left_p1 = phone && deck && self.model.left_p() && side == 0;
        let mir = side == 1 || left_p1;
        let pw = u * if !phone {
            36.0
        } else if deck && side == 1 {
            27.0
        } else {
            30.0
        };
        let sealz = if phone { 2.2 * u } else { 1.75 * u };
        let n = self.model.hv(o + 9);
        let kind = self.sides[side].kind;
        let (whoh, _) = self.p.row_h(&[(F_DISPLAY, 2.3 * u, 0.9), (F_KANJI, 1.25 * u, 1.0), (F_MONO, 0.72 * u, 1.0)]);
        let strip = kind >= 2; // (1: NOMIHOSE, a tag without a strip)
        let srowh = if strip { 1.5 * u } else { 1.45 * u };
        let ph = whoh + 0.55 * u + 1.55 * u + 0.55 * u + srowh + 0.55 * u + 0.42 * u + if n > 0 { (0.55 * u + 0.25 * u) + sealz } else { 0.0 };
        let top = if !phone {
            f_max(2.4 * u, st + u)
        } else if side == 1 {
            3.8 * u + st
        } else {
            (deck_bottom(h, self.model.hv(31), false) - 2.0 * u) - ph
        };
        let left = if side == 1 {
            (w - if phone { 2.2 * u } else { f_max(2.6 * u, l.inset(3) + u) }) - pw
        } else if phone {
            2.2 * u
        } else {
            f_max(2.6 * u, l.inset(2) + u)
        };
        let mut y = top;
        let op = self.layer_op(0);
        self.p.reset();
        self.p.opacity(op);
        if phone {
            let (bx, bw, by, bh) = (left - 2.2 * u, pw + 4.4 * u, top - 1.6 * u, ph + 3.2 * u);
            let cx = bx + (if mir { 0.65 } else { 0.35 }) * bw;
            self.p.radial(out, cx, by + 0.5 * bh, 0.65 * bw, 0.5 * bh, &self.tw.pool[..15]);
        }
        self.name_row(out, side, mir, true, left, y, pw, 2.3 * u, 1.25 * u, 0.72 * u, u);
        y = (y + whoh) + 0.55 * u;
        self.bar(out, side, mir, left, y, pw, 1.55 * u, 0.48, 0.12);
        y = (y + 1.55 * u) + 0.55 * u;
        self.souls(out, side, mir, if mir { left + pw } else { left }, y + 0.5 * (srowh - 1.45 * u), u);
        if strip {
            let sw = (9.0 * 1.05 * u + 8.0 * 0.38 * u) + u;
            self.kit(out, side, mir, if mir { (left + pw) - sw } else { left + sw }, y + 0.5 * srowh, u);
        }
        y = (y + srowh) + 0.55 * u;
        self.meters(out, side, mir, if mir { (left + pw) - 0.64 * pw } else { left }, y, 0.64 * pw, u);
        y = ((y + 0.42 * u) + 0.55 * u) + 0.25 * u;
        if n > 0 {
            self.seal_row(out, side, mir, if mir { left + pw } else { left }, y + 0.5 * sealz, sealz, u);
        }
        self.p.reset();
    }
}
