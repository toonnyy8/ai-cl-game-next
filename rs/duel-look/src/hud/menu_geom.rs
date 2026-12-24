//! port: duel/lisp/lhud-menu-geom.lisp — the Lisp menus' pure layout: menu.css's grids worked out by hand for each screen and form, in
//! CSS px, from the window's size and safe-area insets (CSS px) and the few measured inputs a CSS layout takes from its content. Each
//! function writes its boxes into a `[f32; 32]` (the views multiply by the density). Host-tested against Chrome's boxes of the HTML
//! menus (tests/lhud_menu.rs, tests/duel-rules/lhud-menu.lisp).
//! (FMX / FMN are the Lisp's inline `(if (> a b) a b)`, not fmaxf: a NaN goes through as the Lisp's does.)
#![allow(clippy::manual_clamp)]

/// The geometry lane (`*lm-g*`).
pub type G = [f32; 32];

#[inline]
pub fn fmx(a: f32, b: f32) -> f32 {
    if a > b { a } else { b }
}
#[inline]
pub fn fmn(a: f32, b: f32) -> f32 {
    if a < b { a } else { b }
}

/// +LM-NARROW+: menu.css @media (max-width: 760px).
pub const NARROW: f32 = 760.0;
#[inline]
pub fn narrow_p(cw: f32) -> bool {
    cw <= NARROW
}

/// port: LM-CONTENT! — the .screen's content box for a window CW x CH and insets SL SR ST SB: [0] x0 [1] y0 [2] x1 [3] y1.
pub fn content(out: &mut G, cw: f32, ch: f32, sl: f32, sr: f32, st: f32, sb: f32) {
    out[0] = if sl > 16.0 { sl } else { 16.0 };
    out[1] = st + 64.0;
    out[2] = cw - if sr > 16.0 { sr } else { 16.0 };
    out[3] = (ch - sb) - 60.0;
}

/// port: LM-FIT-K — the zoom (at most 1) that fits a stack NEED CSS px tall (0 = not measured: 1) into a window CH tall with insets
/// ST SB.
pub fn fit_k(need: f32, ch: f32, st: f32, sb: f32) -> f32 {
    if need > 0.0 { fmn(1.0, ((ch - st) - sb) / (need + 124.0)) } else { 1.0 }
}

/// port: LM-TITLE-GEOM! — [4] the wordmark's size, [5] its top, [6] the big kanji's size, [7] its left, [8] its top, [9] the vertical
/// line's centre x (narrow: -1), [10] its top, [11] the t-sub's top, [12] the press's top.
pub fn title(out: &mut G, cw: f32, ch: f32) {
    let narrow = narrow_p(cw);
    let wf = if narrow { 0.31 * cw } else { fmx(84.0, fmn(0.17 * cw, 268.0)) };
    let wh = 2.0 * 0.76 * wf + 0.26 * wf + 0.3 * 0.26 * wf;
    let kz = if narrow { 0.46 * ch } else { fmx(180.0, fmn(0.46 * ch, 520.0)) };
    let bottom = out[3] - 0.02 * ch;
    let press = bottom - 54.0;
    let sub = (press - 26.0) - 20.8;
    let top = (sub - 26.0) - wh;
    (out[4], out[5], out[6], out[11], out[12]) = (wf, top, kz, sub, press);
    if narrow {
        (out[7], out[8], out[9], out[10]) = (out[2] - kz, 0.08 * ch, -1.0, 0.0);
    } else {
        let col = 0.9 * kz + 0.02 * ch + 187.2;
        let y = out[1] + 0.5 * ((out[3] - out[1]) - col);
        (out[7], out[8], out[9], out[10]) = (out[2] - kz, y, out[2] - 0.5 * kz, y + 0.9 * kz + 0.02 * ch);
    }
}

/// port: LM-MODE-GEOM! — LINES the description's line count, TAGROWS the tags' rows: [4] the kanji's size, [5] its left, [6] its top,
/// [7] the card's left, [8] its top, [9] its width, [10] its height, [11] the list's left, [12] its top, [13] its width, [14] a row's
/// height, [15] the row font, [16] the paragraph's size, [17] its line height, [18] the heading shown, [31] the stack's height.
pub fn mode(out: &mut G, cw: f32, ch: f32, lines: i64, tagrows: i64) {
    let narrow = narrow_p(cw);
    let (x0, y0, x1, y1) = (out[0], out[1], out[2], out[3]);
    let en = if narrow { 32.0 } else { fmx(30.0, fmn(0.044 * cw, 54.0)) };
    let rowh = 0.92 * en + if narrow { 18.0 } else { 24.0 };
    let listh = 7.0 * rowh + 12.0;
    let kz = if narrow { 76.0 } else { fmx(96.0, fmn(0.22 * ch, 230.0)) };
    let kh = 2.0 * 0.96 * kz;
    let pz = if narrow { 13.0 } else { 15.0 };
    let plh = pz * if narrow { 1.65 } else { 1.75 };
    let cardh = 22.0 + 10.0 + (if narrow { 0.0 } else { 60.0 }) + lines as f32 * plh + 16.0 + 24.0 * tagrows as f32
        + 8.0 * 0.max(tagrows - 1) as f32
        + 24.0;
    let heroh = fmx(kh, cardh);
    (out[4], out[14], out[15], out[16], out[17], out[18]) = (kz, rowh, en, pz, plh, if narrow { 0.0 } else { 1.0 });
    (out[10], out[31]) = (cardh, if narrow { listh + 18.0 + heroh } else { fmx(listh, heroh) });
    if narrow {
        let htop = fmx(y0, ((y1 - listh) - 18.0) - heroh);
        let ltop = htop + heroh + 18.0;
        out[5] = x0;
        out[6] = htop + 0.5 * (heroh - kh);
        out[7] = x0 + kz + 14.0;
        out[8] = htop + 0.5 * (heroh - cardh);
        out[9] = x1 - (x0 + kz + 14.0);
        (out[11], out[12], out[13]) = (x0, ltop, x1 - x0);
    } else {
        let gap = 0.04 * cw;
        let free = (x1 - x0) - gap;
        let c1 = free * (1.05 / 2.05);
        let c2 = free - c1;
        let htop = y0 + 0.5 * ((y1 - y0) - heroh);
        let cx = x0 + kz + 0.03 * cw;
        out[5] = x0;
        out[6] = htop + 0.5 * (heroh - kh);
        out[7] = cx;
        out[8] = htop + 0.5 * (heroh - cardh);
        out[9] = fmn(349.9, (x0 + c1) - cx);
        out[11] = x0 + c1 + gap;
        out[12] = y0 + fmx(0.0, 0.5 * ((y1 - y0) - listh));
        out[13] = c2;
    }
}

/// +LM-SET-ROWS+: the seven settings, RESET LEARNING, BACK.
pub const SET_ROWS: usize = 9;

/// port: LM-SET-ROW-H — row I's height (CSS px): the padding (NARROW the compaction: 0, .5 desktop at most 820 tall, 1 narrow), the
/// label or the choices, the 1 px rule, the help line's row tweened by HELPK where there is one.
pub fn set_row_h(i: usize, narrow: f32, helpk: f32) -> f32 {
    let pad = if narrow >= 1.0 { 18.0 } else if narrow > 0.0 { 20.0 } else { 28.0 };
    let drops = i == 2 || i == 6;
    let main = if i < 7 { if drops { 28.0 } else { 31.0 } } else if narrow >= 1.0 { 19.0 } else { 22.0 };
    pad + main + 1.0 + if i < 8 { 6.0 + 19.2 * helpk } else { 0.0 }
}

/// port: LM-SET-GEOM! — HELPS each row's help tween: [4] the list's left, [5] its width, [6] the first row's top, [7] the side title's
/// left, [8] its top, [9] the h1's size, [10] the paragraph's width (narrow 0), [11] the compaction, [16 + i] each row's top, [31] the
/// stack's height.
pub fn settings(out: &mut G, cw: f32, ch: f32, helps: &[f32]) {
    let narrow = narrow_p(cw);
    let (x0, y0, x1, y1) = (out[0], out[1], out[2], out[3]);
    let cmp = if narrow { 1.0 } else if ch <= 820.0 { 0.5 } else { 0.0 };
    let gap = if cmp > 0.0 { 2.0 } else { 4.0 };
    let h1 = if narrow { 64.0 } else { fmx(56.0, fmn(0.09 * cw, 140.0)) };
    let kz = if narrow { 28.0 } else { fmx(28.0, fmn(0.04 * cw, 52.0)) };
    let titleh = kz + 18.0 + 0.8 * h1 + if narrow { 0.0 } else { 18.0 + 73.5 };
    let mut listh = 0.0f32;
    for (i, &h) in helps.iter().enumerate().take(SET_ROWS) {
        listh += set_row_h(i, cmp, h) + if i < SET_ROWS - 1 { gap } else { 0.0 };
    }
    (out[9], out[11], out[31]) = (h1, cmp, if narrow { listh + 18.0 + titleh } else { fmx(listh, titleh) });
    let mut top;
    if narrow {
        let ttop = fmx(y0, ((y1 - listh) - 18.0) - titleh);
        top = ttop + titleh + 18.0;
        (out[4], out[5], out[7], out[8], out[10]) = (x0, x1 - x0, x0, ttop, 0.0);
    } else {
        let g = 0.05 * cw;
        let free = (x1 - x0) - g;
        let c1 = free / 2.25;
        top = y0 + fmx(0.0, 0.5 * ((y1 - y0) - listh));
        (out[4], out[5], out[7]) = (x0 + c1 + g, free - c1, x0);
        out[8] = y0 + 0.5 * (fmx(y1 - y0, listh) - titleh);
        out[10] = fmn(279.7, c1);
    }
    out[6] = top;
    for (i, &h) in helps.iter().enumerate().take(SET_ROWS) {
        out[16 + i] = top;
        top = top + set_row_h(i, cmp, h) + gap;
    }
}

/// port: LM-CTL-GEOM! — PHONE the gestures card: [4] the body's left, [5] its width, [6] its top, [7] the title's left, [8] its top,
/// [9] the h1's size, [10] the paragraph's width (narrow 0), [11] the key map's (or the card's) scale, [31] the stack's height.
pub fn controls(out: &mut G, cw: f32, ch: f32, phone: bool) {
    let _ = ch;
    let narrow = narrow_p(cw);
    let (x0, y0, x1, y1) = (out[0], out[1], out[2], out[3]);
    let h1 = if narrow { 52.0 } else { fmx(56.0, fmn(0.09 * cw, 140.0)) };
    let kz = if narrow { 28.0 } else { fmx(28.0, fmn(0.04 * cw, 52.0)) };
    let (bx, bw);
    if narrow {
        (bx, bw) = (x0, x1 - x0);
    } else {
        let g = 0.05 * cw;
        let free = (x1 - x0) - g;
        let c1 = free / 2.25;
        (bx, bw) = (x0 + c1 + g, free - c1);
        out[10] = fmn(279.7, c1);
    }
    let sc = fmn(1.0, bw / if phone { 560.0 } else { 640.0 });
    let bh = if phone { 330.0 * sc } else { 38.0 + 14.0 + 196.0 * sc + 22.0 + 14.0 + 5.0 * 52.4 + 8.0 };
    (out[4], out[5], out[9], out[11]) = (bx, bw, h1, sc);
    let titleh = kz + 18.0 + 0.8 * h1 + if narrow { 0.0 } else { 18.0 + 98.0 };
    out[31] = if narrow { bh + 18.0 + titleh } else { fmx(bh, titleh) };
    if narrow {
        let ttop = fmx(y0, ((y1 - bh) - 18.0) - titleh);
        (out[6], out[7], out[8], out[10]) = (ttop + titleh + 18.0, x0, ttop, 0.0);
    } else {
        out[6] = y0 + fmx(0.0, 0.5 * ((y1 - y0) - bh));
        out[7] = x0;
        out[8] = y0 + 0.5 * (fmx(y1 - y0, bh) - titleh);
    }
}

/// The fighters SELECT's paper scroll shows (the layout does not depend on it: a longer roster is a longer scroll).
pub const NC: usize = 6;

/// SELECT (DUEL_LISP_HUD §18): one paper scroll across the window, one fighter a page, under the head; LAST 0..1 the way to
/// the last page (the difficulty: the paper makes room). CSS px: [4] the head's top, [5] / [6] the paper's top / bottom, [7] the foot's top, [8] a page's width, [9] the cloth
/// edge's width, [10] the window's middle, [11] the fighter's text left, [12] its top (narrow: under the paper; else the paper's
/// middle), [13] its width, [14] the seals' centre y, [15] a seal's size, [16] the pointers' left, [17] their width.
pub fn select(out: &mut G, cw: f32, ch: f32, last: f32) {
    let mut to = *out;
    select_at(out, cw, ch, false);
    select_at(&mut to, cw, ch, true);
    for i in 5..18 {
        out[i] += last * (to[i] - out[i]);
    }
}

fn select_at(out: &mut G, cw: f32, ch: f32, last: bool) {
    let (narrow, short) = (narrow_p(cw), ch <= 560.0);
    let (x0, y0, x1, y1) = (out[0], out[1], out[2], out[3]);
    let cloth = if narrow || short { 8.0 } else { 14.0 };
    let head = if narrow { 74.0 } else { 49.0 };
    let top = y0 + head + if short { 6.0 } else { 14.0 } + cloth;
    let mid = 0.5 * cw;
    (out[4], out[5], out[9], out[10]) = (y0, top, cloth, mid);
    if narrow {
        // (from the bottom: the seals, the fighter's lines or the last page's rows, his name)
        let tall = ch > 700.0;
        let block = if last { 108.0 } else if tall { 112.0 } else { 0.0 };
        let seal = 44.0;
        let name = y1 - if last { 0.0 } else { seal + 16.0 } - block - 71.0;
        (out[6], out[7]) = (name - 14.0 - cloth, name + 71.0);
        (out[8], out[11], out[12], out[13]) = (0.78 * cw, x0, name, x1 - x0);
        (out[14], out[15]) = (y1 - 0.5 * seal, seal);
        (out[16], out[17]) = (x0, x1 - x0);
    } else {
        let seal = if short { 34.0 } else { 46.0 };
        // (without the last page's row, `foot` is where the seals' gap ends)
        let foot = if last { y1 - 54.0 } else { y1 + 6.0 };
        // (a short window: the last page's row takes the seals' place)
        let bot = if short { y1 - 58.0 - cloth } else { foot - 16.0 - seal - 16.0 - cloth };
        // (the fighter's own room each side of the middle, then a column of words)
        let (room, tx) = if short { (130.0, mid + 130.0) } else { (170.0, mid + 180.0) };
        let col = fmn(300.0, mid - room - x0 - 34.0);
        (out[6], out[7], out[8]) = (bot, foot, 0.5 * cw);
        (out[11], out[12], out[13]) = (mid - room - col, 0.5 * (top + bot), col);
        (out[14], out[15]) = (if short { y1 - 24.0 } else { foot - 16.0 - 0.5 * seal }, seal);
        (out[16], out[17]) = (tx, fmn(250.0, x1 - 34.0 - tx));
    }
}
