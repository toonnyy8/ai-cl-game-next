//! port: hisagi-draw.lisp's chain looks: %HS-BLACK-KITE, VFX-HS-CHAIN, %HS-CHAIN2, %HS-COIL, %HS-WRIST-COIL / %HS-WOUND, %HS-KB-WRAP,
//! %HS-SPARKS, %HS-BOLT-SEG / %HS-VOLT (縛雷's lightning along the binding chain), %HS-LO-TRAIL.
use super::{jp, Knobs};
use super::shikai::INK_JADE;
use crate::fx::shapes::{drawing_no, f_clamp, fx_shard, fx_star, hash01, PAL_HIT, PAL_INK, PAL_JADE, PAL_STEEL};
use crate::fx::stamps::envelope;
use crate::fx::{f_hypot3, vtx, Ctx, Mode};
use crate::rig::{Mat4, NJ};
use duel_sim::math::{f_cos, f_hypot, f_max, f_min, f_sin, f_sqrt};

/// `*hs-chain-black*` / `*hs-chain-ink*` as a draw reads them.
#[derive(Clone, Copy, Debug)]
pub struct Pen {
    pub black: bool,
    pub ink: bool,
}

/// port: %HS-BLACK-KITE — a solid black camera-facing kite at (X0 Y0 Z0) along the unit U, LEN long, half-width W0, pushed PUSH m toward
/// the eye (6 alpha vertices at uv 0); INK (P2): the original ink link (FX-SHARD +PAL-INK+, W0 / 0.7, its default push). His chain's
/// links draw through `link` since 2026-12-17; the kite stays black for his cinematics' marks and P2's flow.
#[allow(clippy::too_many_arguments)]
pub fn kite(c: &mut Ctx, ink: bool, x0: f32, y0: f32, z0: f32, ux: f32, uy: f32, uz: f32, len: f32, w0: f32, push: f32) {
    if ink {
        fx_shard(c, x0, y0, z0, ux, uy, uz, len, 1.43 * w0, 0.03, 700.0 + 100.0 * w0, PAL_INK, 0.9, 0.1);
        return;
    }
    flat_kite(c, KITE_BLACK, x0, y0, z0, ux, uy, uz, len, w0, push);
}

/// The black kite's colour, and his chain's (the user, 2026-12-17: 「檜佐木的鎖鏈…被厚重的墨黑包覆而看不出原色，請依據每個角色的專屬印象色
/// 調整」): P1's links a dark jade-tinted steel with a pale jade glint down the heavy ones (his spot, fx-toon-pal.wgsl PAL 13), so the
/// chain reads as his metal, not a black cut-out; P2's the pale jade shard (PAL_JADE, not ink), the value opposite as the mirror's
/// two sets of chains were (DUEL_HISAGI §22.10: P1 black, P2 white-edged).
const KITE_BLACK: [f32; 3] = [0.035, 0.035, 0.05];
const LINK_STEEL: [f32; 3] = [0.16, 0.30, 0.25];
const LINK_GLINT: [f32; 3] = [0.58, 0.82, 0.70];

/// A chain link at (X0 Y0 Z0) along the unit U, LEN long, half-width W0 (the kite's arguments): P1's jade steel with the glint on a
/// heavy link (W0 > 0.02), INK (P2) the pale jade shard.
#[allow(clippy::too_many_arguments)]
pub fn link(c: &mut Ctx, ink: bool, x0: f32, y0: f32, z0: f32, ux: f32, uy: f32, uz: f32, len: f32, w0: f32, push: f32) {
    if ink {
        fx_shard(c, x0, y0, z0, ux, uy, uz, len, 1.43 * w0, 0.03, 700.0 + 100.0 * w0, PAL_JADE, 0.9, 0.1);
        return;
    }
    flat_kite(c, LINK_STEEL, x0, y0, z0, ux, uy, uz, len, w0, push);
    if w0 > 0.02 {
        flat_kite(c, LINK_GLINT, x0, y0, z0, ux, uy, uz, 0.7 * len, 0.3 * w0, push + 0.02);
    }
}

/// %HS-BLACK-KITE's quad in colour RGB.
#[allow(clippy::too_many_arguments)]
fn flat_kite(c: &mut Ctx, rgb: [f32; 3], x0: f32, y0: f32, z0: f32, ux: f32, uy: f32, uz: f32, len: f32, w0: f32, push: f32) {
    let e = c.cam.eye;
    let (dx, dy, dz) = (e[0] - x0, e[1] - y0, e[2] - z0);
    let d = f_max(1e-3, f_hypot3(dx, dy, dz));
    let p = f_min(push, 0.5 * d);
    let sc = (d - p) / d;
    let (x, y, z) = (x0 + p * (dx / d), y0 + p * (dy / d), z0 + p * (dz / d));
    let (sx, sy, sz) = (uy * dz - uz * dy, uz * dx - ux * dz, ux * dy - uy * dx);
    let w = (w0 * sc) / f_max(1e-5, f_hypot3(sx, sy, sz));
    let (f, b) = (0.6 * len * sc, 0.4 * len * sc);
    let Some(v) = c.verts(Mode::Alpha, 6) else { return };
    let (tx, ty, tz) = (x + f * ux, y + f * uy, z + f * uz);
    let (bx, by, bz) = (x - b * ux, y - b * uy, z - b * uz);
    for (px, py, pz) in [(tx, ty, tz), (x + w * sx, y + w * sy, z + w * sz), (bx, by, bz), (tx, ty, tz), (bx, by, bz), (x - w * sx, y - w * sy, z - w * sz)] {
        vtx(v, px, py, pz, 0.0, 0.0, rgb[0], rgb[1], rgb[2], 1.0);
    }
}

/// A trail piece in ink wash (STYLE_INKWASH §6, swing trails; the trails' kites before): the kite's shard as jade ink with a paper core
/// (INK_CORE's black ink until 2026-12-17: his chain's own colour), LOAD 1 wet at the head .. 0 dry at the tail, as its presence, so
/// the tail pieces are thinner and paler with a wider pooled rim.
#[allow(clippy::too_many_arguments)]
pub fn stroke(c: &mut Ctx, x0: f32, y0: f32, z0: f32, ux: f32, uy: f32, uz: f32, len: f32, w0: f32, push: f32, load: f32, seed: f32) {
    fx_shard(c, x0, y0, z0, ux, uy, uz, len, 1.43 * w0, 0.03, 700.0 + seed, INK_JADE, 0.3 + 0.65 * f_clamp(load, 0.0, 1.0), push);
}

/// port: VFX-HS-CHAIN — Kazeshini's chain from A to B sagging SAG m at its middle (SAG < 0: -SAG m of slack, its lowest link 3 cm off
/// the floor): ink links turned alternately with a steel glint every other one (presence K), or the black kites while PEN is black.
pub fn vfx_hs_chain(c: &mut Ctx, pen: Pen, a: [f32; 3], b: [f32; 3], sag: f32, k: f32) {
    let [x0, y0, z0] = a;
    let (dx, dy, dz) = (b[0] - x0, b[1] - y0, b[2] - z0);
    let l = f_max(0.01, f_hypot3(dx, dy, dz));
    let sag = if sag < 0.0 { f_min(f_sqrt(0.375 * l * -sag), f_max(0.0, 0.5 * (y0 + b[1]) - 0.03)) } else { sag };
    let n = (duel_sim::cl::floor_f32((l + (2.67 * sag * sag) / l) / 0.12)).clamp(2, 48);
    let dr = drawing_no(c.clock, 12.0);
    for i in 0..n {
        let u = (0.5 + i as f32) / n as f32;
        let s = 4.0 * sag * u * (1.0 - u);
        let (px, py, pz) = (x0 + u * dx, (y0 + u * dy) - s, z0 + u * dz);
        let ty = dy - 4.0 * sag * (1.0 - 2.0 * u);
        let tl = f_max(0.001, f_hypot3(dx, ty, dz));
        let (ux, uy, uz) = (dx / tl, ty / tl, dz / tl);
        let even = i % 2 == 0;
        if pen.black {
            link(c, pen.ink, px, py, pz, ux, uy, uz, 0.13, if even { 0.028 } else { 0.013 }, 0.1);
        } else {
            fx_shard(c, px, py, pz, ux, uy, uz, 0.13, if even { 0.04 } else { 0.018 }, 0.03, i as f32 + 700.0 + dr, PAL_INK, k, 0.1);
            if even {
                fx_shard(c, px, py, pz, ux, uy, uz, 0.06, 0.01, 0.03, i as f32 + 760.0, PAL_STEEL, k, 0.14);
            }
        }
    }
}

/// port: %HS-CHAIN2 — a taut chain from A to B, in two pieces past 5 m.
pub fn chain2(c: &mut Ctx, pen: Pen, a: [f32; 3], b: [f32; 3]) {
    if f_hypot3(b[0] - a[0], b[1] - a[1], b[2] - a[2]) > 5.0 {
        let m = [0.5 * (a[0] + b[0]), 0.5 * (a[1] + b[1]), 0.5 * (a[2] + b[2])];
        vfx_hs_chain(c, pen, a, m, 0.0, 0.9);
        vfx_hs_chain(c, pen, m, b, 0.0, 0.9);
    } else {
        vfx_hs_chain(c, pen, a, b, 0.0, 0.9);
    }
}

/// port: %HS-COIL — SHIBARI's wrap: three turns of chain round the victim's body (P his feet), 0.42 m round, 0.8-1.3 m up.
pub fn coil(c: &mut Ctx, pen: Pen, p: [f32; 3]) {
    for ring in 0..3 {
        for i in 0..8 {
            let h = 0.8 + 0.25 * ring as f32;
            let a0 = 0.7853982 * (i as f32 + 0.33 * ring as f32);
            let a1 = a0 + 0.7853982;
            let a = [p[0] + 0.42 * f_sin(a0), h + 0.04 * i as f32, p[2] + 0.42 * f_cos(a0)];
            let b = [p[0] + 0.42 * f_sin(a1), h + 0.04 * (i + 1) as f32, p[2] + 0.42 * f_cos(a1)];
            vfx_hs_chain(c, pen, a, b, 0.0, 0.9);
        }
    }
}

/// port: %HS-WRIST-COIL — the chain wound twice round the wrist of forearm joint J (12 chords of black links).
pub fn wrist_coil(c: &mut Ctx, ink: bool, jm: &[Mat4; NJ], j: usize) {
    for i in 0..12 {
        let a0 = 1.0471976 * i as f32;
        let a1 = a0 + 1.0471976;
        let y0 = -0.19 - 0.0045 * i as f32;
        let y1 = y0 - 0.0045;
        let p = jp(jm, j, 0.065 * f_sin(a0), y0, 0.065 * f_cos(a0));
        let q = jp(jm, j, 0.065 * f_sin(a1), y1, 0.065 * f_cos(a1));
        let (dx, dy, dz) = (q[0] - p[0], q[1] - p[1], q[2] - p[2]);
        let l = f_max(1e-4, f_hypot3(dx, dy, dz));
        link(c, ink, p[0], p[1], p[2], dx / l, dy / l, dz / l, 0.06, if i % 2 == 0 { 0.022 } else { 0.01 }, 0.1);
    }
}

/// port: %HS-WOUND — pointer 2 刈: the chain wound round each wrist (the right, then the left).
pub fn wound(c: &mut Ctx, ink: bool, kn: &Knobs, jm: &[Mat4; NJ]) {
    wrist_coil(c, ink, jm, kn.ji.lower_arm_r);
    wrist_coil(c, ink, jm, kn.ji.lower_arm_l);
}

/// port: %HS-KB-WRAP — on clip frames F0 <= FR < F1: the chain wound round the victim (V his feet) and run taut from Hisagi's left fist
/// to its top turn.
#[allow(clippy::too_many_arguments)]
pub fn kb_wrap(c: &mut Ctx, pen: Pen, kn: &Knobs, jm: &[Mat4; NJ], v: [f32; 3], f0: i64, f1: i64, fr: f32) {
    if fr >= f0 as f32 && fr < f1 as f32 {
        coil(c, pen, v);
        let a = jp(jm, kn.ji.weapon_l, 0.0, 0.0, 0.0);
        let (dx, dz) = (a[0] - v[0], a[2] - v[2]);
        let d = f_max(0.01, f_hypot(dx, dz));
        let b = [v[0] + 0.42 * (dx / d), 1.3, v[2] + 0.42 * (dz / d)];
        vfx_hs_chain(c, pen, a, b, 0.0, 0.9);
    }
}

/// port: %HS-SPARKS — N sparks crawling down the taut chain from B to A on the fx clock (jade, a white crackle); N > 4 (the charge on the
/// victim): twice the size, jigged twice as far, and a jade star round the sickle at A.
pub fn sparks(c: &mut Ctx, a: [f32; 3], b: [f32; 3], n: i64) {
    let (dx, dy, dz) = (a[0] - b[0], a[1] - b[1], a[2] - b[2]);
    let l = f_max(0.01, f_hypot3(dx, dy, dz));
    let (ux, uy, uz) = (dx / l, dy / l, dz / l);
    let nl = f_max(0.01, f_hypot3(uy, ux, 0.0));
    let (nx, ny) = (-uy / nl, ux / nl);
    let tm = 1.4 * c.clock;
    let dr = drawing_no(c.clock, 24.0);
    let du = 1.0 / n.max(1) as f32;
    let g = if n > 4 { 2.0 } else { 1.0 };
    for i in 0..n {
        let fi = i as f32;
        let s = tm + du * fi;
        let u = s - duel_sim::cl::floor_f32(s) as f32;
        let jig = 0.05 * g * f_sin(dr + 2.3 * fi);
        let (px, py, pz) = (b[0] + u * dx + jig * nx, b[1] + u * dy + jig * ny, b[2] + u * dz);
        fx_shard(c, px, py, pz, ux, uy, uz, 0.16 * g, 0.03 * g, 0.1, fi + 860.0 + dr, INK_JADE, 0.95, 0.14);
        fx_shard(c, px, py, pz, nx, ny, 0.0, 0.1 * g, 0.012 * g, 0.08, fi + 880.0 + dr, PAL_HIT, 0.95, 0.18);
    }
    if n > 4 {
        fx_star(c, a[0], a[1], a[2], 0.08, 0.34, 7, dr, 0.0, 0.0, 0.25, 890.0 + dr, INK_JADE, 0.9, 0.3);
    }
}

/// port: %HS-BOLT-SEG — jagged lightning from K0 to K1 per cent of P -> Q, WD per cent wide, presence K per cent, SEED its jig's phase.
#[allow(clippy::too_many_arguments)]
pub fn bolt_seg(c: &mut Ctx, p: [f32; 3], q: [f32; 3], k0: i64, k1: i64, seed: i64, wd: i64, k: i64) {
    if k1 <= k0 {
        return;
    }
    let (dx, dy, dz) = (q[0] - p[0], q[1] - p[1], q[2] - p[2]);
    let l = f_max(0.01, f_hypot3(dx, dy, dz));
    let (ux, uy, uz) = (dx / l, dy / l, dz / l);
    let hl = f_max(0.01, f_hypot(ux, uz));
    let (sx, sz) = (uz / hl, -ux / hl);
    let (a0, a1, w, kk) = (0.01 * k0 as f32, 0.01 * k1 as f32, 0.01 * wd as f32, 0.01 * k as f32);
    let sd = seed as f32;
    let n = duel_sim::cl::floor_f32(0.999 + ((a1 - a0) * l) / 0.3).max(1);
    let dr = drawing_no(c.clock, 24.0);
    for i in 0..n {
        let fi = i as f32;
        let s = l * (a0 + (a1 - a0) * ((fi + 0.5) / n as f32));
        let j = 0.09 * w * f_sin(dr + sd + 2.3 * fi);
        let jy = 0.07 * w * f_cos(1.7 * dr + sd + 3.1 * fi);
        let (x, y, z) = (p[0] + s * ux + j * sx, p[1] + s * uy + jy, p[2] + s * uz + j * sz);
        fx_shard(c, x, y, z, ux, uy, uz, 0.42, 0.05 * w, 0.12, fi + 800.0 + dr + sd, INK_JADE, kk, 0.12);
        fx_shard(c, x, y, z, ux, uy, uz, 0.38, 0.016 * w, 0.08, fi + 840.0 + dr + sd, PAL_HIT, kk, 0.16);
    }
}

/// port: %HS-VOLT — 縛雷's lightning along the binding chain from his left fist (JM) to the sickle wound on the victim (PT, his chest;
/// V his feet): MODE 1 CHIKUDEN (the front runs down f10-20, then the coil lights), 2 放電 (the chain lit f2-9, then the burst along it).
#[allow(clippy::too_many_arguments)]
pub fn volt(c: &mut Ctx, kn: &Knobs, jm: &[Mat4; NJ], v: [f32; 3], mode: i32, sf: i64, pt: [f32; 3]) {
    let a = jp(jm, kn.ji.weapon_l, 0.0, 0.0, 0.0);
    let b = pt;
    let dr = drawing_no(c.clock, 24.0);
    if mode == 1 {
        if (10..21).contains(&sf) {
            let u = (10 * (sf - 10)).min(100);
            let fu = 0.01 * u as f32;
            bolt_seg(c, a, b, (u - 35).max(0), u, 0, 100, 95);
            fx_star(c, a[0] + fu * (b[0] - a[0]), a[1] + fu * (b[1] - a[1]), a[2] + fu * (b[2] - a[2]), 0.06, 0.26, 7, dr, 0.0, 0.0, 0.25, 1200.0 + dr, INK_JADE, 0.95, 0.3);
        }
        if (20..36).contains(&sf) {
            let (s, k, _, ph) = envelope((sf - 20) as f32 / 60.0, 1.0, 3.0, 4.0, 8.0, 0.0);
            if ph < 5 {
                let kk = duel_sim::cl::floor_f32(100.0 * k);
                for ring in 0..3 {
                    for i in 0..4 {
                        let h = 0.8 + 0.25 * ring as f32;
                        let i0 = 2 * i;
                        let a0 = 0.7853982 * (i0 as f32 + 0.33 * ring as f32);
                        let a1 = a0 + 0.7853982;
                        let p = [v[0] + 0.42 * f_sin(a0), h + 0.04 * i0 as f32, v[2] + 0.42 * f_cos(a0)];
                        let q = [v[0] + 0.42 * f_sin(a1), h + 0.04 * (i0 + 1) as f32, v[2] + 0.42 * f_cos(a1)];
                        bolt_seg(c, p, q, 0, 100, 5 * ring + i, 80, kk);
                    }
                }
                fx_star(c, b[0], b[1], b[2], 0.1 * s, 0.5 * s, 9, dr, 0.0, 0.0, 0.2, 1210.0 + dr, INK_JADE, k, 0.3);
                c.light(b[0], b[1], b[2], 0.62, 1.0, 0.86, 3.0, 2.0 * k, 8);
            }
        }
    } else {
        if (2..10).contains(&sf) {
            bolt_seg(c, a, b, 0, 100, 7, 40 + 8 * sf, 90);
        }
        if (10..28).contains(&sf) {
            let (s, k, _, ph) = envelope((sf - 10) as f32 / 60.0, 2.0, 4.0, 4.0, 8.0, 0.0);
            if ph < 5 {
                let kk = duel_sim::cl::floor_f32(100.0 * k);
                let (dx, dz) = (b[0] - a[0], b[2] - a[2]);
                let hl = f_max(0.01, f_hypot(dx, dz));
                let (sx, sz) = (dz / hl, -dx / hl);
                bolt_seg(c, a, b, 0, 100, 3, 220, kk);
                for i in 0..7 {
                    let fi = i as f32;
                    let u = 0.125 * (fi + 1.0);
                    let sg = if i % 2 == 0 { 1.0 } else { -1.0 };
                    let ln = s * (0.3 + 0.3 * hash01(fi, dr));
                    let up = s * 0.35 * (hash01(fi + 5.0, dr) - 0.3);
                    let p = [a[0] + u * (b[0] - a[0]), a[1] + u * (b[1] - a[1]), a[2] + u * (b[2] - a[2])];
                    let q = [p[0] + sg * ln * sx, p[1] + up, p[2] + sg * ln * sz];
                    bolt_seg(c, p, q, 0, 100, 11 + 3 * i, 90, kk);
                }
                c.light(0.5 * (a[0] + b[0]), 0.5 * (a[1] + b[1]), 0.5 * (a[2] + b[2]), 0.62, 1.0, 0.86, 4.0 * s, 3.0 * k, 8);
            }
        }
    }
}

/// port: %HS-LO-TRAIL — a swept let-out's trail (KV with both sweeps): its point while out (clip frames F1-F2) over the last 2 frames
/// before FR, a tapered black ribbon (a quarter frame a piece); an ink stroke since STYLE_INKWASH (`stroke`, both pens).
pub fn lo_trail(c: &mut Ctx, kv: &[f32; 16], pos: [f32; 3], yaw: f32, f: f32) {
    let (f1, f2, r) = (kv[1], kv[2], kv[4]);
    if !(kv[12] > 0.5 && kv[15] > 0.5 && f > f1 + 0.25 && f < f2 + 2.0) {
        return;
    }
    let mut p = [0.0f32; 6];
    for k in 0..9 {
        let g = f_clamp(f - 0.25 * k as f32, f1, f2);
        let x = (g - f1) / f_max(1.0, f2 - f1);
        let a = yaw + 0.017453292 * (kv[6] + x * (kv[11] - kv[6]));
        let h = kv[5] + x * (kv[14] - kv[5]);
        (p[3], p[4], p[5]) = (pos[0] + r * -f_sin(a), h, pos[2] + r * -f_cos(a));
        if k > 0 {
            let (dx, dy, dz) = (p[0] - p[3], p[1] - p[4], p[2] - p[5]);
            let l = f_hypot3(dx, dy, dz);
            if l > 0.01 {
                let u = 1.0 - k as f32 / 9.0;
                stroke(c, 0.5 * (p[0] + p[3]), 0.5 * (p[1] + p[4]), 0.5 * (p[2] + p[5]), dx / l, dy / l, dz / l, 1.15 * l, 0.07 * u, 0.1, u, k as f32);
            }
        }
        (p[0], p[1], p[2]) = (p[3], p[4], p[5]);
    }
}
