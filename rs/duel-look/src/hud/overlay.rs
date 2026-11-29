//! port: duel/lisp/lhud-overlay.lisp — the battle's overlays: the dimmed scene under the pause, the intro card (letterbox, the
//! fighter's vertical name column revealed by hd-brush, his reading and line, the VS bar), READY / 斬 with the slash line, the finish
//! (決着 / 時間切れ, the blood splat, K.O. / TIME / DRAW, the winner with his Konpaku, best combo and Kikons), the pause (止 with its
//! blot, the torn paper strip and its rows, each row a hot box 700 + row). Each overlay: a system (…_update) and a view.
use super::battle::Hud;
use super::data;
use super::layout::fl_round;
use super::model::{col_mix, ffl, side_o, tw, F_DISPLAY, F_KANJI, F_MONO, F_SANS};
use super::paint::BIG_PX;
use super::shapes::Xf;
use super::text::Align;
use super::tween::{tween_value, EASE_CUT, EASE_OUT};
use crate::draw::frame::FrameOut;
use duel_sim::math::{f_max, f_min};

/// LHUD-WORDS: S split at its spaces (empty words dropped), as byte ranges.
fn words(s: &str, out: &mut ([(u16, u16); 24], usize)) {
    out.1 = 0;
    let mut i = 0;
    for w in s.split(' ') {
        if !w.is_empty() && out.1 < out.0.len() {
            out.0[out.1] = (i as u16, (i + w.len()) as u16);
            out.1 += 1;
        }
        i += w.len() + 1;
    }
}

impl<'d> Hud<'d> {
    /// port: LHUD-DIM — the paused scene's brightness(.45) as an ink rect of .55 over the scene, on the canvas grade's .5 s ease-out.
    pub(crate) fn dim(&mut self, out: &mut FrameOut) {
        let g = self.layer_op(3);
        if g > 0.002 {
            let (w, h) = (self.lay.w(), self.lay.h());
            self.p.reset();
            self.p.opacity(g);
            self.p.rect(out, 0.0, 0.0, w, h, self.c.dim, None);
            self.p.reset();
        }
    }

    /// port: LHUD-INTRO-UPDATE — the card is on while the intro shows its phases 1-3 (V14) on the HUD's layer (V0 32); a new phase
    /// 1 / 2 restarts the name column with the fighter's full name, reading (S30) and line (S31); phase 3 restarts the slash and READY;
    /// phase 4 (or a skipped intro) hides READY and restarts 斬 (and the slash unless READY ran). FRESH: the letterbox at once.
    pub(crate) fn intro_update(&mut self, fresh: bool) {
        let (now, red) = (self.now(), self.reduced);
        let ph = self.model.hv(14);
        let pp = self.ov_i[2];
        let intro = (1..=3).contains(&ph) && self.model.hv(0) & 32 != 0;
        if intro && self.ov_i[0] != 1 {
            self.ov_t[0] = if fresh { -1e30 } else { now };
        }
        self.ov_i[0] = intro as i64;
        if intro && ph <= 2 && self.ov_i[1] != ph {
            let side = if ph == 2 { 1 } else { 0 };
            let sd = &self.sides[side];
            data::full_name(sd.entry, &sd.label, &mut self.ov_s[0]);
            self.ov_s[1].clear();
            self.ov_s[1].push_str(self.model.hstr(30));
            self.d.cry_line(self.model.hstr(31), &mut self.ov_s[2]);
            self.ov_t[1] = now;
            words(&self.ov_s[1], &mut self.ov_w[0]);
            words(&self.ov_s[2], &mut self.ov_w[1]);
        }
        if (1..=2).contains(&ph) {
            self.ov_i[1] = ph;
        }
        if ph == 3 && pp != 3 && !red {
            (self.ov_t[4], self.ov_t[2]) = (now, now);
        }
        if (ph == 4 && pp != 4) || (ph == 0 && (1..=3).contains(&pp)) {
            self.ov_t[2] = -1e30;
            if !red {
                self.ov_t[3] = now;
                if pp != 3 {
                    self.ov_t[4] = now;
                }
            }
        }
        if ph == 0 {
            self.ov_i[1] = 0;
        }
        self.ov_i[2] = ph;
    }

    /// port: LHUD-VWORDS — a vertical-rl item of the words W (0 the reading, 1 the line) packed into columns at most MX long, from the
    /// right edge RIGHT leftwards, a line height apart, from TOP, spacing SP em; DRAW false only measures. (its length, its columns,
    /// its longest word).
    #[allow(clippy::too_many_arguments)]
    fn vwords(&mut self, out: &mut FrameOut, w: usize, face: i32, col: [f32; 4], draw: bool, right: f32, top: f32, size: f32, sp: f32, mx: f32) -> (f32, f32, f32) {
        let p = &mut self.p;
        p.pen(0.0, 0.0, size).spacing(sp);
        p.measure_vertical(" ", face);
        let spc = p.pen.width;
        let (mut y, mut len, mut minw, mut k) = (0.0f32, 0.0f32, 0.0f32, 0i64);
        let (ws, n) = self.ov_w[w];
        let s = self.ov_s[1 + w].as_str();
        for &(a, b) in &ws[..n] {
            let wd = &s[a as usize..b as usize];
            p.pen(0.0, 0.0, size).spacing(sp);
            p.measure_vertical(wd, face);
            let wl = p.pen.width;
            minw = f_max(minw, wl);
            if y > 0.0 && (y + spc) + wl > mx + 0.5 {
                k += 1;
                y = 0.0;
            }
            if y > 0.0 {
                y += spc;
            }
            if draw {
                p.pen(right - size * (0.5 + k as f32), top + y, size).spacing(sp);
                p.vertical(out, wd, face, col);
            }
            y += wl;
            len = f_max(len, y);
        }
        (len, if n > 0 { (k + 1) as f32 } else { 0.0 }, minw)
    }

    /// port: LHUD-INTRO — the intro card: the letterbox, the name column (P1's from the right, P2's from the left) revealed by
    /// hd-brush with the reading, a blood line and the line beside it, the VS bar.
    pub(crate) fn intro(&mut self, out: &mut FrameOut) {
        if self.ov_i[0] != 1 {
            return;
        }
        let (now, rm) = (self.now(), self.reduced);
        let l = self.lay;
        let (u, w, h, dpr, phone) = (l.u(1.0), l.w(), l.h(), l.dpr(), l.portrait());
        let lb = if rm { 1.0 } else { tw(EASE_CUT, 0.0, 1.0, self.ov_t[0], 0.5, now) };
        let left = self.ov_i[1] == 2;
        let c = self.c.black;
        self.p.reset();
        self.p.rect(out, 0.0, 0.0, w, 0.09 * h * lb, c, None);
        self.p.rect(out, 0.0, h - 0.09 * h * lb, w, 0.09 * h * lb, c, None);
        let (kz, rz, cz) = (7.2 * u, 1.5 * u, 0.9 * u);
        let cryp = self.ov_w[1].1 > 0;
        let top = (if phone { 0.1 } else { 0.12 }) * h;
        let avail = h * (if phone { 0.52 } else { 0.76 }) - u;
        let (paper, steel, blood) = (self.c.paper, self.c.steel, self.c.blood);
        let (rl, _, rmin) = self.vwords(out, 0, F_DISPLAY, paper, false, 0.0, 0.0, rz, 0.5, 1e30);
        let (cl, cmin) = if cryp {
            let (cl, _, cmin) = self.vwords(out, 1, F_MONO, steel, false, 0.0, 0.0, cz, 0.3, 1e30);
            (cl, cmin)
        } else {
            (0.0, rmin)
        };
        let il = if cryp { 8.0 * u } else { 0.0 };
        let gaps = if cryp { 2.8 * u } else { 0.0 };
        let sum = (rl + il) + cl;
        let over = f_max(0.0, (sum + gaps) - avail);
        let rmx = f_max(rmin, rl - (over * rl) / f_max(sum, 1.0));
        let imx = il - (over * il) / f_max(sum, 1.0);
        let cmx = f_max(cmin, cl - (over * cl) / f_max(sum, 1.0));
        let rcols = self.vwords(out, 0, F_DISPLAY, paper, false, 0.0, 0.0, rz, 0.5, rmx).1;
        let ccols = if cryp { self.vwords(out, 1, F_MONO, steel, false, 0.0, 0.0, cz, 0.3, cmx).1 } else { 0.0 };
        let sidew = f_max(rcols * rz, f_max(ccols * cz, dpr));
        let colw = (kz + 1.2 * u) + sidew;
        let x0 = if left { (if phone { 0.06 } else { 0.08 }) * w } else { (if phone { 0.94 } else { 0.92 }) * w - colw };
        let kx = x0 + 0.5 * kz;
        let sr = x0 + colw;
        let sx = sr - 0.5 * sidew;
        let rev = tween_value(&self.tw.brush_kv, self.ov_t[1], now, 0, rm);
        let sop = tween_value(&self.tw.fade_side, self.ov_t[1], now, 0, rm);
        {
            let (p, kv) = (&mut self.p, self.ov_s[0].as_str());
            p.pen(0.0, top, kz).spacing(0.08);
            p.measure_vertical(kv, F_KANJI);
            if rev > 0.0 {
                p.scissor(-1e6, -1e6, 1e6, top + rev * p.pen.width);
                p.pen(kx, top + 6.0 * dpr, kz).spacing(0.08);
                p.vertical(out, kv, F_KANJI, self.c.shade45);
                p.pen(kx, top, kz).spacing(0.08);
                p.vertical(out, kv, F_KANJI, paper);
                p.reset();
            }
        }
        if sop > 0.002 {
            self.p.opacity(sop);
            let mut y = top + u;
            self.vwords(out, 0, F_DISPLAY, paper, true, sr, y, rz, 0.5, rmx);
            if cryp {
                y = (y + f_min(rl, rmx)) + 1.4 * u;
                self.p.rect(out, sx - 0.5 * dpr, y, dpr, imx, blood, None);
                y = (y + imx) + 1.4 * u;
                self.vwords(out, 1, F_MONO, steel, true, sr, y, cz, 0.3, cmx);
            }
            self.p.reset();
        }
        let op = tween_value(&self.tw.fade_vs, self.ov_t[0], now, 0, rm);
        if op > 0.002 {
            let (nz, vz) = (1.9 * u, 3.4 * u);
            let (p, c) = (&mut self.p, &self.c);
            let (a, b) = (self.sides[0].name.as_str(), self.sides[1].name.as_str());
            let (rowh, amax) = p.row_h(&[(F_DISPLAY, nz, 1.0), (F_DISPLAY, vz, 1.0)]);
            let base = (if phone { 0.88 } else { 0.86 }) * h - (rowh - amax);
            let mut x = 0.06 * w;
            let vk = vz / f_min(vz, BIG_PX);
            p.opacity(op);
            p.pen(ffl(x), ffl(base), nz).spacing(0.16);
            p.text(out, a, F_DISPLAY, c.paper);
            x = p.pen.x + 1.4 * u;
            p.push();
            p.transform(x, base, Xf { sx: vk, sy: vk, ..Xf::default() });
            p.pen(x, base, vz / vk).skew(0.25);
            p.text(out, "vs", F_DISPLAY, c.blood);
            x = (x + vk * (p.pen.x - x)) + 1.4 * u;
            p.pop();
            p.pen(ffl(x), ffl(base), nz).spacing(0.16);
            p.text(out, b, F_DISPLAY, c.steel);
        }
        self.p.reset();
    }

    /// One of READY / 斬 (LHUD-READY's WORD): ANIM from START, STR in FACE at SIZE px, SPACING em.
    #[allow(clippy::too_many_arguments)]
    fn ready_word(&mut self, out: &mut FrameOut, anim: usize, start: f32, s: &str, face: i32, size: f32, spacing: f32) {
        let (now, rm, w, h, dpr) = (self.now(), self.reduced, self.lay.w(), self.lay.h(), self.lay.dpr());
        let a = if anim == 0 { &self.tw.ready_r } else { &self.tw.ready_k };
        let (op, sc, bl) = (tween_value(a, start, now, 0, rm), tween_value(a, start, now, 1, rm), tween_value(a, start, now, 2, rm));
        if op <= 0.002 {
            return;
        }
        let (cx, cy) = (0.5 * w, 0.5 * h);
        let (p, c) = (&mut self.p, &self.c);
        let base = (cy - 0.5 * size) + p.line_baseline(face, size, 1.0);
        let soft = 1.0 + 2.0 * bl * dpr;
        p.reset();
        p.opacity(op);
        p.transform(cx, cy, Xf { sx: sc, sy: sc, ..Xf::default() });
        p.pen(0.0, 0.0, size).spacing(spacing);
        p.measure(s, face);
        let x = cx - 0.5 * p.pen.width;
        p.pen(x, base + 6.0 * dpr, size).spacing(spacing).soft(soft);
        p.text(out, s, face, c.shade5);
        p.pen(x, base, size).spacing(spacing).soft(soft);
        p.text(out, s, face, c.paper);
        p.reset();
    }

    /// port: LHUD-READY — READY and 斬 at the centre (hd-ready), the slash line (hd-slash).
    pub(crate) fn ready(&mut self, out: &mut FrameOut) {
        let (now, rm) = (self.now(), self.reduced);
        let l = self.lay;
        let (u, w, h, dpr) = (l.u(1.0), l.w(), l.h(), l.dpr());
        let t4 = self.ov_t[4];
        let a = &self.tw.slash;
        let (s, op, o) = (tween_value(a, t4, now, 0, rm), tween_value(a, t4, now, 1, rm), tween_value(a, t4, now, 2, rm));
        if op > 0.002 && s > 0.001 {
            let x0 = -0.1 * w;
            let ox = x0 + o * 1.2 * w;
            let cy = 0.5 * h;
            let p = &mut self.p;
            p.reset();
            p.opacity(op);
            p.transform(ox, cy + 1.5 * dpr, Xf { sx: s, rot: -0.13963, ..Xf::default() });
            p.rect(out, x0, cy, 1.2 * w, 3.0 * dpr, self.c.paper, None);
            p.reset();
        }
        self.ready_word(out, 0, self.ov_t[2], "READY", F_DISPLAY, 9.0 * u, 0.12);
        self.ready_word(out, 1, self.ov_t[3], "斬", F_KANJI, 15.0 * u, 0.0);
    }

    /// port: LHUD-FINISH-UPDATE — when V15 turns on (1 K.O., 2 TIME with a winner, 3 a draw) its words and the winner (V16) are taken
    /// and its animations start.
    pub(crate) fn finish_update(&mut self) {
        let fk = self.model.hv(15);
        if fk > 0 && fk != self.ov_i[3] {
            let wn = self.model.hv(16);
            let fs = &self.d.fin_strs;
            self.ov_fin = [fs[if fk == 1 { 0 } else { 1 }], fs[match fk {
                1 => 2,
                2 => 3,
                _ => 4,
            }], fs[if wn == 2 { 6 } else { 5 }]];
            self.ov_i[8] = wn;
            if self.ov_i[3] == 0 {
                self.ov_t[5] = self.now();
            }
        }
        self.ov_i[3] = fk;
    }

    /// port: LHUD-FINISH — the bottom 42 % darkened, 決着 / 時間切れ (vertical, hd-brush) over the blood splat, K.O. / TIME / DRAW, the
    /// winner bottom-left (hd-rise) with his Konpaku, best combo and Kikons.
    pub(crate) fn finish(&mut self, out: &mut FrameOut) {
        if self.ov_i[3] <= 0 {
            return;
        }
        let (now, rm, t0) = (self.now(), self.reduced, self.ov_t[5]);
        let l = self.lay;
        let (u, w, h, dpr, phone) = (l.u(1.0), l.w(), l.h(), l.dpr(), l.portrait());
        let hv = |k: usize| self.model.hv(k);
        let (p, c, tws) = (&mut self.p, &self.c, &self.tw);
        let tv = |a: &Vec<f32>, k: usize| tween_value(a, t0, now, k, rm);
        p.reset();
        p.rect(out, 0.0, 0.58 * h, w, 0.42 * h, c.fin0, Some(c.fin1));
        let (op, sc, rot) = (tv(&tws.splat, 0), tv(&tws.splat, 1), 0.017453 * tv(&tws.splat, 2));
        let sz = 8.0 * u;
        let (x0, y0) = (0.93 * w - sz, 0.06 * h);
        if op > 0.002 {
            let pts = &mut self.pts;
            for i in 0..14 {
                (pts[2 * i], pts[2 * i + 1]) = (x0 + sz * tws.splat_pts[2 * i], y0 + sz * tws.splat_pts[2 * i + 1]);
            }
            p.push();
            p.opacity(f_min(1.0, op));
            p.transform(x0 + 0.5 * sz, y0 + 0.5 * sz, Xf { sx: sc, sy: sc, rot, ..Xf::default() });
            p.clip(-1e6, -1e6, 1e6, 1e6, 0.0, 1.0, 0);
            p.centre(x0 + 0.5 * sz, y0 + 0.5 * sz);
            p.poly(out, &pts[..28], c.blood, c.blood);
            p.pop();
        }
        let kz = (if phone { 9.0 } else { 10.5 }) * u;
        let right = (if phone { 0.93 } else { 0.91 }) * w;
        let top = (if phone { 0.08 } else { 0.1 }) * h;
        let kx = right - 0.5 * kz;
        let s = self.ov_fin[0];
        let rev = tv(&tws.brush_kk, 0);
        if rev > 0.0 {
            p.pen(0.0, top, kz);
            p.measure_vertical(s, F_KANJI);
            p.scissor(-1e6, -1e6, 1e6, top + rev * p.pen.width);
            p.pen(kx, top + 8.0 * dpr, kz);
            p.vertical(out, s, F_KANJI, c.shade5);
            p.pen(kx, top, kz);
            p.vertical(out, s, F_KANJI, c.paper);
            p.reset();
        }
        let op = tv(&tws.fade_ko, 0);
        let oz = 1.1 * u;
        let right = (if phone { 0.93 } else { 0.91 }) * w - (if phone { 10.0 } else { 11.5 }) * u;
        if op > 0.002 {
            p.opacity(op);
            p.pen(right - 0.5 * oz, 0.12 * h, oz).spacing(0.6);
            p.vertical(out, self.ov_fin[1], F_MONO, c.paper);
            p.reset();
        }
        let (op, dy) = (tv(&tws.rise, 0), u * tv(&tws.rise, 1));
        if op > 0.002 {
            let (lz, nz, sz) = (0.8 * u, 4.6 * u, u);
            let x = ffl(0.06 * w);
            let wn = self.ov_i[8];
            let name = if wn == 2 { "DRAW" } else { self.sides[if wn == 1 { 1 } else { 0 }].name.as_str() };
            let (wo, lo) = (side_o(if wn == 1 { 1 } else { 0 }), side_o(if wn == 1 { 0 } else { 1 }));
            let bottom = (if phone { 0.88 } else { 0.87 }) * h + dy;
            let sh = 1.4 * sz;
            let y3 = bottom - sh;
            let y2 = (y3 - 0.6 * u) - 0.9 * nz;
            let y1 = (y2 - 0.6 * u) - lz;
            let fl = &self.d.fin_line;
            p.opacity(op);
            p.pen(x, ffl(y1 + p.line_baseline(F_MONO, lz, 1.0)), lz).spacing(0.3);
            p.text(out, self.ov_fin[2], F_MONO, c.steel);
            p.pen(x, ffl(y2 + p.line_baseline(F_DISPLAY, nz, 0.9)), nz).spacing(0.04);
            p.text(out, name, F_DISPLAY, c.paper);
            let base = ffl(y3 + p.line_baseline(F_SANS, sz, 1.4));
            p.pen(x, base, sz);
            let zh = |p: &mut super::paint::Paint, out: &mut FrameOut, s: &str| {
                p.pen(p.pen.x, base, sz);
                p.text(out, s, F_SANS, c.steel);
            };
            let num = |p: &mut super::paint::Paint, out: &mut FrameOut, n: i64| {
                p.pen(p.pen.x, base, sz);
                p.int(out, n, F_MONO, c.paper);
            };
            zh(p, out, fl[0]);
            num(p, out, hv(wo + 3).max(0));
            p.pen(p.pen.x, base, sz);
            p.text(out, fl[3], F_MONO, c.paper);
            num(p, out, hv(lo + 3).max(0));
            zh(p, out, fl[1]);
            num(p, out, hv(wo + 17).max(0));
            zh(p, out, fl[2]);
            num(p, out, hv(wo + 18).max(0));
        }
        self.p.reset();
    }

    /// port: LHUD-PAUSE-UPDATE — opening restarts hd-strip (and the phone's hd-fromtab); a new rows serial (V19) splits the rows (S10
    /// + i, V18 of them); each row's cursor (V17) eases in and out.
    pub(crate) fn pause_update(&mut self) {
        let (now, rm) = (self.now(), self.reduced);
        let paused = self.model.hv(0) & 4 != 0;
        let cur = self.model.hv(17);
        if paused && self.ov_i[4] != 1 {
            (self.ov_t[6], self.ov_t[7], self.ov_t[8]) = (now, self.mouse[0], self.mouse[1]);
        }
        self.ov_i[4] = paused as i64;
        if paused && self.model.hv(19) != self.ov_i[5] {
            let n = self.model.hv(18).clamp(0, 20) as usize;
            for i in 0..n {
                let r = &mut self.pz[i];
                let (has, zh) = self.d.pause_row(self.model.hstr(10 + i), &mut r.0, &mut r.1);
                (r.2, r.3) = (has, zh);
            }
            (self.ov_i[5], self.ov_i[7]) = (self.model.hv(19), n as i64);
        }
        for i in 0..20 {
            self.pz_tr.to(i, if i as i64 == cur { 1.0 } else { 0.0 }, now, 0.2, EASE_OUT, 0.0, rm);
        }
    }

    /// port: LHUD-PZ-MEASURE — each of the N pause rows' grid: the third column's width, the English wrapped in what is left (two
    /// lines at most) and the row's content height; their sum.
    #[allow(clippy::too_many_arguments)]
    fn pz_measure(&mut self, n: usize, cw: f32, enz: f32, zhz: f32, noz: f32, vaz: f32, vah: f32, u: f32, dpr: f32) -> f32 {
        let mut sum = 0.0;
        for i in 0..n {
            let (en, val, has, zh) = &self.pz[i];
            let c3 = if *has {
                (self.p.text_w(val, F_MONO, vaz, 0.12) + 1.2 * u) + 2.0 * dpr
            } else if let Some(z) = zh {
                self.p.text_w(z, F_SANS, zhz, 0.0)
            } else {
                0.0
            };
            let ew = (cw - 4.4 * u) - c3;
            let lines = if en.contains(' ') && self.p.text_w(en, F_DISPLAY, enz, 0.06) > ew { 2 } else { 1 };
            let m = &mut self.pz_m;
            m[3 * i] = f_max(enz * lines as f32, f_max(noz, if *has { vah } else if zh.is_some() { zhz } else { 0.0 }));
            (m[3 * i + 1], m[3 * i + 2]) = (c3, lines as f32);
            sum += m[3 * i];
        }
        sum
    }

    /// port: LHUD-PAUSE — 止 with its blood blot and the paper strip (hd-strip) with the eyebrow and the rows (the cursor's blood
    /// English shifted .6u), each row a hot box (700 + row). The phone: one column, 止 over the strip; with the deck it grows out of
    /// the clock tab (hd-fromtab).
    pub(crate) fn pause(&mut self, out: &mut FrameOut) {
        if self.model.hv(0) & 4 == 0 {
            return;
        }
        let (now, rm) = (self.now(), self.reduced);
        let l = self.lay;
        let (u, w, h, dpr, phone) = (l.u(1.0), l.w(), l.h(), l.dpr(), l.portrait());
        let t0 = self.ov_t[6];
        let n = self.ov_i[7] as usize;
        let long = n > 6;
        let rot = self.model.hv(0) & 64 != 0;
        let enz = u * if phone { if long { 2.0 } else { 2.6 } } else if long { 1.5 } else { 2.1 };
        let zhz = u * if phone { 1.3 } else { 0.95 };
        let noz = u * if phone { 1.0 } else { 0.75 };
        let vaz = u * if phone { 1.1 } else { 0.8 };
        let eyz = 0.8 * u;
        let padv = u * if long { 0.42 } else { 0.75 };
        let vah = (vaz + 0.7 * u) + 2.0 * dpr;
        let bz = u * if phone { 10.0 } else { 13.0 };
        let (bw, bh) = if phone { (bz, 0.9 * bz) } else { (0.9 * bz, bz) };
        let sw = if phone { w - 12.0 * u } else { f_min(46.0 * u, ((w - 16.0 * u) - bw) - 3.0 * u) };
        let rows = self.pz_measure(n, sw - 6.4 * u, enz, zhz, noz, vaz, vah, u, dpr);
        let inner = eyz + 0.8 * u + 0.4 * u + n as f32 * 2.0 * padv + (n.max(1) - 1) as f32 * dpr + rows;
        let sh = inner + 4.4 * u;
        let gtop = 0.5 * (h - ((bh + 2.0 * u) + sh));
        let bx = if phone { 6.0 * u } else { 8.0 * u };
        let by = if phone { gtop } else { 0.5 * (h - bh) };
        let sx = if phone { 6.0 * u } else { (bx + bw) + 3.0 * u };
        let sy = if phone { (gtop + bh) + 2.0 * u } else { 0.5 * (h - sh) };
        let deck = self.model.deck_p();
        let (p, c, tws, pts) = (&mut self.p, &self.c, &self.tw, &mut self.pts);
        p.reset();
        p.push();
        if phone && deck {
            let a = &tws.fromtab;
            let (tx, ty, s, o) = (tween_value(a, t0, now, 0, rm), tween_value(a, t0, now, 1, rm), tween_value(a, t0, now, 2, rm), tween_value(a, t0, now, 3, rm));
            p.transform(bx, by, Xf { sx: s, sy: s, dx: l.vw(tx), dy: l.vh(ty), ..Xf::default() });
            p.opacity(o);
        }
        let d = 0.4 * bw;
        let (ox, oy) = (((bx + bw) + 0.2 * bw) - d, by - 0.08 * bh);
        for i in 0..12 {
            (pts[2 * i], pts[2 * i + 1]) = (ox + d * tws.blot[2 * i], oy + d * tws.blot[2 * i + 1]);
        }
        p.clip(-1e6, -1e6, 1e6, 1e6, 0.0, 1.0, 0);
        p.centre(ox + 0.5 * d, oy + 0.5 * d);
        p.poly(out, &pts[..24], c.blot, c.blot);
        if phone {
            let base = by + p.line_baseline(F_KANJI, bz, 0.9);
            p.pen(bx, base + 6.0 * dpr, bz);
            p.text(out, "止", F_KANJI, c.shade5);
            p.pen(bx, base, bz);
            p.text(out, "止", F_KANJI, c.paper);
        } else {
            p.pen(bx + 0.5 * bw, by + 6.0 * dpr, bz);
            p.vertical(out, "止", F_KANJI, c.shade5);
            p.pen(bx + 0.5 * bw, by, bz);
            p.vertical(out, "止", F_KANJI, c.paper);
        }
        p.pop();
        let k = tween_value(&tws.strip, t0, now, 0, rm);
        let (cx0, cx1) = (sx + 3.4 * u, (sx + sw) - 3.0 * u);
        p.transform(sx, sy + 0.5 * sh, Xf { rot: -0.020944, ..Xf::default() });
        p.scissor(sx - 1.0, -1e6, sx + k * sw, 1e6);
        pts[..8].copy_from_slice(&[sx, sy + 0.02 * sh, sx + sw, sy, sx + 0.986 * sw, sy + 0.98 * sh, sx + 0.014 * sw, sy + sh]);
        p.clip(-1e6, -1e6, 1e6, 1e6, 0.0, 1.0, 0);
        p.poly(out, &pts[..8], c.paper, c.paper);
        let mut y = sy + 2.2 * u;
        p.pen(ffl(cx0), ffl(y + p.line_baseline(F_MONO, eyz, 1.0)), eyz).spacing(0.28);
        p.text(out, if rot { self.d.ey_rotate } else { self.d.ey_pause }, F_MONO, if rot { c.blood } else { c.pz_ey });
        y = ((y + eyz) + 0.8 * u) + 0.4 * u;
        let on_row = self.model.hv(17);
        for i in 0..n {
            let cur = self.pz_tr.value(i, now, rm);
            let on = i as i64 == on_row;
            let (en, val, has, zh) = &self.pz[i];
            let m = &self.pz_m;
            let rowc = m[3 * i];
            let lines = fl_round(m[3 * i + 2]);
            let rowh = rowc + 2.0 * padv;
            let mut cy = (y + padv) + 0.5 * rowc;
            if i > 0 {
                p.rect(out, cx0, y, cx1 - cx0, dpr, c.pz_rule, None);
                y += dpr;
                cy += dpr;
            }
            self.hot.add(700 + i as i32, cx0, y, cx1, y + rowh, &p.xf);
            p.pen(ffl(cx0), ffl((cy - 0.5 * noz) + p.line_baseline(F_MONO, noz, 1.0)), noz);
            p.int_tab(out, i as i64 + 1, F_MONO, if on { c.blood } else { c.pz_no }, 2);
            let ex = ffl(((cx0 + 2.4 * u) + u) + 0.6 * u * cur);
            let col = col_mix(c.ink, c.blood, cur);
            if lines > 1 {
                p.pen(ex, ffl(cy - 0.5 * enz * lines as f32), enz).spacing(0.06);
                p.paragraph(out, en, F_DISPLAY, col, ((cx1 - cx0) - 4.4 * u) - m[3 * i + 1], 1.0, Align::Start);
            } else {
                p.pen(ex, ffl((cy - 0.5 * enz) + p.line_baseline(F_DISPLAY, enz, 1.0)), enz).spacing(0.06);
                p.text(out, en, F_DISPLAY, col);
            }
            if *has {
                let vw = (p.text_w(val, F_MONO, vaz, 0.12) + 1.2 * u) + 2.0 * dpr;
                let vx = cx1 - vw;
                p.rbox(out, vx + 0.5 * vw, cy, 0.5 * vw - 0.5 * dpr, 0.5 * vah - 0.5 * dpr, 0.0, 1.0, dpr, c.ink);
                p.pen(ffl((vx + dpr) + 0.6 * u), ffl((cy - 0.5 * vaz) + p.line_baseline(F_MONO, vaz, 1.0)), vaz).spacing(0.12);
                p.text(out, val, F_MONO, c.ink);
            } else if let Some(z) = zh {
                p.pen(0.0, 0.0, zhz);
                p.measure(z, F_SANS);
                let zx = ffl(cx1 - p.pen.width);
                p.pen(zx, ffl((cy - 0.5 * zhz) + p.line_baseline(F_SANS, zhz, 1.0)), zhz);
                p.text(out, z, F_SANS, c.pz_ey);
            }
            y += rowh;
        }
        p.reset();
    }

    /// port: LHUD-PAUSE-POINTER — the pause rows' pointer presses as hud.js's listeners sent them, on last frame's hot boxes (700 +
    /// row): the mouse moved onto a row puts the cursor there (command 1); a click or a tap on a row puts it there and confirms (1,
    /// then 2). MOUSE the pointer, PRESSED a left click this frame, TAP a tap's place. Into OUT (WEBHUD-PAUSE-CMD's commands, which
    /// the flow applies: Task 5); their count.
    pub fn pause_pointer(&mut self, mouse: [f32; 2], pressed: bool, tap: Option<[f32; 2]>, out: &mut [(i64, i64); 5]) -> usize {
        let n = self.ov_i[7];
        let mut hov = (self.hot.hit(mouse[0], mouse[1]) - 700) as i64;
        let moved = mouse[0] != self.ov_t[7] || mouse[1] != self.ov_t[8];
        (self.ov_t[7], self.ov_t[8]) = (mouse[0], mouse[1]);
        if hov < 0 || hov >= n {
            hov = -1;
        }
        let mut k = 0;
        let mut push = |c: (i64, i64)| {
            out[k] = c;
            k += 1;
        };
        if moved && hov >= 0 && hov != self.ov_i[6] && hov != self.model.hv(17) {
            push((1, hov));
        }
        self.ov_i[6] = hov;
        if hov >= 0 && pressed {
            push((1, hov));
            push((2, 0));
        }
        if let Some(t) = tap {
            let r = (self.hot.hit(t[0], t[1]) - 700) as i64;
            if -1 < r && r < n {
                push((1, r));
                push((2, 0));
            }
        }
        k
    }
}
