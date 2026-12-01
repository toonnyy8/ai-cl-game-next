//! port: duel/lisp/lhud-shapes.lisp LHUD-SHAPES-CARD (debug 2509: one of each paint primitive in a grid of cells) and lhud-battle.lisp
//! LHUD-CARD / LHUD-CARD-DEMO (debug 2518: the legibility card and its phase 1c rows). Debug cards over the scene, not HUD elements.
use super::battle::Hud;
use super::model::{col, ffl, F_DISPLAY, F_KANJI, F_MONO, F_SANS};
use super::shapes::{Ell, Xf};
use super::text::Align;
use super::tween::{tween_value, TweenSlots};
use crate::draw::frame::FrameOut;
use duel_data::Data;
use duel_sim::math::{f_floor, f_max, f_min, f_mod, f_sin};

/// The cards' own state: lhud-model.lisp `*sh-flame*` / `*sh-flame-o*` (the soul flame's outline from +SOUL-PATH+, and closed), and
/// lhud-battle.lisp `*lhud-demo-st*` / `*lhud-demo-se*` (the demo clock's hd-stamp slot).
pub struct Cards {
    sh_flame: Vec<f32>,
    sh_flame_o: Vec<f32>,
    demo: TweenSlots,
}

impl Cards {
    pub fn new(d: &Data) -> Cards {
        let sh_flame = super::shapes::path_points(d.tuning["+SOUL-PATH+"].as_str().expect("+SOUL-PATH+"), 3);
        let mut sh_flame_o = sh_flame.clone(); // (CLOSED-POINTS: its first point appended)
        sh_flame_o.extend_from_slice(&[sh_flame[0], sh_flame[1]]);
        Cards { sh_flame, sh_flame_o, demo: TweenSlots::new(1) }
    }
}

/// port: lhud-shapes.lisp `*sh-pool*` — hud.css's phone ink pool: (t r g b a) x 3, .62 at 0, .32 at 60 %, 0 at 100 %.
const SH_POOL: [f32; 15] = [0.0, 0.043, 0.043, 0.063, 0.62, 0.6, 0.043, 0.043, 0.063, 0.32, 1.0, 0.043, 0.043, 0.063, 0.0];

impl<'d> Hud<'d> {
    /// port: LHUD-SHAPES-CARD — twelve cells (4 x 3 landscape, 3 x 4 portrait), each one primitive or a mock of a handheld-screen
    /// part; BACK (`*lhud-shapes*` :BACK) also draws cell 11's slab on the back layer of a transparent frame (`*render-transparent*`).
    pub fn shapes_card(&mut self, out: &mut FrameOut, d: &Data, back: bool, transparent: &mut bool) {
        let k = |name: &str| col(d, name);
        let (paper, ink, blood, night, steel, stone) = (k("+SH-PAPER+"), k("+SH-INK+"), k("+SH-BLOOD+"), k("+SH-NIGHT+"), k("+SH-STEEL+"), k("+SH-STONE+"));
        let (white, lo, grid, glow, dot, dot1) = (k("+SH-WHITE+"), k("+SH-LO+"), k("+SH-GRID+"), k("+SH-GLOW+"), k("+SH-DOT+"), k("+SH-DOT1+"));
        let (panel, rim, rvrim, backc, shadow, chip) = (k("+SH-PANEL+"), k("+SH-RIM+"), k("+SH-RVRIM+"), k("+SH-BACK+"), k("+SH-SHADOW+"), k("+SH-CHIP+"));
        let l = self.lay;
        let (w, h, dpr) = (l.w(), l.h(), l.dpr());
        let land = w > h;
        let (cols, rows) = if land { (4, 3) } else { (3, 4) };
        let (cw, ch) = (w / cols as f32, (0.94 * h) / rows as f32);
        let s = 0.42 * f_min(cw, ch);
        let lsz = f_min(9.0 * dpr, cw / 26.0);
        let now = self.now();
        let (p, cards, inf) = (&mut self.p, &self.cards, &self.sh_inf[..]);
        let label = |p: &mut super::paint::Paint, out: &mut FrameOut, x: f32, y: f32, txt: &str| {
            p.pen(ffl(x), ffl(y), lsz).spacing(0.12);
            p.text(out, txt, F_MONO, steel);
        };
        const ALL: f32 = 1e5;
        let mut pts = [0.0f32; 16];
        p.reset();
        p.rect(out, 0.0, 0.0, w, h, k("+SH-BG0+"), Some(k("+SH-BG1+")));
        for cell in 0..12 {
            let cx = cw * (0.5 + (cell % cols) as f32);
            let cy = 0.06 * h + ch * (0.5 + (cell / cols) as f32);
            let (lx, ly) = (cx - 0.95 * s, cy + 1.05 * s);
            p.reset();
            let mut pt = |i: usize, x: f32, y: f32| (pts[2 * i], pts[2 * i + 1]) = (x, y);
            match cell {
                0 => {
                    // the Reishi bar, rotated -8 deg: AA ends, a 3-stop fill with an AA moving end and no seam, the grid as stripes
                    let (bw, bh) = (1.8 * s, 0.22 * s);
                    let (bx, by, r) = (cx - 0.5 * bw, cy - 0.5 * bh, 0.7);
                    let (fx1, ym) = (bx + r * bw, by + 0.45 * bh);
                    p.transform(cx, cy, Xf { rot: -0.1396, ..Xf::default() });
                    pt(0, bx, by + 0.18 * bh);
                    pt(1, bx + 0.03 * bw, by);
                    pt(2, bx + bw, by);
                    pt(3, bx + 0.986 * bw, by + bh);
                    pt(4, bx + 0.012 * bw, by + bh);
                    pt(5, bx, by + 0.78 * bh);
                    p.clip(bx, by, bx + bw, by + bh, 0.0, 1.0, 0);
                    p.poly(out, &pts[..12], panel, panel);
                    p.clip(bx, by, fx1, ym, by, ym, 4);
                    p.poly(out, &pts[..12], white, paper);
                    p.clip(bx, ym, fx1, by + bh, ym, by + bh, 4);
                    p.poly(out, &pts[..12], paper, lo);
                    p.clip(bx, by, fx1, by + bh, 0.0, 1.0, 0);
                    p.stripes(bx + 9.0 * dpr, by, 1.0, 0.0, 23.0 * dpr, dpr);
                    p.poly(out, &pts[..12], grid, grid);
                    p.pattern_off();
                    p.reset();
                    label(p, out, lx, ly, "POLY AA+GRAD+STRIPES");
                }
                1 => {
                    // a horizontal gradient on a slanted slab; a screentone faded by a vertical alpha gradient (mask-image)
                    pt(0, cx - 0.8 * s, cy - 0.75 * s);
                    pt(1, cx + 0.95 * s, cy - 0.75 * s);
                    pt(2, cx + 0.8 * s, cy - 0.15 * s);
                    pt(3, cx - 0.95 * s, cy - 0.15 * s);
                    p.clip(-ALL, -ALL, ALL, ALL, 0.0, 1.0, 0);
                    p.grad(cx - s, 0.0, cx + s, 0.0);
                    p.poly(out, &pts[..8], blood, paper);
                    let mut pt = |i: usize, x: f32, y: f32| (pts[2 * i], pts[2 * i + 1]) = (x, y);
                    pt(0, cx - s, cy - 0.05 * s);
                    pt(1, cx + s, cy - 0.05 * s);
                    pt(2, cx + s, cy + 0.9 * s);
                    pt(3, cx - s, cy + 0.9 * s);
                    p.clip(-ALL, -ALL, ALL, ALL, cy - 0.05 * s, cy + 0.9 * s, 0);
                    p.dots(7.0 * dpr, 1.15 * dpr);
                    p.poly(out, &pts[..8], dot, dot1);
                    p.pattern_off();
                    label(p, out, lx, ly, "LINEAR GRAD / DOTS+MASK");
                }
                2 => {
                    // a glow (wide feather) under a bordered box; a tilted paper tag (rotate about its centre); a soft drop shadow
                    let (bx, b) = (cx - 0.4 * s, 0.45 * s);
                    p.rbox(out, bx, cy, b, b, 0.06 * s, 18.0 * dpr, 0.0, glow);
                    p.rbox(out, bx, cy, b, b, 0.06 * s, 1.0, 0.0, night);
                    p.rbox(out, bx, cy, b, b, 0.06 * s, 1.0, 1.5 * dpr, blood);
                    p.push();
                    p.transform(cx + 0.55 * s, cy, Xf { rot: -0.105, ..Xf::default() });
                    p.rbox(out, cx + 0.6 * s, cy + 0.06 * s, 0.25 * s, 0.25 * s, 0.0, 6.0 * dpr, 0.0, shadow);
                    p.rbox(out, cx + 0.55 * s, cy, 0.25 * s, 0.25 * s, 0.0, 1.0, 0.0, paper);
                    p.pop();
                    label(p, out, lx, ly, "BOX GLOW / TILTED TAG");
                }
                3 => {
                    // ellipse, ring, arcs (clockwise .62 and counter-clockwise .3), a glowing ring
                    let e = Ell::default();
                    p.ellipse(out, cx - 0.55 * s, cy - 0.4 * s, 0.35 * s, 0.25 * s, steel, e);
                    p.ellipse(out, cx + 0.45 * s, cy - 0.4 * s, 0.3 * s, 0.3 * s, paper, Ell { thick: 0.06 * s, ..e });
                    let (ax, ay, ar) = (cx - 0.45 * s, cy + 0.45 * s, 0.32 * s);
                    p.ellipse(out, ax, ay, ar, ar, stone, Ell { thick: 0.05 * s, ..e });
                    p.ellipse(out, ax, ay, ar, ar, blood, Ell { thick: 0.05 * s, frac: 0.62, ..e });
                    let bx = cx + 0.45 * s;
                    p.ellipse(out, bx, ay, ar, ar, glow, Ell { thick: 0.04 * s, feather: 10.0 * dpr, ..e });
                    p.ellipse(out, bx, ay, ar, ar, paper, Ell { thick: 0.04 * s, frac: 0.3, ccw: true, ..e });
                    label(p, out, lx, ly, "ELLIPSE RING ARC GLOW");
                }
                4 => {
                    // the 爆 dial mock: night disc and rim, the ink level (a disc cut from below by the scissor), ticks band, red disc
                    let e = Ell::default();
                    let r = 0.7 * s;
                    let lv = 0.5 + 0.5 * f_sin(1.5 * now);
                    let top = (cy + r) - 2.0 * r * lv;
                    let rr = r + 0.12 * s;
                    p.ellipse(out, cx, cy, rr, rr, rvrim, Ell { feather: 14.0 * dpr, ..e });
                    p.ellipse(out, cx, cy, r, r, night, e);
                    p.push();
                    p.scissor(cx - r, top, cx + r, cy + r);
                    p.ellipse(out, cx, cy, r, r, steel, e);
                    p.pop();
                    p.rect(out, cx - r, cy - 0.04 * s, r - 0.12 * s, 0.08 * s, ink, None);
                    p.rect(out, cx + 0.12 * s, cy - 0.04 * s, r - 0.12 * s, 0.08 * s, ink, None);
                    p.ellipse(out, cx, cy, 0.28 * s, 0.28 * s, blood, e);
                    p.ellipse(out, cx, cy, r, r, rvrim, Ell { thick: 1.5 * dpr, ..e });
                    let r8 = r + 0.08 * s;
                    p.ellipse(out, cx, cy, r8, r8, blood, Ell { thick: 0.05 * s, frac: lv, ..e });
                    label(p, out, lx, ly, "DIAL: LEVEL CUT BY SCISSOR");
                }
                5 => {
                    // strokes: the deck's ink line (butt, square joint), the infinity (round, drawn fraction animated)
                    let ln = [cx - s, cy + 0.1 * s, cx + 0.2 * s, cy - 0.35 * s, cx + s, cy - 0.2 * s];
                    p.stroke(out, &ln, 0.06 * s, ink, 1.0, false);
                    p.stroke(out, &ln, 0.02 * s, paper, 1.0, false);
                    p.push();
                    p.transform(33.0, 16.0, Xf { sx: 0.025 * s, sy: 0.025 * s, dx: cx - 33.0, dy: (cy + 0.45 * s) - 16.0, ..Xf::default() });
                    p.stroke(out, inf, 2.6, paper, f_mod(0.5 * now, 1.0), true);
                    p.pop();
                    label(p, out, lx, ly, "STROKES BUTT / ROUND+FRAC");
                }
                6 => {
                    // a radial gradient: the phone plate's ink pool, farthest-side at 35 %
                    p.rect(out, cx - s, cy - 0.4 * s, 2.0 * s, 0.8 * s, paper, None);
                    p.radial(out, cx - 0.3 * s, cy, 1.3 * s, 0.4 * s, &SH_POOL);
                    label(p, out, lx, ly, "RADIAL 3 STOPS");
                }
                7 => {
                    // soul flames from the SVG path: paper fill (star-shaped fan) + ink stroke; at stake (blood 2.4); gone (grey dot)
                    for k in 0..3 {
                        let sc = 0.075 * s;
                        let (fx, fy) = ((cx - 0.9 * s) + k as f32 * 0.65 * s, cy - 0.55 * s);
                        p.reset();
                        p.transform(0.0, 0.0, Xf { sx: sc, sy: sc, dx: fx, dy: fy, ..Xf::default() });
                        if k == 2 {
                            p.ellipse(out, 5.0, 11.0, 1.9, 1.9, stone, Ell::default());
                        } else {
                            p.clip(-ALL, -ALL, ALL, ALL, 0.0, 1.0, 0);
                            p.centre(6.0, 12.6);
                            p.poly(out, &cards.sh_flame, paper, paper);
                            p.stroke(out, &cards.sh_flame_o, if k == 0 { 1.2 } else { 2.4 }, if k == 0 { ink } else { blood }, 1.0, true);
                        }
                    }
                    p.reset();
                    label(p, out, lx, ly, "FLAMES (SVG PATH)");
                }
                8 => {
                    // the scissor's reveal: a slanted slash cut left -> right (hd-cut), looping
                    let u = f_mod(0.6 * now, 1.0);
                    pt(0, cx - s, cy - 0.1 * s);
                    pt(1, cx + s, cy - 0.35 * s);
                    pt(2, cx + 0.9 * s, cy + 0.1 * s);
                    pt(3, cx - 0.95 * s, cy + 0.3 * s);
                    p.scissor(cx - s, cy - s, (cx - s) + 2.0 * s * u, cy + s);
                    p.clip(-ALL, -ALL, ALL, ALL, 0.0, 1.0, 0);
                    p.poly(out, &pts[..8], blood, blood);
                    p.scissor(-1e6, -1e6, 1e6, 1e6);
                    label(p, out, lx, ly, "SCISSOR REVEAL");
                }
                9 => {
                    // group opacity: the same box + disc at 1 and at .3 (per primitive: the overlap shows)
                    for k in 0..2 {
                        let ox = if k == 0 { cx - 0.5 * s } else { cx + 0.5 * s };
                        p.push();
                        if k == 1 {
                            p.opacity(0.3);
                        }
                        p.rbox(out, ox, cy, 0.35 * s, 0.35 * s, 0.05 * s, 1.0, 0.0, paper);
                        p.ellipse(out, ox + 0.2 * s, cy + 0.2 * s, 0.25 * s, 0.25 * s, blood, Ell::default());
                        p.pop();
                    }
                    label(p, out, lx, ly, "OPACITY 1 / .3");
                }
                10 => {
                    // the stance picker's boxes (one lit, rotated -4 deg, x1.08) and the pause chip (cut corner, inset outline)
                    for k in 0..3 {
                        let (bx, by, on) = ((cx - 0.75 * s) + k as f32 * 0.38 * s, cy - 0.45 * s, k == 1);
                        p.push();
                        if on {
                            p.transform(bx, by, Xf { rot: -0.0698, sx: 1.08, sy: 1.08, ..Xf::default() });
                        }
                        p.rbox(out, bx, by, 0.15 * s, 0.15 * s, 0.0, 1.0, if on { 0.0 } else { dpr }, if on { paper } else { rim });
                        p.pop();
                    }
                    pt(0, cx - s, cy + 0.05 * s);
                    pt(1, cx + 0.2 * s, cy + 0.05 * s);
                    pt(2, cx + 0.4 * s, cy + 0.25 * s);
                    pt(3, cx + 0.4 * s, cy + 0.8 * s);
                    pt(4, cx - s, cy + 0.8 * s);
                    p.clip(-ALL, -ALL, ALL, ALL, 0.0, 1.0, 0);
                    p.poly(out, &pts[..10], chip, chip);
                    p.pen(ffl(cx - 0.8 * s), ffl(cy + 0.55 * s), 12.0 * dpr).spacing(0.18);
                    p.text(out, "II PAUSE", F_MONO, paper);
                    label(p, out, lx, ly, "STANCE BOXES / PAUSE CHIP");
                }
                _ => {
                    // the back layer: a slab under the scene, shown only on a transparent frame (2509's third state)
                    if back {
                        *transparent = true;
                        p.with_back(|p| {
                            p.rect(out, 0.0, 0.0, w, 0.5 * h, blood, Some(backc));
                            p.dots(7.0 * dpr, 1.15 * dpr);
                            p.rect(out, 0.0, 0.0, w, 0.5 * h, dot1, None);
                            p.pattern_off();
                        });
                    }
                    p.rbox(out, cx, cy, 0.8 * s, 0.5 * s, 0.0, 1.0, dpr, rim);
                    label(p, out, lx, ly, "BACK LAYER (2509 x2)");
                }
            }
        }
        p.reset();
    }

    /// port: LHUD-CARD — debug 2518's card: each row of `*lhud-card*` (face, size: CSS px or, negative, -k / 100 battle units, the
    /// string) on an ink panel at 24 CSS px from the left, from 30 % of the height, a row every 1.9 em (line-height 1).
    pub fn card(&mut self, out: &mut FrameOut, d: &Data) {
        let l = self.lay;
        let (w, h, dpr, u) = (l.w(), l.h(), l.dpr(), l.u(1.0));
        let (x, y0) = (24.0 * dpr, 0.3 * h);
        let mut y = y0;
        let p = &mut self.p;
        p.reset();
        p.rect(out, 12.0 * dpr, y0 - 12.0 * dpr, w - 24.0 * dpr, 0.42 * h, col(d, "+C-CARD+"), None);
        for row in d.tuning["*LHUD-CARD*"].as_array().expect("*LHUD-CARD*") {
            let (face, sz, s) = (row[0].as_i64().unwrap() as i32, row[1].as_i64().unwrap(), row[2].as_str().unwrap());
            let size = if sz < 0 { u * (-sz as f32 / 100.0) } else { dpr * sz as f32 }; // (LHUD-CARD-SIZE)
            let base = duel_sim::cl::round_f32(y + p.line_baseline(face, size, 1.0)) as f32; // ((round (+ y (line-a face size 1f0))))
            p.pen(duel_sim::cl::round_f32(x) as f32, base, size);
            p.text(out, s, face, self.c.paper);
            y += 1.9 * size;
        }
    }

    /// port: LHUD-CARD-DEMO — the card's phase 1c rows, placed from this frame's layout: a wrapped zh paragraph, the handheld screen's
    /// pointer seals and ATK, a tabular clock popping (hd-stamp) at each new second, a vertical column; each a hot box that the mouse
    /// (MOUSE, window px: last frame's boxes) frames in stone.
    pub fn card_demo(&mut self, out: &mut FrameOut, d: &Data, mouse: [f32; 2]) {
        let (now, l) = (self.now(), self.lay);
        let (dpr, u) = (l.dpr(), l.u(1.0));
        let x = if l.portrait() { l.css(24.0) } else { 0.52 * l.w() };
        let mut y = if l.portrait() { 0.3 * l.h() + 16.5 * u } else { 0.3 * l.h() }; // (portrait: under the card's rows)
        let pw = if l.portrait() { l.css(150.0) } else { l.css(168.0) }; // the paragraph's width
        let hov = self.hot.hit(mouse[0], mouse[1]);
        let sec = f_floor(now) as i64; // ((fl-floor now))
        let (paper, stone, steel, blood) = (self.c.paper, self.c.stone, self.c.steel, self.c.blood);
        let (p, hot) = (&mut self.p, &mut self.hot);
        // register a hot box; the hovered one gets a stone frame
        let mut hot_box = |p: &mut super::paint::Paint, out: &mut FrameOut, id: i32, x0: f32, y0: f32, x1: f32, y1: f32| {
            let (cx, cy, hw, hh) = (0.5 * (x0 + x1), 0.5 * (y0 + y1), 0.5 * (x1 - x0), 0.5 * (y1 - y0));
            hot.add(id, x0, y0, x1, y1, &p.xf);
            if hov == id {
                p.rbox(out, cx, cy, hw, hh, dpr, 1.0, dpr, stone);
            }
        };
        let t = &d.tuning;
        p.reset();
        // 1. a wrapped paragraph, 11 CSS px, line-height 1.6
        p.pen(ffl(x), ffl(y), l.css(11.0));
        p.paragraph(out, t["*LHUD-DEMO-PARA*"].as_str().unwrap(), F_SANS, paper, pw, 1.6, Align::Start);
        let ph = p.pen.width;
        hot_box(p, out, 1, x, y, x + pw, y + ph);
        y = y + ph + l.css(10.0);
        // 2. the handheld seals: kanji .78u + " · " + the mono word .78u, .16em spaced, end-aligned at the paragraph's right edge, a row
        //    every 1.3 em; ATK (display, 1.6u, .3em spaced) on the first row's baseline at the left
        let (kz, mz, right) = (0.78 * u, 0.78 * u, x + pw);
        let mut y1 = y;
        for lab in t["*LHUD-DEMO-SEALS*"].as_array().unwrap() {
            let (kanji, rest) = (lab[0].as_str().unwrap(), lab[1].as_str().unwrap());
            let base = ffl(y1 + p.line_baseline(F_KANJI, kz, 1.0));
            p.pen(0.0, 0.0, mz).spacing(0.16);
            p.measure(rest, F_MONO);
            let w = p.pen.width;
            p.pen(ffl(right - w), base, kz);
            p.text_aligned(out, kanji, F_KANJI, paper, Align::End);
            p.pen(ffl(right - w), base, mz).spacing(0.16);
            p.text(out, rest, F_MONO, stone);
            y1 += 1.3 * kz;
        }
        p.pen(ffl(x), ffl(y + p.line_baseline(F_KANJI, kz, 1.0)), 1.6 * u).spacing(0.3);
        p.text(out, "ATK", F_DISPLAY, steel);
        let bot = f_max(y1, y + 1.6 * u);
        hot_box(p, out, 2, x, y, right, bot);
        y = bot + 0.6 * u;
        // 3. the clock: tabular digits, 4.3u display, popping (hd-stamp) at each new second; PAUSE spaced .3em beside
        let cz = 4.3 * u;
        let base = ffl(y + p.line_baseline(F_DISPLAY, cz, 1.0));
        self.cards.demo.watch(0, sec, now);
        p.pen(0.0, 0.0, cz);
        p.measure_int_tab(99, F_DISPLAY, 2);
        let cw = p.pen.width;
        let (stamp, st) = (&self.tw.stamp, self.cards.demo.starts[0]);
        let sc = tween_value(stamp, st, now, 0, self.reduced);
        let rot = 0.017453 * tween_value(stamp, st, now, 1, self.reduced);
        p.xform(x + 0.5 * cw, base - 0.35 * cz, sc, sc, rot, 0.0, 0.0, 1.0);
        p.pen(x, base, cz);
        p.int_tab(out, sec.rem_euclid(100), F_DISPLAY, paper, 2);
        p.reset();
        p.pen(ffl(x + cw + 0.8 * u), base, 0.95 * u).spacing(0.3);
        p.text(out, "PAUSE", F_MONO, steel);
        hot_box(p, out, 3, x, y, x + cw, y + cz);
        y += 5.0 * u;
        // 4. a vertical column at the right: 月牙天衝 upright, then K.O. turned (writing-mode: vertical-rl), 2.4u
        let vz = 2.4 * u;
        let vx = x + pw + if l.portrait() { l.css(40.0) } else { l.css(60.0) };
        let vy = if l.portrait() { y - 9.2 * u } else { 0.3 * l.h() };
        p.pen(vx, vy, vz).spacing(0.08);
        p.vertical(out, t["*LHUD-DEMO-V*"].as_str().unwrap(), F_KANJI, paper);
        let py = p.pen.y;
        p.pen(vx, py + 0.4 * vz, 0.6 * vz).spacing(0.3);
        p.vertical(out, "K.O.", F_MONO, blood);
        let py = p.pen.y;
        hot_box(p, out, 4, vx - 0.5 * vz, vy, vx + 0.5 * vz, py);
    }
}
