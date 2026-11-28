//! port: duel/lisp/lhud-fx.lisp — the battle screen's passing elements: the layer fades and the paused grade, the combo under the
//! attacker's plate (each hit stamps it), the move's name (hd-cut), the prompt (the Kikon's hold ring), the touch ink (ripples,
//! brush trails, the gesture's word, the hold ring: drawn only on the deck). Each element: a system (…_update) and a view.
use super::battle::{Hud, FX_N};
use super::geom::deck_bottom;
use super::model::{alpha, ffl, round_div, side_o, tw, F_DISPLAY, F_KANJI, F_MONO};
use super::shapes::{Ell, Xf};
use super::tween::{ease, tween_value, EASE, EASE_OUT, EASE_SNAP};
use crate::draw::frame::FrameOut;
use duel_sim::math::{f_abs, f_atan2, f_cos, f_max, f_min, f_sin, f_sqrt};

/// `*lhud-scale-marks*`: a scaled SP segment's dim mark on its callout.
const SCALE_MARKS: [&str; 5] = ["x0.5", "x0.6", "x0.7", "x0.8", "x0.9"];

impl<'d> Hud<'d> {
    /// port: LHUD-LAYERS-UPDATE — the layer fades from V0 (2 cinematic, 4 paused); FRESH (the HUD's first frame after being off): at
    /// their targets at once.
    pub(crate) fn layers_update(&mut self, fresh: bool) {
        let (now, rm, v0) = (self.now(), self.reduced, self.model.hv(0));
        let (cine, paused) = (v0 & 2 != 0, v0 & 4 != 0);
        let k = if fresh { 0.0 } else { 1.0 };
        let t = &mut self.lay_tr;
        t.to(0, if cine { 0.0 } else if paused { 0.3 } else { 1.0 }, now, k * 0.3, EASE, 0.0, rm);
        t.to(1, if cine || paused { 0.0 } else { 1.0 }, now, k * 0.3, EASE, 0.0, rm);
        t.to(2, if paused { 0.0 } else { 1.0 }, now, k * 0.3, EASE, 0.0, rm);
        t.to(3, if paused { 1.0 } else { 0.0 }, now, k * 0.5, EASE_OUT, 0.0, rm);
    }

    /// The combo's opacity and x shift (u) now.
    fn combo_go(&self, side: usize, now: f32) -> (f32, f32) {
        let f = &self.cb_f[8 * side..8 * side + 8];
        (tw(1, f[0], f[1], f[2], 0.25, now), tw(2, f[3], f[4], f[5], 0.35, now))
    }

    /// port: LHUD-COMBO-UPDATE — a new serial (V o+13) takes the hits / damage / scale and restarts hd-stamp; on for 1.2 s (PRACTICE:
    /// until the next); the first serial seen is not shown.
    pub(crate) fn combo_update(&mut self, side: usize) {
        let (now, o, fo, io) = (self.now(), side_o(side), 8 * side, 6 * side);
        let sh = if side == 1 { 2.0 } else { -2.0 };
        let ser = self.model.hv(o + 13);
        let go_to = |h: &mut Hud, on: bool| {
            let (op, tx) = h.combo_go(side, now);
            let f = &mut h.cb_f;
            (f[fo], f[fo + 1], f[fo + 2]) = (op, if on { 1.0 } else { 0.0 }, now);
            (f[fo + 3], f[fo + 4], f[fo + 5]) = (tx, if on { 0.0 } else { sh }, now);
            h.cb_i[io + 4] = on as i64;
        };
        if self.cb_i[io + 5] == 0 {
            (self.cb_i[io], self.cb_i[io + 4], self.cb_i[io + 5]) = (ser, 0, 1);
            (self.cb_f[fo + 3], self.cb_f[fo + 4]) = (sh, sh);
        } else if ser != self.cb_i[io] {
            self.cb_i[io] = ser;
            if ser > 0 {
                let (hits, dmg, sc) = (self.model.hv(o + 10), self.model.hv(o + 11), round_div(self.model.hv(o + 12), 10));
                (self.cb_i[io + 1], self.cb_i[io + 2], self.cb_i[io + 3]) = (hits, dmg, sc);
                (self.cb_f[fo + 6], self.cb_f[fo + 7]) = (if self.reduced { -1e30 } else { now }, now);
                if self.cb_i[io + 4] == 0 {
                    go_to(self, true);
                }
            }
        }
        if self.cb_i[io + 4] == 1 && !self.model.practice_p() && now - self.cb_f[fo + 7] > 1.2 {
            go_to(self, false);
        }
    }

    /// port: LHUD-COMBO — side SIDE's combo: the count on the blood slash, HITS, the DMG / SCALE line, under its plate.
    pub(crate) fn combo(&mut self, out: &mut FrameOut, side: usize) {
        let now = self.now();
        let l = self.lay;
        let (u, w, h, st, phone) = (l.u(1.0), l.w(), l.h(), l.inset(0), l.portrait());
        let (fo, io) = (8 * side, 6 * side);
        let deck = self.model.deck_p();
        let left = phone && deck && self.model.left_p();
        let right_al = if left { side == 0 } else { side == 1 };
        let (op0, txu) = self.combo_go(side, now);
        let op = op0 * self.layer_op(0);
        if op <= 0.002 {
            return;
        }
        let (hits, dmg, sc) = (self.cb_i[io + 1], self.cb_i[io + 2], self.cb_i[io + 3]);
        let (ns, hs, ds) = (6.2 * u, 1.5 * u, 0.95 * u);
        let p = &mut self.p;
        let (crowh, amax) = p.row_h(&[(F_DISPLAY, ns, 0.8), (F_DISPLAY, hs, 1.0)]);
        let ad = p.line_baseline(F_MONO, ds, 1.0);
        let boxh = (crowh + 0.2 * u) + ds;
        let right = w - 2.6 * u;
        let ctop = if !phone {
            16.4 * u + st
        } else if side == 1 {
            20.5 * u + st
        } else if deck {
            (deck_bottom(h, self.model.hv(31), true) - 9.6 * u) - boxh
        } else {
            (deck_bottom(h, 0, false) - 19.0 * u) - boxh
        };
        p.pen(0.0, 0.0, ns);
        p.measure_int(hits, F_DISPLAY);
        let wn = p.pen.width;
        let wh = p.text_w("HITS", F_DISPLAY, hs, 0.18);
        let mut wd = 0.0;
        p.pen(0.0, 0.0, ds).spacing(0.1);
        p.measure("DMG ", F_MONO);
        wd += p.pen.width;
        p.measure_int(dmg, F_MONO);
        wd += p.pen.width;
        p.measure(" · SCALE ", F_MONO);
        wd += p.pen.width;
        p.measure_int(sc, F_MONO);
        wd += p.pen.width;
        p.measure("%", F_MONO);
        wd += p.pen.width;
        let cw = (wn + 0.6 * u) + wh;
        let cx = if right_al { right - cw } else { 2.6 * u };
        let base = ctop + amax;
        let tx = txu * u;
        let sbw = if right_al { cw } else { f_max(cw, wd) };
        let (sx, sw, sy, shh) = (cx - 0.06 * sbw, 1.2 * sbw, ctop + 0.44 * crowh, 0.34 * crowh);
        let (oy, k) = (sy + 0.5 * shh, 0.4452);
        let c = &self.c;
        let pts = &mut self.pts;
        p.reset();
        p.xform(0.0, 0.0, 1.0, 1.0, 0.0, tx, 0.0, op);
        for (i, (x, y)) in [(0.0f32, 0.3f32), (1.0, 0.0), (0.96, 1.0), (0.02, 0.8)].into_iter().enumerate() {
            let yy = sy + shh * y;
            (pts[2 * i], pts[2 * i + 1]) = ((sx + sw * x) - k * (yy - oy), yy);
        }
        p.clip(-1e5, -1e5, 1e5, 1e5, 0.0, 1.0, 0);
        p.poly(out, &pts[..8], c.slash, c.slash);
        let e = ease(EASE_SNAP, (now - self.cb_f[fo + 6]) / 0.24);
        let s = 1.5 + -0.5 * e;
        let rot = -0.10472 * (1.0 - e);
        let (bx, byc) = (cx + 0.5 * wn, (base - amax) + 0.4 * ns);
        p.xform(bx, byc, s, s, rot, tx, 0.0, op);
        p.pen(cx, base + 0.25 * u, ns).skew(0.25);
        p.pen.x = cx + 0.25 * u;
        p.int(out, hits, F_DISPLAY, c.blood);
        p.pen(cx, base, ns).skew(0.25);
        p.int(out, hits, F_DISPLAY, c.paper);
        p.xform(0.0, 0.0, 1.0, 1.0, 0.0, tx, 0.0, op);
        p.pen(ffl((cx + wn) + 0.6 * u), ffl(base), hs).spacing(0.18).edge(0.53);
        p.text(out, "HITS", F_DISPLAY, c.paper);
        let dx = if right_al { right - wd } else { cx };
        let dy = ((ctop + crowh) + 0.2 * u) + ad;
        p.pen(ffl(dx), ffl(dy), ds).spacing(0.1);
        p.text(out, "DMG ", F_MONO, c.steel);
        p.int(out, dmg, F_MONO, c.paper);
        p.text(out, " · SCALE ", F_MONO, c.steel);
        p.int(out, sc, F_MONO, c.paper);
        p.text(out, "%", F_MONO, c.paper);
        p.reset();
    }

    /// port: LHUD-CALLOUT-UPDATE — a new callout serial (V o+14): on (opacity .2 s, hd-cut .32 s), off 1.5 s later; the first serial
    /// seen is not shown.
    pub(crate) fn callout_update(&mut self, side: usize) {
        let (now, o, fo, io) = (self.now(), side_o(side), 4 * side, 3 * side);
        let ser = self.model.hv(o + 14);
        let go_to = |f: &mut [f32; 8], to: f32| {
            f[fo] = tw(1, f[fo], f[fo + 1], f[fo + 2], 0.2, now);
            (f[fo + 1], f[fo + 2]) = (to, now);
        };
        let iv = &mut self.cl_i;
        if iv[io + 2] == 0 {
            (iv[io], iv[io + 2]) = (ser, 1);
        } else if ser != iv[io] {
            iv[io] = ser;
            if ser > 0 {
                go_to(&mut self.cl_f, 1.0);
                self.cl_f[fo + 3] = if self.reduced { -1e30 } else { now };
                (iv[io + 1], iv[6 + side]) = (1, self.model.hv(o + 28));
            }
        }
        if iv[io + 1] == 1 && now - self.cl_f[fo + 3] > 1.5 {
            go_to(&mut self.cl_f, 0.0);
            iv[io + 1] = 0;
        }
    }

    /// port: LHUD-CALLOUT — side SIDE's move name under its plate: the kanji and the romaji on one baseline (P2 from the right),
    /// revealed left to right (hd-cut), a scaled SP segment's dim mark after.
    pub(crate) fn callout(&mut self, out: &mut FrameOut, side: usize) {
        let now = self.now();
        let fo = 4 * side;
        let f = &self.cl_f;
        let op = tw(1, f[fo], f[fo + 1], f[fo + 2], 0.2, now) * self.layer_op(0);
        if op <= 0.002 {
            return;
        }
        let l = self.lay;
        let (u, h, st, phone) = (l.u(1.0), l.h(), l.inset(0), l.portrait());
        let deck = self.model.deck_p();
        let left = phone && deck && self.model.left_p();
        let rev = if left { side == 0 } else { side == 1 };
        let sd = &self.sides[side];
        let (kan, rom) = (sd.kan, sd.rom.as_str());
        let p = &mut self.p;
        let kz = 1.9 * u;
        let rz = if kan.is_some() { 0.95 * u } else { 1.5 * u };
        let (rowh, amax) = if kan.is_some() { p.row_h(&[(F_KANJI, kz, 1.0), (F_DISPLAY, rz, 1.0)]) } else { p.row_h(&[(F_DISPLAY, rz, 1.0)]) };
        let wk = kan.map_or(0.0, |k| p.text_w(k, F_KANJI, kz, 0.0));
        let wr = p.text_w(rom, F_DISPLAY, rz, 0.28);
        let gap = if kan.is_some() { 0.7 * u } else { 0.0 };
        let sc = self.cl_i[6 + side];
        let mark = (sc < 950).then(|| SCALE_MARKS[(round_div(sc, 100) - 5).clamp(0, 4) as usize]);
        let mz = 0.8 * u;
        let wm = mark.map_or(0.0, |m| p.text_w(m, F_MONO, mz, 0.08));
        let gm = if mark.is_some() { 0.7 * u } else { 0.0 };
        let tw0 = (((wk + gap) + wr) + gm) + wm;
        let top = if !phone {
            13.6 * u + st
        } else if side == 1 {
            17.0 * u + st
        } else if deck {
            (deck_bottom(h, self.model.hv(31), true) - 6.4 * u) - rowh
        } else {
            (deck_bottom(h, 0, false) - 15.5 * u) - rowh
        };
        let x0 = if rev { (l.w() - 2.6 * u) - tw0 } else { 2.6 * u };
        let by = ffl(top + amax);
        let cut = ease(EASE_OUT, (now - self.cl_f[fo + 3]) / 0.32);
        let c = &self.c;
        p.reset();
        p.opacity(op);
        p.scissor(x0 - u, top - u, (x0 + cut * (tw0 + u)) + if cut >= 1.0 { u } else { 0.0 }, (top + rowh) + u);
        let xk = if rev { (x0 + tw0) - wk } else { x0 };
        let xr = if rev { (x0 + wm) + gm } else { (x0 + wk) + gap };
        let xm = if rev { x0 } else { (xr + wr) + gm };
        if let Some(k) = kan {
            p.pen(ffl(xk), by, kz);
            p.text(out, k, F_KANJI, c.paper);
        }
        p.pen(ffl(xr), by, rz).spacing(0.28);
        p.text(out, rom, F_DISPLAY, if kan.is_some() { c.steel } else { c.paper });
        if let Some(m) = mark {
            p.pen(ffl(xm), by, mz).spacing(0.08);
            p.text(out, m, F_MONO, c.scale_mark);
        }
        p.reset();
    }

    /// port: LHUD-PROMPT-UPDATE — V2 kind (0 none, 1 hold SP, 2 SP · AS n, 3 Burst, 4 awaken: not on the phone's deck), V3 arg; the
    /// text kept through the fade; the Kikon hold ring restarted when kind 1 begins.
    pub(crate) fn prompt_update(&mut self) {
        let (now, rm) = (self.now(), self.reduced);
        let mut k = self.model.hv(2);
        if k == 4 && self.lay.portrait() && self.model.deck_p() {
            k = 0;
        }
        if k > 0 {
            (self.pr_i[0], self.pr_i[1]) = (k, self.model.hv(3));
            self.pr_rom.clear();
            self.pr_rom.push_str(self.model.hstr(9));
            self.pr_key.clear();
            self.pr_key_on = k != 4;
            if self.pr_key_on {
                self.pr_key.push_str(self.model.hstr(8));
            }
        }
        if k == 1 && self.pr_i[2] != 1 {
            self.pr_t = [now, self.model.hv(3).max(1) as f32 / 60.0];
        }
        self.pr_i[2] = k;
        self.pr_f.to(0, if k > 0 { 1.0 } else { 0.0 }, now, 0.2, EASE, 0.0, rm);
        self.pr_f.to(1, if k > 0 { 0.0 } else { 1.0 }, now, 0.3, EASE_OUT, 0.0, rm);
    }

    /// port: LHUD-PROMPT-SUB — the prompt's second line at X Y, SZ px; DRAW false: its width into the pen's.
    #[allow(clippy::too_many_arguments)]
    fn prompt_sub(&mut self, out: &mut FrameOut, k: i64, a: i64, kan: Option<&str>, draw: bool, sz: f32, x: f32, y: f32) {
        let (p, steel, rom) = (&mut self.p, self.c.steel, self.pr_rom.as_str());
        p.pen(x, y, sz).spacing(0.16);
        let mut w = 0.0;
        // a text (Ok) or an integer (Err) run, drawn or measured
        let mut t = |p: &mut super::paint::Paint, out: &mut FrameOut, r: Result<&str, i64>| match (draw, r) {
            (true, Ok(s)) => p.text(out, s, F_MONO, steel),
            (true, Err(n)) => p.int(out, n, F_MONO, steel),
            (false, r) => {
                match r {
                    Ok(s) => p.measure(s, F_MONO),
                    Err(n) => p.measure_int(n, F_MONO),
                }
                w += p.pen.width;
            }
        };
        match k {
            1 => {
                t(p, out, Ok("KIKON · 毀魂 "));
                t(p, out, Err(a));
                t(p, out, Ok("F"));
            }
            2 => {
                t(p, out, Ok("J HIT → "));
                if let Some(k) = kan {
                    t(p, out, Ok(k));
                    t(p, out, Ok(" · "));
                }
                t(p, out, Ok(rom));
            }
            3 => t(p, out, Ok(if a == 2 { "ORANGE · 爆氣" } else { "BLUE · 爆氣" })),
            _ => t(p, out, Ok("HOLD 爆 · 覺醒 READY")),
        }
        if !draw {
            p.pen.width = w;
        }
    }

    /// LHUD-MOVE-KANJI-CACHED: the kanji of the prompt's AS romaji, looked up only when the string changed.
    fn prompt_kanji(&mut self) -> Option<&'d str> {
        let c = &mut self.pr_kc;
        if !c.2 || c.0 != self.pr_rom {
            c.0.clear();
            c.0.push_str(&self.pr_rom);
            c.1 = self.d.move_kanji(&self.pr_rom);
            c.2 = true;
        }
        c.1
    }

    /// port: LHUD-PROMPT — what a press can do now: the words over the line, the Kikon's hold ring (毀) before them; a desktop:
    /// centred 5.5u over the bottom with the key cap; the phone: over the deck, 2.6u from the right.
    pub(crate) fn prompt(&mut self, out: &mut FrameOut) {
        let now = self.now();
        let op = self.pr_f.value(0, now, self.reduced) * self.layer_op(0);
        if op <= 0.002 {
            return;
        }
        let l = self.lay;
        let (u, w, h, phone, dpr) = (l.u(1.0), l.w(), l.h(), l.portrait(), l.dpr());
        let (k, a) = (self.pr_i[0], self.pr_i[1]);
        let kan = self.prompt_kanji();
        let hold = self.pr_i[2] == 1;
        let (wz, sz) = (1.3 * u, 0.65 * u);
        let what = match k {
            1 => "HOLD SP",
            2 => "SP · AS",
            3 => if a == 2 { "CHAIN" } else { "BURST" },
            _ => "AWAKEN",
        };
        let mut ww = self.p.text_w(what, F_DISPLAY, wz, 0.24);
        ww += if k == 2 {
            self.p.pen(0.0, 0.0, wz).spacing(0.24);
            self.p.measure_int(a, F_DISPLAY);
            self.p.pen.width
        } else {
            0.0
        };
        self.prompt_sub(out, k, a, kan, false, sz, 0.0, 0.0);
        let sw = self.p.pen.width;
        let key = !phone && self.pr_key_on && !self.pr_key.is_empty();
        let kz = 0.95 * u;
        let capw = if key { (self.p.text_w(&self.pr_key, F_MONO, kz, 0.08) + 1.6 * u) + 2.0 * dpr } else { 0.0 };
        let caph = (kz + 1.1 * u) + 4.0 * dpr;
        let bw = f_max(ww, sw);
        let ringw = if hold { 3.2 * u + u } else { 0.0 };
        let capg = if key { capw + u } else { 0.0 };
        let boxw = (ringw + capg) + bw;
        let boxh = f_max(if key { caph } else { 0.0 }, if hold { 3.2 * u } else { 2.3 * u });
        let deck = self.model.deck_p();
        let left = phone && deck && self.model.left_p();
        let x0 = if !phone { 0.5 * (w - boxw) } else if left { 2.6 * u } else { (w - 2.6 * u) - boxw };
        let bottom = if !phone {
            h - 5.5 * u
        } else if deck {
            deck_bottom(h, self.model.hv(31), true) - 3.0 * u
        } else {
            0.96 * h - 28.0 * u
        };
        let y0 = (bottom - boxh) + u * self.pr_f.value(1, now, self.reduced);
        let cy = y0 + 0.5 * boxh;
        let (tx, ty) = ((x0 + ringw) + capg, cy - 1.15 * u);
        let (p, c) = (&mut self.p, &self.c);
        p.reset();
        p.opacity(op);
        if hold {
            let rr = 3.2 * u * (15.9 / 36.0);
            let th = 3.2 * u * (3.0 / 36.0);
            let rcx = x0 + 1.6 * u;
            let f = f_min(1.0, (now - self.pr_t[0]) / f_max(0.001, self.pr_t[1]));
            let gz = 1.25 * u;
            p.ellipse(out, rcx, cy, rr + 0.5 * th, rr + 0.5 * th, c.ringbg, Ell { thick: th, ..Ell::default() });
            if f > 0.0 {
                p.ellipse(out, rcx, cy, rr + 0.5 * th, rr + 0.5 * th, c.blood, Ell { thick: th, frac: f, ..Ell::default() });
            }
            p.pen(0.0, 0.0, gz);
            p.measure("毀", F_KANJI);
            let gx = rcx - 0.5 * p.pen.width;
            let gy = (cy - 0.5 * gz) + p.line_baseline(F_KANJI, gz, 1.0);
            p.pen(gx, gy, gz);
            p.text(out, "毀", F_KANJI, c.paper);
        }
        if key {
            let (kx, ky, r) = (x0 + ringw, cy - 0.5 * caph, 3.0 * dpr);
            p.rbox(out, kx + 0.5 * capw, cy, 0.5 * capw, 0.5 * caph, r, 1.0, 0.0, c.hkey);
            p.rbox(out, kx + 0.5 * capw, cy, 0.5 * capw - 0.5 * dpr, 0.5 * caph - 0.5 * dpr, r, 1.0, dpr, c.steel);
            p.rect(out, kx + r, (ky + caph) - 3.0 * dpr, capw - 2.0 * r, 3.0 * dpr, c.steel, None);
            let by = ffl(((ky + dpr) + 0.55 * u) + p.line_baseline(F_MONO, kz, 1.0));
            p.pen(ffl((kx + 0.8 * u) + dpr), by, kz).spacing(0.08);
            p.text(out, &self.pr_key, F_MONO, c.paper);
        }
        let col = match k {
            4 => c.reiatsu,
            3 => c.blood,
            _ => c.paper,
        };
        let by = ffl(ty + p.line_baseline(F_DISPLAY, wz, 1.0));
        p.pen(ffl(tx), by, wz).spacing(0.24).edge(0.47);
        p.text(out, what, F_DISPLAY, col);
        if k == 2 {
            p.int(out, a, F_DISPLAY, col);
        }
        let sy = ffl(((ty + wz) + 0.35 * u) + p.line_baseline(F_MONO, sz, 1.0));
        self.prompt_sub(out, k, a, kan, true, sz, ffl(tx), sy);
        self.p.reset();
    }

    /// port: LHUD-FX-ADD — start an ink in the next slot of the ring (the oldest is reused).
    #[allow(clippy::too_many_arguments)]
    pub(crate) fn fx_add(&mut self, kind: i64, word: i64, x: f32, y: f32, len: f32, ang: f32) {
        let n = self.fx_i[2 * FX_N] as usize;
        let o = 6 * n;
        (self.fx_i[2 * n], self.fx_i[2 * n + 1]) = (kind, word);
        self.fx_f[o..o + 5].copy_from_slice(&[self.p.ui_clock, x, y, len, ang]);
        self.fx_i[2 * FX_N] = ((n + 1) % FX_N) as i64;
    }

    /// port: LHUD-FX-UPDATE — a new touch event (V5 serial; the first seen only recorded): its ripple / trail and word; the hold ring
    /// (V11) shown and restarted when it appears.
    pub(crate) fn fx_update(&mut self) {
        let b = 2 * FX_N;
        let ser = self.model.hv(5);
        let (w, h) = (self.lay.w(), self.lay.h());
        let hv = |k: usize| self.model.hv(k) as f32;
        if ser != self.fx_i[b + 1] {
            if self.fx_i[b + 1] != -1 && ser > 0 && !self.reduced && self.model.deck_p() {
                let k = self.model.hv(6);
                let (x, y) = ((w * hv(7)) / 1000.0, (h * hv(8)) / 1000.0);
                let (mut dx, mut dy) = ((w * hv(9)) / 1000.0, (h * hv(10)) / 1000.0);
                match k {
                    1 | 3 => {
                        self.fx_add(if k == 3 { 2 } else { 1 }, 0, x, y, 0.0, 0.0);
                        self.fx_add(4, if k == 3 { 1 } else { 0 }, x, y, 0.0, 0.0);
                    }
                    2 | 4 | 6 => {
                        let mut len = f_max(1.0, f_sqrt(dx * dx + dy * dy));
                        let mn = 0.2 * w;
                        if len < mn {
                            (dx, dy, len) = (dx * (mn / len), dy * (mn / len), mn);
                        }
                        self.fx_add(3, 0, x - dx, y - dy, len, f_atan2(dy, dx));
                        self.fx_add(4, if k == 4 { 2 } else if k == 6 { 3 } else if dy > f_abs(dx) { 4 } else { 5 }, x, y, 0.0, 0.0);
                    }
                    7 => self.fx_add(4, 6, x, y, 0.0, 0.0),
                    _ => {}
                }
            }
            self.fx_i[b + 1] = ser;
        }
        let ring = self.model.hv(11) == 1 && self.model.deck_p();
        if ring && self.fx_i[b + 2] == 0 {
            self.fx_ring = [self.p.ui_clock, (w * self.model.hv(12) as f32) / 1000.0, (h * self.model.hv(13) as f32) / 1000.0];
        }
        self.fx_i[b + 2] = ring as i64;
    }

    /// port: LHUD-WORD — a gesture word centred on X, rising from Y (hd-gname) from T0.
    fn word(&mut self, out: &mut FrameOut, word: usize, x: f32, y: f32, t0: f32) {
        let (now, rm, u, dpr) = (self.now(), self.reduced, self.lay.u(1.0), self.lay.dpr());
        let gz = 2.4 * u;
        let op = tween_value(&self.tw.gname, t0, now, 0, rm);
        let dy = gz * tween_value(&self.tw.gname_y, t0, now, 0, rm);
        let (s, ck) = self.d.words[word];
        let (p, c) = (&mut self.p, &self.c);
        let ww = p.text_w(s, F_DISPLAY, gz, 0.2);
        if op > 0.002 {
            p.push();
            p.opacity(op);
            let bx = ffl(x - 0.5 * ww);
            let by = ffl((y + dy) + p.line_baseline(F_DISPLAY, gz, 1.0));
            p.pen(bx, by + 2.0 * dpr, gz).spacing(0.2);
            p.text(out, s, F_DISPLAY, c.word_shadow);
            p.pen(bx, by, gz).spacing(0.2);
            p.text(out, s, F_DISPLAY, match ck {
                1 => c.blood,
                2 => c.reiatsu,
                _ => c.paper,
            });
            p.pop();
        }
    }

    /// port: LHUD-FX — the touch ink over everything (ripples, brush trails, the words; the Kikon hold ring under the thumb). Drawn
    /// with the phone's deck only (Task 7 calls it).
    pub fn touch_ink(&mut self, out: &mut FrameOut) {
        let (now, rm, u, dpr) = (self.now(), self.reduced, self.lay.u(1.0), self.lay.dpr());
        self.p.reset();
        if self.fx_i[2 + 2 * FX_N] == 1 {
            let rr = 7.0 * u * (15.9 / 18.0);
            let th = 14.0 * u * (3.0 / 36.0);
            let f = f_min(1.0, (now - self.fx_ring[0]) / 0.6);
            if f > 0.0 {
                let (x, y) = (self.fx_ring[1], self.fx_ring[2]);
                self.p.ellipse(out, x, y, rr + 0.5 * th, rr + 0.5 * th, self.c.blood, Ell { thick: th, frac: f, ..Ell::default() });
            }
        }
        for n in 0..FX_N {
            let (k, o) = (self.fx_i[2 * n], 6 * n);
            let (t0, x, y) = (self.fx_f[o], self.fx_f[o + 1], self.fx_f[o + 2]);
            if !(k > 0 && now - t0 < 0.9) {
                continue;
            }
            match k {
                1 | 2 => {
                    let s = tween_value(&self.tw.ink, t0, now, 0, rm);
                    let op = tween_value(&self.tw.ink, t0, now, 1, rm);
                    let r = 8.0 * u;
                    if op > 0.002 {
                        let col = alpha(if k == 2 { self.c.blood } else { self.c.paper }, op);
                        self.p.ellipse(out, x, y, s * r, s * r, col, Ell { thick: s * 2.0 * dpr, ..Ell::default() });
                    }
                }
                3 => {
                    let (len, ang) = (self.fx_f[o + 3], self.fx_f[o + 4]);
                    let op = tween_value(&self.tw.trail, t0, now, 0, rm);
                    let cl = tween_value(&self.tw.trail_cut, t0, now, 0, rm);
                    let (th, hl) = (0.8 * u, 0.5 * len);
                    if op > 0.002 {
                        let (p, c, pts) = (&mut self.p, &self.c, &mut self.pts);
                        p.push();
                        p.transform(x, y, Xf { rot: ang, ..Xf::default() });
                        p.opacity(op);
                        p.scissor(x, (y - th) - 1.0, x + cl * len, (y + th) + 1.0);
                        for i in 0..9 {
                            let a = 0.19635 * i as f32;
                            (pts[2 * i], pts[2 * i + 1]) = ((x + hl) + hl * f_sin(a), y - th * f_cos(a));
                        }
                        pts[18..22].copy_from_slice(&[x, y + th, x, y - th]);
                        p.clip(-1e6, -1e6, 1e6, 1e6, 0.0, 1.0, 0);
                        p.grad(x, 0.0, x + len, 0.0);
                        p.poly(out, &pts[..22], c.trail0, c.paper);
                        p.pop();
                    }
                }
                4 => self.word(out, self.fx_i[2 * n + 1] as usize, x, y, t0),
                _ => {}
            }
        }
        self.p.reset();
    }
}
