//! port: duel/lisp/lhud-menu.lisp — the menus drawn by Lisp: the frame (`Hud::menu_draw`, LHUD-MENU-DRAW: the systems, the pointer,
//! the screen's view, the rails and the cut), the backdrop (the wash; SELECT's world in the back layer), the rails, the cut between
//! screens, the pointer (hot boxes -> the screens' commands through `Ui`'s queue), the input kind, and the devices every screen
//! shares: the key cap, the shape glyphs, the brush, the seal, the torn paper, the option slab. The screens: menu_front.rs (TITLE,
//! MODE, RESULTS), menu_set.rs (SETTINGS, CONTROLS), menu_select.rs (SELECT); the tables menu_data.rs; the layout menu_geom.rs. The
//! model is webui.rs's `Ui` (V k), the one thing the views read of the game. 0 allocations a frame.
use super::battle::Hud;
use super::layout::FORM_NARROW;
use super::menu_geom::{self as geom, G, NC, SET_ROWS};
use super::model::{alpha, ffl, F_DISPLAY, F_KANJI, F_MONO};
use super::paint::Paint;
use super::shapes::{Ell, Xf};
use super::text::Align;
use super::tween::{tween_value, Transitions};
use crate::draw::frame::FrameOut;
use duel_sim::math::{f_max, f_min, f_sin};

/// SDF edges for the CSS weights each face is not baked at (lower = bolder) and the display face's condensing at 800 / 700.
pub(crate) const ED8: f32 = 0.53;
pub(crate) const ED7: f32 = 0.56;
pub(crate) const EM4: f32 = 0.55;
pub(crate) const ES4: f32 = 0.525;
pub(crate) const EK6: f32 = 0.55;
pub(crate) const WD8: f32 = 0.94;
pub(crate) const WD7: f32 = 0.9;
/// +HOT-MENU+: the menus' hot ids (10000 + kind x 1000 + n).
pub const HOT_MENU: i32 = 10000;
/// +ASH-N+.
const ASH_N: usize = 60;
/// +SEL-K+ / +SET-K+: transitions a SELECT card / a SETTINGS row.
pub(crate) const SEL_K: usize = 7;
pub(crate) const SET_K: usize = 15;

/// The keys LM-INPUT-STEP counts as the keyboard (SDL scancodes: W S A D J K, the arrows, Enter, Escape, Space).
pub const INPUT_KEYS: [u16; 13] = [26, 22, 4, 7, 13, 14, 82, 81, 80, 79, 40, 41, 44];

/// This frame's devices as the menus' look reads them (the driver's, before the draw): one of `INPUT_KEYS` pressed, a pad button of
/// LM-INPUT-STEP's pressed, a tap (its place), the mouse (window px), its motion and a left click.
#[derive(Clone, Copy, Debug, Default)]
pub struct MenuInput {
    pub key: bool,
    pub pad: bool,
    pub tap: Option<[f32; 2]>,
    pub mouse: [f32; 2],
    pub moved: bool,
    pub click: bool,
}

/// The menus' state (lhud-menu*.lisp's defvars: each screen's component state, changed only by its system).
pub struct Menu {
    /// `*lm-i*`: [0] the screen last drawn, [1] the input kind (0 keys, 1 pad, 2 touch), [2] the hot id under the mouse last frame.
    pub(crate) i: [i64; 8],
    /// `*lm-t*`: [0] the cut's start, [1] when the screen came up, [2] the ash's last clock.
    pub(crate) t: [f32; 4],
    /// `*lm-ash*` (x y r v s red per particle) and its LCG `*lm-rng*` (stepped on TITLE; no view draws it, as in the Lisp).
    ash: [f32; 6 * ASH_N],
    rng: i64,
    /// `*lm-fit*`.
    fit: [f32; 8],
    /// `*lm-g*` / `*lm-g2*` (CSS px) and `*lm-pts*`.
    pub(crate) g: G,
    pub(crate) g2: [f32; 16],
    pub(crate) pts: [f32; 144],
    pub(crate) ft_tr: Transitions,
    pub(crate) mode_tr: Transitions,
    pub(crate) mode_i: i64,
    pub(crate) mode_t: f32,
    pub(crate) res_tr: Transitions,
    pub(crate) sel_tr: Transitions,
    pub(crate) sel_tr2: Transitions,
    pub(crate) sel_t: [f32; NC],
    pub(crate) sel_i: [i64; NC],
    pub(crate) set_tr: Transitions,
    pub(crate) ctl_tr: Transitions,
    pub input: MenuInput,
}

impl Default for Menu {
    fn default() -> Menu {
        let mut m = Menu {
            i: [-1; 8],
            t: [-100.0; 4],
            ash: [0.0; 6 * ASH_N],
            rng: 12345,
            fit: [0.0; 8],
            g: [0.0; 32],
            g2: [0.0; 16],
            pts: [0.0; 144],
            ft_tr: Transitions::new(4, 0.0),
            mode_tr: Transitions::new(21, 0.0),
            mode_i: -1,
            mode_t: -100.0,
            res_tr: Transitions::new(9, 0.0),
            sel_tr: Transitions::new(NC * SEL_K, 0.0),
            sel_tr2: Transitions::new(16, 0.0),
            sel_t: [-100.0; NC],
            sel_i: [0; NC],
            set_tr: Transitions::new(SET_ROWS * SET_K, 0.0),
            ctl_tr: Transitions::new(8, 0.0),
            input: MenuInput::default(),
        };
        m.ash_init();
        m
    }
}

impl Menu {
    /// LM-RND — a cosmetic random 0..1 from the ash's own LCG (not the sim's stream).
    fn rnd(&mut self) -> f32 {
        self.rng = (self.rng * 1103 + 12345) & 0xFFFFF;
        self.rng as f32 / 1048576.0
    }
    /// port: LM-ASH-INIT — menu.js startAsh's particles, made once.
    fn ash_init(&mut self) {
        for i in 0..ASH_N {
            let o = 6 * i;
            self.ash[o] = self.rnd();
            self.ash[o + 1] = self.rnd();
            self.ash[o + 2] = 0.4 + 1.8 * self.rnd();
            self.ash[o + 3] = 0.00012 + 0.0004 * self.rnd();
            self.ash[o + 4] = 6.28 * self.rnd();
            self.ash[o + 5] = if self.rnd() < 0.06 { 1.0 } else { 0.0 };
        }
    }
}

// ---------------------------------------------------------------- text helpers (the Lisp's macros)

/// LM-TEXT — S with its baseline at BASE from X (ALIGN), SIZE px, letter SPACING, the SDF EDGE; the display face at 800 / 700
/// condensed by WD8 / WD7 about X.
#[allow(clippy::too_many_arguments)]
pub(crate) fn lm_text(p: &mut Paint, out: &mut FrameOut, s: &str, face: i32, col: [f32; 4], x: f32, base: f32, size: f32, spacing: f32, edge: f32, align: Align) {
    let k = if face == F_DISPLAY && edge == ED8 {
        Some(WD8)
    } else if face == F_DISPLAY && edge == ED7 {
        Some(WD7)
    } else {
        None
    };
    match k {
        Some(k) => {
            p.push();
            p.transform(x, 0.0, Xf { sx: k, ..Xf::default() });
            p.pen(x, base, size).spacing(spacing).edge(edge);
            p.text_aligned(out, s, face, col, align);
            p.pop();
        }
        None => {
            p.pen(x, base, size).spacing(spacing).edge(edge);
            p.text_aligned(out, s, face, col, align);
        }
    }
}

/// LM-DW — the width of display text S at 800 (condensed by K).
pub(crate) fn lm_dw(p: &mut Paint, s: &str, size: f32, spacing: f32, k: f32) -> f32 {
    k * p.text_w(s, F_DISPLAY, size, spacing)
}

/// LM-SHAPE-CHAR-P — is S made only of the glyphs no face carries (⇧ ␣ ▶ ◀ ✚ ↺)?
pub(crate) fn shape_char_p(s: &str) -> bool {
    !s.is_empty() && s.chars().all(|c| "⇧␣▶◀✚↺".contains(c))
}

impl<'d> Hud<'d> {
    #[inline]
    pub(crate) fn uv(&self, k: usize) -> i64 {
        self.ui.v[k]
    }
    #[inline]
    pub(crate) fn css(&self, k: f32) -> f32 {
        self.lay.css(k)
    }
    /// LM-CW / LM-CH: the window in CSS px.
    #[inline]
    pub(crate) fn lm_cw(&self) -> f32 {
        self.lay.w() / self.lay.dpr()
    }
    #[inline]
    pub(crate) fn lm_ch(&self) -> f32 {
        self.lay.h() / self.lay.dpr()
    }
    /// LMG: box value I of `*lm-g*` in device px.
    #[inline]
    pub(crate) fn lmg(&self, i: usize) -> f32 {
        self.lay.dpr() * self.mn.g[i]
    }
    /// LM-BEGIN-GEOM — `*lm-g*` [0..3] := this frame's content box.
    pub(crate) fn begin_geom(&mut self) {
        let (l, d) = (self.lay, self.lay.dpr());
        let (cw, ch) = (self.lm_cw(), self.lm_ch());
        geom::content(&mut self.mn.g, cw, ch, l.inset(2) / d, l.inset(3) / d, l.inset(0) / d, l.inset(1) / d);
    }
    /// LM-ENTERED-P — did the screen come up this frame?
    #[inline]
    pub(crate) fn entered_p(&self) -> bool {
        self.mn.t[1] == self.p.ui_clock
    }
    /// LM-HOT — a hot box of KIND, N.
    pub(crate) fn lm_hot(&mut self, kind: i32, n: i64, x0: f32, y0: f32, x1: f32, y1: f32) {
        self.hot.add(HOT_MENU + 1000 * kind + n as i32, x0, y0, x1, y1, &self.p.xf);
    }
    /// TWV: animation A at NOW from START (reduced motion as the HUD's).
    #[inline]
    pub(crate) fn twv(&self, a: &[f32], start: f32, prop: usize) -> f32 {
        tween_value(a, start, self.p.ui_clock, prop, self.reduced)
    }

    // ---------------------------------------------------------------- the systems

    /// port: LM-ASH-STEP — the title's ash: rise, sway, wrap to the bottom at a new x (the UI clock's dt in ms, at most 50).
    fn ash_step(&mut self) {
        let now = self.p.ui_clock;
        let mn = &mut self.mn;
        let dt = f_min(50.0, 1000.0 * (now - mn.t[2]));
        mn.t[2] = now;
        if dt > 0.0 && !self.reduced {
            for i in 0..ASH_N {
                let o = 6 * i;
                mn.ash[o + 1] -= mn.ash[o + 3] * dt;
                mn.ash[o + 4] += dt * 0.0011;
                mn.ash[o] += f_sin(mn.ash[o + 4]) * 0.00025 * dt;
                if mn.ash[o + 1] < -0.02 {
                    mn.ash[o + 1] = 1.02;
                    mn.ash[o] = mn.rnd();
                }
            }
        }
    }

    /// port: LM-INPUT-STEP — menu.js's input kind: a key (or a click) -> keys, a pad button -> pad, a tap -> touch.
    fn input_step(&mut self) {
        let i = self.mn.input;
        if i.key || i.click {
            self.mn.i[1] = 0;
        } else if i.pad {
            self.mn.i[1] = 1;
        } else if i.tap.is_some() {
            self.mn.i[1] = 2;
        }
    }

    /// port: LM-SYSTEMS — a new screen starts the cut (not the first screen, not under reduced motion), the input kind, the ash, then
    /// each screen's system.
    fn menu_systems(&mut self, scr: i64) {
        let now = self.p.ui_clock;
        if scr != self.mn.i[0] {
            if scr > 0 && self.mn.i[0] > 0 && !self.reduced {
                self.mn.t[0] = now;
            }
            if scr > 0 {
                self.mn.t[1] = now;
            }
            self.mn.i[0] = scr;
        }
        self.input_step();
        if scr == 1 {
            self.ash_step();
        }
        self.mode_update();
        self.results_update();
        self.settings_update();
        self.controls_update();
        self.select_update();
    }

    // ---------------------------------------------------------------- the pointer

    /// port: LM-PRESS — a click (TAP false) or a tap on hot box ID: menu.js's click handler, as commands.
    fn press(&mut self, id: i32, tap: bool) {
        let scr = self.uv(0);
        let (k, n) = if id >= HOT_MENU { (((id - HOT_MENU) / 1000) as i64, ((id - HOT_MENU) % 1000) as i64) } else { (-1, -1) };
        let u = &mut self.ui;
        if u.v[11] != 1 && (scr == 1 || scr == 6) {
        } else if scr == 1 {
            u.send(2, 0);
        } else if scr == 4 && u.v[10] == 1 {
            u.send(2, 0);
        } else if k == 1 || k == 2 {
            u.send(1, n);
            u.send(2, 0);
        } else if k == 3 {
            if n >= self.md.settings.len() as i64 {
                u.send(1, n);
                u.send(2, 0);
            } else {
                u.send(1, n);
            }
        } else if k == 4 {
            u.send(7, n);
        } else if k == 5 {
            u.send(1, n.div_euclid(10));
            u.send(if n % 10 == 0 { 4 } else { 5 }, 0);
        } else if k == 6 {
            u.send(8, n);
        } else if k == 7 {
            u.send(1, n);
            u.send(2, 0);
        } else if k == 8 {
            let cur = if u.v[2] == 1 { u.v[4] } else { u.v[3] };
            if u.v[2] < 2 {
                if n != cur {
                    u.send(6, n);
                }
                if n == cur || !tap {
                    u.send(2, 0);
                }
            }
        } else if k == 9 {
            let d = n - u.v[5];
            u.send(1, 0); // (LM-SELECT-ROW-OF 1: always the first row)
            for _ in 0..d.abs() {
                u.send(if d > 0 { 5 } else { 4 }, 0);
            }
        } else if k == 10 {
            if n != u.v[7] {
                u.send(1, if u.v[8] & 1 != 0 { 1 } else { 0 }); // (LM-SELECT-ROW-OF 2)
                u.send(5, 0);
            }
        } else if k == 11 {
            u.send(2, 0);
        }
    }

    /// port: LM-HOVER — the mouse entered hot box ID: its row becomes the cursor.
    fn hover(&mut self, id: i32) {
        if id >= HOT_MENU {
            let (k, n) = ((id - HOT_MENU) / 1000, ((id - HOT_MENU) % 1000) as i64);
            let row = match k {
                1 | 2 | 3 | 7 => n,
                4 | 5 => n.div_euclid(10),
                _ => -1,
            };
            if row >= 0 && row != self.uv(1) {
                self.ui.send(1, row);
            }
        }
    }

    /// port: LM-POINTER — this frame's pointer against last frame's hot boxes: hover on the mouse moving into a new box, a click or a
    /// tap presses.
    fn pointer(&mut self) {
        let i = self.mn.input;
        let [mx, my] = i.mouse;
        if i.moved {
            let h = self.hot.hit(mx, my);
            if h as i64 != self.mn.i[2] {
                self.mn.i[2] = h as i64;
                if h >= 0 {
                    self.hover(h);
                }
            }
        }
        if i.click {
            let h = self.hot.hit(mx, my);
            self.press(h, false);
        }
        if let Some([tx, ty]) = i.tap {
            let h = self.hot.hit(tx, ty);
            self.press(h, true);
        }
    }

    // ---------------------------------------------------------------- the backdrop

    /// LM-TONE — the screentone (7 px dots at ALPHA) masked by a 170-degree gradient FROM -> TO over the window.
    fn tone(&mut self, out: &mut FrameOut, a: f32, from: f32, to: f32) {
        let (w, h) = (self.lay.w(), self.lay.h());
        let (dx, dy) = (0.17365f32, 0.98481f32);
        let len = w * dx + h * dy;
        let x0 = 0.5 * w - 0.5 * len * dx;
        let y0 = 0.5 * h - 0.5 * len * dy;
        let c = alpha(self.md.c.tone, 0.16 * a);
        let (dots, rad) = (self.css(7.0), self.css(1.15));
        let p = &mut self.p;
        let pts = [0.0, 0.0, w, 0.0, w, h, 0.0, h];
        p.clip(0.0, 0.0, w, h, 0.0, 1.0, 0);
        p.grad(x0 + from * len * dx, y0 + from * len * dy, x0 + to * len * dx, y0 + to * len * dy);
        p.dots(dots, rad);
        p.poly(out, &pts, self.md.c.tone0, c);
        p.pattern_off();
    }

    /// port: LM-WASH — every screen but SELECT: the radial ink, the vertical ink, the screentone.
    fn wash(&mut self, out: &mut FrameOut) {
        let (w, h) = (self.lay.w(), self.lay.h());
        let p = &mut self.p;
        p.reset();
        p.radial(out, 0.7 * w, 0.3 * h, 1.2 * w, 0.9 * h, &self.md.wash_st);
        p.rect(out, 0.0, 0.0, w, h, self.md.c.wash0, Some(self.md.c.wash1));
        self.tone(out, 0.45, 0.25, 0.8);
    }

    /// port: LM-WORLD — SELECT's back layer: the radial night, its screentone, the paper grain's mean.
    pub(crate) fn world(&mut self, out: &mut FrameOut) {
        let (w, h) = (self.lay.w(), self.lay.h());
        let p = &mut self.p;
        p.reset();
        p.rect(out, 0.0, 0.0, w, h, self.c.ink, None);
        p.radial(out, 0.78 * w, 0.18 * h, 1.2 * w, 0.8 * h, &self.md.world_st);
        self.tone(out, 0.5, 0.2, 0.75);
        self.p.rect(out, 0.0, 0.0, w, h, self.md.c.grain, None);
    }

    // ---------------------------------------------------------------- shared devices

    /// port: LM-KEY-CAP — menu.css .key at X / TOP: min 22 wide, 22 tall, the label 10px mono paper (a shape label drawn as shapes);
    /// its width.
    pub(crate) fn key_cap(&mut self, out: &mut FrameOut, s: &str, face: i32, x: f32, y: f32) -> f32 {
        let dpr = self.lay.dpr();
        let fz = self.css(10.0);
        let tw = self.p.text_w(s, face, fz, 0.0);
        let shape = shape_char_p(s);
        let nch = s.chars().count();
        let w = f_max(self.css(22.0), (if shape { nch as f32 * self.css(10.0) } else { tw }) + self.css(12.0));
        let (h, r) = (self.css(22.0), self.css(3.0));
        let (cl, cb, paper) = (self.md.c.cap_line, self.md.c.cap_bg, self.c.paper);
        self.p.rbox(out, x + 0.5 * w, y + 0.5 * h, 0.5 * w, 0.5 * h, r, 1.0, 0.0, cl);
        self.p.rbox(out, x + 0.5 * w, y + 0.5 * (h - dpr), 0.5 * w - dpr, 0.5 * (h - dpr) - dpr, f_max(0.0, r - dpr), 1.0, 0.0, cb);
        if shape {
            for (i, c) in s.chars().enumerate() {
                let cx = x + 0.5 * w + (i as f32 - 0.5 * (nch as f32 - 1.0)) * self.css(10.0);
                self.shape_glyph(out, c, cx, y + 0.5 * (h - dpr), self.css(10.0), paper);
            }
        } else {
            lm_text(&mut self.p, out, s, face, paper, ffl(x + 0.5 * w), ffl(y + 0.5 * (h - dpr) + 0.36 * fz), fz, 0.0, 0.5, Align::Center);
        }
        w
    }

    /// port: LM-SHAPE-GLYPH — C (⇧ ␣ ▶ ◀ ✚ ↺) as strokes / a polygon centred at CX CY, its em E.
    pub(crate) fn shape_glyph(&mut self, out: &mut FrameOut, c: char, cx: f32, cy: f32, e: f32, col: [f32; 4]) {
        let h = 0.5 * e;
        let lw = f_max(self.lay.dpr(), 0.11 * e);
        let p = &mut self.p;
        match c {
            '⇧' => {
                let q = [cx, cy - h, cx + h, cy, cx + 0.25 * e, cy, cx + 0.25 * e, cy + h, cx - 0.25 * e, cy + h, cx - 0.25 * e, cy, cx - h, cy, cx - 0.0, cy - h];
                p.stroke(out, &q, lw, col, 1.0, true);
            }
            '␣' => {
                let q = [cx - h, cy - 0.15 * e, cx - h, cy + 0.2 * e, cx + h, cy + 0.2 * e, cx + h, cy - 0.15 * e];
                p.stroke(out, &q, lw, col, 1.0, false);
            }
            '▶' | '◀' => {
                let d = if c == '▶' { 1.0 } else { -1.0 };
                let q = [cx - d * 0.32 * e, cy - 0.4 * e, cx + d * 0.4 * e, cy, cx - d * 0.32 * e, cy + 0.4 * e];
                p.clip(-1e6, -1e6, 1e6, 1e6, 0.0, 1.0, 0);
                p.poly(out, &q, col, col);
            }
            '✚' => {
                p.stroke(out, &[cx - h, cy, cx + h, cy], 1.6 * lw, col, 1.0, false);
                p.stroke(out, &[cx, cy - h, cx, cy + h], 1.6 * lw, col, 1.0, false);
            }
            '↺' => {
                p.ellipse(out, cx, cy, 0.38 * e, 0.38 * e, col, Ell { thick: lw, frac: 0.8, ..Ell::default() });
                let q = [cx - 0.05 * e, cy - 0.62 * e, cx + 0.18 * e, cy - 0.38 * e, cx - 0.05 * e, cy - 0.14 * e];
                p.clip(-1e6, -1e6, 1e6, 1e6, 0.0, 1.0, 0);
                p.poly(out, &q, col, col);
            }
            _ => {}
        }
    }

    /// port: LM-BRUSH — the brush behind a focused row: the box B (x0 y0 x1 y1), scaleX K from the left (FLIP: from the right,
    /// mirrored).
    pub(crate) fn brush(&mut self, out: &mut FrameOut, b: [f32; 4], k: f32, flip: bool) {
        if k <= 0.002 {
            return;
        }
        let [x0, y0, x1, y1] = b;
        let (sx, sy) = ((x1 - x0) / 600.0, (y1 - y0) / 60.0);
        let (paper, paper0, s1, s2) = (self.c.paper, self.md.c.paper0, self.md.c.streak1, self.md.c.streak2);
        let p = &mut self.p;
        p.push();
        p.transform(if flip { x1 } else { x0 }, 0.0, Xf { sx: k, ..Xf::default() });
        let md = &self.md;
        let pts = &mut self.mn.pts;
        for (src, c0, c1, tail) in [(&md.brush, paper, paper0, true), (&md.streak1, s1, s1, false), (&md.streak2, s2, s2, false)] {
            let n = src.len() / 2;
            for i in 0..n {
                let ux = src[2 * i];
                pts[2 * i] = if flip { x1 - sx * ux } else { x0 + sx * ux };
                pts[2 * i + 1] = y0 + sy * src[2 * i + 1];
            }
            if tail {
                // (the gradient is per vertex: the solid part and the tail are cut apart at 86 %, the split not antialiased)
                let xs = if flip { x1 - sx * 516.0 } else { x0 + sx * 516.0 };
                let xe = if flip { x1 - sx * 600.0 } else { x0 + sx * 600.0 };
                if flip { p.clip(xs, -1e6, 1e6, 1e6, 0.0, 1.0, 0) } else { p.clip(-1e6, -1e6, xs, 1e6, 0.0, 1.0, 0) }
                p.poly(out, &pts[..2 * n], c0, c0);
                if flip { p.clip(-1e6, -1e6, xs, 1e6, 0.0, 1.0, 0) } else { p.clip(xs, -1e6, 1e6, 1e6, 0.0, 1.0, 0) }
                p.grad(xs, 0.0, xe, 0.0);
                p.poly(out, &pts[..2 * n], c0, c1);
            } else {
                p.clip(-1e6, -1e6, 1e6, 1e6, 0.0, 1.0, 0);
                p.poly(out, &pts[..2 * n], c0, c1);
            }
        }
        p.pop();
    }

    /// port: LM-SEAL — a blood square at CX CY, SIZE, the kanji S (Mincho, FZ px) paper; scaled SC and turned ROT degrees.
    #[allow(clippy::too_many_arguments)]
    pub(crate) fn lm_seal(&mut self, out: &mut FrameOut, s: &str, cx: f32, cy: f32, size: f32, fz: f32, sc: f32, rot: f32) {
        if sc <= 0.002 {
            return;
        }
        let (hs, dpr) = (0.5 * size, self.lay.dpr());
        let (r3, r2) = (self.css(3.0), self.css(2.0));
        let (blood, hi, paper) = (self.c.blood, self.md.c.seal_hi, self.c.paper);
        let p = &mut self.p;
        p.push();
        p.transform(cx, cy, Xf { sx: sc, sy: sc, rot: 0.017453 * rot, ..Xf::default() });
        p.rbox(out, cx, cy, hs, hs, r3, 1.0, 0.0, blood);
        p.rbox(out, cx, cy, hs - dpr, hs - dpr, r2, 1.0, 2.0 * dpr, hi);
        lm_text(p, out, s, F_KANJI, paper, ffl(cx), cy + 0.36 * fz, fz, 0.0, 0.5, Align::Center);
        p.pop();
    }

    /// port: LM-TORN — torn paper: the box B as a polygon whose edges are jittered by a fixed hash (±J device px), filled COL, then
    /// DOTS (a 5 px halftone).
    pub(crate) fn torn(&mut self, out: &mut FrameOut, b: [f32; 4], j: f32, col: [f32; 4], dots: bool, seed: i64) {
        let [x0, y0, x1, y1] = b;
        let hash = |a: i64, b: i64| ((a * 131 + b * 977 + 7) * 1103).rem_euclid(1021) as f32 / 1020.0;
        let side = 8;
        let pts = &mut self.mn.pts;
        let mut n = 0;
        let mut pt = |x: f32, y: f32| {
            (pts[2 * n], pts[2 * n + 1]) = (x, y);
            n += 1;
        };
        for i in 0..side {
            let u = i as f32 / side as f32;
            pt(x0 + u * (x1 - x0), y0 + j * (2.0 * hash(seed, i) - 1.0));
        }
        for i in 0..side {
            let u = i as f32 / side as f32;
            pt(x1 + j * (2.0 * hash(seed, 20 + i) - 1.0), y0 + u * (y1 - y0));
        }
        for i in 0..side {
            let u = i as f32 / side as f32;
            pt(x1 - u * (x1 - x0), y1 + j * (2.0 * hash(seed, 40 + i) - 1.0));
        }
        for i in 0..side {
            let u = i as f32 / side as f32;
            pt(x0 + j * (2.0 * hash(seed, 60 + i) - 1.0), y1 - u * (y1 - y0));
        }
        let (dp, dr, dot) = (self.css(5.0), self.css(0.9), self.md.c.paper_dot);
        let p = &mut self.p;
        p.clip(-1e6, -1e6, 1e6, 1e6, 0.0, 1.0, 0);
        p.centre(0.5 * (x0 + x1), 0.5 * (y0 + y1));
        p.poly(out, &self.mn.pts[..2 * n], col, col);
        if dots {
            p.clip(-1e6, -1e6, 1e6, 1e6, 0.0, 1.0, 0);
            p.centre(0.5 * (x0 + x1), 0.5 * (y0 + y1));
            p.dots(dp, dr);
            p.poly(out, &self.mn.pts[..2 * n], dot, dot);
            p.pattern_off();
        }
    }

    /// port: LM-SLAB — the skewed paper slab behind a current option: the box B inset 2px -4px, skewX(-14deg), scaleX K, COL.
    pub(crate) fn slab(&mut self, out: &mut FrameOut, b: [f32; 4], k: f32, col: [f32; 4]) {
        if k <= 0.002 {
            return;
        }
        let x0 = b[0] - self.css(4.0);
        let y0 = b[1] + self.css(2.0);
        let x1 = b[2] + self.css(4.0);
        let y1 = b[3] - self.css(2.0);
        let sk = 0.2493 * 0.5 * (y1 - y0);
        let xr = x0 + k * (x1 - x0);
        let q = [x0 + sk, y0, xr + sk, y0, xr - sk, y1, x0 - sk, y1];
        self.p.clip(-1e6, -1e6, 1e6, 1e6, 0.0, 1.0, 0);
        self.p.poly(out, &q, col, col);
    }

    // ---------------------------------------------------------------- the rails

    /// port: LM-HINTS — the bottom rail's hints from X, the row's top Y: MOVE, CHANGE, CONFIRM / START, BACK by the input kind; narrow
    /// windows drop MOVE and BACK.
    fn hints(&mut self, out: &mut FrameOut, scr: i64, mut x: f32, y: f32) {
        let k = self.mn.i[1];
        let narrow = self.lay.menu_form() == FORM_NARROW;
        let (fz, gap, g2) = (self.css(10.0), self.css(14.0), self.css(7.0));
        let stone = self.c.stone;
        let mut hint = |h: &mut Self, out: &mut FrameOut, cap: &str, word: &str| {
            let w = h.key_cap(out, cap, F_MONO, x, y);
            x = x + w + g2;
            let b = ffl(y + 0.5 * h.css(22.0) + 0.36 * fz);
            lm_text(&mut h.p, out, word, F_MONO, stone, ffl(x), b, fz, 0.1, EM4, Align::Start);
            x = x + h.p.text_w(word, F_MONO, fz, 0.1) + gap;
        };
        if scr != 1 && !narrow {
            hint(self, out, if k == 1 { "✚" } else { "W S" }, "MOVE");
        }
        if scr == 3 || scr == 5 {
            hint(self, out, if k == 1 { "◀▶" } else { "A D" }, "CHANGE");
        }
        hint(self, out, match k {
            1 => "A",
            2 => "TAP",
            _ => "J",
        }, if scr == 1 { "START" } else { "CONFIRM" });
        if scr != 1 && !narrow {
            hint(self, out, match k {
                1 => "B",
                2 => "BACK",
                _ => "K",
            }, "BACK");
        }
    }

    /// port: LM-RAILS — the top rail (the blood tick and SOUL DUEL NEXT, the crumb at the right) and the bottom rail (the hints).
    fn rails(&mut self, out: &mut FrameOut, scr: i64) {
        let l = self.lay;
        let (w, h) = (l.w(), l.h());
        let narrow = l.menu_form() == FORM_NARROW;
        let gl = f_max(self.css(16.0), l.inset(2)) + self.css(8.0);
        let gr = f_max(self.css(16.0), l.inset(3)) + self.css(8.0);
        let top = l.inset(0) + self.css(if narrow { 12.0 } else { 14.0 });
        let mz = self.css(15.0);
        let cr = self.md.screens[scr.clamp(0, 6) as usize];
        let (blood, steel, stone) = (self.c.blood, self.c.steel, self.c.stone);
        let (c11, c1, c22, c2, c32) = (self.css(11.0), self.css(1.0), self.css(22.0), self.css(2.0), self.css(32.0));
        let p = &mut self.p;
        p.reset();
        p.push();
        p.transform(gl + c11, top + 0.5 * mz, Xf { rot: -0.4189, ..Xf::default() });
        p.rect(out, gl + 0.0, (top + 0.5 * mz) - c1, c22, c2, blood, None);
        p.pop();
        let base = top + p.line_baseline(F_DISPLAY, mz, 1.0);
        lm_text(p, out, "SOUL DUEL NEXT", F_DISPLAY, steel, ffl(gl + c32), ffl(base), mz, 0.18, ED8, Align::Start);
        if let Some((kj, word)) = cr {
            let kz = self.css(13.0);
            let kw = self.p.text_w(kj, F_KANJI, kz, 0.1);
            let kx = (w - gr) - kw;
            let wz = self.css(10.0);
            let cy = top + 0.5 * mz;
            let c10 = self.css(10.0);
            let p = &mut self.p;
            let kb = (cy - 0.5 * kz) + p.line_baseline(F_KANJI, kz, 1.0);
            lm_text(p, out, kj, F_KANJI, steel, ffl(kx), ffl(kb), kz, 0.1, 0.5, Align::Start);
            if !narrow {
                let wb = (cy - 0.5 * wz) + p.line_baseline(F_MONO, wz, 1.0);
                lm_text(p, out, word, F_MONO, stone, ffl(kx - c10), ffl(wb), wz, 0.14, EM4, Align::End);
            }
        }
        let y = ((h - l.inset(1)) - self.css(14.0)) - self.css(22.0);
        self.hints(out, scr, gl, y);
    }

    /// port: LM-CUT — the screen change's cut over everything: the ink wipe and the blood diagonal, drawn by its middle, then faded.
    fn cut(&mut self, out: &mut FrameOut) {
        let (now, st) = (self.p.ui_clock, self.mn.t[0]);
        if now - st >= 0.4 {
            return;
        }
        let (w, h) = (self.lay.w(), self.lay.h());
        let pr = self.twv(&self.md.cut_ink, st, 0);
        let dr = self.twv(&self.md.cut_line, st, 0);
        let op = self.twv(&self.md.cut_line, st, 1);
        let (ink, blood, c3) = (self.c.ink, self.c.blood, self.css(3.0));
        let p = &mut self.p;
        p.reset();
        if pr < 0.55 {
            let u = pr / 0.55;
            p.clip(-1e6, -1e6, 1e6, 1e6, 0.0, 1.0, 0);
            p.poly(out, &[u * w, 0.0, w, 0.0, w, h, 0.0, h], ink, ink);
        } else {
            let u = (pr - 0.55) / 0.45;
            if u < 0.999 {
                p.clip(-1e6, -1e6, 1e6, 1e6, 0.0, 1.0, 0);
                p.poly(out, &[w, u * h, w, h, u * w, h], ink, ink);
            }
        }
        if op > 0.002 && dr > 0.002 {
            p.stroke(out, &[1.04 * w, -0.04 * h, -0.04 * w, 1.04 * h], c3, alpha(blood, op), dr, true);
        }
    }

    // ---------------------------------------------------------------- the frame

    /// port: LM-ZOOM! — the frame's density for screen SCR's view, shrunk when its stack did not fit last frame (LM-UNZOOM! puts it
    /// back; the rails and the cut keep the real one).
    fn zoom(&mut self, scr: usize) {
        let l = &mut self.lay.0;
        let d = l[2];
        let k = geom::fit_k(self.mn.fit[scr], l[1] / d, l[4] / d, l[5] / d);
        self.mn.fit[7] = d;
        l[2] = d * k;
        l[9] = l[0] / (d * k);
    }
    fn unzoom(&mut self, scr: usize) {
        let l = &mut self.lay.0;
        let d = self.mn.fit[7];
        self.mn.fit[scr] = self.mn.g[31];
        l[2] = d;
        l[9] = l[0] / d;
    }

    /// port: LHUD-MENU-DRAW — the menus of this frame (after LHUD-DRAW set the frame's layout and started the hot boxes): the systems,
    /// the pointer against last frame's boxes, the screen (SELECT's back layer and world under the scene; MODE, SETTINGS, CONTROLS and
    /// RESULTS shrunk to fit a short window), the rails and the cut.
    pub fn menu_draw(&mut self, out: &mut FrameOut) {
        let scr = self.uv(0);
        self.menu_systems(scr);
        if scr > 0 {
            self.pointer();
            if scr == 5 {
                self.select_back(out);
            } else {
                self.wash(out);
            }
            match scr {
                1 => self.title(out),
                5 => self.select(out),
                2 | 3 | 4 | 6 => {
                    self.zoom(scr as usize);
                    match scr {
                        2 => self.mode(out),
                        3 => self.settings(out),
                        4 => self.controls(out),
                        _ => self.results(out),
                    }
                    self.unzoom(scr as usize);
                }
                _ => {}
            }
            self.rails(out, scr);
            self.cut(out);
        }
    }
}
