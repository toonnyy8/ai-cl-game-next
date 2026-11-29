//! port: duel/lisp/lhud-menu-select.lisp — SELECT (menu.css #s-select, .fighter, .slot, .diff, .opt). The fighter stands between two
//! layers: the back layer (WITH-PAINT-BACK, under the transparent scene: the world, the cards' fills, screentone and emblems; on a phone
//! also the other cards' text, so the fighter covers it) and the front (the head, the slots, the cards' text, the pick seals, the foot's
//! rows). `select_spot` gives MENU-CAMERA the focused card's model spot from the same tweened layout the view draws.
use super::battle::Hud;
use super::layout::fl_round;
use super::menu::{lm_dw, lm_text, ED8, EK6, EM4, ES4, SEL_K, WD8};
use super::menu_data::sel_title;
use super::menu_geom::{self as geom, narrow_p, wh, xy, NC};
use super::model::{col_mix, ffl, F_DISPLAY, F_KANJI, F_MONO, F_SANS};
use super::shapes::Xf;
use super::text::Align;
use super::tween::{EASE, EASE_OUT};
use crate::draw::frame::FrameOut;
use duel_sim::math::{f_max, f_min};

impl<'d> Hud<'d> {
    /// LM-SEL-CUR — the card the cursor is on (the last page: P2's pick).
    fn sel_cur(&self) -> i64 {
        if self.uv(2) >= 1 { self.uv(4) } else { self.uv(3) }
    }
    /// LM-SEL-PICKED-P — is roster index R picked (P1 from phase 1, P2 from phase 2)?
    fn picked_p(&self, r: i64) -> bool {
        (self.uv(2) >= 1 && r == self.uv(3)) || (self.uv(2) >= 2 && r == self.uv(4))
    }

    /// port: LM-SELECT-UPDATE — each card's weight (focus 2.6, narrow 4), fill, emblem, details, the pick stamps; the slots, the last
    /// page's rows and their options.
    pub(crate) fn select_update(&mut self) {
        if self.uv(0) != 5 {
            return;
        }
        let (now, rm, snap) = (self.p.ui_clock, self.reduced, self.entered_p());
        let (cur, ph, rows, row) = (self.sel_cur(), self.uv(2), self.uv(8), self.uv(1));
        let narrow = narrow_p(self.lm_cw());
        let last = ph >= 2;
        let to = |v: &mut super::tween::Transitions, i: usize, x: f32, dur: f32, curve: i32, delay: f32| {
            v.to(i, x, now, if snap { 0.0 } else { dur }, curve, if snap { 0.0 } else { delay }, rm);
        };
        for k in 0..NC {
            let r = self.md.card_order[k] as i64;
            let b = k * SEL_K;
            let foc = r == cur;
            let f = if foc { 1.0 } else { 0.0 };
            let pk = self.picked_p(r);
            let tr = &mut self.mn.sel_tr;
            to(tr, b, if foc { if narrow { 4.0 } else { 2.6 } } else { 1.0 }, 0.6, EASE_OUT, 0.0);
            to(tr, b + 1, f, 0.4, EASE, 0.0);
            to(tr, b + 2, f, 0.7, EASE_OUT, 0.0);
            to(tr, b + 3, 420.0 * f, 0.6, EASE_OUT, 0.0);
            to(tr, b + 4, f, 0.4, EASE, if foc { 0.1 } else { 0.0 });
            if pk && self.mn.sel_i[k] == 0 {
                self.mn.sel_t[k] = now;
            }
            self.mn.sel_i[k] = pk as i64;
        }
        let (v5, v7) = (self.uv(5), self.uv(7));
        let t2 = &mut self.mn.sel_tr2;
        to(t2, 0, if ph == 0 { 1.0 } else { 0.0 }, 0.3, EASE, 0.0);
        to(t2, 1, if ph == 1 { 1.0 } else { 0.0 }, 0.3, EASE, 0.0);
        let drow = if rows & 1 != 0 { 0 } else { -1 };
        let crow = if rows & 2 != 0 { if rows & 1 != 0 { 1 } else { 0 } } else { -1 };
        to(t2, 2, if last && row == drow { 1.0 } else { 0.35 }, 0.3, EASE, 0.0);
        to(t2, 3, if last && row == crow { 1.0 } else { 0.35 }, 0.3, EASE, 0.0);
        for k in 0..3 {
            let f = if k as i64 == v5 { 1.0 } else { 0.0 };
            to(t2, 4 + k, f, 0.3, EASE_OUT, 0.0);
            to(t2, 7 + k, f, 0.2, EASE, 0.0);
        }
        for k in 0..2 {
            let on = if (if k == 0 { 1 } else { 0 }) == v7 { 1.0 } else { 0.0 };
            to(t2, 10 + k, on, 0.3, EASE_OUT, 0.0);
            to(t2, 12 + k, on, 0.2, EASE, 0.0);
        }
    }

    /// port: LM-SEL-LAYOUT — `*lm-g*` := SELECT's boxes with the cards' tweened weights.
    fn sel_layout(&mut self) {
        self.begin_geom();
        let (now, rm) = (self.p.ui_clock, self.reduced);
        for k in 0..NC {
            self.mn.g2[k] = self.mn.sel_tr.value(k * SEL_K, now, rm);
        }
        let (cw, ch, wv) = (self.lm_cw(), self.lm_ch(), self.mn.g2);
        let last = self.uv(2) >= 2;
        geom::select(&mut self.mn.g, cw, ch, &wv[..NC], last);
    }

    /// LM-CARD-NAME-SIZE — a card's name size (CSS px): clamp(34px, 4.6vw, 70px); narrow 34, the focused 48.
    fn card_name_size(&self, foc: bool) -> f32 {
        let cw = self.lm_cw();
        if narrow_p(cw) {
            if foc { 48.0 } else { 34.0 }
        } else {
            f_max(34.0, f_min(0.046 * cw, 70.0))
        }
    }

    /// port: LM-CARD-BODY-H — card K's text block above its bottom padding (CSS px): the details tweened by their max-height, 10, the
    /// name (.85 line), 10, the kanji line 13.
    fn card_body_h(&mut self, k: usize) -> f32 {
        let (now, rm) = (self.p.ui_clock, self.reduced);
        let narrow = narrow_p(self.lm_cw());
        let r = self.md.card_order[k];
        let tag = self.md.cards[r].as_ref().map_or("", |c| c.tag);
        let foc = r as i64 == self.sel_cur();
        let nz = self.card_name_size(foc);
        let cw = self.mn.g[wh(k)] - if narrow { 32.0 } else { 44.0 };
        let short = self.lm_ch() <= 560.0;
        let ptrs = if narrow { 155.0 } else if short { 0.0 } else { 77.0 };
        let c14 = self.css(14.0);
        self.p.pen(0.0, 0.0, c14);
        let lines = self.p.measure_paragraph(tag, F_SANS, self.lay.dpr() * f_min(cw, 321.6));
        let moreh = lines as f32 * 23.8 + if ptrs > 0.0 { (if short { 8.0 } else { 14.0 }) + ptrs } else { 0.0 };
        f_min(moreh, self.mn.sel_tr.value(k * SEL_K + 3, now, rm)) + 10.0 + 0.85 * nz + 10.0 + 13.0
    }

    /// port: LM-SELECT-SPOT for MENU-CAMERA — the focused card's model spot (permille of the window: x, y): desktop the card's centre
    /// across and 52 % of the way from its top to its kanji line; a phone 74 % across and its middle. (LM-SELECT-SPOT lays out twice,
    /// once per axis, with the same result.)
    pub fn select_spot(&mut self) -> [i64; 2] {
        self.sel_layout();
        let cur = self.sel_cur();
        let c = self.md.card_order.iter().position(|&r| r as i64 == cur).unwrap_or(1);
        let g = &self.mn.g;
        let (x, y, w, h) = (g[xy(c)], g[xy(c) + 1], g[wh(c)], g[wh(c) + 1]);
        let (cw, ch) = (self.lm_cw(), self.lm_ch());
        if narrow_p(cw) {
            [fl_round(1000.0 * ((x + 0.74 * w) / cw)), fl_round(1000.0 * ((y + 0.5 * h) / ch))]
        } else {
            let sx = fl_round(1000.0 * ((x + 0.5 * w) / cw));
            self.sel_layout();
            let bh = self.card_body_h(c);
            let jp = f_max(y + 20.0, ((y + h) - 22.0) - bh);
            [sx, fl_round(1000.0 * ((y + 0.52 * (jp - y)) / ch))]
        }
    }

    /// port: LM-CARD-TEXT — card K's text: the kanji line, the name, the details (by their max-height and opacity), the pick seal
    /// with P1 over P1's.
    fn card_text(&mut self, out: &mut FrameOut, k: usize) {
        let (now, rm, d) = (self.p.ui_clock, self.reduced, self.lay.dpr());
        let narrow = narrow_p(self.lm_cw());
        let md = self.md.clone();
        let r = md.card_order[k];
        let Some(card) = md.cards[r].as_ref() else { return };
        let b = k * SEL_K;
        let foc = r as i64 == self.sel_cur();
        let (x, y, w, h) = (self.lmg(xy(k)), self.lmg(xy(k) + 1), self.lmg(wh(k)), self.lmg(wh(k) + 1));
        let pl = self.css(if narrow { 16.0 } else { 22.0 });
        let pb = self.css(if narrow { 14.0 } else { 22.0 });
        let mut nz = d * self.card_name_size(foc);
        let bh = d * self.card_body_h(k);
        let mut ty = f_max(y + self.css(if narrow { 12.0 } else { 20.0 }), ((y + h) - pb) - bh);
        let tx = ffl(x + pl);
        let tw = (w - pl) - pl;
        let mh = d * self.mn.sel_tr.value(b + 3, now, rm);
        let mo = self.mn.sel_tr.value(b + 4, now, rm);
        let nw = self.p.text_w(card.en, F_DISPLAY, nz, -0.005);
        if nw > tw {
            nz *= tw / nw;
        }
        let (stone, paper, steel, blood) = (self.c.stone, self.c.paper, self.c.steel, self.c.blood);
        let short = self.lm_ch() <= 560.0;
        let (c13, c10, c14) = (self.css(13.0), self.css(10.0), self.css(14.0));
        let wk = self.mn.g[wh(k)];
        let p = &mut self.p;
        p.push();
        p.scissor(x, y, x + w, y + h);
        let jb = ffl(ty + p.line_baseline(F_KANJI, c13, 1.0));
        lm_text(p, out, card.jp, F_KANJI, stone, tx, jb, c13, 0.3, EK6, Align::Start);
        ty = ty + c13 + c10;
        let nb = ffl(ty + p.line_baseline(F_DISPLAY, nz, 0.85));
        lm_text(p, out, card.en, F_DISPLAY, paper, tx, nb, nz, -0.005, 0.5, Align::Start);
        ty = ty + 0.85 * nz + c10;
        if mo > 0.002 && mh > 0.5 {
            p.push();
            p.scissor(x, ty, x + w, f_min(y + h, ty + mh));
            p.opacity(mo);
            p.pen(tx, ffl(ty), c14).edge(ES4);
            p.paragraph(out, card.tag, F_SANS, steel, d * f_min(wk - if narrow { 32.0 } else { 44.0 }, 321.6), 1.7, Align::Start);
            let py = ty + p.pen.width + self.lay.css(if short { 8.0 } else { 14.0 });
            if !(!narrow && short) {
                let l = self.lay;
                let pw = if narrow { tw } else { (tw - 2.0 * d) / 3.0 };
                let ph = l.css(if narrow { 51.0 } else { 77.0 });
                let front = md.c.ptr_front;
                for j in 0..3 {
                    let (pn, pz) = card.ptrs[j];
                    let px = if narrow { tx } else { tx + j as f32 * (pw + d) };
                    let pyj = if narrow { py + j as f32 * (ph + d) } else { py };
                    let num = ["01", "02", "03"][j];
                    p.rect(out, px, pyj, pw, ph, front, None);
                    if narrow {
                        let base = ffl(pyj + l.css(7.0) + p.line_baseline(F_DISPLAY, l.css(15.0), 1.1));
                        lm_text(p, out, num, F_MONO, blood, ffl(px + l.css(10.0)), base, l.css(10.0), 0.1, 0.5, Align::Start);
                        lm_text(p, out, pn, F_DISPLAY, paper, ffl(px + l.css(40.0)), base, l.css(15.0), 0.04, ED8, Align::Start);
                        let zb = ffl((pyj + l.css(7.0) + l.css(20.5)) + p.line_baseline(F_SANS, l.css(11.0), 1.5));
                        lm_text(p, out, pz, F_SANS, stone, ffl(px + l.css(40.0)), zb, l.css(11.0), 0.0, ES4, Align::Start);
                    } else {
                        let py0 = pyj + l.css(10.0);
                        let nb = ffl(py0 + p.line_baseline(F_MONO, l.css(10.0), 1.0));
                        lm_text(p, out, num, F_MONO, blood, ffl(px + l.css(12.0)), nb, l.css(10.0), 0.1, 0.5, Align::Start);
                        let eb = ffl((py0 + l.css(16.0)) + p.line_baseline(F_DISPLAY, l.css(15.0), 1.1));
                        lm_text(p, out, pn, F_DISPLAY, paper, ffl(px + l.css(12.0)), eb, l.css(15.0), 0.04, ED8, Align::Start);
                        let zb = ffl((py0 + l.css(38.5)) + p.line_baseline(F_SANS, l.css(11.0), 1.5));
                        lm_text(p, out, pz, F_SANS, stone, ffl(px + l.css(12.0)), zb, l.css(11.0), 0.0, ES4, Align::Start);
                    }
                }
            }
            p.pop();
        }
        p.pop();
        // the pick seal (right 18, bottom 18; narrow 44 at 12) with P1 over P1's pick
        if self.picked_p(r as i64) {
            let st = self.mn.sel_t[k];
            let (sc, rot, op) = (self.twv(&md.stamp, st, 0), self.twv(&md.stamp, st, 1), self.twv(&md.stamp, st, 2));
            let ss = self.css(if narrow { 44.0 } else { 58.0 });
            let m = self.css(if narrow { 12.0 } else { 18.0 });
            let cx = ((x + w) - m) - 0.5 * ss;
            let cy = ((y + h) - m) - 0.5 * ss;
            if sc > 0.002 {
                let (c4, ez, c8, c10) = (self.css(4.0), self.css(if narrow { 20.0 } else { 26.0 }), self.css(8.0), self.css(10.0));
                let p1 = self.uv(2) >= 1 && r as i64 == self.uv(3);
                let p = &mut self.p;
                p.push();
                p.transform(cx, cy, Xf { sx: sc, sy: sc, rot: 0.017453 * rot, ..Xf::default() });
                p.opacity(op);
                p.rbox(out, cx, cy, 0.5 * ss, 0.5 * ss, c4, 1.0, 0.0, blood);
                lm_text(p, out, card.emblem, F_KANJI, paper, ffl(cx), cy + 0.36 * ez, ez, 0.0, 0.5, Align::Center);
                if p1 {
                    lm_text(p, out, "P1", F_MONO, blood, ffl(cx), ffl((cy - 0.5 * ss) - c8), c10, 0.0, 0.5, Align::Center);
                }
                p.pop();
            }
        }
    }

    /// port: LM-SELECT-BACK — the back layer (under the transparent scene): the world, each card's fill, its screentone and its emblem,
    /// cut to the card; on a phone the other cards' text too. (Its `*render-transparent*` is DRAW-SCENE's on SELECT already: draw/mod.rs.)
    pub(crate) fn select_back(&mut self, out: &mut FrameOut) {
        self.sel_layout();
        let was = self.p.set_back(true); // (WITH-PAINT-BACK)
        self.world(out);
        let (now, rm) = (self.p.ui_clock, self.reduced);
        let narrow = narrow_p(self.lm_cw());
        let ch = self.lm_ch();
        let ez = self.css(if narrow { 0.3 * ch } else { f_max(160.0, f_min(0.4 * ch, 420.0)) });
        let md = self.md.clone();
        let c = &md.c;
        let cur = self.sel_cur();
        for k in 0..NC {
            let b = k * SEL_K;
            let (x, y, w, h) = (self.lmg(xy(k)), self.lmg(xy(k) + 1), self.lmg(wh(k)), self.lmg(wh(k) + 1));
            let kf = self.mn.sel_tr.value(b + 1, now, rm);
            let ke = self.mn.sel_tr.value(b + 2, now, rm);
            let r = md.card_order[k];
            let (dp, dr) = (self.css(6.0), self.css(1.2));
            let p = &mut self.p;
            p.reset();
            p.rect(out, x, y, w, h, col_mix(c.card_bg, c.card_foc, kf), None);
            p.clip(x, y, x + w, y + h, 0.0, 1.0, 0);
            p.grad(0.0, y + h, 0.0, y + 0.3 * h);
            p.dots(dp, dr);
            p.poly(out, &[x, y, x + w, y, x + w, y + h, x, y + h], c.card_dot, c.card_dot0);
            p.pattern_off();
            p.scissor(x, y, x + w, y + h);
            // the emblem: its em box's right edge at the card's right + 4 % of the card, its top at -4 % (translateX -6 % focused)
            if let Some(card) = md.cards[r].as_ref() {
                let eb = (y + -0.04 * h) + p.line_baseline(F_KANJI, ez, 1.0);
                let ex = (((x + w) + 0.04 * w) - ez) - ke * 0.06 * ez;
                lm_text(p, out, card.emblem, F_KANJI, col_mix(c.slate, c.emb_foc, ke), ex, eb, ez, 0.0, 0.5, Align::Start);
            }
            if narrow && r as i64 != cur {
                self.p.reset();
                self.card_text(out, k);
            }
        }
        self.p.reset();
        self.p.set_back(was);
    }

    /// port: LM-SELECT — the front: the eyebrow and heading, the two slots (the active one's blood border), the cards' text and hot
    /// boxes (the narrow window's other cards drawn in the back layer), the last page's DIFFICULTY / CAMERA rows and START.
    pub(crate) fn select(&mut self, out: &mut FrameOut) {
        self.sel_layout();
        let (now, rm) = (self.p.ui_clock, self.reduced);
        let cw = self.lm_cw();
        let narrow = narrow_p(cw);
        let (ph, mode) = (self.uv(2), self.uv(6).clamp(0, 3));
        let (x0, x1, y0) = (self.lmg(0), self.lmg(2), self.lmg(1));
        let hz = self.css(if narrow { 30.0 } else { f_max(30.0, f_min(0.04 * cw, 48.0)) });
        let md = self.md.clone();
        let c = &md.c;
        let (stone, paper, blood, ink) = (self.c.stone, self.c.paper, self.c.blood, self.c.ink);
        let (c10, c20) = (self.css(10.0), self.css(20.0));
        self.p.reset();
        let eb = ffl(y0 + self.p.line_baseline(F_MONO, c10, 1.0));
        lm_text(&mut self.p, out, "FIGHTERS · 4 PLAYABLE", F_MONO, stone, ffl(x0), eb, c10, 0.2, EM4, Align::Start);
        let hb = ffl((y0 + c20) + self.p.line_baseline(F_DISPLAY, hz, 0.9));
        lm_text(&mut self.p, out, sel_title(ph, mode), F_DISPLAY, paper, ffl(x0), hb, hz, 0.02, ED8, Align::Start);
        // the slots: right-aligned (narrow: under the heading, each half), bottom with the heading's
        {
            let who = md.sel_who[mode as usize];
            let sb = if narrow { y0 + self.css(114.0) } else { y0 + c20 + 0.9 * hz };
            let sh = self.css(49.0);
            let sy = sb - sh;
            let n1 = if ph >= 0 { md.card_name(self.uv(3)) } else { "—" };
            let n2 = if ph >= 1 { md.card_name(self.uv(4)) } else { "—" };
            let (bz, ez, c120, c30) = (self.css(20.0), self.css(9.0), self.css(120.0), self.css(30.0));
            let w1 = if narrow {
                0.5 * ((x1 - x0) - c10)
            } else {
                let a = lm_dw(&mut self.p, n1, bz, 0.06, WD8);
                let b = self.p.text_w(who[0], F_MONO, ez, 0.2);
                f_max(c120, c30 + f_max(a, b))
            };
            let w2 = if narrow {
                w1
            } else {
                let a = lm_dw(&mut self.p, n2, bz, 0.06, WD8);
                let b = self.p.text_w(who[1], F_MONO, ez, 0.2);
                f_max(c120, c30 + f_max(a, b))
            };
            let mut sx2 = x1 - w2;
            let sx1 = if narrow { x0 } else { (sx2 - c10) - w1 };
            if narrow {
                sx2 = x0 + w1 + c10;
            }
            let (c2, c16, c8, c21) = (self.css(2.0), self.css(16.0), self.css(8.0), self.css(21.0));
            for (sx, caption, name, i, done) in [(sx1, who[0], n1, 0, ph >= 1), (sx2, who[1], n2, 1, ph >= 2)] {
                let ka = self.mn.sel_tr2.value(i, now, rm);
                let p = &mut self.p;
                p.rect(out, sx, sy, c2, sh, col_mix(c.sel_line, blood, ka), None);
                let cb = ffl((sy + c8) + p.line_baseline(F_MONO, ez, 1.0));
                lm_text(p, out, caption, F_MONO, stone, ffl(sx + c16), cb, ez, 0.2, EM4, Align::Start);
                let nb = ffl((sy + c21) + p.line_baseline(F_DISPLAY, bz, 1.0));
                lm_text(p, out, name, F_DISPLAY, if ka > 0.5 || done { paper } else { stone }, ffl(sx + c16), nb, bz, 0.06, ED8, Align::Start);
            }
        }
        // the cards: hot boxes, the text (narrow: only the focused card's here)
        let cur = self.sel_cur();
        for k in 0..NC {
            let r = md.card_order[k] as i64;
            self.p.reset();
            let (x, y, w, h) = (self.lmg(xy(k)), self.lmg(xy(k) + 1), self.lmg(wh(k)), self.lmg(wh(k) + 1));
            self.lm_hot(8, r, x, y, x + w, y + h);
            if !(narrow && r != cur) {
                self.card_text(out, k);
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
                let op = h.mn.sel_tr2.value(live, now, rm);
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
