//! port: duel/lisp/lhud-clock.lisp — the battle clock: the seconds (the last ten in blood, hd-tick) or PRACTICE's ∞ (hd-write) over
//! its caption, at the top centre (desktop / landscape) or the top-left of a phone in portrait. The deck's clock tab (the pause chip)
//! is the deck's: Task 7.
use super::battle::Hud;
use super::model::{ffl, F_DISPLAY, F_MONO};
use super::shapes::Xf;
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
        if deck {
            self.unported.get_or_insert("the deck's clock tab (lhud-clock.lisp: Task 7)");
            return;
        }
        self.p.reset();
        self.p.opacity(op);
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
