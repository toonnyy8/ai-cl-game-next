//! port: duel/lisp/lhud-deck.lisp — the phone's deck and what sits on it (DUEL_LISP_HUD §13): the thumb's paper and the SP 技 / ATK 斬
//! labels (LHUD-DECK), 爆's dial (LHUD-DIAL, LHUD-FACE), your stance seals around it (LHUD-RING), and the system that turns V4's bits and
//! the flash step's edges into the dial's animations and words (LHUD-DECK-UPDATE); also lhud-plate.lisp's LHUD-PLATE-LINE (your plate
//! lying on the deck's line). Places come from the model's permille numbers (V30-V43). 0 allocations a frame.
use super::battle::Hud;
use super::geom::{deck_line, dial_band, seal_ring};
use super::model::{alpha, col_mix, ffl, F_DISPLAY, F_KANJI, F_MONO};
use super::shapes::{Ell, Xf};
use super::tween::{tween_value, EASE, EASE_OUT, EASE_SNAP};
use crate::draw::frame::FrameOut;
use duel_sim::math::{cos_d, f_cos, f_max, f_min, f_sqrt, sin_d};

/// `*lhud-circ*`: a unit circle as 48 points, clockwise from the top (`(f32 (sin a))`, A from the double / long-float PI).
pub(crate) fn unit_circle() -> [f32; 96] {
    std::array::from_fn(|k| {
        let a = (2.0 * std::f64::consts::PI * (k / 2) as f64) / 48.0;
        if k % 2 == 0 { sin_d(a) as f32 } else { -cos_d(a) as f32 }
    })
}

impl<'d> Hud<'d> {
    /// The model's permille V of the width / height.
    fn pw(&self, k: usize) -> f32 {
        (self.lay.w() * self.model.hv(k) as f32) / 1000.0
    }
    fn ph(&self, k: usize) -> f32 {
        (self.lay.h() * self.model.hv(k) as f32) / 1000.0
    }

    /// port: LHUD-DECK-UPDATE — the dial's state from V4 (1 ready, 2 holding, 4 pressed, 8 a burst possible, 16 / 32 / 64 your burst's
    /// colour) and P1's flash step (V56): the level, armed and its hd-arm, a Hoho's slosh, holding's hd-awfill, the press's words (BURST
    /// / NO BURST and hd-deny; 覺醒 AWAKEN on a held release), ready's hd-kak; the stance seals' on; a refused SP press; a breakthrough.
    pub(crate) fn deck_update(&mut self) {
        let (now, rm) = (self.now(), self.reduced);
        let hv = |k: usize| self.model.hv(k);
        let b = hv(4);
        let pb = 0.max(self.dk_i[0]);
        let fs = 0.001 * 0.max(1000.min(hv(56))) as f32;
        let mode = b & 112;
        let fb = self.d.fs_burst;
        let armed = mode == 0 && fs >= fb - 0.0005;
        let ready = b & 1 != 0;
        let n = hv(59);
        let red = !rm;
        let deck = self.model.deck_p();
        let (aw, sb, res) = (0.001 * 0.max(1000.min(hv(57))) as f32, 0.001 * 0.max(hv(72)) as f32, 0.001 * 0.max(hv(76)) as f32);
        let t = &mut self.dk_tr;
        t.to(0, fs, now, 0.45, EASE_OUT, 0.0, rm);
        t.to(1, if armed { 1.0 } else { 0.0 }, now, 0.25, EASE, 0.0, rm);
        t.to(2, aw, now, 0.4, EASE_OUT, 0.0, rm);
        t.to(3, sb, now, 0.4, EASE_OUT, 0.0, rm);
        for i in 0..4 {
            t.to(4 + i, if n == 1 + i as i64 { 1.0 } else { 0.0 }, now, 0.25, EASE_OUT, 0.0, rm);
        }
        t.to(8, if b & 4 != 0 { 0.9 } else { 1.0 }, now, 0.15, EASE_SNAP, 0.0, rm);
        t.to(9, fs + res, now, 0.35, EASE_OUT, 0.0, rm);
        let ser = hv(79);
        if self.dk_i[3] >= 0 && ser > 0 && ser != self.dk_i[3] && !rm {
            self.dk_t[5] = now;
        }
        self.dk_i[3] = ser;
        let ser = hv(55);
        if self.dk_i[4] >= 0 && ser > 0 && ser != self.dk_i[4] {
            self.dk_t[7] = now;
        }
        self.dk_i[4] = ser;
        if red && self.dk_t[6] >= 0.0 && deck {
            if armed && self.dk_i[1] != 1 {
                self.dk_t[0] = now;
            }
            if mode == 0 && fs < self.dk_t[6] - 0.25 {
                self.dk_t[2] = now; // a Hoho: the ink drops a third
            }
        }
        if deck {
            let press = |h: &mut Hud| {
                if mode == 0 {
                    if fs >= fb - 0.0005 {
                        h.dial_word(6);
                    } else {
                        if red {
                            h.dk_t[1] = now;
                        }
                        h.dial_word(7);
                    }
                }
            };
            if b & 2 != 0 && pb & 2 == 0 {
                self.dk_t[3] = now;
            }
            if self.dk_i[0] >= 0 {
                if b & 4 != 0 && pb & 4 == 0 && b & 1 == 0 {
                    press(self);
                }
                if pb & 2 != 0 && b & 2 == 0 && b & 4 != 0 {
                    self.dial_word(8);
                }
                if pb & 2 != 0 && b & 2 == 0 && b & 4 == 0 {
                    press(self);
                }
            }
        }
        if ready && self.dk_i[2] != 1 {
            self.dk_t[4] = now;
        }
        (self.dk_i[0], self.dk_i[1], self.dk_i[2], self.dk_t[6]) = (b, armed as i64, ready as i64, fs);
    }

    /// port: LHUD-DIAL-WORD — a word over 爆 (at the seal's top centre): BURST, NO BURST, 覺醒 AWAKEN.
    fn dial_word(&mut self, word: i64) {
        let (x, y) = (self.pw(36), self.ph(37) - self.pw(38));
        self.fx_add(4, word, x, y, 0.0, 0.0);
    }

    /// port: LHUD-DECK — the deck (z 9, under your plate): from the pad's top (V43) to its bottom, transparent -> .42 ink at 22 % ->
    /// .58, a 7 px dot screen over it; SP 技 at 5 % from the thumb's edge, 1.8 cm over 44 % of the deck; ATK 斬 at 8 % from the far edge,
    /// 16 % over the bottom. The left hand swaps the edges.
    pub(crate) fn deck(&mut self, out: &mut FrameOut) {
        let (u, dpr, left, op, now) = (self.lay.u(1.0), self.lay.dpr(), self.model.left_p(), self.layer_op(1), self.now());
        let ts = self.dk_t;
        let fl = f_max(0.0, 1.0 - (now - ts[5]) / 0.45);
        let dn = u * tween_value(&self.tw.deny, ts[5], now, 0, self.reduced);
        let (fs, cost) = (self.model.hv(56), self.model.hv(77));
        let bk = now - ts[7] < 0.7;
        let word = if bk {
            Some("BREAK")
        } else if cost <= 0 {
            None
        } else if fs <= 0 {
            Some("EMPTY")
        } else if fs < cost {
            Some("SHORT")
        } else {
            None
        };
        if op <= 0.002 {
            return;
        }
        let hv = |k: usize| self.model.hv(k);
        let g = deck_line(self.lay.w(), self.lay.h(), hv(30), hv(31), hv(32), hv(33), hv(34), hv(35), left);
        let (x, y, dw, dh) = (g[4], g[5], g[6], g[7]);
        let ext = f_max(0.0, (self.lay.h() * (hv(31) - hv(43)) as f32) / 1000.0);
        let (y0, th) = (y - ext, dh + ext);
        let y22 = y0 + 0.22 * th;
        let (p, c) = (&mut self.p, &self.c);
        p.reset();
        p.opacity(op);
        p.rect(out, x, y0, dw, y22 - y0, c.deck0, Some(c.deck1));
        p.rect(out, x, y22, dw, (y + dh) - y22, c.deck1, Some(c.deck2));
        p.dots(7.0 * dpr, 1.2 * dpr);
        p.rect(out, x, y0, dw, th, c.deckdot, None);
        p.pattern_off();
        let (sz, kz) = (1.6 * u, 1.5 * u);
        let sw = p.text_w("SP", F_DISPLAY, sz, 0.3);
        let aw = p.text_w("ATK", F_DISPLAY, sz, 0.3);
        let kw = p.text_w("技", F_KANJI, kz, 0.0);
        let gap = 0.8 * u;
        let (rowh, lab) = p.row_h(&[(F_DISPLAY, sz, 1.0), (F_KANJI, kz, 1.0)]);
        let mut spx = if left { x + 0.05 * dw } else { (((x + dw) - 0.05 * dw) - sw - gap) - kw };
        let spy = ((y + 0.44 * dh) + -68.03 * dpr) + lab;
        let atw = (aw + gap) + kw;
        let atx = if left { ((x + dw) - 0.08 * dw) - atw } else { x + 0.08 * dw };
        let aty = (((y + dh) - 0.16 * dh) - rowh) + lab;
        spx += dn;
        p.pen(ffl(spx), ffl(spy), sz).spacing(0.3);
        p.text(out, "SP", F_DISPLAY, if fl > 0.01 { col_mix(c.zl, c.blood, fl) } else { c.zl });
        p.pen(ffl((spx + sw) + gap), ffl(spy), kz);
        p.text(out, "技", F_KANJI, if fl > 0.01 { col_mix(c.zlk, c.blood, fl) } else { c.zlk });
        if let Some(wd) = word {
            let wz = 0.8 * u;
            p.pen(ffl(spx), ffl(spy + 1.5 * u), wz).spacing(0.2);
            p.text(out, wd, F_MONO, if bk { c.paper } else if fs <= 0 { c.sp_empty } else { c.sp_short });
        }
        p.pen(ffl(atx), ffl(aty), sz).spacing(0.3);
        p.text(out, "ATK", F_DISPLAY, c.zl);
        p.pen(ffl((atx + aw) + gap), ffl(aty), kz);
        p.text(out, "斬", F_KANJI, c.zlk);
        p.reset();
    }

    /// port: LHUD-FACE — one face of 爆 (爆 over RV, the ticks at 1/3 and 2/3) centred at CX CY, the face's radius R, the armed blend ARM;
    /// INK: the face inside the ink.
    #[allow(clippy::too_many_arguments)]
    fn face(&mut self, out: &mut FrameOut, ink: bool, cx: f32, cy: f32, r: f32, arm: f32, u: f32) {
        let dpr = self.lay.dpr();
        let (bz, rz, th) = (2.2 * u, 0.85 * u, 2.0 * r);
        let hgt = (bz + 2.0 * dpr) + rz;
        let top = cy - 0.5 * hgt;
        let (p, c) = (&mut self.p, &self.c);
        let bw = p.text_w("爆", F_KANJI, bz, 0.0);
        let rw = p.text_w("RV", F_MONO, rz, 0.12);
        for i in 0..2 {
            let yb = (cy + r) - th * if i == 0 { 0.33333 } else { 0.66667 };
            let yc = yb - 0.75 * dpr;
            let g = u * if i == 0 { 1.05 } else { 1.35 };
            let dy = yc - cy;
            let half = f_sqrt(f_max(0.0, r * r - dy * dy));
            let col = if ink { c.tick_in } else { col_mix(c.tick, c.paper, arm) };
            if half > g {
                p.rect(out, cx - half, yb - 1.5 * dpr, half - g, 1.5 * dpr, col, None);
                p.rect(out, cx + g, yb - 1.5 * dpr, half - g, 1.5 * dpr, col, None);
            }
        }
        let lb = p.line_baseline(F_KANJI, bz, 1.0);
        p.pen(ffl(cx - 0.5 * bw), ffl(top + lb), bz);
        p.text(out, "爆", F_KANJI, if ink { c.ink } else { col_mix(c.stone, c.paper, arm) });
        let lb = p.line_baseline(F_MONO, rz, 1.0);
        p.pen(ffl(cx - 0.5 * rw), ffl(((top + bz) + 2.0 * dpr) + lb), rz).spacing(0.12);
        p.text(out, "RV", F_MONO, if ink { c.ink } else { c.steel });
    }

    /// The circle polygon placed at (CX CY), radius RI (`*lhud-circ-p*`).
    fn circ_at(&mut self, cx: f32, cy: f32, ri: f32) {
        for i in 0..96 {
            self.circ_p[i] = (if i % 2 == 0 { cx } else { cy }) + ri * self.circ[i];
        }
    }

    /// port: LHUD-DIAL — 爆: night disc and rim (armed: blood, a ring, a glow when a burst is possible; ready: a reiatsu glow), the ink
    /// level with the inked face inside it and the plain face above it, the awakening ring outside (SUBLIMATION pink, DRIVE red, ready:
    /// thicker and breathing), the hold ring, 覺 when ready (hd-kak); pressed scale .9, hd-arm, hd-deny, hd-dip.
    pub(crate) fn dial(&mut self, out: &mut FrameOut) {
        let op = self.layer_op(1);
        if op <= 0.002 {
            return;
        }
        let (now, rm, u, dpr) = (self.now(), self.reduced, self.lay.u(1.0), self.lay.dpr());
        let (cx, cy, r) = (self.pw(36), self.ph(37), self.pw(38));
        let b = self.model.hv(4);
        let (mode, ready, can, m, left) = (b & 112, b & 1 != 0, b & 8 != 0, self.model.hv(73), self.model.left_p());
        let (tr, ts) = (&self.dk_tr, self.dk_t);
        let (lv, arm) = (tr.value(0, now, rm), tr.value(1, now, rm));
        let armed = mode == 0 && arm > 0.5;
        let (aw, sb, pr, tot) = (tr.value(2, now, rm), tr.value(3, now, rm), tr.value(8, now, rm), tr.value(9, now, rm));
        let tw = &self.tw;
        let (ka, kr) = (tween_value(&tw.arm, ts[0], now, 0, rm), tween_value(&tw.arm, ts[0], now, 1, rm));
        let dx = u * tween_value(&tw.deny, ts[1], now, 0, rm);
        let dy = u * tween_value(&tw.dip, ts[2], now, 0, rm);
        let s = pr * ka;
        let ri = r - 1.5 * dpr;
        {
            let (p, c) = (&mut self.p, &self.c);
            p.reset();
            p.opacity(op);
            p.transform(cx, cy, Xf { sx: s, sy: s, dx, dy, ..Xf::default() });
            if armed && can {
                p.ellipse(out, cx, cy, r, r, c.rv_ring1, Ell { feather: 1.4 * u, ..Ell::default() });
            } else if armed {
                p.ellipse(out, cx, cy, r + dpr, r + dpr, c.rv_ring1, Ell { thick: dpr, ..Ell::default() });
            } else if ready {
                p.ellipse(out, cx, cy, r, r, c.readyglow, Ell { feather: 1.6 * u, ..Ell::default() });
            }
            if kr > 0.01 {
                p.ellipse(out, cx, cy, r + 3.0 * dpr, r + 3.0 * dpr, alpha(c.blood, kr), Ell { thick: 3.0 * dpr, ..Ell::default() });
            }
            p.ellipse(out, cx, cy, r, r, c.night, Ell::default());
            p.ellipse(out, cx, cy, r, r, col_mix(c.rv_rim, c.blood, arm), Ell { thick: 1.5 * dpr, ..Ell::default() });
        }
        // the ink level: the well's disc cut from below at LV of its height, with the inked face inside it
        let top = (cy + ri) - (2.0 * ri) * lv;
        if tot - lv > 0.004 {
            let ttop = (cy + ri) - (2.0 * ri) * f_min(1.0, tot);
            self.circ_at(cx, cy, ri);
            let (p, c) = (&mut self.p, &self.c);
            p.clip((cx - ri) - 2.0, ttop, (cx + ri) + 2.0, top, 0.0, 1.0, 0);
            p.poly(out, &self.circ_p, c.reserve, c.reserve);
            p.clip(-1e5, -1e5, 1e5, 1e5, 0.0, 1.0, 0);
        }
        if lv > 0.001 {
            self.circ_at(cx, cy, ri);
            let c = &self.c;
            let bc = match mode {
                16 => c.burst_w,
                32 => c.burst_b,
                _ => c.burst_o,
            };
            let fs = 0.001 * 0.max(1000.min(self.model.hv(56))) as f32;
            let low = dial_band(fs, 0.001 * 0.max(1000.min(self.model.hv(75))) as f32);
            let ylow = (cy + ri) - (2.0 * ri) * low;
            let band = mode == 32 && ylow > top + 0.5;
            let p = &mut self.p;
            p.clip((cx - ri) - 2.0, top, (cx + ri) + 2.0, (cy + ri) + 2.0, top, cy + ri, 2);
            if mode != 0 && mode != 32 {
                p.poly(out, &self.circ_p, bc, bc);
            } else {
                p.poly(out, &self.circ_p, col_mix(c.lvl0, c.white, arm), col_mix(c.lvl1, c.lvlw1, arm));
            }
            if band {
                p.clip((cx - ri) - 2.0, top, (cx + ri) + 2.0, ylow, top, ylow, 10);
                p.poly(out, &self.circ_p, bc, bc);
            }
            self.p.push();
            self.p.scissor(cx - ri, top, cx + ri, cy + ri);
            self.face(out, true, cx, cy, ri, arm, u);
            self.p.pop();
        }
        if lv < 0.999 {
            self.p.push();
            self.p.scissor(cx - ri, cy - ri, cx + ri, top);
            self.face(out, false, cx, cy, ri, arm, u);
            self.p.pop();
        }
        // the awakening ring: the svg inset -.92u, r 18.4 of 40, strokes in its units
        let k = (2.0 * ri + 1.84 * u) / 40.0;
        let rr = 18.4 * k;
        let rdy = ready || m == 3;
        let aww = k * if rdy { 2.1 } else { 1.65 };
        let breath = if rdy { 0.5 - 0.5 * f_cos(3.927 * now) } else { 0.0 };
        let (p, c) = (&mut self.p, &self.c);
        let awc = if m >= 2 { c.drive } else { c.reiatsu };
        p.ellipse(out, cx, cy, rr + 0.75 * k, rr + 0.75 * k, c.trk, Ell { thick: 1.5 * k, ..Ell::default() });
        if aw > 0.001 {
            if breath > 0.01 {
                let rb = (rr + 0.5 * aww) + 2.5 * dpr;
                let e = Ell { thick: aww + 5.0 * dpr, feather: 2.5 * dpr, frac: aw, ccw: left };
                p.ellipse(out, cx, cy, rb, rb, alpha(awc, 0.6 * breath), e);
            }
            p.ellipse(out, cx, cy, rr + 0.5 * aww, rr + 0.5 * aww, awc, Ell { thick: aww, frac: aw, ccw: left, ..Ell::default() });
        }
        if m == 1 && sb > 0.001 {
            p.ellipse(out, cx, cy, rr + 0.95 * k, rr + 0.95 * k, c.pink, Ell { thick: 1.9 * k, frac: sb, ccw: left, ..Ell::default() });
        }
        if b & 2 != 0 {
            let f = f_min(1.0, (now - ts[3]) / 0.3); // the hold ring: hd-awfill .3 s linear
            if f > 0.0 {
                p.ellipse(out, cx, cy, 17.1 * k, 17.1 * k, c.reiatsu, Ell { thick: 3.0 * k, frac: f, ccw: left, ..Ell::default() });
            }
        }
        if ready {
            // 覺: top -2.6u, 1.25u Mincho ink on reiatsu, padding .25u .35u (hd-kak)
            let ko = tween_value(&self.tw.kak, ts[4], now, 0, rm);
            let ks = tween_value(&self.tw.kak, ts[4], now, 1, rm);
            let krot = 0.017453 * tween_value(&self.tw.kak, ts[4], now, 2, rm);
            let kz = 1.25 * u;
            let (kw, kh) = (kz + 0.7 * u, kz + 0.5 * u);
            let (kcx, kcy) = (cx, (((cy - r) + 1.5 * dpr) + -2.6 * u) + 0.5 * kh);
            if ko > 0.002 {
                p.push();
                p.transform(kcx, kcy, Xf { rot: krot, sx: ks, sy: ks, ..Xf::default() });
                p.opacity(ko);
                p.rbox(out, kcx, kcy, 0.5 * kw, 0.5 * kh, 0.0, 1.0, 0.0, c.reiatsu);
                let gw = p.text_w("覺", F_KANJI, kz, 0.0);
                let lb = p.line_baseline(F_KANJI, kz, 1.0);
                p.pen(kcx - 0.5 * gw, (kcy - 0.5 * kz) + lb, kz);
                p.text(out, "覺", F_KANJI, c.ink);
                p.pop();
            }
        }
        p.reset();
    }

    /// port: LHUD-RING — your stance seals around 爆 (a circle of 6.2u at `*lhud-seal-angles*`, mirrored by the hand; the live one paper,
    /// rotated -4deg and scaled 1.1 about the 0 x 0 box's corner), the live one's name 9.4u from the middle on the far side.
    pub(crate) fn ring(&mut self, out: &mut FrameOut) {
        let (op, n) = (self.layer_op(1), self.model.hv(59));
        if !(op > 0.002 && n > 0) {
            return;
        }
        let (now, rm, u, left, dpr) = (self.now(), self.reduced, self.lay.u(1.0), self.model.left_p(), self.lay.dpr());
        let (cx, cy, sz, hz) = (self.pw(36), self.ph(37), 2.2 * u, 1.1 * u);
        let seals = self.sides[0].seals;
        let ns = seals.len().min(4);
        let g = seal_ring(cx, cy, 6.2 * u, left, &self.d.seal_angles);
        let locks = self.model.hv(74);
        self.p.reset();
        self.p.opacity(op);
        for (i, sl) in seals.iter().take(ns).enumerate() {
            let on = self.dk_tr.value(4 + i, now, rm);
            self.p.push();
            if on > 0.001 {
                self.p.transform(cx + hz, cy + hz, Xf { rot: -0.069813 * on, sx: 1.0 + 0.1 * on, sy: 1.0 + 0.1 * on, ..Xf::default() });
            }
            let bg = Some(self.c.seal_bg);
            self.seal(out, super::data::seal(sl).0, locks & (1 << i) != 0, bg, g[2 * i], g[2 * i + 1], sz, on);
            self.p.pop();
        }
        let name = super::data::seal(&seals[(n as usize).min(ns) - 1]).1;
        let pz = 0.78 * u;
        let pw = self.p.text_w(name, F_MONO, pz, 0.14);
        let px = if left { cx + 9.4 * u } else { (cx - 9.4 * u) - pw };
        let py = ffl((cy - 0.45 * u) + self.p.line_baseline(F_MONO, pz, 1.0));
        let (p, c) = (&mut self.p, &self.c);
        p.pen(ffl(px), py + dpr, pz).spacing(0.14);
        p.text(out, name, F_MONO, c.word_shadow);
        p.pen(ffl(px), py, pz).spacing(0.14);
        p.text(out, name, F_MONO, c.steel);
        self.marks_at(out, 0, if left { (px + pw) + 0.5 * u } else { px - 0.5 * u }, cy, u, !left);
        self.p.reset();
    }

    /// port: lhud-plate.lisp LHUD-PLATE-LINE — P1's plate lying on the deck's SP / ATK line: rotated about the line's far point, the bar
    /// centred on the line, the flames and the name row above it; the left hand mirrors it.
    pub(crate) fn plate_line(&mut self, out: &mut FrameOut) {
        let (u, left) = (self.lay.u(1.0), self.model.left_p());
        let hv = |k: usize| self.model.hv(k);
        let g = deck_line(self.lay.w(), self.lay.h(), hv(30), hv(31), hv(32), hv(33), hv(34), hv(35), left);
        let len = g[2];
        let x0 = if left { -len } else { 0.0 };
        let pad = 1.4 * u;
        let (whoh, _) = self.p.row_h(&[(F_DISPLAY, 1.75 * u, 0.8), (F_KANJI, u, 1.0), (F_MONO, 0.72 * u, 1.0)]);
        let sw = (9.0 * 1.05) * u + (8.0 * 0.38) * u;
        let rb = -1.2 * u;
        self.p.reset();
        self.p.opacity(self.layer_op(0));
        self.p.transform(0.0, 0.0, Xf { rot: g[3], dx: g[0], dy: g[1], ..Xf::default() });
        self.bar(out, 0, left, x0 + pad, -0.65 * u, len - 2.0 * pad, 1.3 * u, 0.55, 0.42);
        let sx = if left { ((x0 + len) - pad) - 0.4 * u } else { (x0 + pad) + 0.4 * u };
        self.souls(out, 0, left, sx, rb - 1.45 * u, u);
        let wx = if left { x0 + pad } else { (((x0 + pad) + 0.4 * u) + sw) + 1.1 * u };
        let ww = (((len - 2.0 * pad) - 0.4 * u) - sw) - 1.1 * u;
        self.name_row(out, 0, left, false, wx, rb - whoh, ww, 1.75 * u, u, 0.72 * u, u);
        if (2..=11).contains(&self.sides[0].kind) {
            self.kit(out, 0, left, if left { x0 + 0.5 * len } else { x0 + pad }, (0.65 * u + 0.35 * u) + 0.75 * u, u);
        }
        self.p.reset();
    }
}
