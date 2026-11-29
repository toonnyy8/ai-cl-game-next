//! port: duel/lisp/lhud-clock.lisp — the battle clock: the seconds (the last ten in blood, hd-tick) or PRACTICE's ∞ (hd-write) over
//! its caption, at the top centre (desktop / landscape) or the top-left of a phone in portrait; with the phone's deck the clock tab,
//! which is the pause chip.
use super::battle::Hud;
use super::model::{ffl, F_DISPLAY, F_KANJI, F_MONO};
use super::shapes::{Ell, Xf};
use super::tween::tween_value;
use crate::draw::frame::FrameOut;
use duel_sim::math::{f_max, f_min, f_mod};

impl<'d> Hud<'d> {
    /// port: LHUD-CLOCK-UPDATE — PRACTICE's ∞ restarts hd-write when it appears.
    pub(crate) fn clock_update(&mut self) {
        let inf = self.model.practice_p() && self.model.hv(0) & 1 != 0;
        if inf && self.ck_i != 1 {
            self.ck_f = self.now();
        }
        self.ck_i = inf as i64;
    }

    /// port: LHUD-INF — PRACTICE's ∞ (viewBox 66 x 32, stroke 2.6 round, a 2 px shadow) drawn by hd-write, its origin at X Y, K
    /// device px a viewBox unit.
    fn inf(&mut self, out: &mut FrameOut, x: f32, y: f32, k: f32) {
        let dpr = self.lay.dpr();
        let f = tween_value(&self.tw.write, self.ck_f, self.now(), 0, self.reduced);
        if f > 0.001 {
            let (p, c, pts) = (&mut self.p, &self.c, &self.sh_inf[..]);
            p.push();
            p.transform(0.0, 0.0, Xf { sx: k, sy: k, dx: x, dy: y + 2.0 * dpr, ..Xf::default() });
            p.stroke(out, pts, 2.6, c.clock_shade, f, true);
            p.pop();
            p.push();
            p.transform(0.0, 0.0, Xf { sx: k, sy: k, dx: x, dy: y, ..Xf::default() });
            p.stroke(out, pts, 2.6, c.paper, f, true);
            p.pop();
        }
    }

    /// port: LHUD-DIGITS — the seconds T0 (two digits at least, tabular, a 3 px shadow; the last ten in blood, dimmed every other
    /// half second) at X on the baseline BASE, TZ px.
    fn digits(&mut self, out: &mut FrameOut, t0: i64, x: f32, base: f32, tz: f32) {
        let end = t0 <= 10;
        let blink = end && f_mod(self.now(), 1.0) >= 0.5;
        let dpr = self.lay.dpr();
        let (p, c) = (&mut self.p, &self.c);
        p.push();
        if blink {
            p.opacity(0.55);
        }
        p.pen(ffl(x), base + 3.0 * dpr, tz).spacing(0.01);
        p.int_tab(out, t0, F_DISPLAY, c.clock_shade, 2);
        p.pen(ffl(x), base, tz).spacing(0.01);
        p.int_tab(out, t0, F_DISPLAY, if end { c.blood } else { c.paper }, 2);
        p.pop();
    }

    /// port: LHUD-CLOCK's deck branch — the clock tab on Lisp's chip 6 (10.4 x 8.4u from its middle - 5.2u / 4.2u): a cut-corner tab
    /// (an inset .28 line, a small ring top-right), the seconds (800 3.4u) or ∞, and II 止 PAUSE at its bottom.
    fn clock_tab(&mut self, out: &mut FrameOut, t0: i64, prac: bool) {
        let l = self.lay;
        let (u, dpr) = (l.u(1.0), l.dpr());
        let bx = (l.w() * self.model.hv(39) as f32) / 1000.0 - 5.2 * u;
        let by = (l.h() * self.model.hv(40) as f32) / 1000.0 - 4.2 * u;
        let (bw, bh) = (10.4 * u, 8.4 * u);
        let (cx, cy) = (bx + 1.3 * u, by + 1.1 * u);
        {
            let (p, c, pts) = (&mut self.p, &self.c, &mut self.pts);
            pts[..10].copy_from_slice(&[bx, by, bx + bw, by, bx + bw, by + 0.78 * bh, bx + 0.86 * bw, by + bh, bx, by + bh]);
            p.clip(-1e6, -1e6, 1e6, 1e6, 0.0, 1.0, 0);
            p.poly(out, &pts[..10], c.tab, c.tab);
            p.rect(out, bx, by, bw, dpr, c.tab_line, None);
            p.rect(out, bx, by + dpr, dpr, bh - 2.0 * dpr, c.tab_line, None);
            p.rect(out, bx, (by + bh) - dpr, 0.86 * bw, dpr, c.tab_line, None);
            p.rect(out, (bx + bw) - dpr, by + dpr, dpr, 0.78 * bh - dpr, c.tab_line, None);
            let r = 0.35 * u;
            p.ellipse(out, ((bx + bw) - 0.95 * u) - r, (by + 0.75 * u) + r, r, r, c.tab_dot, Ell { thick: dpr, ..Ell::default() });
        }
        if prac {
            self.inf(out, cx, cy, 0.1 * u);
        } else {
            let tz = 3.4 * u;
            let base = ffl(cy + self.p.line_baseline(F_DISPLAY, tz, 0.85));
            self.digits(out, t0, cx, base, tz);
        }
        let (rh, kz, pz) = (1.45 * u, 1.45 * u, u);
        let ry = ((by + bh) - u) - rh;
        let rc = ry + 0.5 * rh;
        let mut x = cx;
        let (p, c) = (&mut self.p, &self.c);
        p.rect(out, x, rc - 0.575 * u, 0.32 * u, 1.15 * u, c.paper, None);
        p.rect(out, x + 0.56 * u, rc - 0.575 * u, 0.32 * u, 1.15 * u, c.paper, None);
        x = (x + 0.88 * u) + 0.55 * u;
        let lb = p.line_baseline(F_KANJI, kz, 1.0);
        p.pen(ffl(x), ffl((rc - 0.5 * kz) + lb), kz);
        p.text(out, "止", F_KANJI, c.paper);
        x = (x + p.text_w("止", F_KANJI, kz, 0.0)) + 0.55 * u;
        let lb = p.line_baseline(F_MONO, pz, 1.0);
        p.pen(ffl(x), ffl((rc - 0.5 * pz) + lb), pz).spacing(0.16);
        p.text(out, "PAUSE", F_MONO, c.steel);
    }

    /// port: LHUD-CLOCK — the clock (.3 paused, out in a cinematic): the seconds or the ∞ over the caption, centred at the top on a
    /// desktop, from the left on a phone in portrait. Hidden when V1 < 0 outside PRACTICE.
    pub(crate) fn clock(&mut self, out: &mut FrameOut) {
        let l = self.lay;
        let (u, w, phone) = (l.u(1.0), l.w(), l.portrait());
        let deck = phone && self.model.deck_p();
        let t0 = self.model.hv(1);
        let prac = self.model.practice_p();
        let op = self.layer_op(0) * if deck { self.layer_op(2) } else { 1.0 };
        if !(op > 0.002 && (prac || t0 >= 0)) {
            return;
        }
        self.p.reset();
        self.p.opacity(op);
        if deck {
            self.clock_tab(out, t0, prac);
            self.p.reset();
            return;
        }
        let tz = (if phone { 3.4 } else { 4.3 }) * u;
        let iw = (if phone { 6.6 } else { 7.0 }) * u;
        let ih = (if phone { 3.2 } else { 3.6 }) * u;
        let rz = 0.62 * u;
        let cap = if prac { self.d.ck_prac } else { self.d.ck_round };
        let rw = self.p.text_w(cap, F_MONO, rz, 0.3);
        let tw = if prac {
            iw
        } else {
            self.p.pen(0.0, 0.0, tz).spacing(0.01);
            self.p.measure_int_tab(t0, F_DISPLAY, 2);
            self.p.pen.width
        };
        let gw = f_max(tw, rw);
        let r1 = if prac { ih } else { 0.85 * tz };
        let top = if phone { 3.4 * u + l.inset(0) } else { f_max(1.6 * u, l.inset(0) + 0.6 * u) };
        let left = if phone { 2.4 * u } else { 0.5 * (w - gw) };
        let x1 = if phone { left } else { left + 0.5 * (gw - tw) };
        let x2 = if phone { left } else { left + 0.5 * (gw - rw) };
        if prac {
            let k = f_min(iw / 66.0, ih / 32.0);
            self.inf(out, x1 + 0.5 * (iw - 66.0 * k), top + 0.5 * (ih - 32.0 * k), k);
        } else {
            let base = ffl(top + self.p.line_baseline(F_DISPLAY, tz, 0.85));
            self.digits(out, t0, x1, base, tz);
        }
        let by = ffl(((top + r1) + 0.3 * u) + self.p.line_baseline(F_MONO, rz, 1.0));
        self.p.pen(ffl(x2), by, rz).spacing(0.3);
        self.p.text(out, cap, F_MONO, self.c.stone);
        self.p.reset();
    }
}
