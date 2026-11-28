//! port: engine/lisp/text.lisp — text layout on the paint stream's SDF runs: aligned runs, tabular digits, wrapped paragraphs
//! (layout.rs WRAP-LINES: CJK between any two characters, Latin at spaces, kinsoku), vertical columns (writing-mode: vertical-rl:
//! CJK upright, Latin turned 90 degrees clockwise) and the CSS line box's baseline. Indices into a string are character indices.
//! The Lisp caches a paragraph's breaks per string (EQ) / face / width / spacing; the breaks are a pure function of those, and no
//! caller changes a string in place (duel/lisp/lhud-*.lisp), so here they are laid out again each call into preallocated scratch:
//! the same lines, 0 B (`*text-cache-max*` has nothing to bound).
use super::layout::{wide_char_p, wrap_lines};
use super::paint::{Paint, BIG_PX, DIGITS};
use crate::draw::frame::FrameOut;

/// text-align: start, centre, end (the paragraph's alignment ratio 0, 0.5, 1).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Align {
    Start,
    Center,
    End,
}

impl Paint {
    /// port: text.lisp LINE-BASELINE — the baseline's depth in a CSS line box of line-height LH (a ratio) for SIZE px of FACE:
    /// half-leading + ascent.
    pub fn line_baseline(&self, face: i32, size: f32, lh: f32) -> f32 {
        let (asc, dsc) = (self.font.ascent(face), self.font.descent(face));
        0.5 * size * (lh - (asc + dsc)) + asc * size
    }

    /// port: text.lisp %PAINT-ALIGNED / PAINT-TEXT-ALIGNED — draw S with the pen's x at its start, centre or end; the pen advances.
    pub fn text_aligned(&mut self, out: &mut FrameOut, s: &str, face: i32, col: [f32; 4], align: Align) {
        if align != Align::Start {
            self.run(None, s, face, col, 0, None);
            self.pen.x -= if align == Align::Center { 0.5 * self.pen.width } else { self.pen.width };
        }
        self.run(Some(out), s, face, col, 0, None);
    }

    /// port: text.lisp TAB-CELL — the tabular cell of FACE (em): the widest of 0-9 in the tier BIG picks.
    pub fn tab_cell(&self, face: i32, big: bool) -> f32 {
        self.font.tab_adv[face as usize + if big { 4 } else { 0 }]
    }

    /// port: text.lisp %PAINT-INT-TAB — N's digits zero-padded to DIGITS, each centred in the tabular cell (no string made).
    fn int_tab_run(&mut self, out: Option<&mut FrameOut>, n: i64, face: i32, col: [f32; 4], digits: i64) {
        let size = self.pen.size;
        let cell = size * self.tab_cell(face, size > BIG_PX) + size * self.pen.spacing;
        let (m, x0) = (n.abs(), self.pen.x);
        let (mut div, mut nd) = (1i64, 1i64);
        while m >= div * 10 {
            div *= 10;
            nd += 1;
        }
        while nd < digits {
            div *= 10;
            nd += 1;
        }
        let Some(out) = out else {
            self.pen.width = cell * nd as f32;
            self.pen.x = x0;
            return;
        };
        while div >= 1 {
            let (s, x) = (DIGITS[((m / div) % 10) as usize], self.pen.x);
            self.run(None, s, face, col, 0, None);
            self.pen.x = x + 0.5 * (cell - self.pen.width);
            self.run(Some(out), s, face, col, 0, None);
            self.pen.x = x + cell;
            div /= 10;
        }
    }
    /// port: text.lisp PAINT-INT-TAB — draw N in tabular figures, zero-padded to DIGITS (a clock whose digits never shift); the
    /// pen advances.
    pub fn int_tab(&mut self, out: &mut FrameOut, n: i64, face: i32, col: [f32; 4], digits: i64) {
        self.int_tab_run(Some(out), n, face, col, digits);
    }
    /// port: text.lisp PAINT-MEASURE-INT-TAB — its advance, into pen.width.
    pub fn measure_int_tab(&mut self, n: i64, face: i32, digits: i64) {
        self.int_tab_run(None, n, face, [0.0; 4], digits);
    }

    /// port: text.lisp TEXT-LAYOUT — S's lines in FACE wrapped at W_EM em (<= 0: no wrap) with the pen's letter spacing: `br` :=
    /// WRAP-LINES's start / end pairs, `ws` := each line's advance (em).
    fn layout(&mut self, s: &str, face: i32, w_em: f32) {
        let sp = self.pen.spacing;
        self.codes.clear();
        self.adv.clear();
        self.ws.clear();
        for c in s.chars() {
            let gi = self.font.find(face, c as u32, false);
            self.codes.push(c as u32);
            self.adv.push(if gi >= 0 { self.font.gf[8 + 9 * gi as usize] + sp } else { 0.0 });
        }
        wrap_lines(&self.codes, &self.adv, if w_em > 0.0 { w_em } else { 1e30 }, &self.kinsoku, &mut self.br);
        for l in 0..self.br.len() / 2 {
            let mut w = 0.0f32;
            for i in self.br[2 * l]..self.br[2 * l + 1] {
                w += self.adv[i as usize];
            }
            self.ws.push(w);
        }
    }

    /// port: text.lisp %PAINT-PARAGRAPH / PAINT-PARAGRAPH — S in FACE as a block: the pen's x / y = the box's left / top, WIDTH px
    /// to wrap at (0: no wrap; newlines always break), line-height LH, ALIGN inside WIDTH. pen.width := the block's height.
    #[allow(clippy::too_many_arguments)]
    pub fn paragraph(&mut self, out: &mut FrameOut, s: &str, face: i32, col: [f32; 4], width: f32, lh: f32, align: Align) {
        let align = match align {
            Align::Start => 0.0,
            Align::Center => 0.5,
            Align::End => 1.0,
        };
        let (size, x0, top) = (self.pen.size, self.pen.x, self.pen.y);
        self.layout(s, face, if width > 0.0 { width / size } else { 0.0 });
        let base = top + self.line_baseline(face, size, lh);
        let nl = self.ws.len();
        for l in 0..nl {
            let (b0, b1, w) = (self.br[2 * l] as usize, self.br[2 * l + 1] as usize, self.ws[l]);
            self.pen.x = x0 + align * (width - size * w);
            self.pen.y = base + lh * size * l as f32;
            self.run(Some(out), s, face, col, b0, Some(b1));
        }
        (self.pen.x, self.pen.y, self.pen.width) = (x0, top, lh * size * nl as f32);
    }

    /// port: text.lisp PAINT-MEASURE-PARAGRAPH — the number of lines PAINT-PARAGRAPH makes of S at WIDTH px.
    pub fn measure_paragraph(&mut self, s: &str, face: i32, width: f32) -> usize {
        self.layout(s, face, if width > 0.0 { width / self.pen.size } else { 0.0 });
        self.ws.len()
    }

    /// port: text.lisp %PAINT-VERTICAL / PAINT-VERTICAL — S down a column: the pen's x = the column's centre, y = its top; CJK and
    /// kana upright one em apart, other characters turned 90 degrees clockwise by their advance. pen.y advances; pen.width := the
    /// column's length.
    pub fn vertical(&mut self, out: &mut FrameOut, s: &str, face: i32, col: [f32; 4]) {
        let (xc, mut y, size, edge0) = (self.pen.x, self.pen.y, self.pen.size, self.pen.edge);
        let ls = size * self.pen.spacing;
        let (big, asc, dsc, y0) = (size > BIG_PX, self.font.ascent(face), self.font.descent(face), y);
        let (grow, soft) = self.small_text(size, self.pen.soft);
        for c in s.chars() {
            let c = c as u32;
            let (gi, up) = (self.font.find(face, c, big), wide_char_p(c));
            if gi < 0 {
                continue;
            }
            let gi = gi as usize;
            let (o, gf) = (9 * gi, &self.font.gf);
            let edge = self.font.glyph_edge(edge0, grow, gi);
            let adv = size * gf[o + 8];
            let (gl, gt, gw, gh) = (size * gf[o + 4], size * gf[o + 5], size * gf[o + 6], size * gf[o + 7]);
            let uv = [gf[o], gf[o + 1], gf[o + 2], gf[o + 3]];
            if gw > 0.0 {
                if up {
                    // upright: the ideographic em box (0.88 em over the baseline) is the column's next em, centred on XC
                    let gx0 = (xc - 0.5 * adv) + gl;
                    let base = y + size * 0.88;
                    let gy0 = base - gt;
                    self.glyph_quad(out, gx0, gy0, gx0 + gw, gy0 + gh, uv, 0.0, 0.0, false, col, edge, soft);
                } else {
                    // sideways: turned 90 degrees clockwise, the em box centred on XC
                    let bx = xc - 0.5 * size * (asc - dsc); // the baseline's x
                    self.glyph_quad(out, bx - (gh - gt), y + gl, bx + gt, y + gl + gw, uv, 0.0, 0.0, true, col, edge, soft);
                }
            }
            y = y + if up { size } else { adv } + ls;
        }
        (self.pen.width, self.pen.y) = (y - y0, y);
    }

    /// port: text.lisp PAINT-MEASURE-VERTICAL — the length of S's column, into pen.width.
    pub fn measure_vertical(&mut self, s: &str, face: i32) {
        let size = self.pen.size;
        let big = size > BIG_PX;
        let mut len = 0.0f32;
        for c in s.chars() {
            let c = c as u32;
            let gi = self.font.find(face, c, big);
            if gi >= 0 {
                len += (if wide_char_p(c) { size } else { size * self.font.gf[8 + 9 * gi as usize] }) + size * self.pen.spacing;
            }
        }
        self.pen.width = len;
    }
}
