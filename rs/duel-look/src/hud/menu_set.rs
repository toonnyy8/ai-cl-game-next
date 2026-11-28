//! port: duel/lisp/lhud-menu-set.lisp — SETTINGS and CONTROLS (menu.css #s-settings, #s-controls, .side-title, .set, .opt, .drops,
//! .tabs, .kbd, .binds, .phone). Each screen: a system (the focus bar, the help line's height, the arrows, each option's slab and
//! colour, the drops; the tabs' slabs) from the model (V1 the cursor, V40-47 the settings, V9 / V10 / V50-57 the controls) and a view.
use super::battle::Hud;
use super::menu::{lm_dw, lm_text, shape_char_p, ED7, ED8, EM4, ES4, SET_K, WD8};
use super::menu_data::PhoneText;
use super::menu_geom::{self as geom, narrow_p, SET_ROWS};
use super::model::{alpha, col_mix, ffl, F_DISPLAY, F_KANJI, F_MONO, F_SANS};
use super::shapes::{Ell, Xf};
use super::text::Align;
use super::tween::{EASE, EASE_OUT};
use crate::draw::frame::FrameOut;
use duel_sim::math::{f_hypot, f_max, f_min};

impl<'d> Hud<'d> {
    /// port: LM-SIDE-TITLE — at `*lm-g*` [7] / [8]: K (Mincho blood), H1 ([9], .8 upper), PARA (14px / 1.75 steel, [10] wide; none
    /// when 0), 18 apart.
    fn side_title(&mut self, out: &mut FrameOut, k: &str, h1: &str, para: &str) {
        let narrow = narrow_p(self.lm_cw());
        let x = ffl(self.lmg(7));
        let mut y = self.lmg(8);
        let kz = self.css(if narrow { 28.0 } else { f_max(28.0, f_min(0.04 * self.lm_cw(), 52.0)) });
        let (hz, pw) = (self.lmg(9), self.lmg(10));
        let (c18, c14, blood, paper, steel) = (self.css(18.0), self.css(14.0), self.c.blood, self.c.paper, self.c.steel);
        let p = &mut self.p;
        p.reset();
        let b = ffl(y + p.line_baseline(F_KANJI, kz, 1.0));
        lm_text(p, out, k, F_KANJI, blood, x, b, kz, 0.1, 0.5, Align::Start);
        y = y + kz + c18;
        let b = ffl(y + p.line_baseline(F_DISPLAY, hz, 0.8));
        lm_text(p, out, h1, F_DISPLAY, paper, x, b, hz, -0.01, 0.5, Align::Start);
        y = y + 0.8 * hz + c18;
        if pw > 0.0 {
            p.pen(x, ffl(y), c14).edge(ES4);
            p.paragraph(out, para, F_SANS, steel, pw, 1.75, Align::Start);
        }
    }

    // ---------------------------------------------------------------- SETTINGS

    /// port: LM-SETTINGS-UPDATE — the cursor's bar, help and arrows; each option's slab and colour; the drops' on / current.
    pub(crate) fn settings_update(&mut self) {
        if self.uv(0) != 3 {
            return;
        }
        let (now, rm, cur, snap) = (self.p.ui_clock, self.reduced, self.uv(1), self.entered_p());
        let md = self.md.clone();
        let tr = &mut self.mn.set_tr;
        let mut to = |i: usize, v: f32, dur: f32, curve: i32| {
            tr.to(i, v, now, if snap { 0.0 } else { dur }, curve, 0.0, rm);
        };
        for i in 0..SET_ROWS {
            let b = i * SET_K;
            let f = if i as i64 == cur { 1.0 } else { 0.0 };
            to(b, f, 0.3, EASE_OUT);
            to(b + 1, 60.0 * f, 0.4, EASE_OUT);
            to(b + 2, f, 0.2, EASE);
            if let Some(row) = md.settings.get(i) {
                let v = self.ui.v[40 + i];
                for j in 0..row.opts.len() as i64 {
                    let o = b + 3 + 2 * j as usize;
                    if row.drops {
                        to(o, if j <= v { 1.0 } else { 0.0 }, 0.25, EASE);
                        to(o + 1, if j == v { 1.0 } else { 0.0 }, 0.25, EASE_OUT);
                    } else {
                        to(o, if j == v { 1.0 } else { 0.0 }, 0.3, EASE_OUT);
                        to(o + 1, if j == v { 1.0 } else { 0.0 }, 0.2, EASE);
                    }
                }
            }
        }
    }

    /// port: LM-CHOICES-W — row I's .choices width (device px): the arrows (desktop), its options or drops, 2 apart.
    fn choices_w(&mut self, i: usize) -> f32 {
        let md = self.md.clone();
        let row = &md.settings[i];
        let n = row.opts.len();
        let narrow = narrow_p(self.lm_cw());
        let mut w = if narrow { 0.0 } else { self.css(56.0) + self.css(4.0) };
        if row.drops {
            w += self.css(20.0) + n as f32 * self.css(9.0) + (n as f32 - 1.0) * self.css(7.0);
        } else {
            for (j, o) in row.opts.iter().enumerate() {
                let (c15, c24, c2) = (self.css(15.0), self.css(24.0), self.css(2.0));
                w += lm_dw(&mut self.p, o, c15, 0.12, WD8) + c24 + if j > 0 { c2 } else { 0.0 };
            }
        }
        w
    }

    /// Row I's label and help (`*lm-settings*` / `*lm-set-extra*`).
    fn set_row_text(&self, i: usize) -> (&'d str, Option<&'d str>) {
        let md = &self.md;
        match md.settings.get(i) {
            Some(r) => (r.en, Some(r.help)),
            None => md.set_extra[i - md.settings.len()],
        }
    }

    /// port: LM-SET-ROW-W — row I's width (device px) and its help's line count: the list's width, or on a narrow window with V41 = 1
    /// its fit-content.
    fn set_row_w(&mut self, i: usize) -> (f32, f32) {
        let narrow = narrow_p(self.lm_cw());
        let setting = i < self.md.settings.len();
        let (lab, help) = self.set_row_text(i);
        let pl = self.css(if narrow { 16.0 } else { 20.0 });
        let pr = self.css(if narrow { 10.0 } else { 18.0 });
        let lz = self.css(if narrow { 19.0 } else { 22.0 });
        let cw = if setting { self.choices_w(i) } else { 0.0 };
        let mut w = self.lmg(5);
        if narrow && self.uv(41) == 1 {
            let (c18, c12) = (self.css(18.0), self.css(12.0));
            let a = lm_dw(&mut self.p, lab, lz, 0.08, WD8) + c18 + cw;
            let b = help.map_or(0.0, |h| self.p.text_w(h, F_SANS, c12, 0.0));
            w = f_min(w, pl + f_max(a, b) + pr);
        }
        let mut lines = 0.0;
        if let Some(h) = help {
            let c12 = self.css(12.0);
            self.p.pen(0.0, 0.0, c12);
            lines = self.p.measure_paragraph(h, F_SANS, (w - pl) - pr) as f32;
        }
        (w, lines)
    }

    /// port: LM-SET-ROW — SETTINGS row I: the focus wash and bar, the label, the choices (arrows, options with their slabs or the
    /// drops), the help line clipped to its max-height, the rule; hot boxes for the row, each option and arrow.
    fn set_row(&mut self, out: &mut FrameOut, i: usize) {
        let (now, rm, d) = (self.p.ui_clock, self.reduced, self.lay.dpr());
        let b = i * SET_K;
        let narrow = narrow_p(self.lm_cw());
        let cmp = self.mn.g[11];
        let md = self.md.clone();
        let setting = i < md.settings.len();
        let (lab, help) = self.set_row_text(i);
        let pt = self.css(if narrow { 9.0 } else if cmp > 0.0 { 10.0 } else { 14.0 });
        let pl = self.css(if narrow { 16.0 } else { 20.0 });
        let pr = self.css(if narrow { 10.0 } else { 18.0 });
        let lz = self.css(if narrow { 19.0 } else { 22.0 });
        let mainh = self.css(if setting { if md.settings[i].drops { 28.0 } else { 31.0 } } else if narrow { 19.0 } else { 22.0 });
        let kh = self.mn.g2[i];
        let x = self.lmg(4);
        let y = d * self.mn.g[16 + i];
        let (w, _) = self.set_row_w(i);
        let cw = if setting { self.choices_w(i) } else { 0.0 };
        let h = d * geom::set_row_h(i, cmp, kh);
        let tv = |h: &Self, k: usize| h.mn.set_tr.value(k, now, rm);
        let kb = tv(self, b);
        let foc = i as i64 == self.uv(1);
        let c = &md.c;
        let (paper, stone, ink, blood) = (self.c.paper, self.c.stone, self.c.ink, self.c.blood);
        self.p.reset();
        self.lm_hot(3, i as i64, x, y, x + w, y + h);
        if foc {
            let p = &mut self.p;
            p.clip(x, y, x + w, y + h, 0.0, 1.0, 0);
            p.grad(x, 0.0, x + 0.7 * w, 0.0);
            p.poly(out, &[x, y, x + w, y, x + w, y + h, x, y + h], c.set_wash, c.set_wash0);
        }
        if kb > 0.002 {
            // the bar: 3 px, inset by the padding, scaleY from its middle
            let bt = y + pt;
            let bb = ((y + h) - pt) - 0.0;
            let bm = 0.5 * (bt + bb);
            let bh = kb * 0.5 * (bb - bt);
            let c3 = self.css(3.0);
            self.p.rect(out, x, bm - bh, c3, 2.0 * bh, blood, None);
        }
        self.p.rect(out, x, (y + h) - d, w, d, c.rule, None);
        let cy = y + pt + 0.5 * f_max(mainh, lz);
        let lb = ffl((cy - 0.5 * lz) + self.p.line_baseline(F_DISPLAY, lz, 1.0));
        lm_text(&mut self.p, out, lab, F_DISPLAY, if setting { paper } else { stone }, ffl(x + pl), lb, lz, 0.08, ED8, Align::Start);
        if setting {
            let row = &md.settings[i];
            let n = row.opts.len();
            let v = self.uv(40 + i);
            let mut cx = ((x + w) - pr) - cw;
            let ka = tv(self, b + 2);
            let (c14, c28, c2, c11) = (self.css(14.0), self.css(28.0), self.css(2.0), self.css(11.0));
            let arrow = |h: &mut Self, out: &mut FrameOut, cx: &mut f32, g: char, dir: i64| {
                h.lm_hot(5, 10 * i as i64 + dir, *cx, cy - c14, *cx + c28, cy + c14);
                if ka > 0.002 {
                    h.shape_glyph(out, g, *cx + c14, cy, c11, alpha(stone, ka));
                }
                *cx = *cx + c28 + c2;
            };
            if !narrow {
                arrow(self, out, &mut cx, '◀', 0);
            }
            if row.drops {
                // the drops: 9 wide, 10 + 4j tall, bottom-aligned in 28
                let mut dx = cx + self.css(10.0);
                for j in 0..n {
                    let on = tv(self, b + 3 + 2 * j);
                    let ck = tv(self, b + 4 + 2 * j);
                    let dh = self.css(10.0 + 4.0 * j as f32);
                    let sc = 1.0 + 0.15 * ck;
                    let bot = (cy - c14) + c28;
                    let cc = col_mix(col_mix(c.drop, paper, on), blood, ck);
                    let (c35, c125, c45) = (self.css(3.5), self.css(12.5), self.css(4.5));
                    self.lm_hot(4, (10 * i + j) as i64, dx - c35, cy - c14, dx + c125, cy + c14);
                    self.p.ellipse(out, dx + c45, bot - 0.5 * dh * sc, sc * c45, 0.5 * sc * dh, cc, Ell::default());
                    dx = dx + self.css(9.0) + self.css(7.0);
                }
                cx = dx + self.css(-7.0) + self.css(10.0) + c2;
            } else {
                for j in 0..n {
                    // the options: 800 15px .12em, padded 8 12, the slab under the current
                    let s = row.opts[j];
                    let (c15, c24, c155, c31, c12, c8) = (self.css(15.0), self.css(24.0), self.css(15.5), self.css(31.0), self.css(12.0), self.css(8.0));
                    let ow = lm_dw(&mut self.p, s, c15, 0.12, WD8) + c24;
                    let ks = tv(self, b + 3 + 2 * j);
                    let kc = tv(self, b + 4 + 2 * j);
                    let oy = cy - c155;
                    self.lm_hot(4, (10 * i + j) as i64, cx, oy, cx + ow, oy + c31);
                    self.slab(out, [cx, oy, cx + ow, oy + c31], ks, paper);
                    let tb = ffl((oy + c8) + self.p.line_baseline(F_DISPLAY, c15, 1.0));
                    lm_text(&mut self.p, out, s, F_DISPLAY, col_mix(stone, ink, kc), ffl(cx + c12), tb, c15, 0.12, ED8, Align::Start);
                    cx = cx + ow + c2;
                }
            }
            if !narrow {
                arrow(self, out, &mut cx, '▶', 1);
            }
            let _ = v;
        }
        // the help: 400 12px / 1.6 stone, under the row's first line (gap 6), clipped to its max-height
        if let Some(hs) = help
            && kh > 0.002
        {
            let hy = y + pt + f_max(mainh, lz) + self.css(6.0);
            let (c192, c12) = (self.css(19.2), self.css(12.0));
            let p = &mut self.p;
            p.push();
            p.scissor(-1e5, hy, 1e5, hy + kh * c192);
            p.pen(ffl(x + pl), ffl(hy), c12).edge(ES4);
            p.paragraph(out, hs, F_SANS, stone, (w - pl) - pr, 1.6, Align::Start);
            p.pop();
        }
    }

    /// port: LM-SETTINGS — the side title (設定, SETTINGS, the paragraph) and the nine rows.
    pub(crate) fn settings(&mut self, out: &mut FrameOut) {
        self.begin_geom();
        let (now, rm) = (self.p.ui_clock, self.reduced);
        for i in 0..SET_ROWS {
            // (the help's height: min(its lines x 19.2, the max-height tween), in lines)
            let (_, lines) = self.set_row_w(i);
            self.mn.g2[i] = f_min(19.2 * lines, self.mn.set_tr.value(1 + i * SET_K, now, rm)) / 19.2;
        }
        let (cw, ch, hv) = (self.lm_cw(), self.lm_ch(), self.mn.g2);
        geom::settings(&mut self.mn.g, cw, ch, &hv[..SET_ROWS]);
        let p = self.md.set_p;
        self.side_title(out, "設定", "SETTINGS", p);
        for i in 0..SET_ROWS {
            self.set_row(out, i);
        }
    }

    // ---------------------------------------------------------------- CONTROLS

    /// port: LM-CONTROLS-UPDATE — the column tabs' slabs and colours (V9 mod 10).
    pub(crate) fn controls_update(&mut self) {
        if self.uv(0) != 4 {
            return;
        }
        let (now, rm, snap) = (self.p.ui_clock, self.reduced, self.entered_p());
        let col = 0.max(self.uv(9)).rem_euclid(10);
        for k in 0..4 {
            let f = if k as i64 == col { 1.0 } else { 0.0 };
            self.mn.ctl_tr.to(k, f, now, if snap { 0.0 } else { 0.3 }, EASE_OUT, 0.0, rm);
            self.mn.ctl_tr.to(4 + k, f, now, if snap { 0.0 } else { 0.2 }, EASE, 0.0, rm);
        }
    }

    /// port: LM-DASHED-RECT — a dashed 1 px outline (stroke-dasharray 4 5) of the rect at X Y W H, the dashes scaled by SCALE.
    #[allow(clippy::too_many_arguments)]
    fn dashed_rect(&mut self, out: &mut FrameOut, x: f32, y: f32, w: f32, h: f32, col: [f32; 4], scale: f32) {
        let on = scale * self.css(4.0);
        let step = scale * self.css(9.0);
        let lw = self.lay.dpr();
        let p = &mut self.p;
        for (ax, ay, bx, by) in [(x, y, x + w, y), (x + w, y, x + w, y + h), (x + w, y + h, x, y + h), (x, y + h, x, y)] {
            let len = f_hypot(bx - ax, by - ay);
            let (ux, uy) = ((bx - ax) / len, (by - ay) / len);
            let mut s = 0.0f32;
            while s < len {
                let e = f_min(len, s + on);
                p.stroke(out, &[ax + ux * s, ay + uy * s, ax + ux * e, ay + uy * e], lw, col, 1.0, false);
                s += step;
            }
        }
    }

    /// port: LM-PHONE-CARD — the 560 x 330 card at `*lm-g*` [4] / [6], scaled [11]: the rounded card, the SP / ATTACK zones (dashed),
    /// the gesture list, the thumb rising over the ATTACK zone.
    fn phone_card(&mut self, out: &mut FrameOut) {
        let d = self.lay.dpr();
        let sc = d * self.mn.g[11];
        let (x, y, st) = (self.lmg(4), self.lmg(6), self.mn.t[1]);
        let md = self.md.clone();
        let (ty, top) = (self.twv(&md.thumb, st, 0), self.twv(&md.thumb, st, 1));
        let c = &md.c;
        let (paper, stone, steel, blood) = (self.c.paper, self.c.stone, self.c.steel, self.c.blood);
        let vx = |u: f32| x + sc * u;
        let vy = |u: f32| y + sc * u;
        let p = &mut self.p;
        p.reset();
        p.rbox(out, vx(280.0), vy(165.0), sc * 279.0, sc * 164.0, sc * 28.0, 1.0, 0.0, c.cap_line);
        p.rbox(out, vx(280.0), vy(165.0), sc * 279.0 - d, sc * 164.0 - d, sc * 28.0 - d, 1.0, 0.0, c.phone);
        p.rbox(out, vx(416.0), vy(98.0), sc * 116.0, sc * 64.0, sc * 6.0, 1.0, 0.0, c.zone_hi);
        p.rbox(out, vx(416.0), vy(230.0), sc * 116.0, sc * 64.0, sc * 6.0, 1.0, 0.0, c.zone_lo);
        self.dashed_rect(out, vx(300.0), vy(34.0), sc * 232.0, sc * 128.0, blood, sc / d);
        self.dashed_rect(out, vx(300.0), vy(166.0), sc * 232.0, sc * 128.0, c.zone_lo_line, sc / d);
        let p = &mut self.p;
        for &(ux, uy, kind, s) in &md.phone {
            let (px, py) = (vx(ux), vy(uy));
            match kind {
                PhoneText::Big => lm_text(p, out, s, F_DISPLAY, paper, px, py, sc * 22.0, 0.14, ED8, Align::Start),
                PhoneText::Zh => lm_text(p, out, s, F_SANS, stone, px, py, sc * 11.0, 0.1, ES4, Align::Start),
                // (.phone text's fill wins over the red attribute)
                PhoneText::Red | PhoneText::Mono => lm_text(p, out, s, F_MONO, steel, px, py, sc * 12.0, 0.1, 0.5, Align::Start),
            }
        }
        if top > 0.002 {
            p.push();
            p.opacity(top);
            p.transform(0.0, 0.0, Xf { dy: sc * ty, ..Xf::default() });
            p.ellipse(out, vx(460.0), vy(250.0), sc * 22.0, sc * 22.0, c.thumb, Ell::default());
            p.ellipse(out, vx(460.0), vy(250.0), sc * 22.0, sc * 22.0, paper, Ell { thick: d, ..Ell::default() });
            p.stroke(out, &[vx(460.0), vy(232.0), vx(460.0), vy(206.0)], sc * 2.0, paper, 1.0, false);
            p.stroke(out, &[vx(453.0), vy(214.0), vx(460.0), vy(206.0), vx(467.0), vy(214.0)], sc * 2.0, paper, 1.0, false);
            p.pop();
        }
    }

    /// port: LM-KBD — the 640 x 196 key map at X0 / Y0, SC device px a unit: 40 px caps 6 apart (SHIFT 70, the blood-stroked
    /// modifier), rows indented 18, SPACE 250 x 34; the caps bound in this column (a KEYS column) paper; the labels at 482.
    fn kbd(&mut self, out: &mut FrameOut, pad: bool, x0: f32, y0: f32, sc: f32) {
        let d = self.lay.dpr();
        let mut y = 8.0f32;
        let tz = sc * 13.0;
        let md = self.md.clone();
        let c = &md.c;
        let (paper, ink, steel, stone, blood) = (self.c.paper, self.c.ink, self.c.steel, self.c.stone, self.c.blood);
        let v = self.ui.v;
        let hot_p = |name: &str| !pad && (50..58).any(|i| name == md.bind_name(v[i], false));
        #[allow(clippy::too_many_arguments)]
        let cap = |h: &mut Self, out: &mut FrameOut, name: &str, cx: f32, cy: f32, cw: f32, ch: f32, md_: bool| {
            let hot = hot_p(name);
            let (bx, by, bw, bh) = (x0 + sc * cx, y0 + sc * cy, sc * cw, sc * ch);
            let p = &mut h.p;
            p.rbox(out, bx + 0.5 * bw, by + 0.5 * bh, 0.5 * bw, 0.5 * bh, sc * 4.0, 1.0, 0.0, if md_ { blood } else if hot { paper } else { c.cap_line });
            p.rbox(out, bx + 0.5 * bw, by + 0.5 * bh, 0.5 * bw - d, 0.5 * bh - d, f_max(0.0, sc * 4.0 - d), 1.0, 0.0, if hot { paper } else { c.ptr_bg });
            lm_text(p, out, name, F_MONO, if hot { ink } else { steel }, ffl(bx + 0.5 * bw), ffl(by + sc * 25.0), tz, 0.0, 0.5, Align::Center);
        };
        for (ri, r) in md.kbd_rows.iter().enumerate() {
            let mut cx = 8.0 + 18.0 * ri as f32;
            for k in r {
                let cw = if *k == "SHIFT" { 70.0 } else { 40.0 };
                cap(self, out, k, cx, y, cw, 40.0, *k == "SHIFT");
                cx = cx + cw + 6.0;
            }
            y += 46.0;
        }
        cap(self, out, "SPACE", 150.0, y, 250.0, 34.0, false);
        // the labels (400 10px mono stone .1em): the bound names then their roles, two runs
        let lz = sc * 10.0;
        let lx = ffl(x0 + sc * 482.0);
        for (uy, shift, i, word) in
            [(25.0, false, 7, " · BURST"), (41.0, true, 7, " · AWAKEN"), (71.0, false, 4, " · ATTACK"), (87.0, true, 4, " · SP"), (125.0, false, 6, " · FUNCTION"), (160.0, false, 5, " · STEP"), (176.0, true, 5, " · HOHO")]
        {
            let by = ffl(y0 + sc * uy);
            self.p.pen(lx, by, lz).spacing(0.1).edge(EM4);
            if shift {
                self.shape_glyph(out, '⇧', lx + 0.5 * lz, by - 0.36 * lz, lz, stone);
                self.p.pen(lx + lz, by, lz).spacing(0.1).edge(EM4);
                self.p.text(out, " + ", F_MONO, stone);
            }
            self.p.text(out, md.bind_name(v[50 + i], pad), F_MONO, stone);
            self.p.text(out, word, F_MONO, stone);
        }
    }

    /// port: LM-CONTROLS — the side title (操作, CONTROLS, the paragraph), then the keys page (the column tabs, the key map, the ⇧
    /// combos, the ten binding rows in two columns, the capture's PRESS) or, on a phone (V10), the gestures card.
    pub(crate) fn controls(&mut self, out: &mut FrameOut) {
        self.begin_geom();
        let phone = self.uv(10) == 1;
        let (now, rm, d) = (self.p.ui_clock, self.reduced, self.lay.dpr());
        let (cw, ch) = (self.lm_cw(), self.lm_ch());
        let narrow = narrow_p(cw);
        geom::controls(&mut self.mn.g, cw, ch, phone);
        let md = self.md.clone();
        self.side_title(out, "操作", "CONTROLS", if phone { md.ctl_p_phone } else { md.ctl_p });
        if phone {
            self.phone_card(out);
            return;
        }
        let c = &md.c;
        let (paper, stone, ink, steel, blood) = (self.c.paper, self.c.stone, self.c.ink, self.c.steel, self.c.blood);
        let col = 0.max(self.uv(9)).rem_euclid(10);
        let cap = self.uv(9) >= 10;
        let pad = col % 2 == 1;
        let (x, mut y, bw, tz) = (self.lmg(4), self.lmg(6), self.lmg(5), self.css(18.0));
        self.p.reset();
        // the tabs
        let mut tx = x;
        for k in 0..4 {
            let s = md.cols[k];
            let (c32, c38, c16, c10, c4) = (self.css(32.0), self.css(38.0), self.css(16.0), self.css(10.0), self.css(4.0));
            let ow = lm_dw(&mut self.p, s, tz, 0.12, WD8) + c32;
            self.lm_hot(6, k as i64, tx, y, tx + ow, y + c38);
            let ks = self.mn.ctl_tr.value(k, now, rm);
            self.slab(out, [tx, y, tx + ow, y + c38], ks, paper);
            let kc = self.mn.ctl_tr.value(4 + k, now, rm);
            let tb = ffl((y + c10) + self.p.line_baseline(F_DISPLAY, tz, 1.0));
            lm_text(&mut self.p, out, s, F_DISPLAY, col_mix(stone, ink, kc), ffl(tx + c16), tb, tz, 0.12, ED8, Align::Start);
            tx = tx + ow + c4;
        }
        y += self.css(52.0);
        let ksc = d * self.mn.g[11];
        self.kbd(out, pad, x, y, ksc);
        y += d * 196.0 * self.mn.g[11];
        // the combos: ⇧ + the cap and the word, 18 apart (12px / 1.6 sans steel)
        {
            let mut cx = x;
            let wz = self.css(if narrow { 11.0 } else { 12.0 });
            for k in 0..3 {
                let cb = md.combos[k];
                let (c6, c15) = (self.css(6.0), self.css(15.0));
                cx = cx + self.key_cap(out, "⇧", F_MONO, cx, y) + c6;
                lm_text(&mut self.p, out, "+", F_SANS, steel, ffl(cx), ffl(y + c15), wz, 0.0, 0.5, Align::Start);
                cx = cx + self.p.text_w("+", F_SANS, wz, 0.0) + c6;
                cx = cx + self.key_cap(out, if cb.0 == " " { "␣" } else { cb.0 }, F_MONO, cx, y) + c6;
                lm_text(&mut self.p, out, cb.1, F_SANS, steel, ffl(cx), ffl(y + c15), wz, 0.0, ES4, Align::Start);
                cx = cx + self.p.text_w(cb.1, F_SANS, wz, 0.0) + self.css(if narrow { 10.0 } else { 18.0 });
            }
        }
        y = y + self.css(22.0) + self.css(14.0);
        // the bindings: two columns 18 apart, rows 52.4 (narrow 33 / no small line) 2 apart
        let gap = self.css(if narrow { 10.0 } else { 18.0 });
        let cwd = 0.5 * (bw - gap);
        let (rh, az, sz) = (self.css(if narrow { 33.0 } else { 52.4 }), self.css(if narrow { 13.0 } else { 15.0 }), self.css(11.0));
        for i in 0..10 {
            let bx = x + (i % 2) as f32 * (cwd + gap);
            let by = y + (i / 2) as f32 * (rh + self.css(2.0));
            let r = md.binds[i];
            let foc = i as i64 == self.uv(1);
            let extra = i >= 8;
            let capt = cap && foc && i < 8;
            let (c8, c16, c3, c12, c22, c10) = (self.css(8.0), self.css(16.0), self.css(3.0), self.css(12.0), self.css(22.0), self.css(10.0));
            self.lm_hot(7, i as i64, bx, by, bx + cwd, by + rh);
            if foc {
                self.p.rect(out, bx, by, cwd, rh, c.bind_foc, None);
                self.p.rect(out, bx, by + c8, c3, rh - c16, blood, None);
            }
            self.p.rect(out, bx, (by + rh) - d, cwd, d, c.rule, None);
            let ay = by + self.css(if narrow { 8.0 } else { 9.0 });
            let ab = ffl(ay + self.p.line_baseline(F_DISPLAY, az, 1.2));
            lm_text(&mut self.p, out, r.0, F_DISPLAY, if extra { stone } else { paper }, ffl(bx + c12), ab, az, 0.1, ED7, Align::Start);
            if !narrow {
                let sb = ffl((ay + 1.2 * az) + self.p.line_baseline(F_SANS, sz, 1.4));
                lm_text(&mut self.p, out, r.1, F_SANS, stone, ffl(bx + c12), sb, sz, 0.1, ES4, Align::Start);
            }
            // the key: the binding's name (PRESS while capturing, pulsing in blood), ↺ / K for the two extra rows
            let name = if capt {
                "PRESS"
            } else if i == 8 {
                "↺"
            } else if i == 9 {
                "K"
            } else {
                md.bind_name(self.uv(50 + i), pad)
            };
            let nw = if shape_char_p(name) { name.chars().count() as f32 * c10 } else { self.p.text_w(name, F_MONO, c10, 0.0) };
            let kw = f_max(c22, nw + c12);
            let kx = ((bx + cwd) - c12) - kw;
            let ky = by + 0.5 * (rh - c22);
            if capt {
                let op = self.twv(&md.pulse1, self.mn.t[1], 0);
                let (c11, c105, c36) = (self.css(11.0), self.css(10.5), self.css(3.6));
                self.p.rbox(out, kx + 0.5 * kw, ky + c11, 0.5 * kw, c11, c3, 1.0, d, blood);
                lm_text(&mut self.p, out, name, F_MONO, alpha(blood, op), ffl(kx + 0.5 * kw), ffl(ky + c105 + c36), c10, 0.0, 0.5, Align::Center);
            } else {
                self.key_cap(out, name, F_MONO, kx, ky);
            }
        }
    }
}
