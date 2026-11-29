//! port: duel/lisp/lhud-geom.lisp — the handheld battle screen's geometry as pure functions of the model's permille numbers and the
//! window (device px, origin top-left, y down). Floats in C order (sinf / cosf / atan2f / sqrtf / fminf / fmaxf).
use duel_sim::math::{f_atan2, f_cos, f_max, f_min, f_sin, f_sqrt};

/// port: LHUD-DECK-LINE! — the deck rect X0 Y0 X1 Y1 (permille of W x H), the line's heights FAR / NEAR (permille of the deck's
/// height), LEFT the left hand: [0] the line's far point x, [1] its y, [2] its length, [3] your plate's rotation, [4..7] the deck's
/// left, top, width, height.
#[allow(clippy::too_many_arguments)]
pub fn deck_line(w: f32, h: f32, x0: i64, y0: i64, x1: i64, y1: i64, far: i64, near: i64, left: bool) -> [f32; 8] {
    let dw = (w * (x1 - x0) as f32) / 1000.0;
    let dh = (h * (y1 - y0) as f32) / 1000.0;
    let rise = ((near - far) as f32 / 1000.0) * dh;
    let len = f_sqrt(dw * dw + rise * rise);
    let ang = f_atan2(rise, dw);
    [
        (w * (if left { x1 } else { x0 }) as f32) / 1000.0,
        (h * y0 as f32) / 1000.0 + dh * (far as f32 / 1000.0),
        len,
        if left { -ang } else { ang },
        (w * x0 as f32) / 1000.0,
        (h * y0 as f32) / 1000.0,
        dw,
        dh,
    ]
}

/// port: LHUD-CELL-BURN — a flash-step cell I filled to K: where the burning span starts inside it (LO the span's lower end in cells).
pub fn cell_burn(lo: f32, i: i64, k: f32) -> f32 {
    f_min(k, f_max(0.0, f_min(1.0, lo - i as f32)))
}

/// port: LHUD-DIAL-BAND — 爆's ink level where a BLUE burst's burning span starts (1: nothing burns).
pub fn dial_band(fs: f32, burn: f32) -> f32 {
    if burn > 0.0 { f_min(1.0, f_max(0.0, fs - burn)) } else { 1.0 }
}

/// port: LHUD-SEAL-RING! — the four stance seals' centres on a circle of R around (CX CY) at ANGLES (degrees; MIRROR: negated).
pub fn seal_ring(cx: f32, cy: f32, r: f32, mirror: bool, angles: &[f32; 4]) -> [f32; 8] {
    let mut out = [0.0; 8];
    for i in 0..4 {
        let a = angles[i] * if mirror { -0.017453292 } else { 0.017453292 };
        (out[2 * i], out[2 * i + 1]) = (cx + r * f_sin(a), cy - r * f_cos(a));
    }
    out
}

/// port: LHUD-DECK-BOTTOM — hud.css --deck as a y: the deck's top (permille Y0 of H) with the deck, else 4 % above the bottom.
pub fn deck_bottom(h: f32, y0: i64, deck: bool) -> f32 {
    if deck { (h * y0 as f32) / 1000.0 } else { 0.96 * h }
}
