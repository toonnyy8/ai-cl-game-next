//! port: duel/lisp/yama-look.lisp art batch S1 — the Shikai's looks (SL0-SL9, art S3's stances; 爆炎 draws them too, T2): Ryujin
//! Jakka's fire on the blade (YAMA-BLADE-FIRE), the burning pommel, the stances' fire (YAMA-STANCE-FIRE), the moves' own looks
//! (YAMA-SK-MOVES), and the fire hazards' looks: NS1a's spiral, NS2a's wave, NS1b's column, NS1c's tornado, the burning ring, the
//! dome (%YA-PILLAR shared with 爆炎's ENNETSU); and yama.lisp YAMA-FOOTPRINTS (debug 87481).
#![allow(clippy::approx_constant, clippy::excessive_precision, clippy::too_many_arguments)]
use super::{core, hf, hz_tier, rib, up, ya_k, ya_seg, ya_tongue, ya_tongue4, Knobs};
use crate::fx::shapes::*;
use crate::fx::stamps::{boom, f_atan2};
use crate::fx::vfx::{n_of, t_blob};
use crate::fx::{Ctx, Mode};
use duel_data::Move;
use duel_sim::components::{Hazard, HazardKind, HzData};
use duel_sim::ecs::Entity;
use duel_sim::math::{f_abs, f_cos, f_hypot, f_max, f_min, f_sin, f_sqrt};
use duel_sim::state::Match;

/// port: yama-look.lisp YAMA-BLADE-FIRE — SL0, Ryujin Jakka engulfed: a FIRE sheath along BASE .. TIP, three tongues, a warm line, the
/// tier's white core; scraps only inside a move. MODE 0 at rest, 1 a move's startup to S + A, 2 an NS (the tier's share), + 10 in 爆炎.
pub fn blade_fire(c: &mut Ctx, tip: [f32; 3], base: [f32; 3], mode: i64, ti: i64, rdt: f32) {
    let blaze = mode >= 10;
    let m = mode % 10;
    let tier = if blaze { 2 } else { ti };
    let p = (if blaze { 1.3 } else { 1.0 })
        * match m {
            0 => 0.5,
            1 => 1.0,
            _ => hf(tier),
        };
    let [x0, y0, z0] = base;
    let (bx, by, bz) = (tip[0] - x0, tip[1] - y0, tip[2] - z0);
    let (fp, sd) = (flow_ph(c.clock), -3.0);
    let cw = if m == 0 {
        if blaze { 0.4 } else { 0.0 }
    } else {
        core(tier)
    };
    rib(c, base, [bx, by, bz], 0.075 * p, 0.045 * p, [0.3, 0.15], sd, 0.2, PAL_FIRE, 0.95, fp, 0.01, 4);
    if cw > 0.0 {
        let cp = away_from_eye(c.cam, base, -0.02);
        rib(c, cp, [0.9 * bx, 0.9 * by, 0.9 * bz], cw * 0.06 * p, cw * 0.03 * p, [0.3, 0.15], sd - 30.0, 0.15, PAL_HIT, 0.95, fp, 0.0, 3);
    }
    for j in 0..3 {
        let f = j as f32;
        let u = 0.25 + 0.27 * f;
        let h = p * (0.26 + 0.26 * flow01(c.clock, f, 3.1));
        let lx = 0.14 * (flow01(c.clock, f, 5.3) - 0.5);
        let lz = 0.14 * (flow01(c.clock, f, 7.9) - 0.5);
        let t = away_from_eye(c.cam, [x0 + u * bx, y0 + u * by, z0 + u * bz], 0.04);
        rib(c, t, [lx, h, lz], 0.09 * p, 0.0, [0.3, 0.12], sd - 7.0 * (f + 1.0), 0.25, PAL_FIRE, 0.95, fp + f, 0.03, 5);
    }
    let rb = Ribbon { p: base, a: [bx, by, bz], w0: 0.01, w1: 0.006, c0: [1.0, 0.55, 0.25, -0.25], c1: [1.0, 0.5, 0.2, -0.15], ph: 0.0, sway: 0.0, bend: [0.0; 3] };
    fx_ribbon(c, &rb, 1, Mode::Add);
    if m > 0 {
        let c = &mut c.em();
        let n = n_of(c, 10.0 * p, rdt);
        for _ in 0..n {
            let u = c.rr(0.2, 1.0);
            let (vx, vy, vz) = (c.rr(-0.4, 0.4), c.rr(0.8, 1.6), c.rr(-0.4, 0.4));
            let l = c.rr(0.3, 0.5);
            let s = p * c.rr(0.035, 0.06);
            t_blob(c, x0 + u * bx, y0 + u * by + 0.05, z0 + u * bz, vx, vy, vz, l, s, -2.0, 0.3, PAL_FIRE);
        }
    }
}

/// port: yama-look.lisp %YA-POMMEL-FIRE — SL9's burning pommel on the handle's end V: two tongues.
pub fn pommel_fire(c: &mut Ctx, v: [f32; 3]) {
    let fp = flow_ph(c.clock);
    for j in 0..2 {
        let f = j as f32;
        let a = [0.06 * (flow01(c.clock, f, 2.7) - 0.5), 0.16 + 0.08 * flow01(c.clock, f, 1.9), 0.0];
        ya_tongue(c, [v[0], v[1] - 0.04, v[2]], a, 0.06, 0, 0.95, 140.0 + f, fp + f, 3, true, PAL_FIRE);
    }
}

/// port: yama-look.lisp YAMA-STANCE-FIRE — the stances' looks on the blade BASE .. TIP at tier TI: CODE 1 不知火's corkscrew, 2 城郭炎上's
/// drip off the point, 3 撫斬's EMBER line down the blade and a ring where the point meets the plaza.
pub fn stance_fire(c: &mut Ctx, tip: [f32; 3], base: [f32; 3], code: i64, ti: i64) {
    let [x0, y0, z0] = base;
    let [tx, ty, tz] = tip;
    let (bx, by, bz) = (tx - x0, ty - y0, tz - z0);
    let (cl, dr, hf) = (c.clock, flow_ph(c.clock), hf(ti));
    match code {
        1 => {
            let bl = f_max(0.01, f_sqrt(bx * bx + by * by + bz * bz));
            let (ax, ay, az) = (bx / bl, by / bl, bz / bl);
            let (n1x, n1z) = (-az, ax);
            let nl = f_max(0.01, f_sqrt(n1x * n1x + n1z * n1z));
            let (n1x, n1z) = (n1x / nl, n1z / nl);
            let (n2x, n2y, n2z) = (n1z * ay, n1x * az - n1z * ax, -(n1x * ay));
            let (r, spin) = (0.075 * hf, 1.5708 * cl);
            for s in 0..2 {
                for i in 0..8 {
                    let u0 = 0.125 * i as f32;
                    let u1 = u0 + 0.125;
                    let ph = 3.1416 * s as f32;
                    let (a0, a1) = (spin + ph + 9.42 * u0, spin + ph + 9.42 * u1);
                    let (r0, r1) = (r * (0.6 + 0.4 * u0), r * (0.6 + 0.4 * u1));
                    let (c0, s0, c1, s1) = (r0 * f_cos(a0), r0 * f_sin(a0), r1 * f_cos(a1), r1 * f_sin(a1));
                    let p0 = [x0 + u0 * bx + c0 * n1x + s0 * n2x, y0 + u0 * by + s0 * n2y, z0 + u0 * bz + c0 * n1z + s0 * n2z];
                    let p1 = [x0 + u1 * bx + c1 * n1x + s1 * n2x, y0 + u1 * by + s1 * n2y, z0 + u1 * bz + c1 * n1z + s1 * n2z];
                    ya_seg(c, p0, p1, 0.022 * hf, 0.016 * hf, ti, 0.95, 200.0 + 9.0 * s as f32 + i as f32, dr + i as f32, PAL_FIRE);
                }
            }
        }
        2 => {
            ya_tongue(c, [tx, ty + 0.03, tz], [0.0, -0.26 * hf, 0.0], 0.055 * hf, ti, 0.95, 210.0, dr, 3, true, PAL_FIRE);
            for j in 0..3 {
                let p = 0.833 * cl + 0.3333 * j as f32;
                let ph = p - ffloor(p);
                let y = ty - 0.12 - 0.8 * ph * ph;
                let w = 0.04 * hf * (1.0 - 0.6 * ph);
                ya_seg(c, [tx, y + 0.13 * hf, tz], [tx, y, tz], w, 0.5 * w, ti, 0.95 - 0.5 * ph, 220.0 + j as f32, dr + j as f32, PAL_FIRE);
            }
        }
        3 => {
            let b = 0.8 + 0.15 * f_sin(2.618 * cl);
            let e = away_from_eye(c.cam, base, -0.03);
            rib(c, e, [bx, by, bz], 0.016, 0.01, [0.3, 0.2], -230.0, 0.1, PAL_EMBER, ya_k(b), dr, 0.0, 3);
            tring(c, tx, 0.0, tz, 0.07, 0.025, PAL_EMBER, 0.8 * b, 231.0, 8);
        }
        _ => {}
    }
}

/// port: yama-look.lisp YAMA-SK-CODE — YAMA-SK-MOVES's code for the Shikai / 爆炎 move MV, or 0.
pub fn sk_code(mv: &Move) -> i64 {
    match mv.name.as_str() {
        "ya-n3c" | "ya-as3c" | "ya-b-as3c" => 1,
        "ya-sa" => 2,
        "ya-b-sa" => 3,
        "ya-as1" | "ya-b-as1" => 5,
        "ya-b-n3c" => 8,
        "ya-n2a" | "ya-b-n2a" => 9,
        "ya-n2b" | "ya-b-n2b" => 10,
        _ => 0,
    }
}

/// NADEGIRI's hairline across the cut's arc at neck height (codes 1 and 8, S and S+1).
fn nade_hairline(c: &mut Ctx, x: f32, z: f32, fx: f32, fz: f32, px: f32, pz: f32, seed: f32) {
    fx_crescent(
        c,
        [x + 1.54 * fx + -1.84 * px, 1.45, z + 1.54 * fz + -1.84 * pz],
        [x + 1.54 * fx + 1.84 * px, 1.45, z + 1.54 * fz + 1.84 * pz],
        [x + 3.26 * fx, 1.45, z + 3.26 * fz],
        0.03,
        false,
        0.02,
        150.0 + seed,
        PAL_INK,
        0.98,
        0.2,
    );
}

/// port: yama-look.lisp YAMA-SK-MOVES — the Shikai's (and 爆炎's) moves' own looks at his feet POS facing YAW, frame SF of the move CODE,
/// tier TI: 1 NADEGIRI's hairline and late seam, 2 / 3 TAIMATSU's halo, 5 AS1's corkscrew, 8 爆炎's true NADEGIRI, 9 NS2a's flame fan,
/// 10 NS2b's start (the fan burning out across the link).
pub fn sk_moves(c: &mut Ctx, pos: [f32; 3], yaw: f32, code: i64, sf: i64, ti: i64) {
    let (x, z) = (pos[0], pos[2]);
    let (fx, fz) = (-f_sin(yaw), -f_cos(yaw));
    let (px, pz) = (-fz, fx);
    let (dr, hf) = (flow_ph(c.clock), hf(ti));
    let seed = 3.0 * x + z;
    match code {
        1 => {
            if (14..=15).contains(&sf) {
                nade_hairline(c, x, z, fx, fz, px, pz, seed);
            }
            if (38..=52).contains(&sf) {
                let g = f_min(1.0, (sf - 37) as f32 / 3.0);
                let k = f_clamp(0.98 * ((53 - sf) as f32 / 7.0), 0.0, 0.98);
                ground_seg(c, x + 0.6 * fx, z + 0.6 * fz, x + 2.4 * fx, z + 2.4 * fz, 0.012, 0.05, 1.0, 0.6, 151.0 + seed, 0.15, toon_a(PAL_INK, k));
                ground_seg(c, x + 0.6 * fx, z + 0.6 * fz, x + 2.4 * fx, z + 2.4 * fz, 0.014, 0.02, 1.0, 0.6, 152.0 + seed, 0.1, toon_a(PAL_EMBER, k));
                for j in 0..14 {
                    let sd = if j < 7 { -1.0 } else { 1.0 };
                    let i = (j % 7) as f32;
                    let u = (i + 0.5) / 7.0;
                    let along = 0.6 + 1.8 * u;
                    let off = sd * (0.05 + 0.3 * g * u);
                    let hh = hf * g * (0.4 + 1.4 * u) * (0.8 + 0.3 * flow01(c.clock, i + 8.0 * sd, 4.1));
                    if hash01(i + 3.0 * sd, 6.3) <= hf {
                        ya_tongue4(c, [x + along * fx + off * px, 0.02, z + along * fz + off * pz], [sd * 0.35 * hh * px, hh, sd * 0.35 * hh * pz], 0.13, ti, k, 160.0 + i + 8.0 * sd, dr + i);
                    }
                }
                c.light(x + 1.6 * fx, 0.8, z + 1.6 * fz, 1.0, 0.45, 0.12, 3.0, 0.7 * k, 7);
            }
        }
        2 | 3 => {
            if (12..=27).contains(&sf) {
                let rr = if code == 3 { 3.2 } else { 2.4 };
                let g = f_clamp((sf - 11) as f32 / 5.0, 0.0, 1.0);
                let k = if sf <= 23 { 0.98 } else { 0.98 * ((28 - sf) as f32 / 5.0) };
                let rad = 0.6 + (rr - 0.6) * g;
                let n = 18.min(6 + 3 * (sf - 11).max(0));
                if sf >= 14 {
                    tring(c, x, 0.0, z, rr, 0.05, PAL_EMBER, k, seed + 1.0, 32);
                }
                let i = away_from_eye(c.cam, [x, 1.05, z], 0.7);
                fx_disc(c, i[0], i[1], i[2], 0.85, 0.25, 170.0 + seed, PAL_INK, 0.9 * k, 0.0);
                for i in 0..18 {
                    if i < n {
                        let f = i as f32;
                        let an = f_atan2(fz, fx) + 0.349 * f;
                        let (cs, s) = (f_cos(an), f_sin(an));
                        let (tx, tz) = (x + rad * cs, z + rad * s);
                        let nq = near_cam(c.cam, tx, tz, 1.5, 4.5);
                        let hh = hf * (0.75 + 0.5 * flow01(c.clock, f, 4.9)) * (0.08 + 0.92 * nq * nq);
                        if hash01(f, 3.7) <= hf {
                            ya_tongue4(c, [tx, 0.03, tz], [0.35 * hh * cs, hh, 0.35 * hh * s], 0.17, ti, k, 180.0 + f, dr + f);
                        }
                    }
                }
                c.light(x, 1.2, z, 1.0, 0.45, 0.12, 1.5 * rr, 1.1 * k, 7);
            }
        }
        8 => {
            if (14..=15).contains(&sf) {
                nade_hairline(c, x, z, fx, fz, px, pz, seed);
            }
            if (38..=64).contains(&sf) {
                let g = f_min(1.0, (sf - 37) as f32 / 3.0);
                let k = f_clamp(0.98 * ((65 - sf) as f32 / 8.0), 0.0, 0.98);
                ground_seg(c, x + 0.6 * fx, z + 0.6 * fz, x + 8.0 * fx, z + 8.0 * fz, 0.012, 0.05, 1.0, 0.6, 151.0 + seed, 0.15, toon_a(PAL_INK, k));
                ground_seg(c, x + 0.6 * fx, z + 0.6 * fz, x + 8.0 * fx, z + 8.0 * fz, 0.014, 0.02, 1.0, 0.6, 152.0 + seed, 0.1, toon_a(PAL_EMBER, k));
                for j in 0..20 {
                    let sd = if j < 10 { -1.0 } else { 1.0 };
                    let i = (j % 10) as f32;
                    let u = (i + 0.5) / 10.0;
                    let along = 0.6 + 7.4 * u;
                    let rise = if along <= 2.4 { 0.4 + 0.78 * (along - 0.6) } else { 1.8 - 0.21 * (along - 2.4) };
                    let off = sd * (0.05 + 0.3 * g * f_min(1.0, 3.0 * u));
                    let hh = hf * g * rise * (0.8 + 0.3 * flow01(c.clock, i + 12.0 * sd, 4.1));
                    ya_tongue(c, [x + along * fx + off * px, 0.02, z + along * fz + off * pz], [sd * 0.35 * hh * px, hh, sd * 0.35 * hh * pz], 0.13, ti, k, 160.0 + i + 12.0 * sd, dr + i, 4, false, PAL_FIRE);
                }
                c.light(x + 2.4 * fx, 0.8, z + 2.4 * fz, 1.0, 0.45, 0.12, 3.5, 0.8 * k, 7);
            }
        }
        9 => {
            if (19..=30).contains(&sf) {
                let full = sf >= 20;
                let k = if sf <= 22 { 0.98 } else { 0.98 * ((31 - sf) as f32 / 9.0) };
                let b0 = if sf <= 22 { 1.0472 } else { 1.0472 - 0.2618 * (sf - 22) as f32 };
                let b1 = if full { -1.0472 } else { 0.6632 };
                let lift = 0.06 * (sf - 22).max(0) as f32;
                for i in 0..10 {
                    let (u0, u1) = (i as f32 / 10.0, (i + 1) as f32 / 10.0);
                    let (a0, a1) = (b0 + u0 * (b1 - b0), b0 + u1 * (b1 - b0));
                    let (c0, s0, c1, s1) = (f_cos(a0), f_sin(a0), f_cos(a1), f_sin(a1));
                    let (dx0, dz0, dx1, dz1) = (c0 * fx + s0 * px, c0 * fz + s0 * pz, c1 * fx + s1 * px, c1 * fz + s1 * pz);
                    let (tx, tz) = (c0 * px - s0 * fx, c0 * pz - s0 * fz);
                    let (y0, y1) = (0.98 - 0.1 * (a0 / 1.0472), 0.98 - 0.1 * (a1 / 1.0472));
                    let (w0, w1) = (hf * (0.05 + 0.15 * f_sin(3.1416 * u0)), hf * (0.05 + 0.15 * f_sin(3.1416 * u1)));
                    let fi = i as f32;
                    let b = away_from_eye(c.cam, [x + 2.35 * dx0, y0, z + 2.35 * dz0], 0.06);
                    let e = away_from_eye(c.cam, [x + 2.35 * dx1, y1, z + 2.35 * dz1], 0.06);
                    ya_seg(c, b, e, 1.4 * w0, 1.4 * w1, 0, k, 200.0 + fi, dr, PAL_EMBER);
                    ya_seg(c, [x + 2.35 * dx0, y0, z + 2.35 * dz0], [x + 2.35 * dx1, y1, z + 2.35 * dz1], w0, w1, ti, k, 210.0 + fi, dr + fi, PAL_FIRE);
                    ya_seg(c, [x + 1.85 * dx0, y0 + 0.12, z + 1.85 * dz0], [x + 1.85 * dx1, y1 + 0.12, z + 1.85 * dz1], 0.55 * w0, 0.55 * w1, ti, 0.95 * k, 220.0 + fi, dr + fi, PAL_FIRE);
                    ya_seg(c, [x + 1.3 * dx0, y0 + 0.24, z + 1.3 * dz0], [x + 1.3 * dx1, y1 + 0.24, z + 1.3 * dz1], 0.35 * w0, 0.35 * w1, 0, 0.9 * k, 230.0 + fi, dr + fi, PAL_EMBER);
                    if i > 0 && hash01(fi, 9.7) <= hf {
                        let hh = hf * (0.5 + lift) * (0.7 + 0.6 * flow01(c.clock, fi, 6.1));
                        ya_tongue4(c, [x + 2.3 * dx0, y0, z + 2.3 * dz0], [hh * (0.3 * dx0 + 0.45 * tx), hh, hh * (0.3 * dz0 + 0.45 * tz)], 0.13 * hf, ti, k, 240.0 + fi, dr + fi);
                    }
                }
                let (cs, s) = (f_cos(b1), f_sin(b1));
                let (dx, dz) = (cs * fx + s * px, cs * fz + s * pz);
                let hh = hf * 0.55;
                ya_tongue4(c, [x + 2.3 * dx, 0.98 - 0.1 * (b1 / 1.0472), z + 2.3 * dz], [0.3 * hh * -dz, hh, 0.3 * hh * dx], 0.12 * hf, ti, k, 250.0, dr);
                c.light(x + 1.6 * fx, 1.0, z + 1.6 * fz, 1.0, 0.45, 0.12, 3.5, 0.9 * k, 7);
            }
        }
        10 => {
            if sf <= 8 {
                sk_moves(c, pos, yaw, 9, sf + 22, ti);
            }
        }
        5 if (10..=14).contains(&sf) => {
            {
                let k = if sf <= 12 { 0.98 } else { 0.98 * ((15 - sf) as f32 / 3.0) };
                let spin = flow_ph_at(c.clock, 18.849556);
                for st in 0..2 {
                    for i in 0..5 {
                        let u0 = 0.2 * i as f32;
                        let u1 = u0 + 0.2;
                        let ph = 3.1416 * st as f32;
                        let (s0, s1) = (0.2 + 1.4 * u0, 0.2 + 1.4 * u1);
                        let (a0, a1) = (spin + ph + 4.0 * s0, spin + ph + 4.0 * s1);
                        let (r0, r1) = (0.3 * hf * (1.0 - 0.5 * u0), 0.3 * hf * (1.0 - 0.5 * u1));
                        let p0 = [x + s0 * fx + r0 * f_cos(a0) * px, 1.1 + r0 * f_sin(a0), z + s0 * fz + r0 * f_cos(a0) * pz];
                        let p1 = [x + s1 * fx + r1 * f_cos(a1) * px, 1.1 + r1 * f_sin(a1), z + s1 * fz + r1 * f_cos(a1) * pz];
                        ya_seg(c, p0, p1, 0.09 * (1.0 - 0.5 * u0), 0.09 * (1.0 - 0.5 * u1), ti, k, 190.0 + 7.0 * st as f32 + i as f32, dr + i as f32, PAL_FIRE);
                    }
                }
            }
        }
        _ => {}
    }
}

// ---------------------------------------------------------------- the fire hazards' looks

/// port: yama-look.lisp YAMA-SPIRAL-LOOK — NS1a's spiral (SL1, the :wave 2 x size wide): two strands wound round the lane's axis over an
/// EMBER backing, a rolling head, an EMBER strip on the floor; T2 the scorch.
pub fn spiral_look(c: &mut Ctx, kn: &Knobs, m: &Match, hz: &Hazard) {
    let wave_half = kn.wave_half;
    let (x, z, w, yaw, age, life) = (hz.x, hz.z, hz.size, hz.yaw, hz.age, hz.life);
    let ti = hz_tier(m, hz);
    let hf = hf(ti);
    let (fx, fz) = (-f_sin(yaw), -f_cos(yaw));
    let (px, pz) = (-fz, fx);
    let dr = flow_ph(c.clock);
    let k = f_clamp(0.98 * ((life - age) as f32 / 6.0), 0.0, 0.98);
    let tail = f_min(2.5, age as f32 * (kn.spiral_speed / 60.0));
    let len = wave_half + tail;
    let (hx, hz2) = (x + wave_half * fx, z + wave_half * fz);
    let rv = 0.75 * hf;
    let yc = 0.2 + rv;
    let spin = flow_ph_at(c.clock, 18.849556);
    let seed = 7.0 * yaw;
    ground_seg(c, hx, hz2, hx - len * fx, hz2 - len * fz, 0.012, w, 1.0, 0.3, 20.0 + seed, 0.2, toon_a(PAL_EMBER, 0.5 * k));
    if ti == 2 {
        let sc = age.min(30) as f32 * (kn.spiral_speed / 60.0);
        if sc > len {
            ground_seg(c, hx - len * fx, hz2 - len * fz, hx - sc * fx, hz2 - sc * fz, 0.011, 0.6 * w, 0.8, 0.1, 21.0 + seed, 0.3, toon_a(PAL_EMBER, 0.5 * k));
        }
    }
    let s = away_from_eye(c.cam, [hx - len * fx, yc, hz2 - len * fz], 0.35);
    rib(c, s, [len * fx, 0.0, len * fz], 0.2 * rv, 0.8 * rv, [0.3, 0.25], -40.0 - f_abs(seed), 0.3, PAL_EMBER, ya_k(0.9 * k), dr, 0.05, 5);
    for st in 0..2 {
        for i in 0..10 {
            let u0 = 0.1 * i as f32;
            let u1 = u0 + 0.1;
            let ph = 3.1416 * st as f32;
            let (s0, s1) = (wave_half - 0.12 - u0 * len, wave_half - 0.12 - u1 * len);
            let (a0, a1) = (spin + ph + 2.6 * s0, spin + ph + 2.6 * s1);
            let (r0, r1) = (0.85 * w * (1.0 - 0.55 * u0), 0.85 * w * (1.0 - 0.55 * u1));
            let (v0, v1) = (rv * (1.0 - 0.45 * u0), rv * (1.0 - 0.45 * u1));
            let (c0, c1) = (r0 * f_cos(a0), r1 * f_cos(a1));
            if hash01(i as f32 + 11.0 * st as f32, 5.3) <= hf {
                ya_seg(
                    c,
                    [x + s0 * fx + c0 * px, yc + v0 * f_sin(a0), z + s0 * fz + c0 * pz],
                    [x + s1 * fx + c1 * px, yc + v1 * f_sin(a1), z + s1 * fz + c1 * pz],
                    0.12 * (1.0 - 0.7 * u0),
                    0.12 * (1.0 - 0.7 * u1),
                    ti,
                    k,
                    seed + 13.0 * st as f32 + i as f32,
                    dr + i as f32,
                    PAL_FIRE,
                );
            }
        }
    }
    for j in 0..6 {
        let f = j as f32;
        let an = 1.0472 * f + 0.5 * spin;
        let l = (0.32 + 0.18 * flow01(c.clock, f, 4.7)) * (0.5 + 0.5 * hf);
        let (ca, sa) = (f_cos(an), f_sin(an));
        if hash01(f, 6.1) <= hf {
            ya_tongue4(c, [x - 0.12 * fx, yc, z - 0.12 * fz], [l * (0.7 * ca - 0.3) * fx, l * sa, l * (0.7 * ca - 0.3) * fz], 0.13, ti, k, 50.0 + f + seed, dr + f);
        }
    }
    c.light(x, yc, z, 1.0, 0.45, 0.12, 3.0, 0.7 * k, 7);
}

/// port: yama-look.lisp %YA-WAVE-LINE — NS2a's wave base: 9 points along its crescent, the middle at (X Z), the ends bowed back 0.7 m,
/// HW either side across (SX SZ), shifted by (OX OZ).
fn wave_line(xs: &mut [f32; 9], zs: &mut [f32; 9], x: f32, z: f32, sx: f32, sz: f32, fx: f32, fz: f32, hw: f32, ox: f32, oz: f32) {
    for i in 0..9 {
        let u = 0.25 * i as f32 - 1.0;
        let b = 0.7 * u * u;
        xs[i] = x + ox + sx * u * hw + -(b * fx);
        zs[i] = z + oz + sz * u * hw + -(b * fz);
    }
}

/// port: yama-look.lisp YAMA-LANCE-LOOK — NS2a's stream (the :wave 1.2 m wide): batch 1's fire wave, an EMBER backing wall, the tier's
/// white wall, camera-facing tongues seen edge-on, a FIRE lens, an EMBER scorch, T光 along the base, scraps.
pub fn lance_look(c: &mut Ctx, kn: &Knobs, m: &Match, hz: &Hazard, rdt: f32) {
    let wave_half = kn.wave_half;
    let (yaw, age, life, size, x0, z0) = (hz.yaw, hz.age, hz.life, hz.size, hz.x, hz.z);
    let width = 2.0 * size;
    let ti = hz_tier(m, hz);
    let (up, cw) = (up(ti), core(ti));
    let (fx, fz) = (-f_sin(yaw), -f_cos(yaw));
    let (sx, sz) = (-fz, fx);
    let (x, z) = (x0 + wave_half * fx, z0 + wave_half * fz);
    let (dr, fp) = (drawing_no(c.clock, 12.0), flow_ph(c.clock));
    let a = sage(c.clock, age as f32 / 60.0, 2.0);
    let hold = f_max(0.0, life as f32 - 22.0);
    let e = c.cam.eye;
    let (vx, vz) = (x - e[0], z - e[2]);
    let vl = f_max(0.01, f_hypot(vx, vz));
    let (ox, oz, sd) = (0.35 * (vx / vl), 0.35 * (vz / vl), 0.0);
    let (es, k, _, ph) = crate::fx::stamps::envelope(a, 1.0, 3.0, hold, 18.0, 0.0);
    let hw = 0.5 * width * es;
    let al = f_clamp(sx * vx + sz * vz, -hw, hw);
    let hgt = 2.6 * up * es * (0.4 + 0.6 * near_cam(c.cam, x - sx * al, z - sz * al, 1.0, 3.5));
    if ph == 1 {
        fx_star(c, x, 1.2, z, 0.48, 0.69, 12, 6.2831855 * hash01(0.3, dr), 0.0, 0.0, 0.1, dr, PAL_HIT, 0.98, 0.45);
    }
    let (mut xs, mut zs) = ([0.0f32; 9], [0.0f32; 9]);
    wave_line(&mut xs, &mut zs, x, z, sx, sz, fx, fz, hw, ox, oz);
    fx_wall(c, &xs, &zs, 9, 1.2 * hgt, 6, 0.25, 20.0 + sd, PAL_EMBER, k);
    wave_line(&mut xs, &mut zs, x, z, sx, sz, fx, fz, hw, 0.0, 0.0);
    fx_wall(c, &xs, &zs, 9, hgt, 6, 0.2, 3.0 + sd, PAL_FIRE, k);
    if ti > 0 {
        wave_line(&mut xs, &mut zs, x, z, sx, sz, fx, fz, 0.85 * hw, -0.3 * ox, -0.3 * oz);
        fx_wall(c, &xs, &zs, 9, cw * hgt, 6, 0.2, 5.0 + sd, PAL_HIT, k);
        wave_line(&mut xs, &mut zs, x, z, sx, sz, fx, fz, hw, 0.0, 0.0);
    }
    let edge = f_abs((sx * vx + sz * vz) / vl);
    let tw = 0.5 * es * f_clamp((edge - 0.35) / 0.5, 0.0, 1.0);
    if tw > 0.0 {
        for j in 0..5usize {
            let i = 1 + (6 * j) / 4;
            let f = j as f32;
            let tsd = -60.0 - f - sd;
            let th = hgt * (0.55 + 0.35 * flow01(c.clock, f, 4.3));
            let tl = 0.3 * (flow01(c.clock, f, 6.7) - 0.5);
            rib(c, [xs[i], 0.02, zs[i]], [tl * fx, th, tl * fz], tw, 0.0, [1.0, 0.2], tsd, 0.25, PAL_FIRE, k, fp + f, 0.08, 6);
        }
    }
    fx_crescent(c, [xs[0], 1.2, zs[0]], [xs[8], 1.2, zs[8]], [x + 0.7 * fx, 1.2, z + 0.7 * fz], 0.16 * es, false, 0.05, 9.0, PAL_FIRE, k, 0.5);
    ground_seg(c, x, z, x - 1.4 * fx, z - 1.4 * fz, 0.03, 0.3 * hw, 1.0, 0.2, 40.0 + sd, 0.3, toon_a(PAL_EMBER, 0.9 * k));
    let col = [1.0, 0.7, 0.3, -0.4 * k];
    fx_ribbon(c, &Ribbon { p: [x, 0.05, z], a: [sx * hw, 0.0, sz * hw], w0: 0.02, w1: 0.02, c0: col, c1: col, ph: 0.0, sway: 0.0, bend: [0.0; 3] }, 1, Mode::Add);
    fx_ribbon(c, &Ribbon { p: [x, 0.05, z], a: [-sx * hw, 0.0, -sz * hw], w0: 0.02, w1: 0.02, c0: col, c1: col, ph: 0.0, sway: 0.0, bend: [0.0; 3] }, 1, Mode::Add);
    if k > 0.3 {
        let c = &mut c.em();
        let n = n_of(c, 14.0, rdt);
        for _ in 0..n {
            let u = c.rr(-0.9, 0.9);
            let b = 0.7 * u * u;
            let sp = c.rr(3.0, 6.0);
            let py = hgt * c.rr(0.5, 0.9);
            let vy = c.rr(0.5, 1.5);
            let l = c.rr(0.25, 0.4);
            let s = c.rr(0.08, 0.15);
            t_blob(c, x + sx * u * hw + -(b * fx), py, z + sz * u * hw + -(b * fz), sp * fx, vy, sp * fz, l, s, -1.0, 0.3, PAL_FIRE);
        }
    }
    c.light(x, 1.2, z, 1.0, 0.45, 0.12, 6.0, 2.5, 7);
}

/// port: yama-look.lisp YAMA-COLUMN-LOOK — NS1b's 'unknown fire' (the :ya-col): through the delay an EMBER ring pulsing and five ghost
/// lights circling in; on the eruption one FIRE column, EMBER behind, the tier's core, a crown of tongues.
pub fn column_look(c: &mut Ctx, kn: &Knobs, m: &Match, hz: &Hazard) {
    let (x, z, r, d, age, life) = (hz.x, hz.z, hz.size, hz.delay, hz.age, hz.life);
    let ti = hz_tier(m, hz);
    let (hf, cw, dr) = (hf(ti), core(ti), flow_ph(c.clock));
    let seed = x + 3.0 * z;
    let q = near_cam(c.cam, x, z, 2.0, 8.0);
    let ws = f_max(0.15, near_cam(c.cam, x, z, 0.0, 9.0));
    let k = if d > 0 { 0.98 } else { f_clamp(0.98 * ((life - age) as f32 / 18.0), 0.0, 0.98) };
    if d > 0 {
        let p = 1.0 - d as f32 / kn.col_delay;
        let pulse = 0.75 + 0.2 * f_cos(flow_ph_at(c.clock, 37.699112));
        tring(c, x, 0.0, z, r, 0.05, PAL_EMBER, pulse, seed + 1.0, 32);
        for i in 0..5 {
            let f = i as f32;
            let an = 1.2566 * f + 3.0 * p;
            let rr = r * (0.95 - 0.6 * p);
            let y = 0.3 + 0.5 * hash01(f, seed) + 0.06 * f_sin(dr + f);
            let (lx, lz) = (x + rr * f_cos(an), z + rr * f_sin(an));
            ya_tongue(c, [lx, y - 0.06, lz], [0.0, 0.22 * (0.7 + 0.3 * pulse), 0.0], 0.06, 0, 0.9 * pulse, 80.0 + f + seed, dr + f, 3, false, PAL_FIRE);
        }
    } else {
        let h = kn.fire_h * hf * (0.4 + 0.6 * q);
        let sd = -3.0 - f_abs(seed);
        tring(c, x, 0.0, z, r, 0.06, PAL_EMBER, k, seed + 1.0, 32);
        if ti == 2 {
            tring(c, x, 0.0, z, 0.5 * r, 0.5 * r, PAL_EMBER, 0.45 * k, seed + 2.0, 32);
        }
        let b = away_from_eye(c.cam, [x, 0.0, z], 0.15);
        rib(c, b, [0.0, 1.08 * h, 0.0], 1.08 * r * ws, 0.3 * r * ws, [0.3, 0.15], sd - 20.0, 0.25, PAL_EMBER, ya_k(k), dr, 0.05, 6);
        rib(c, [x, 0.0, z], [0.0, h, 0.0], r * ws, 0.22 * r * ws, [0.3, 0.15], sd, 0.25, PAL_FIRE, ya_k(k), dr, 0.04, 6);
        if ti > 0 {
            let cp = away_from_eye(c.cam, [x, 0.0, z], -0.1);
            rib(c, cp, [0.0, 0.85 * h, 0.0], cw * 0.6 * r * ws, cw * 0.15 * r * ws, [0.3, 0.15], sd - 40.0, 0.2, PAL_HIT, ya_k(k), dr, 0.04, 5);
        }
        for j in 0..6 {
            let f = j as f32;
            let an = 1.0472 * f + 0.5 * flow01(c.clock, f, 5.1);
            let hc = 0.35 * h * (0.6 + 0.4 * flow01(c.clock, f, 2.3));
            if hash01(f, 8.3) <= hf {
                ya_tongue(c, [x + 0.2 * r * ws * f_cos(an), 0.85 * h, z + 0.2 * r * ws * f_sin(an)], [0.5 * hc * f_cos(an), hc, 0.5 * hc * f_sin(an)], 0.14 * ws, ti, k, 90.0 + f + seed, dr + f, 4, false, PAL_FIRE);
            }
        }
        c.light(x, 1.2, z, 1.0, 0.45, 0.12, 3.5, 0.7 * k, 7);
    }
}

/// port: yama-look.lisp YAMA-TORNADO-LOOK — NS1c's tornado (the :wave 3.5 m wide): four stacked tilted bands turning, FIRE on the
/// camera's side, INK on the far one, an EMBER stripe climbing round them, the box on the floor; 爆炎's (:track) leans toward the
/// victim's side. POS the drawn place of a fighter.
pub fn tornado_look(c: &mut Ctx, kn: &Knobs, m: &Match, hz: &Hazard, pos: &dyn Fn(Entity) -> [f32; 3]) {
    let wave_half = kn.wave_half;
    let (x, z, w, yaw, age, life) = (hz.x, hz.z, hz.size, hz.yaw, hz.age, hz.life);
    let ti = hz_tier(m, hz);
    let hf = hf(ti);
    let e = c.cam.eye;
    let (fx, fz) = (-f_sin(yaw), -f_cos(yaw));
    let (px, pz) = (-fz, fx);
    let (dr, seed) = (flow_ph(c.clock), 9.0 * yaw);
    let (ex, ez) = (e[0] - x, e[2] - z);
    let el = f_max(0.01, f_hypot(ex, ez));
    let q = near_cam(c.cam, x, z, 1.5, 6.0);
    let hs = hf * (0.45 + 0.55 * q);
    let k = f_clamp(0.98 * ((life - age) as f32 / 6.0), 0.0, 0.98);
    let track = matches!(hz.data, HzData::Ya(d) if d.track().is_some());
    let mut lean = 0.0;
    if let Some(tg) = track.then(|| duel_sim::hazards::hazard_target(m, hz)).flatten() {
        let tq = pos(tg);
        let (bx, bz) = (tq[0] - x, tq[2] - z);
        let bl = f_max(0.01, f_hypot(bx, bz));
        lean = (bx * px + bz * pz) / bl;
    }
    ground_seg(c, x - wave_half * fx, z - wave_half * fz, x + wave_half * fx, z + wave_half * fz, 0.013, w, 1.0, 0.5, 24.0 + seed, 0.2, toon_a(PAL_EMBER, 0.55 * k));
    if ti == 2 {
        let sc = age.min(30) as f32 * (kn.tornado_speed / 60.0);
        if sc > wave_half {
            ground_seg(c, x - wave_half * fx, z - wave_half * fz, x - sc * fx, z - sc * fz, 0.011, 0.7 * w, 0.8, 0.1, 25.0 + seed, 0.3, toon_a(PAL_EMBER, 0.5 * k));
        }
    }
    for b in 0..4 {
        let bf = b as f32;
        let ra = w * (1.0 - 0.22 * bf);
        let rl = if b == 0 { wave_half } else { f_min(ra, 0.5 + 0.2 * bf) };
        let yb = hs * (0.18 + 0.85 * bf);
        let tk = 0.17 * hs;
        let spin = flow_ph_at(c.clock, 6.6) + 0.9 * bf;
        let tilt = 0.18 * hs;
        let lb = lean * (bf / 3.0);
        let (x, z) = (x + lb * px, z + lb * pz);
        for i in 0..12 {
            let a0 = spin + 0.5236 * i as f32;
            let a1 = a0 + 0.5236;
            let (ca0, sa0, ca1, sa1) = (f_cos(a0), f_sin(a0), f_cos(a1), f_sin(a1));
            let (ox0, oz0) = (ra * ca0 * px + rl * sa0 * fx, ra * ca0 * pz + rl * sa0 * fz);
            let (ox1, oz1) = (ra * ca1 * px + rl * sa1 * fx, ra * ca1 * pz + rl * sa1 * fz);
            let far = (ex * (ox0 + ox1) + ez * (oz0 + oz1)) / el < 0.0;
            if hash01(i as f32 + 17.0 * bf, 2.9) <= hf {
                let (p0, p1) = ([x + ox0, yb + tilt * sa0, z + oz0], [x + ox1, yb + tilt * sa1, z + oz1]);
                let (sd, ph) = (seed + 12.0 * bf + i as f32, dr + i as f32);
                if far {
                    ya_seg(c, p0, p1, tk, tk, 0, k, sd, ph, PAL_INK);
                } else {
                    ya_seg(c, p0, p1, tk, tk, ti, k, sd, ph, PAL_FIRE);
                }
            }
        }
        if b < 3 {
            let a = spin + 0.8;
            let ra2 = w * (0.78 - 0.22 * bf);
            let (x0, z0) = (x + ra * f_cos(a) * px, z + ra * f_cos(a) * pz);
            let (x1, z1) = (x + ra2 * f_cos(a + 0.9) * px, z + ra2 * f_cos(a + 0.9) * pz);
            ya_seg(c, [x0, yb, z0], [x1, yb + 0.85 * hs, z1], 0.4 * tk, 0.3 * tk, 0, 0.9 * k, seed + 70.0 + bf, dr, PAL_EMBER);
        }
    }
    c.light(x, 1.5, z, 1.0, 0.45, 0.12, 4.0, 0.8 * k, 7);
}

/// port: yama-look.lisp %YA-PILLAR — one pillar of fire at ground (X Z): a FIRE column HEIGHT m over an EMBER backing, an EMBER stripe,
/// a crown of tongues, an EMBER scorch ring, scraps (by DT); AGE / LIFE seconds, W0 the base half-width, TIER's white core.
pub fn pillar(c: &mut Ctx, x: f32, z: f32, age: f32, life: f32, hgt: f32, w0: f32, ti: i64, dt: f32) {
    let a1 = sage(c.clock, age, 1.0);
    let rise = f_clamp((duel_sim::cl::floor_f32(24.0 * a1) + 1) as f32 / 3.0, 0.0, 1.0);
    let dr = flow_ph(c.clock);
    let k = 0.98 * f_clamp((life - age) / 0.25, 0.0, 1.0);
    let q = near_cam(c.cam, x, z, 2.0, 8.0);
    let ws = (w0 / 0.32) * f_max(0.1, near_cam(c.cam, x, z, 0.0, 9.0));
    let h = hgt * rise * (0.4 + 0.6 * q) * (0.9 + 0.1 * flow01(c.clock, 0.0, 0.37 * x));
    let sd = f_abs(3.1 * z) + f_abs(1.3 * x);
    if k > 0.02 {
        tring(c, x, 0.0, z, w0 - 0.08, 0.08, PAL_EMBER, 0.9 * k, sd, 16);
        let b = away_from_eye(c.cam, [x, 0.0, z], 0.12);
        rib(c, b, [0.0, 1.08 * h, 0.0], 0.4 * ws, 0.26 * ws, [1.0, 0.35], -20.0 - sd, 0.3, PAL_EMBER, k, dr, 0.05, 7);
        rib(c, [x, 0.0, z], [0.0, h, 0.0], 0.32 * ws, 0.2 * ws, [1.0, 0.35], -3.0 - sd, 0.25, PAL_FIRE, k, dr, 0.04, 7);
        let s = away_from_eye(c.cam, [x, 0.1, z], -0.1);
        rib(c, s, [0.0, 0.95 * h, 0.0], 0.07 * ws, 0.045 * ws, [1.0, 0.4], -9.0 - sd, 0.1, PAL_EMBER, k, 2.0 * dr, 0.25, 8);
        if ti > 0 {
            let cw = if ti == 1 { 0.3 } else { 0.6 };
            let cp = away_from_eye(c.cam, [x, 0.0, z], -0.14);
            rib(c, cp, [0.0, 0.7 * h, 0.0], cw * 0.32 * ws, cw * 0.15 * ws, [1.0, 0.35], -30.0 - sd, 0.2, PAL_HIT, k, dr, 0.04, 5);
        }
        if rise >= 1.0 && q > 0.5 {
            for j in 0..6 {
                let f = j as f32;
                let an = 1.0472 * f + 0.5 * flow01(c.clock, f, 5.1);
                let hc = 0.18 * hgt * (0.7 + 0.5 * flow01(c.clock, f, 2.3));
                tongue(c, [x + 0.16 * f_cos(an), 0.94 * h, z + 0.16 * f_sin(an)], [0.6 * hc * f_cos(an), hc, 0.6 * hc * f_sin(an)], 0.11, PAL_FIRE, k, 60.0 + f + sd, dr + f, 0.03, 4, 0.3);
            }
        }
        let c = &mut c.em();
        let n = n_of(c, 10.0 * rise * q, dt);
        for _ in 0..n {
            let px = x + c.rr(-0.3, 0.3);
            let py = h * c.rr(0.85, 1.0);
            let pz = z + c.rr(-0.3, 0.3);
            let (vx, vy, vz) = (c.rr(-0.8, 0.8), c.rr(1.5, 3.0), c.rr(-0.8, 0.8));
            let l = c.rr(0.3, 0.5);
            let s = c.rr(0.08, 0.15);
            t_blob(c, px, py, pz, vx, vy, vz, l, s, -1.0, 0.3, PAL_FIRE);
        }
    }
}

/// port: yama-look.lisp YAMA-RING-LOOK — 城郭炎上's burning ring (:ya-ring): an EMBER ring on the band and six pillars on the circle by
/// its charge (hits left: 2 full, 1 lower, 0 only the embers); its last 15 f gutter.
pub fn ring_look(c: &mut Ctx, kn: &Knobs, m: &Match, hz: &Hazard, rdt: f32) {
    let (x, z, r, age, life, hl) = (hz.x, hz.z, hz.size, hz.age, hz.life, hz.hits_left);
    let ti = hz_tier(m, hz);
    let up = up(ti);
    let seed = x + 5.0 * z;
    let g = f_clamp((life - age) as f32 / 15.0, 0.0, 1.0);
    let k = 0.98 * f_min(1.0, 2.0 * g);
    let (as_, ls) = (age as f32 / 60.0, life as f32 / 60.0);
    let ch = match hl {
        0 => 0.0,
        1 => 0.7,
        _ => 1.0,
    };
    let h = 1.4 * up * ch;
    let w0 = kn.ring_band * if hl == 1 { 0.8 } else { 1.0 };
    tring(c, x, 0.0, z, r, kn.ring_band, PAL_EMBER, (if hl == 0 { 0.6 } else { 0.75 }) * k, seed + 1.0, 32);
    if ch > 0.0 {
        for i in 0..6 {
            let an = 1.0472 * i as f32;
            pillar(c, x + r * f_cos(an), z + r * f_sin(an), as_, ls, h, w0, ti, rdt);
        }
    }
    c.light(x, 0.8, z, 1.0, 0.45, 0.12, 3.5, 0.8 * k * ch, 6);
}

/// port: yama-look.lisp YAMA-DOME-LOOK — the dome (:ya-dome): ages 0-2 three tiers of tongues leaning in, boiling; from age 3 the
/// detonation (batch 1's :boom and :ring), scraps over ages 3-5, a light fading.
pub fn dome_look(c: &mut Ctx, m: &Match, hz: &Hazard, rdt: f32) {
    let (x, z, r, age, life) = (hz.x, hz.z, hz.size, hz.age, hz.life);
    let ti = hz_tier(m, hz);
    let (up, cw) = (up(ti), core(ti));
    let big_h = 1.15 * r * up;
    let (drawing, fp, sd) = (drawing_no(c.clock, 12.0), flow_ph(c.clock), 0.0);
    let seed = 3.0 * x + z;
    let kl = f_clamp(0.98 * ((life - age) as f32 / 14.0), 0.0, 0.98);
    if ti == 2 {
        tring(c, x, 0.0, z, 0.5 * r, 0.5 * r, PAL_EMBER, 0.45 * kl, seed + 2.0, 32);
    }
    if age < 3 {
        let ua = 0.8 + sage(c.clock, age as f32 / 60.0, 1.0);
        let seethe = f_clamp((ua - 0.7) / 0.15, 0.0, 1.0);
        tring(c, x, 0.0, z, r - 0.07, 0.07, PAL_EMBER, 0.9, sd, 32);
        for tier in 0..3 {
            let tf = tier as f32;
            let n = 12 - 3 * tier;
            let nf = n as f32;
            let rad = r * (1.0 - 0.27 * tf);
            let y0 = big_h * 0.3 * tf;
            let lean = 0.45 + 0.25 * tf;
            let spin = 0.7 * tf;
            let w = 0.3 * ((6.2832 * rad) / nf);
            for i in 0..n {
                let f = i as f32;
                let an = spin + (6.2832 * f) / nf;
                let (ca, sa) = (f_cos(an), f_sin(an));
                let (bx, bz) = (x + rad * ca, z + rad * sa);
                let hh = big_h * (0.95 - 0.25 * tf) * 0.7 * ((0.8 - 0.15 * seethe) + (0.4 + 0.5 * seethe) * flow01(c.clock, f, 3.7 + tf));
                let (ax, az) = (-lean * rad * ca, -lean * rad * sa);
                let tsd = 13.0 * tf + f + sd;
                if tier == 0 {
                    let kp = away_from_eye(c.cam, [bx, y0, bz], 0.1);
                    tongue(c, kp, [1.1 * ax, 1.15 * hh, 1.1 * az], 1.2 * w, PAL_EMBER, 0.95, 100.0 + tsd, fp + f, 0.05, 6, 0.3);
                }
                tongue(c, [bx, y0, bz], [ax, hh, az], w, PAL_FIRE, 0.95, tsd, fp + f, 0.05, 6, 0.3);
                if ti > 0 {
                    let cp = away_from_eye(c.cam, [bx, y0, bz], -0.05);
                    tongue(c, cp, [0.5 * ax, 0.5 * hh, 0.5 * az], cw * w, PAL_HIT, 0.95, 200.0 + tsd, fp + f, 0.05, 6, 0.3);
                }
            }
        }
        {
            let c = &mut c.em();
            let n = n_of(c, 40.0, rdt);
            for _ in 0..n {
                let an = c.rr(0.0, 6.2832);
                let rr = r * c.rr(0.3, 1.0);
                let py = big_h * c.rr(0.3, 0.9);
                let (vx, vy, vz) = (c.rr(-0.4, 0.4), c.rr(1.2, 2.4), c.rr(-0.4, 0.4));
                let l = c.rr(0.3, 0.45);
                let s = c.rr(0.1, 0.18);
                t_blob(c, x + rr * f_cos(an), py, z + rr * f_sin(an), vx, vy, vz, l, s, -1.0, 0.3, PAL_FIRE);
            }
        }
        c.light(x, 1.5, z, 1.0, 0.35, 0.08, 10.0, 1.8, 8);
    } else {
        let b = (age - 3) as f32 / 60.0;
        let (a, ar) = (sage(c.clock, b, 2.0), sage(c.clock, b, 2.0));
        let (sc, rs) = (r, 1.2 * r);
        let v = f_clamp(b / 0.15, 0.0, 1.0);
        let (es, k, _, ph) = crate::fx::stamps::envelope(a, 1.0, 3.0, 6.0, 24.0, 0.0);
        boom(c, [x, 1.3, z], sc, up, es, k, ph, seed, drawing);
        let (_, k, _, ph) = crate::fx::stamps::envelope(ar, 0.0, 2.0, 3.0, 14.0, 0.0);
        if ph < 5 {
            tring(c, x, 0.0, z, rs * (0.4 + 7.0 * ar), rs * 0.12, PAL_FIRE, k, seed, 32);
            tring(c, x, 0.0, z, rs * (0.3 + 4.5 * ar), 0.04, PAL_FIRE, k, seed + 1.0, 32);
        }
        if age < 6 {
            let c = &mut c.em();
            let n = n_of(c, 520.0, rdt);
            for _ in 0..n {
                let an = c.rr(0.0, 6.2832);
                let sp = c.rr(3.0, 7.0);
                let py = c.rr(0.6, 2.0);
                let vy = c.rr(1.0, 4.0);
                let l = c.rr(0.4, 0.7);
                let s = c.rr(0.25, 0.45);
                t_blob(c, x, py, z, sp * f_cos(an), vy, sp * f_sin(an), l, s, -1.0, 0.3, PAL_FIRE);
            }
            let n = n_of(c, 200.0, rdt);
            for _ in 0..n {
                let an = c.rr(0.0, 6.2832);
                let sp = c.rr(1.0, 2.5);
                let py = c.rr(0.5, 2.0);
                let vy = c.rr(0.8, 1.8);
                let l = c.rr(0.9, 1.4);
                let s = c.rr(0.4, 0.7);
                t_blob(c, x + r * 0.5 * f_cos(an), py, z + r * 0.5 * f_sin(an), sp * f_cos(an), vy, sp * f_sin(an), l, s, -0.3, 0.3, PAL_BLACK_SMOKE);
            }
            let n = n_of(c, 320.0, rdt);
            for _ in 0..n {
                let an = c.rr(0.0, 6.2832);
                let sp = c.rr(5.0, 10.0);
                let vy = c.rr(1.0, 5.0);
                let l = c.rr(0.5, 0.8);
                let s = c.rr(0.12, 0.22);
                crate::cine::ken::t_shard(c, x, 1.3, z, sp * f_cos(an), vy, sp * f_sin(an), l, s, 6.0, PAL_EMBER);
            }
        }
        if v < 1.0 {
            c.light(x, 1.5, z, 1.0, 0.5, 0.2, 16.0, 3.5 * (1.0 - v), 9);
        }
    }
}

// ---------------------------------------------------------------- debug 87481

/// port: engine/lisp/fx.lisp DRAW-CIRCLE — a horizontal circle of radius R at (X Y Z) in (R G B) as SEGMENTS FX-LINEs (its angles and
/// points doubles, `pi` being one).
fn draw_circle(c: &mut Ctx, x: f32, y: f32, z: f32, r: f32, rgb: [f32; 3], segments: usize, width: f32, alpha: f32) {
    let step = (2.0 * std::f64::consts::PI) / segments as f64;
    for i in 0..segments {
        let (a0, a1) = (i as f64 * step, (i + 1) as f64 * step);
        let p = |a: f64| [(x as f64 + r as f64 * libm::sin(a)) as f32, y, (z as f64 + r as f64 * libm::cos(a)) as f32];
        fx_line(c, p(a0), p(a1), width, rgb[0], rgb[1], rgb[2], alpha, Mode::Add, width, alpha);
    }
}

/// port: yama.lisp YAMA-FOOTPRINTS — debug 87481: E's fire hazards' sim footprints on the floor in cyan (a :wave's box, a disc of its
/// size, the ring's band).
pub fn footprints(c: &mut Ctx, kn: &Knobs, m: &Match, e: Entity) {
    const CYAN: [f32; 3] = [0.2, 1.0, 1.0];
    for s in 0..m.ents.top {
        let Some(h) = m.ents.at(s) else { continue };
        let Some(hz) = m.hazard.get(h) else { continue };
        if hz.owner != e || hz.hw.is_none() {
            continue;
        }
        let (x, z, s, yaw) = (hz.x, hz.z, hz.size, hz.yaw);
        match hz.kind {
            Some(HazardKind::Wave) => {
                let (l, fx, fz) = (kn.wave_half, duel_sim::math::fwd_x(yaw), duel_sim::math::fwd_z(yaw));
                let (px, pz) = (-fz, fx);
                let cs = [
                    (l * fx + s * px, l * fz + s * pz),
                    (l * fx - s * px, l * fz - s * pz),
                    (-(l * fx) - s * px, -(l * fz) - s * pz),
                    (-(l * fx) + s * px, -(l * fz) + s * pz),
                ];
                for i in 0..4 {
                    let (a, b) = (cs[i], cs[(i + 1) % 4]);
                    fx_line(c, [x + a.0, 0.04, z + a.1], [x + b.0, 0.04, z + b.1], 0.02, CYAN[0], CYAN[1], CYAN[2], 1.0, Mode::Add, 0.02, 1.0);
                }
            }
            Some(HazardKind::YaRing) => {
                draw_circle(c, x, 0.04, z, s - kn.ring_band, CYAN, 48, 0.02, 1.0);
                draw_circle(c, x, 0.04, z, s + kn.ring_band, CYAN, 48, 0.02, 1.0);
            }
            _ => draw_circle(c, x, 0.04, z, s, CYAN, 48, 0.02, 1.0),
        }
    }
}
