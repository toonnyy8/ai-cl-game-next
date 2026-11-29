//! port: engine/lisp/layout.lisp — the paint stream's 2D layout: the frame's units (device px, CSS px, the battle unit u, vw / vh),
//! CSS clamp(), anchors with the safe-area insets, ratio splits, stacks, the mirror, and the line breaker (CJK between any two
//! characters, Latin at spaces, kinsoku). Device pixels, origin top-left, y down. Pure: the frame is a value (`Lay`).

/// port: layout.lisp FL-FLOOR (`(cl_fixnum)floorf(x)`).
#[inline]
pub fn fl_floor(x: f32) -> i64 {
    duel_sim::cl::floor_f32(x)
}
/// port: layout.lisp FL-ROUND — round half up, `floorf(x + 0.5f)` (not CL ROUND's ties to even).
#[inline]
pub fn fl_round(x: f32) -> i64 {
    duel_sim::cl::floor_f32(x + 0.5)
}

/// port: layout.lisp +FORM-DESK+ / +FORM-NARROW+ / +FORM-SHORT+.
pub const FORM_DESK: i32 = 0;
pub const FORM_NARROW: i32 = 1;
pub const FORM_SHORT: i32 = 2;

/// port: layout.lisp `*lay*`: [0] width [1] height (device px) [2] the density [3] the battle unit u [4..7] the safe-area insets
/// top, bottom, left, right (device px) [8] 1 when portrait [9] the width in CSS px.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Lay(pub [f32; 10]);

impl Lay {
    /// port: layout.lisp LAYOUT-FRAME! — the window W x H (device px), the density DPR, the insets ST SB SL SR (CSS px). u is
    /// hud.css's --u: min(1vw, 1.7778vh), and 2.36vw in portrait.
    pub fn frame(w: f32, h: f32, dpr: f32, st: f32, sb: f32, sl: f32, sr: f32) -> Lay {
        let portrait = h > w;
        let u = if portrait {
            0.0236 * w
        } else {
            let (a, b) = (0.01 * w, 0.017778 * h);
            if a < b { a } else { b }
        };
        let cw = w / if dpr > 0.0 { dpr } else { 1.0 };
        Lay([w, h, dpr, u, st * dpr, sb * dpr, sl * dpr, sr * dpr, if portrait { 1.0 } else { 0.0 }, cw])
    }
    /// LAY-W / LAY-H / LAY-DPR.
    pub fn w(&self) -> f32 {
        self.0[0]
    }
    pub fn h(&self) -> f32 {
        self.0[1]
    }
    pub fn dpr(&self) -> f32 {
        self.0[2]
    }
    /// LAY-PORTRAIT-P.
    pub fn portrait(&self) -> bool {
        self.0[8] > 0.5
    }
    /// LAY-U: K battle units (device px).
    pub fn u(&self, k: f32) -> f32 {
        self.0[3] * k
    }
    /// LAY-CSS: K CSS px.
    pub fn css(&self, k: f32) -> f32 {
        self.0[2] * k
    }
    /// LAY-VW / LAY-VH: `(* 0.01 extent k)`.
    pub fn vw(&self, k: f32) -> f32 {
        0.01 * self.0[0] * k
    }
    pub fn vh(&self, k: f32) -> f32 {
        0.01 * self.0[1] * k
    }
    /// LAY-INSET: SIDE 0 top, 1 bottom, 2 left, 3 right (device px).
    pub fn inset(&self, side: usize) -> f32 {
        self.0[4 + side]
    }
    /// port: layout.lisp LAY-MENU-FORM — narrow at most 760 CSS px wide, short at most 560 tall, else desk.
    pub fn menu_form(&self) -> i32 {
        let l = &self.0;
        let (cw, ch) = (l[9], l[1] / if l[2] > 0.0 { l[2] } else { 1.0 });
        if cw <= 760.0 {
            FORM_NARROW
        } else if ch <= 560.0 {
            FORM_SHORT
        } else {
            FORM_DESK
        }
    }
    /// port: layout.lisp LAY-SAFE — max(A, inset + B) for SIDE.
    pub fn safe(&self, side: usize, a: f32, b: f32) -> f32 {
        let v = self.0[4 + side] + b;
        if a > v { a } else { v }
    }
}

/// port: layout.lisp CSS-CLAMP — max(LO, min(PREF, HI)): LO wins when LO > HI.
pub fn css_clamp(lo: f32, pref: f32, hi: f32) -> f32 {
    let m = if pref < hi { pref } else { hi };
    if lo > m { lo } else { m }
}

/// port: layout.lisp LAY-ANCHOR — where a box of SIZE starts along EXTENT, placed from EDGE (0 start, 0.5 centre, 1 end), OFF inward.
pub fn lay_anchor(edge: f32, off: f32, size: f32, extent: f32) -> f32 {
    if edge < 0.25 {
        off
    } else if edge > 0.75 {
        extent - off - size
    } else {
        0.5 * (extent - size) + off
    }
}

/// port: layout.lisp LAY-MIRROR — X (a box of width W in BX..BX + BW) flipped left / right in that box.
pub fn lay_mirror(x: f32, w: f32, bx: f32, bw: f32) -> f32 {
    (bx + bw) - (x - bx) - w
}

/// port: layout.lisp LAY-SPLIT! — W cut into the tracks of WEIGHTS (fr) with GAP between, from X: OUT gets x, width per track.
pub fn lay_split(out: &mut [f32], mut x: f32, w: f32, gap: f32, weights: &[f32]) {
    let n = weights.len();
    let free = w - gap * n.saturating_sub(1) as f32;
    let mut sum = 0.0f32;
    for &k in weights {
        sum += k;
    }
    if sum <= 0.0 {
        sum = 1.0;
    }
    for (i, &k) in weights.iter().enumerate() {
        let tw = free * (k / sum);
        (out[2 * i], out[2 * i + 1]) = (x, tw);
        x = x + tw + gap;
    }
}

/// port: layout.lisp LAY-STACK! — children of SIZES GAP apart in START..START + EXTENT aligned by ALIGN: OUT gets each start;
/// returns the stack's length.
pub fn lay_stack(out: &mut [f32], sizes: &[f32], start: f32, gap: f32, align: f32, extent: f32) -> f32 {
    let mut total = gap * sizes.len().saturating_sub(1) as f32;
    for &s in sizes {
        total += s;
    }
    let mut p = start + align * (extent - total);
    for (i, &s) in sizes.iter().enumerate() {
        out[i] = p;
        p = p + s + gap;
    }
    total
}

// ---------------------------------------------------------------- line breaking (zh-TW wrap with kinsoku)

/// port: layout.lisp `*kinsoku-no-start*` / `*kinsoku-no-end*` (tuning.json): characters that never start / end a line.
#[derive(Clone, Debug)]
pub struct Kinsoku {
    pub no_start: String,
    pub no_end: String,
}

impl Kinsoku {
    pub fn new(d: &duel_data::Data) -> Kinsoku {
        let s = |k: &str| d.tuning[k].as_str().unwrap_or_else(|| panic!("tuning {k}: a string")).to_string();
        Kinsoku { no_start: s("*KINSOKU-NO-START*"), no_end: s("*KINSOKU-NO-END*") }
    }
}

/// port: layout.lisp WIDE-CHAR-P — CJK, kana, full-width forms, CJK punctuation (a break either side).
pub fn wide_char_p(c: u32) -> bool {
    (0x2E80..=0x9FFF).contains(&c) || (0xF900..=0xFAFF).contains(&c) || (0xFF00..=0xFFEF).contains(&c) || (0x3000..=0x303F).contains(&c)
}

/// port: layout.lisp BREAK-OK-P — may a break fall before index I of CODES?
fn break_ok_p(codes: &[u32], i: usize, k: &Kinsoku) -> bool {
    let (a, b) = (codes[i - 1], codes[i]);
    let has = |s: &str, c: u32| char::from_u32(c).is_some_and(|ch| s.contains(ch));
    if has(&k.no_start, b) || has(&k.no_end, a) || b == 32 {
        false
    } else {
        a == 32 || wide_char_p(a) || wide_char_p(b)
    }
}

/// port: layout.lisp WRAP-LINES — greedy breaking of CODES (character codes; ADV their advances) into lines at most WIDTH long;
/// OUT := each line's start and end (character indices, end exclusive, hanging spaces left out). A newline always breaks; a line
/// with no allowed break is cut where it overflows. OUT is cleared first (it grows only past its longest text).
pub fn wrap_lines(codes: &[u32], adv: &[f32], width: f32, k: &Kinsoku, out: &mut Vec<u32>) {
    out.clear();
    let n = codes.len();
    let emit = |out: &mut Vec<u32>, s: usize, mut e: usize| {
        while e > s && codes[e - 1] == 32 {
            e -= 1;
        }
        out.push(s as u32);
        out.push(e as u32);
    };
    let mut start = 0;
    while start < n {
        let (mut x, mut i, mut last_ok) = (0.0f32, start, None);
        while i < n {
            let c = codes[i];
            if c == 10 {
                break;
            }
            if i > start && break_ok_p(codes, i, k) {
                last_ok = Some(i);
            }
            if x + adv[i] > width && i > start && c != 32 {
                break;
            }
            x += adv[i];
            i += 1;
        }
        if i >= n {
            emit(out, start, n);
            start = n;
        } else if codes[i] == 10 {
            emit(out, start, i);
            start = i + 1;
        } else if let Some(b) = last_ok.filter(|&b| b > start) {
            emit(out, start, b);
            start = b;
        } else {
            emit(out, start, i);
            start = i;
        }
        while start < n && codes[start] == 32 {
            start += 1;
        }
    }
}
