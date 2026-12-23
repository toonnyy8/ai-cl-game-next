//! SELECT (DUEL_LISP_HUD §18, the user, 2026-12-22: 「選角界面目前越來越擁擠了，請改成滾動式捲軸讓視覺更加舒適，或是有其他 diegetic UI 的設計能使用也可以」):
//! the roster is one paper scroll unrolled across the window between two wooden rollers, a page a fighter, his kanji written on it in
//! ink; he stands before the page at the middle and leaves with it. A / D, a finger's drag, the wheel or a tap on his seal under the paper
//! turns it; a pick stamps the page. (Until then: lhud-menu-select.lisp's row of cards.)
//! Two layers: the back layer under the transparent scene (the world, the paper and what is written on it, so the fighter covers it), and
//! the front (the head, the seals, the last page's rows; on a phone the fighter's words, under the paper). `select_spot` gives MENU-CAMERA
//! the fighter's place from the same scroll.
use super::battle::Hud;
use super::layout::fl_round;
use super::menu::{lm_dw, lm_text, ED8, EK6, EM4, ES4, WD8};
use super::menu_data::sel_title;
use super::menu_geom::{self as geom, narrow_p, NC};
use super::model::{alpha, col_mix, ffl, F_DISPLAY, F_KANJI, F_MONO, F_SANS};
use super::shapes::{Ell, Xf};
use super::text::Align;
use super::tween::{EASE, EASE_OUT};
use crate::draw::frame::FrameOut;
use duel_sim::math::{f_abs, f_cos, f_floor, f_max, f_min, f_mod};

/// The scroll's own colours: aged washi (darker than the haori, so white cloth reads on it), its cloth edging, the rollers' wood.
const WASHI: [[f32; 4]; 2] = [[0.80, 0.77, 0.70, 1.0], [0.69, 0.655, 0.58, 1.0]];
const CLOTH: [f32; 4] = [0.125, 0.145, 0.215, 1.0];
const THREAD: [f32; 4] = [0.70, 0.58, 0.34, 0.9];
const WOOD: [[f32; 4]; 3] = [[0.09, 0.055, 0.045, 1.0], [0.36, 0.22, 0.15, 1.0], [0.52, 0.36, 0.25, 1.0]];
/// How fast the paper settles (1/s), and the wheel's shortest time between two pages (s).
const SETTLE: f32 = 11.0;
const WHEEL_GAP: f32 = 0.16;
/// A finger let go this far across (pages) turns the page though it never reached the next one.
const FLICK: f32 = 0.12;

impl<'d> Hud<'d> {
    /// LM-SEL-CUR — the fighter the cursor is on (the last page: P2's pick).
    fn sel_cur(&self) -> i64 {
        if self.uv(2) >= 1 { self.uv(4) } else { self.uv(3) }
    }
    /// The page of roster index R.
    fn sel_page(&self, r: i64) -> usize {
        self.md.card_order.iter().position(|&x| x as i64 == r).unwrap_or(1)
    }
    /// LM-SEL-PICKED-P — is roster index R picked (P1 from phase 1, P2 from phase 2)?
    fn picked_p(&self, r: i64) -> bool {
        (self.uv(2) >= 1 && r == self.uv(3)) || (self.uv(2) >= 2 && r == self.uv(4))
    }
    /// Page K's distance from the middle, in pages, the short way round.
    fn sel_rel(&self, k: usize) -> f32 {
        let n = NC as f32;
        f_mod(k as f32 - self.mn.sel_s + 0.5 * n + 8.0 * n, n) - 0.5 * n
    }

    /// The paper's step (once a frame, by the UI clock): under a finger it goes with the finger and the pick follows the page at the
    /// middle; else it settles on the pick, the short way round.
    fn sel_scroll(&mut self) {
        let now = self.p.ui_clock;
        let dt = now - self.mn.sel_clock;
        if self.uv(0) != 5 || dt <= 0.0 {
            return;
        }
        self.mn.sel_clock = now;
        let n = NC as f32;
        let cur = self.sel_page(self.sel_cur()) as f32;
        if dt > 0.5 || self.reduced {
            (self.mn.sel_s, self.mn.sel_grab) = (cur, None); // (the screen just came up)
            return;
        }
        let input = self.mn.input;
        if self.uv(2) < 2 {
            if input.wheel != 0 && now - self.mn.sel_wheel >= WHEEL_GAP {
                self.mn.sel_wheel = now;
                self.ui.send(if input.wheel > 0 { 5 } else { 4 }, 0);
            }
            if let Some(dx) = input.drag {
                let from = *self.mn.sel_grab.get_or_insert(self.mn.sel_s);
                self.mn.sel_s = from - dx / f_max(1.0, self.lmg(8));
                let near = self.md.card_order[f_mod(f_floor(self.mn.sel_s + 0.5) + 8.0 * n, n) as usize % NC] as i64;
                if near != self.sel_cur() {
                    self.ui.send(6, near);
                }
                return;
            }
        }
        if let Some(from) = self.mn.sel_grab.take() {
            let by = self.mn.sel_s - from;
            if self.uv(2) < 2 && f_abs(by) >= FLICK && f_floor(self.mn.sel_s + 0.5) == f_floor(from + 0.5) {
                self.ui.send(if by > 0.0 { 5 } else { 4 }, 0);
            }
        }
        let to = cur + n * f_floor((self.mn.sel_s - cur) / n + 0.5);
        self.mn.sel_s += (to - self.mn.sel_s) * (1.0 - duel_sim::cl::expf(-SETTLE * dt));
    }

    /// SELECT's system: the paper, the seals under it, the pick stamps, the head's slots and the last page's rows.
    pub(crate) fn select_update(&mut self) {
        if self.uv(0) != 5 {
            return;
        }
        self.sel_layout();
        self.sel_scroll();
        let (now, rm, snap) = (self.p.ui_clock, self.reduced, self.entered_p());
        let (cur, ph, rows, row) = (self.sel_cur(), self.uv(2), self.uv(8), self.uv(1));
        let last = ph >= 2;
        let to = |v: &mut super::tween::Transitions, i: usize, x: f32, dur: f32, curve: i32| {
            v.to(i, x, now, if snap { 0.0 } else { dur }, curve, 0.0, rm);
        };
        for k in 0..NC {
            let r = self.md.card_order[k] as i64;
            to(&mut self.mn.sel_tr, k, if r == cur { 1.0 } else { 0.0 }, 0.25, EASE_OUT);
            let pk = self.picked_p(r);
            if pk && self.mn.sel_i[k] == 0 {
                self.mn.sel_t[k] = now;
            }
            self.mn.sel_i[k] = pk as i64;
        }
        let (v5, v7) = (self.uv(5), self.uv(7));
        let t2 = &mut self.mn.sel_tr2;
        to(t2, 0, if ph == 0 { 1.0 } else { 0.0 }, 0.3, EASE);
        to(t2, 1, if ph == 1 { 1.0 } else { 0.0 }, 0.3, EASE);
        to(t2, 14, if last { 1.0 } else { 0.0 }, 0.35, EASE);
        let drow = if rows & 1 != 0 { 0 } else { -1 };
        let crow = if rows & 2 != 0 { if rows & 1 != 0 { 1 } else { 0 } } else { -1 };
        to(t2, 2, if last && row == drow { 1.0 } else { 0.35 }, 0.3, EASE);
        to(t2, 3, if last && row == crow { 1.0 } else { 0.35 }, 0.3, EASE);
        for k in 0..3 {
            let f = if k as i64 == v5 { 1.0 } else { 0.0 };
            to(t2, 4 + k, f, 0.3, EASE_OUT);
            to(t2, 7 + k, f, 0.2, EASE);
        }
        for k in 0..2 {
            let on = if (if k == 0 { 1 } else { 0 }) == v7 { 1.0 } else { 0.0 };
            to(t2, 10 + k, on, 0.3, EASE_OUT);
            to(t2, 12 + k, on, 0.2, EASE);
        }
    }

    /// The way to the last page, 0..1.
    fn sel_last(&self) -> f32 {
        self.mn.sel_tr2.value(14, self.p.ui_clock, self.reduced)
    }
    /// `*lm-g*` := SELECT's boxes.
    fn sel_layout(&mut self) {
        self.begin_geom();
        let (cw, ch, last) = (self.lm_cw(), self.lm_ch(), self.sel_last());
        geom::select(&mut self.mn.g, cw, ch, last);
    }

    /// The fighter's place for MENU-CAMERA (permille of the window: x, y), on his page at the paper's middle, and the camera's distance
    /// (m): 2.3 m (a short window: 2) fill the paper's height (its 60-degree lens).
    pub fn select_spot(&mut self) -> ([i64; 2], f32) {
        self.sel_layout();
        let (g, rel) = (self.mn.g, self.sel_rel(self.sel_page(self.sel_cur())));
        let (cw, ch) = (self.lm_cw(), self.lm_ch());
        let d = (if ch <= 560.0 { 2.0 } else { 2.3 }) * ch / (1.1547 * f_max(1.0, g[6] - g[5]));
        ([fl_round(1000.0 * (g[10] + rel * g[8]) / cw), fl_round(1000.0 * (0.5 * (g[5] + g[6])) / ch)], f_max(1.0, f_min(d, 12.0))) // (a window not measured yet: no camera inside him)
    }

    /// The back layer (under the transparent scene): the world, the paper scroll and its writing, the rollers.
    pub(crate) fn select_back(&mut self, out: &mut FrameOut) {
        self.sel_layout();
        let was = self.p.set_back(true); // (WITH-PAINT-BACK)
        self.world(out);
        let (w, narrow, short) = (self.lay.w(), narrow_p(self.lm_cw()), self.lm_ch() <= 560.0);
        let (top, bot, pw, cloth, mid) = (self.lmg(5), self.lmg(6), self.lmg(8), self.lmg(9), self.lmg(10));
        let (d, ink) = (self.lay.dpr(), self.c.ink);
        let (h, my) = (bot - top, 0.5 * (top + bot));
        {
            // the paper: its shadow, the cloth edging and a gold thread, the washi, its fibres
            let (c22, c7, c08, c3) = (self.css(22.0), self.css(7.0), self.css(0.8), self.css(3.0));
            let p = &mut self.p;
            p.reset();
            p.rect(out, 0.0, bot + cloth, w, c22, alpha(ink, 0.6), Some(alpha(ink, 0.0)));
            p.rect(out, 0.0, top - cloth, w, h + 2.0 * cloth, CLOTH, None);
            p.rect(out, 0.0, top - c3, w, d, THREAD, None);
            p.rect(out, 0.0, bot + c3 - d, w, d, THREAD, None);
            p.rect(out, 0.0, top, w, h, WASHI[0], Some(WASHI[1]));
            p.clip(0.0, top, w, bot, 0.0, 1.0, 0);
            p.dots(c7, c08);
            p.poly(out, &[0.0, top, w, top, w, bot, 0.0, bot], alpha(ink, 0.07), alpha(ink, 0.07));
            p.pattern_off();
        }
        let ez = f_min(0.92 * h, if narrow { 0.86 * w } else { 0.36 * w });
        let md = self.md.clone();
        for k in 0..NC {
            let rel = self.sel_rel(k);
            let x = mid + rel * pw;
            if f_abs(rel) * pw > 0.5 * (w + pw) + ez {
                continue;
            }
            let r = md.card_order[k];
            let Some(card) = md.cards[r].as_ref() else { continue };
            let near = f_max(0.0, 1.0 - f_abs(rel));
            let p = &mut self.p;
            p.reset();
            p.scissor(0.0, top, w, bot);
            // the sheet's joint, the wash under the kanji, the kanji
            p.rect(out, x - 0.5 * pw, top, d, h, alpha(ink, 0.16), None);
            p.ellipse(out, x + 0.06 * ez, my + 0.05 * ez, 0.44 * ez, 0.40 * ez, alpha(ink, 0.10 * near), Ell { feather: 0.22 * ez, ..Ell::default() });
            let eb = my - 0.5 * ez + p.line_baseline(F_KANJI, ez, 1.0);
            lm_text(p, out, card.emblem, F_KANJI, alpha(ink, 0.16 + 0.14 * near), x, eb, ez, 0.0, 0.5, Align::Center);
            if !narrow {
                self.sel_words(out, k, rel * pw, f_max(0.0, 1.0 - 2.4 * f_abs(rel)), short);
            }
            self.sel_stamp(out, k, x, narrow, narrow || short);
        }
        // the rollers at both ends: the paper winds onto them, their grain turning with it
        let (rw, over) = (self.css(if narrow { 9.0 } else if short { 14.0 } else { 20.0 }), self.css(if narrow { 7.0 } else { 12.0 }));
        let turn = 6.2831855 * self.mn.sel_s * pw / (8.0 * rw);
        let (shade, cap) = (self.css(if narrow { 16.0 } else { 34.0 }), self.css(if narrow { 5.0 } else { 8.0 }));
        for side in [0.0f32, 1.0] {
            let cx = if side == 0.0 { rw } else { w - rw };
            let (y0, y1) = (top - cloth - over, bot + cloth + over);
            let p = &mut self.p;
            p.reset();
            let sx = if side == 0.0 { 2.0 * rw } else { w - 2.0 * rw };
            let ex = if side == 0.0 { sx + shade } else { sx - shade };
            p.clip(-1e6, -1e6, 1e6, 1e6, 0.0, 1.0, 0);
            p.grad(sx, 0.0, ex, 0.0);
            p.poly(out, &[f_min(sx, ex), top - cloth, f_max(sx, ex), top - cloth, f_max(sx, ex), bot + cloth, f_min(sx, ex), bot + cloth], alpha(ink, 0.45), alpha(ink, 0.0));
            for (a, b, c0, c1) in [(-1.0, -0.3, WOOD[0], WOOD[2]), (-0.3, 1.0, WOOD[2], WOOD[0])] {
                p.clip(-1e6, -1e6, 1e6, 1e6, 0.0, 1.0, 0);
                p.grad(cx + a * rw, 0.0, cx + b * rw, 0.0);
                p.poly(out, &[cx + a * rw, y0, cx + b * rw, y0, cx + b * rw, y1, cx + a * rw, y1], c0, c1);
            }
            for i in 0..5 {
                let a = f_mod(turn + 1.2566371 * i as f32 + 62.831855, 6.2831855);
                if a < std::f32::consts::PI {
                    p.rect(out, cx + rw * f_cos(a) - 0.5 * d, y0, d, y1 - y0, alpha(WOOD[0], 0.55), None);
                }
            }
            for y in [y0 - cap, y1] {
                p.rect(out, cx - 0.7 * rw, y, 1.4 * rw, cap, WOOD[1], Some(WOOD[0]));
            }
        }
        self.p.reset();
        self.p.set_back(was);
    }

    /// The fighter's words written on his page (a window wider than a phone's), DX px from the middle, at OP: at the left his name and
    /// what he is, at the right his three pointers' themes.
    fn sel_words(&mut self, out: &mut FrameOut, k: usize, dx: f32, op: f32, short: bool) {
        if op <= 0.01 {
            return;
        }
        let md = self.md.clone();
        let Some(card) = md.cards[md.card_order[k]].as_ref() else { return };
        let (x, my, w, tx, tw) = (self.lmg(11) + dx, self.lmg(12), self.lmg(13), self.lmg(16) + dx, self.lmg(17));
        let (ink, blood) = (self.c.ink, self.c.blood);
        let soft = alpha(ink, 0.78);
        let l = self.lay;
        let (jz, c14, lh) = (l.css(if short { 11.0 } else { 15.0 }), l.css(if short { 12.0 } else { 15.0 }), if short { 1.45 } else { 1.7 });
        let (g1, g2) = (l.css(if short { 5.0 } else { 10.0 }), l.css(if short { 6.0 } else { 16.0 }));
        let mut nz = l.css(if short { 34.0 } else { 64.0 });
        let p = &mut self.p;
        p.push();
        p.opacity(op);
        let nw = lm_dw(p, card.en, nz, -0.005, WD8);
        if nw > w {
            nz *= w / nw;
        }
        p.pen(0.0, 0.0, c14);
        let lines = p.measure_paragraph(card.tag, F_SANS, w) as f32;
        let mut y = my - 0.5 * (jz + g1 + 0.85 * nz + g2 + lines * lh * c14);
        lm_text(p, out, card.jp, F_KANJI, soft, ffl(x), ffl(y + p.line_baseline(F_KANJI, jz, 1.0)), jz, 0.3, EK6, Align::Start);
        y += jz + g1;
        lm_text(p, out, card.en, F_DISPLAY, ink, ffl(x), ffl(y + p.line_baseline(F_DISPLAY, nz, 0.85)), nz, -0.005, ED8, Align::Start);
        y += 0.85 * nz + g2;
        p.pen(ffl(x), ffl(y), c14).edge(ES4);
        p.paragraph(out, card.tag, F_SANS, soft, w, lh, Align::Start);
        let rh = l.css(if short { 44.0 } else { 78.0 });
        let (ez, zz, mz) = (l.css(if short { 15.0 } else { 20.0 }), l.css(if short { 11.0 } else { 13.0 }), l.css(10.0));
        for (j, (en, zh)) in card.ptrs.iter().enumerate() {
            let y = my + (j as f32 - 1.5) * rh;
            if j > 0 {
                p.rect(out, tx, y, tw, l.dpr(), alpha(ink, 0.22), None);
            }
            let y = y + 0.5 * (rh - ez - 0.35 * ez - zz);
            let nb = ffl(y + p.line_baseline(F_DISPLAY, ez, 1.0));
            lm_text(p, out, ["01", "02", "03"][j], F_MONO, blood, ffl(tx), nb, mz, 0.1, 0.5, Align::Start);
            lm_text(p, out, en, F_DISPLAY, ink, ffl(tx + l.css(28.0)), nb, ez, 0.03, ED8, Align::Start);
            lm_text(p, out, zh, F_SANS, soft, ffl(tx + l.css(28.0)), ffl(y + 1.35 * ez + p.line_baseline(F_SANS, zz, 1.0)), zz, 0.0, ES4, Align::Start);
        }
        p.pop();
    }

    /// The pick's seal stamped on page K, its middle at X: at the fighter's feet, on a phone upright over his shoulder.
    fn sel_stamp(&mut self, out: &mut FrameOut, k: usize, x: f32, narrow: bool, small: bool) {
        let r = self.md.card_order[k] as i64;
        if !self.picked_p(r) {
            return;
        }
        let md = self.md.clone();
        let Some(card) = md.cards[r as usize].as_ref() else { return };
        let st = self.mn.sel_t[k];
        let (sc, rot, op) = (self.twv(&md.stamp, st, 0), self.twv(&md.stamp, st, 1), self.twv(&md.stamp, st, 2));
        if sc <= 0.002 {
            return;
        }
        let ss = self.css(if small { 46.0 } else { 74.0 });
        let (bot, c4, c10) = (self.lmg(6), self.css(4.0), self.css(10.0));
        let (cx, cy) = if narrow { (x + 0.39 * self.lay.w() - 0.5 * ss, self.lmg(5) + 0.72 * ss + c10) } else { (x - if small { 2.1 } else { 1.9 } * ss, bot - 0.62 * ss - c10) };
        // (the slots' own names; both on one page: the first's)
        let who = md.sel_who[self.uv(6).clamp(0, 3) as usize][(r != self.uv(3)) as usize].split(" · ").next().unwrap_or("");
        let (blood, washi) = (self.c.blood, WASHI[0]);
        let p = &mut self.p;
        p.push();
        p.transform(cx, cy, Xf { sx: sc, sy: sc, rot: 0.017453 * rot, ..Xf::default() });
        p.opacity(op);
        p.rbox(out, cx, cy, 0.5 * ss, 0.5 * ss, c4, 1.0, 0.0, blood);
        p.rbox(out, cx, cy, 0.44 * ss, 0.44 * ss, 0.6 * c4, 1.0, 0.3 * c4, washi);
        lm_text(p, out, card.emblem, F_KANJI, washi, ffl(cx), cy + 0.17 * ss, 0.48 * ss, 0.0, 0.5, Align::Center);
        lm_text(p, out, who, F_MONO, blood, ffl(cx), ffl(cy - 0.5 * ss - 0.5 * c10), c10, 0.0, 0.5, Align::Center);
        p.pop();
    }

    /// The front: the head and its two slots, a phone's words under the paper, the seals, the last page's rows, the hot boxes.
    pub(crate) fn select(&mut self, out: &mut FrameOut) {
        self.sel_layout();
        let (now, rm) = (self.p.ui_clock, self.reduced);
        let cw = self.lm_cw();
        let (narrow, short, tall) = (narrow_p(cw), self.lm_ch() <= 560.0, self.lm_ch() > 700.0);
        let last = self.sel_last();
        let (ph, mode, cur) = (self.uv(2), self.uv(6).clamp(0, 3), self.sel_cur());
        let (x0, x1, y0) = (self.lmg(0), self.lmg(2), self.lmg(4));
        let hz = self.css(if narrow || short { 28.0 } else { f_max(30.0, f_min(0.036 * cw, 46.0)) });
        let md = self.md.clone();
        let c = &md.c;
        let (stone, paper, blood, ink, steel) = (self.c.stone, self.c.paper, self.c.blood, self.c.ink, self.c.steel);
        let c10 = self.css(10.0);
        self.p.reset();
        let hb = ffl(y0 + self.p.line_baseline(F_DISPLAY, hz, 0.9));
        lm_text(&mut self.p, out, sel_title(ph, mode), F_DISPLAY, paper, ffl(x0), hb, hz, 0.02, ED8, Align::Start);
        // the slots: at the right of the heading (narrow: under it, half each)
        {
            let who = md.sel_who[mode as usize];
            let (sh, sy) = if narrow { (self.css(36.0), y0 + self.css(38.0)) } else { (self.css(45.0), y0) };
            let n1 = md.card_name(self.uv(3));
            let n2 = if ph >= 1 { md.card_name(self.uv(4)) } else { "—" };
            let (bz, ez, c30) = (self.css(if narrow { 17.0 } else { 20.0 }), self.css(9.0), self.css(30.0));
            let c120 = self.css(120.0);
            let mut wide = |n: &str, cap: &str| {
                if narrow {
                    0.5 * ((x1 - x0) - c10)
                } else {
                    f_max(c120, c30 + f_max(lm_dw(&mut self.p, n, bz, 0.06, WD8), self.p.text_w(cap, F_MONO, ez, 0.2)))
                }
            };
            let (w1, w2) = (wide(n1, who[0]), wide(n2, who[1]));
            let sx2 = if narrow { x0 + w1 + c10 } else { x1 - w2 };
            let sx1 = if narrow { x0 } else { (sx2 - c10) - w1 };
            let (c2, pad, cy, ny) = (self.css(2.0), self.css(if narrow { 12.0 } else { 16.0 }), self.css(3.0), self.css(if narrow { 17.0 } else { 20.0 }));
            for (sx, caption, name, i, done) in [(sx1, who[0], n1, 0, ph >= 1), (sx2, who[1], n2, 1, ph >= 2)] {
                let ka = self.mn.sel_tr2.value(i, now, rm);
                let p = &mut self.p;
                p.rect(out, sx, sy, c2, sh, col_mix(c.sel_line, blood, ka), None);
                let cb = ffl((sy + cy) + p.line_baseline(F_MONO, ez, 1.0));
                lm_text(p, out, caption, F_MONO, stone, ffl(sx + pad), cb, ez, 0.2, EM4, Align::Start);
                let nb = ffl((sy + ny) + p.line_baseline(F_DISPLAY, bz, 1.0));
                lm_text(p, out, name, F_DISPLAY, if ka > 0.5 || done { paper } else { stone }, ffl(sx + pad), nb, bz, 0.06, ED8, Align::Start);
            }
        }
        // the hot boxes: the fighter (pick him, on the last page START), his neighbours' pages, then the seals over them
        let page = self.sel_page(cur);
        let (top, foot, w) = (self.lmg(5), if narrow { self.lmg(7) } else { self.lmg(6) }, self.lay.w());
        self.lm_hot(if ph >= 2 { 11 } else { 8 }, if ph >= 2 { 0 } else { cur }, 0.0, top, w, foot);
        if ph < 2 {
            let edge = (if narrow { 0.16 } else { 0.18 }) * w;
            self.lm_hot(8, md.card_order[(page + NC - 1) % NC] as i64, 0.0, top, edge, self.lmg(6));
            self.lm_hot(8, md.card_order[(page + 1) % NC] as i64, w - edge, top, w, self.lmg(6));
        }
        // a phone's words, under the paper; they turn with the page
        if narrow {
            let (x, y, tw) = (self.lmg(11), self.lmg(12), self.lmg(13));
            let rel = self.sel_rel(page);
            if let Some(card) = md.cards[cur.max(0) as usize].as_ref() {
                let l = self.lay;
                let dx = 0.35 * rel * self.mn.g[8] * l.dpr();
                let (jz, nz, tz) = (l.css(12.0), l.css(44.0), l.css(14.0));
                let p = &mut self.p;
                p.push();
                p.opacity(f_max(0.0, 1.0 - 2.2 * f_abs(rel)));
                lm_text(p, out, card.jp, F_KANJI, stone, ffl(x + dx), ffl(y + p.line_baseline(F_KANJI, jz, 1.0)), jz, 0.3, EK6, Align::Start);
                let nb = ffl(y + l.css(21.0) + p.line_baseline(F_DISPLAY, nz, 0.85));
                lm_text(p, out, card.en, F_DISPLAY, paper, ffl(x + dx), nb, nz, -0.005, ED8, Align::Start);
                if last < 0.99 && tall {
                    p.opacity(1.0 - last);
                    let y = y + l.css(71.0);
                    p.pen(ffl(x + dx), ffl(y), tz).edge(ES4);
                    p.paragraph(out, card.tag, F_SANS, steel, tw, 1.6, Align::Start);
                    let py = y + l.css(58.0);
                    for (j, (en, zh)) in card.ptrs.iter().enumerate() {
                        let px = x + dx + j as f32 * tw / 3.0;
                        p.rect(out, px, py, l.css(1.0), l.css(38.0), alpha(blood, 0.8), None);
                        let (ez, zz) = (l.css(15.0), l.css(10.0));
                        lm_text(p, out, en, F_DISPLAY, paper, ffl(px + l.css(9.0)), ffl(py + l.css(2.0) + p.line_baseline(F_DISPLAY, ez, 1.0)), ez, 0.03, ED8, Align::Start);
                        lm_text(p, out, zh, F_SANS, stone, ffl(px + l.css(9.0)), ffl(py + l.css(24.0) + p.line_baseline(F_SANS, zz, 1.0)), zz, 0.0, ES4, Align::Start);
                    }
                }
                p.pop();
            }
        }
        // the seals: the whole roster, the pick's fighter in blood
        let seals = if narrow || short { 1.0 - last } else { 1.0 };
        if seals > 0.01 {
            let (cy, sz) = (self.lmg(14), self.lmg(15));
            let gap = self.css(if narrow { 14.0 } else { 16.0 });
            let x = self.lmg(10) - 0.5 * (NC as f32 - 1.0) * (sz + gap);
            for k in 0..NC {
                let r = md.card_order[k];
                let Some(card) = md.cards[r].as_ref() else { continue };
                let f = self.mn.sel_tr.value(k, now, rm);
                let (cx, pk) = (x + k as f32 * (sz + gap), self.picked_p(r as i64));
                let hs = 0.5 * sz * (0.86 + 0.14 * f);
                let (c4, c15) = (self.css(4.0), self.css(1.5));
                let p = &mut self.p;
                p.reset();
                p.opacity(seals);
                if f > 0.01 {
                    p.rbox(out, cx, cy, hs, hs, c4, 1.0, 0.0, alpha(blood, f));
                }
                p.rbox(out, cx, cy, hs, hs, c4, 1.0, c15, col_mix(if pk { blood } else { c.sel_line }, blood, f));
                lm_text(p, out, card.emblem, F_KANJI, col_mix(if pk { blood } else { stone }, paper, f), ffl(cx), cy + 0.66 * hs * 0.55, 1.1 * hs, 0.0, 0.5, Align::Center);
                let hw = 0.5 * (sz + gap);
                if ph < 2 {
                    self.lm_hot(8, r as i64, cx - hw, cy - hw, cx + hw, cy + hw);
                }
            }
        }
        // the foot (the last page): DIFFICULTY (EASY NORMAL HARD), CAMERA (BEHIND SIDE), START
        if ph >= 2 {
            self.p.reset();
            let fy = self.lmg(7);
            let oz = self.css(18.0);
            let mut x = x0;
            let ez = c10;
            let rows = self.uv(8);
            let group = |h: &mut Self, out: &mut FrameOut, x: &mut f32, label: &str, i0: usize, names: &[&str], hotk: i32, hotn: &dyn Fn(usize) -> i64, slab: usize, live: usize| {
                let op = last * h.mn.sel_tr2.value(live, now, rm);
                h.p.push();
                h.p.opacity(op);
                let (c19, c14, c32, c38, c16, c4, c12) = (h.css(19.0), h.css(14.0), h.css(32.0), h.css(38.0), h.css(16.0), h.css(4.0), h.css(12.0));
                lm_text(&mut h.p, out, label, F_MONO, stone, ffl(*x), ffl(fy + c19 + 0.36 * ez), ez, 0.2, EM4, Align::Start);
                *x = *x + h.p.text_w(label, F_MONO, ez, 0.2) + c14;
                for (j, s) in names.iter().enumerate() {
                    let ow = lm_dw(&mut h.p, s, oz, 0.12, WD8) + c32;
                    h.lm_hot(hotk, hotn(j), *x, fy, *x + ow, fy + c38);
                    let ks = h.mn.sel_tr2.value(slab + j, now, rm);
                    h.slab(out, [*x, fy, *x + ow, fy + c38], ks, paper);
                    let kc = h.mn.sel_tr2.value(slab + i0 + j, now, rm);
                    let tb = ffl((fy + h.css(10.0)) + h.p.line_baseline(F_DISPLAY, oz, 1.0));
                    lm_text(&mut h.p, out, s, F_DISPLAY, col_mix(stone, ink, kc), ffl(*x + c16), tb, oz, 0.12, ED8, Align::Start);
                    *x = *x + ow + c4;
                }
                h.p.pop();
                *x += c12;
            };
            if rows & 1 != 0 {
                group(self, out, &mut x, "DIFFICULTY", 3, &md.diffs, 9, &|j| j as i64, 4, 2);
            }
            if rows & 2 != 0 {
                group(self, out, &mut x, "CAMERA", 2, &["BEHIND", "SIDE"], 10, &|j| if j == 0 { 1 } else { 0 }, 10, 3);
            }
            // START (narrow: on the next line)
            let sx = if narrow { x0 } else { x };
            let sy = if narrow { fy + self.css(38.0) + self.css(16.0) } else { fy };
            let w = self.press_frame(out, "START", sx, sy);
            let c54 = self.css(54.0);
            self.lm_hot(11, 0, sx, sy, sx + w, sy + c54);
        }
    }
}
