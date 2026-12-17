//! port: hisagi-draw.lisp's left sickle and the Shikai's looks: %HS-POINT, %HS-PLACE!, %HS-HAWSER, %HS-DRAW, %HS-HODEN-BURST, %HS-ZAN,
//! %HS-KIN, %HS-TSUMUJI-CUTS (the Bankai's forms draw the sickles and the bolt through %HS-DRAW too).
use super::chain::{chain2, coil, sparks, vfx_hs_chain, wound, Pen};
use super::{jp, HsLook, Knobs, Wpn};
use crate::fx::shapes::{drawing_no, f_clamp, fx_crescent, fx_disc, fx_shard, fx_star, hash01, tring, INK, INK_CORE, PAL_GOLD, PAL_HIT, PAL_JADE};

/// STYLE_INKWASH: Hisagi's spots inside ink (fx-toon-pal.wgsl IPAL 13 / 14): jade or gold with an ink rim and a paper core.
pub(crate) const INK_JADE: f32 = INK + PAL_JADE;
const INK_GOLD: f32 = INK + PAL_GOLD;
use crate::fx::stamps::envelope;
use crate::fx::{f_hypot3, Ctx};
use crate::rig::{Mat4, NJ};
use duel_sim::math::{f_cos, f_hypot, f_max, f_min, f_sin};

/// port: %HS-POINT — one of the left sickle's points by CODE (0 the left fist, 1 the thrown grip, 2 the anchor, 3 the windmill's
/// circle, 5 `*hs-pt*`, 6-8 over the victim, 9 the saw's wheel, 10 K1's sweep end, 11 HS-CORE-SEG's far end, 12 TSUMUJI's orbit, else
/// the sim hand). FA his facing / the flight's reach, POS his feet, ANCHOR the anchor (x z), V the victim's feet.
#[allow(clippy::too_many_arguments)]
pub fn point(c: &Ctx, s: &HsLook, kn: &Knobs, code: i32, jm: &[Mat4; NJ], pos: [f32; 3], fa: &[f32; 4], anchor: [f32; 2], v: [f32; 3]) -> [f32; 3] {
    let yaw = fa[0];
    let (fx, fz) = (-f_sin(yaw), -f_cos(yaw));
    match code {
        0 => jp(jm, kn.ji.weapon_l, 0.0, 0.0, 0.0),
        1 => {
            let d = fa[1] - 0.75;
            [pos[0] + d * fx, 1.1, pos[2] + d * fz]
        }
        2 => {
            let (ax, az) = (anchor[0], anchor[1]);
            let (hx, hz, hr) = (v[0] - ax, v[2] - az, kn.hook_r);
            if hx * hx + hz * hz < hr * hr { [v[0], v[1] + 1.1, v[2]] } else { [ax, 0.06, az] }
        }
        3 => {
            let a = 12.0 * c.clock;
            [pos[0] + 1.9 * f_sin(a), 1.7, pos[2] + 1.9 * f_cos(a)]
        }
        5 => s.pt,
        6..=8 => {
            let h = match code {
                6 => kn.anchor_up,
                7 => 3.0,
                _ => 3.8,
            };
            [v[0], v[1] + h, v[2]]
        }
        9 => {
            let g = s.fr - 8.0;
            let th = 1.5707964 - 0.1 * g * g;
            let o = jp(jm, kn.ji.weapon_l, 0.0, 0.0, 0.0);
            [o[0] + 0.8 * f_cos(th) * fx, o[1] + 0.8 * f_sin(th), o[2] + 0.8 * f_cos(th) * fz]
        }
        10 => {
            let (r, a) = (6.0 * s.ks[0], yaw - 0.6981317);
            [pos[0] - r * f_sin(a), 1.0, pos[2] - r * f_cos(a)]
        }
        11 | 12 => {
            let (dx, dz) = (v[0] - pos[0], v[2] - pos[2]);
            let d = f_hypot(dx, dz);
            let cc = kn.core_chain;
            let k = if d > cc { cc / d } else { 1.0 };
            let mut o = [pos[0] + k * dx, v[1] + kn.anchor_up, pos[2] + k * dz];
            if code == 12 {
                let r = kn.tsumuji_orbit;
                let b = 4.4434609 + 0.3926991 * (s.fr - 14.0);
                let a = yaw + b;
                o[0] -= r * f_sin(a);
                o[1] += 0.404 * r * f_cos(b);
                o[2] -= r * f_cos(a);
            }
            o
        }
        _ => [pos[0] + kn.hand_ahead * fx, pos[1] + kn.hand_up, pos[2] + kn.hand_ahead * fz],
    }
}

/// port: %HS-PLACE! — the flying sickle's world matrix: its grip at V turned to his facing FA[0]; SPIN 0 pitched forward, 1 tumbling,
/// 2 the Shikai's flat disc, 3 the upright saw, 4 point down, 5 TSUMUJI's tipped flat disc.
pub fn place(c: &Ctx, v: [f32; 3], fa: &[f32; 4], spin: i32) -> Mat4 {
    if spin == 5 {
        let (fx, fz) = (-f_sin(fa[0]), -f_cos(fa[0]));
        let a = -40.0 * c.clock;
        let (cs, s) = (f_cos(a), f_sin(a));
        let (ct, st) = (0.9271839f32, 0.3746066f32);
        let mut m = [
            fx * st,
            -ct,
            fz * st,
            0.0,
            cs * fz + s * ct * fx,
            s * st,
            cs * -fx + s * ct * fz,
            0.0,
            cs * ct * fx - s * fz,
            cs * st,
            cs * ct * fz - s * -fx,
            0.0,
            0.0,
            0.0,
            0.0,
            1.0,
        ];
        for i in 0..3 {
            m[12 + i] = v[i] - 0.5 * m[4 + i];
        }
        return m;
    }
    if spin >= 3 {
        let (fx, fz) = (-f_sin(fa[0]), -f_cos(fa[0]));
        let a = -30.0 * c.clock;
        let saw = spin == 3;
        let cs = if saw { f_cos(a) } else { 0.0 };
        let s = if saw { f_sin(a) } else { -1.0 };
        let kr = if saw { 0.5f32 } else { 0.0 };
        let ku = if saw { 0.8660254f32 } else { 1.0 };
        let (ux, uz) = (kr * fz, -kr * fx);
        let mut m = [-ku * fz, kr, ku * fx, 0.0, cs * fx + s * ux, s * ku, cs * fz + s * uz, 0.0, cs * ux - s * fx, cs * ku, cs * uz - s * fz, 0.0, 0.0, 0.0, 0.0, 1.0];
        let k = if saw { 0.5 } else { 0.75 };
        for i in 0..3 {
            m[12 + i] = v[i] - k * m[4 + i];
        }
        return m;
    }
    if spin == 2 {
        let a = fa[0] + 25.0 * c.clock;
        let (yx, yz) = (-f_sin(a), -f_cos(a));
        let (fx, fz) = (-f_sin(fa[0]), -f_cos(fa[0]));
        let (cx, cz) = (v[0] + 0.15 * fx, v[2] + 0.15 * fz);
        [0.0, -1.0, 0.0, 0.0, yx, 0.0, yz, 0.0, -yz, 0.0, yx, 0.0, cx - 0.5 * yx, v[1], cz - 0.5 * yz, 1.0]
    } else {
        let yaw = fa[0];
        let pitch = if spin == 0 { -1.5708 } else { 9.0 * c.clock };
        let (cy, sy, cp, sp) = (f_cos(yaw), f_sin(yaw), f_cos(pitch), f_sin(pitch));
        [cy, 0.0, -sy, 0.0, sy * sp, cp, cy * sp, 0.0, sy * cp, -sp, cy * cp, 0.0, v[0], v[1], v[2], 1.0]
    }
}

/// port: %HS-HAWSER — pointer 2's stance: the chain from W (the right rod's butt) up to the left fist, over his left shoulder and down
/// his back to the left sickle hanging there point down (FA[0] turned 45 degrees for it and back: the Lisp's float round trip).
fn hawser(c: &mut Ctx, pen: Pen, kn: &Knobs, wp: &Wpn, jm: &[Mat4; NJ], fa: &mut [f32; 4], w: [f32; 3]) {
    let yaw = fa[0];
    let (fx, fz) = (-f_sin(yaw), -f_cos(yaw));
    let q = jp(jm, kn.ji.weapon_l, 0.0, 0.0, 0.0);
    vfx_hs_chain(c, pen, w, q, 0.08, 0.9);
    let mut v = jp(jm, kn.ji.shoulder_l, 0.0, 0.0, 0.0);
    v[1] += 0.1;
    vfx_hs_chain(c, pen, q, v, 0.02, 0.9);
    let mut h = [v[0] - 0.24 * fx - -0.2 * fz, v[1] - 0.3, v[2] - 0.24 * fz - 0.2 * fx];
    vfx_hs_chain(c, pen, v, h, 0.02, 0.9);
    h[1] -= 0.97;
    fa[0] += 0.785;
    let m = place(c, h, fa, 4);
    fa[0] -= 0.785;
    wp.draw(c, "kazeshini", &m);
}

/// port: %HS-DRAW — the left sickle and the chain: in the left fist (A = B = 0: the chain slack between the fists), else at the point
/// between codes A and B at N / D (%HS-POINT), the chain to it from the right fist; the pulls (B 4) along the sim's segment;
/// LIGHTNING: TSUZURI RAIDEN's bolt; LO the looks' bits (1 2 4 8 16 32 64 128, a path's spin << 8, 2048 4096 8192 16384 32768).
#[allow(clippy::too_many_arguments)]
pub fn hs_draw(c: &mut Ctx, s: &mut HsLook, kn: &Knobs, wp: &Wpn, jm: &[Mat4; NJ], pos: [f32; 3], anchor: [f32; 2], vpos: [f32; 3], a: i32, b: i32, n: i64, d: i64,
               lightning: bool, lo: i32) {
    let pen = s.pen();
    let l = s.lo;
    let mut w = jp(jm, kn.ji.weapon_r, 0.0, 0.0, 0.22);
    if lo & 1 != 0 {
        let q = [l[1], l[2], l[3]];
        vfx_hs_chain(c, pen, w, q, 0.06, 0.9);
        w = q;
    }
    if a == 0 && b == 0 {
        if lo & 2048 != 0 {
            hawser(c, pen, kn, wp, jm, &mut s.a, w);
        } else {
            let v;
            if lo & 2 != 0 {
                wp.draw(c, "kazeshini", &s.ml);
                v = [l[9], l[10], l[11]];
                let q = [l[12], l[13], l[14]];
                if l[15] > 5.5 {
                    chain2(c, pen, v, q);
                } else {
                    vfx_hs_chain(c, pen, v, q, 0.06, 0.9);
                }
            } else {
                let m = crate::draw::camera::m4_mul(&jm[kn.ji.weapon_l], wp.weapon_m);
                wp.draw(c, "kazeshini", &m);
                v = jp(jm, kn.ji.weapon_l, 0.0, 0.0, 0.22);
            }
            if lo & 8 != 0 {
                let q = [vpos[0], vpos[1] + 1.45, vpos[2]];
                vfx_hs_chain(c, pen, w, q, 0.02, 0.9);
                vfx_hs_chain(c, pen, q, v, 0.02, 0.9);
            } else if lo & 3 != 0 {
                vfx_hs_chain(c, pen, w, v, -0.5, 0.9);
            } else if lo & 4096 != 0 {
                vfx_hs_chain(c, pen, w, v, 0.03, 0.9);
                sparks(c, w, v, 4);
            } else if lo & 8192 != 0 {
                vfx_hs_chain(c, pen, w, v, 0.05, 0.9);
            } else {
                vfx_hs_chain(c, pen, w, v, -1.2, 0.9);
            }
            if lo & 8192 != 0 {
                wound(c, pen.ink, kn, jm);
            }
        }
    } else {
        let u = f_clamp(n as f32 / d.max(1) as f32, 0.0, 1.0);
        let ov = (lo >> 8) & 7;
        let spin = if ov > 0 {
            ov
        } else if lo & 64 != 0 && a != 2 && b != 2 && b != 4 {
            2
        } else if a == b {
            0
        } else {
            1
        };
        let fa = s.a;
        let mut v = point(c, s, kn, a, jm, pos, &fa, anchor, vpos);
        let q = point(c, s, kn, b, jm, pos, &fa, anchor, vpos);
        for i in 0..3 {
            v[i] += u * (q[i] - v[i]);
        }
        s.foe_d = if ov > 0 { f_hypot(v[0] - vpos[0], v[2] - vpos[2]) } else { -1.0 };
        if lo & 128 != 0 {
            let k = 1.1 * f_sin(3.1415927 * u);
            let yaw = fa[0];
            v[0] -= k * f_cos(yaw);
            v[2] += k * f_sin(yaw);
        }
        let m = place(c, v, &fa, spin);
        wp.draw(c, "kazeshini", &m);
        if spin == 3 || spin == 5 {
            let dr = drawing_no(c.clock, 12.0);
            for j in 0..3 {
                let h = 2.0943951 * j as f32;
                let (tq, mq) = (h + 1.5707964, h + 0.7853982);
                let (ch, sh, ct, st) = (0.55 * f_cos(h), 0.55 * f_sin(h), 0.55 * f_cos(tq), 0.55 * f_sin(tq));
                let (cm, sm) = (0.7778 * f_cos(mq), 0.7778 * f_sin(mq));
                let at = |p: f32, q: f32| [v[0] + p * m[4] + q * m[8], v[1] + p * m[5] + q * m[9], v[2] + p * m[6] + q * m[10]];
                fx_crescent(c, at(ct, st), at(ch, sh), at(cm, sm), 0.06, true, 0.03, 900.0 + dr + j as f32, INK_CORE, 0.85, 0.2);
            }
        }
        if spin >= 2 {
            for i in 0..3 {
                v[i] = m[12 + i] + -0.22 * m[4 + i];
            }
        } else {
            for i in 0..3 {
                v[i] -= 0.22 * m[4 + i];
            }
        }
        if lo & 4 != 0 {
            let q = jp(jm, kn.ji.weapon_l, 0.0, 0.0, 0.0);
            vfx_hs_chain(c, pen, w, q, -0.4, 0.9);
            if ov > 0 {
                chain2(c, pen, q, v);
            } else if lo & 32768 != 0 {
                vfx_hs_chain(c, pen, q, v, 0.03, 0.9);
            } else if a == b {
                vfx_hs_chain(c, pen, q, v, 0.12, 0.9);
            } else {
                vfx_hs_chain(c, pen, q, v, 0.04, 0.9);
            }
            if lo & 16384 != 0 {
                sparks(c, v, q, 10);
            }
        } else if a == b {
            vfx_hs_chain(c, pen, w, v, 0.12, 0.9);
        } else {
            vfx_hs_chain(c, pen, w, v, 0.04, 0.9);
        }
        if b == 4 {
            let v = [anchor[0], kn.anchor_up, anchor[1]];
            let q = point(c, s, kn, 4, jm, pos, &fa, anchor, vpos);
            vfx_hs_chain(c, pen, v, q, 0.0, 0.7);
            if lo & 16 != 0 {
                let v = jp(jm, kn.ji.weapon_l, 0.0, 0.0, 0.0);
                vfx_hs_chain(c, pen, q, v, 0.05, 0.8);
            }
        }
        if lo & 32 != 0 {
            coil(c, pen, vpos);
        }
    }
    if lightning {
        let yaw = s.a[0];
        let (fx, fz) = (-f_sin(yaw), -f_cos(yaw));
        let dr = drawing_no(c.clock, 24.0);
        let nb = 1 + duel_sim::cl::floor_f32(2.0 * (s.a[2] - 0.5));
        for i in 0..nb {
            let fi = i as f32;
            let s = 0.5 + 0.5 * fi;
            let jig = 0.12 * f_sin(dr + 2.3 * fi);
            let (px, pz) = (pos[0] + s * fx + jig * fz, (pos[2] + s * fz) - jig * fx);
            fx_shard(c, px, 1.1, pz, fx, 0.0, fz, 0.55, 0.05, 0.12, fi + 800.0 + dr, INK_JADE, 0.95, 0.12);
            fx_shard(c, px, 1.1, pz, fx, 0.0, fz, 0.5, 0.016, 0.08, fi + 840.0 + dr, PAL_HIT, 0.95, 0.16);
        }
    }
}

/// port: %HS-HODEN-BURST — 放電's burst on the victim AGE frames after its hit, at his chest (VJM his joints): a jade star, eight jagged
/// bolts with white cores, ink flecks, a jade ring and light; sized by the distance factor (`*hs-g*` [0]). STYLE_INKWASH: the flash, the
/// star, bolts, flecks and ring jade ink with a white-hot core (IPAL 13; the flash an ink blot and the flecks an ink wash until the
/// user's 「看不出原色」, 2026-12-17).
pub fn hoden_burst(c: &mut Ctx, s: &HsLook, kn: &Knobs, vjm: &[Mat4; NJ], age: i64) {
    let p = jp(vjm, kn.ji.chest, 0.0, 0.0, 0.0);
    let d = s.g[0];
    let (cc, nr) = (kn.core_chain, kn.hoden_near);
    let x = f_clamp((cc - d) / (cc - nr), 0.0, 1.0);
    let sc = 0.8 + 0.6 * x;
    let dr = drawing_no(c.clock, 24.0);
    let (sz, k, fl, ph) = envelope(age as f32 / 60.0, 2.0, 4.0, 4.0, 8.0, 0.0);
    if ph >= 5 {
        return;
    }
    let [x0, y0, z0] = p;
    let r = sz * sc;
    if fl > 0.5 {
        fx_disc(c, x0, y0, z0, 0.5 * r, 0.1, 990.0 + dr, INK_JADE, 0.98, -1.0);
    }
    fx_star(c, x0, y0, z0, 0.2 * r, 0.8 * r, 9, dr, 0.0, 0.0, 0.2, 950.0 + dr, INK_JADE, k, 0.3);
    for i in 0..8 {
        let fi = i as f32;
        let a = 6.2831855 * (0.125 * fi + 0.08 * hash01(fi, dr));
        let e = 1.1 * (hash01(fi + 3.0, dr) - 0.5);
        let (ux, uy, uz) = (f_cos(e) * f_cos(a), f_sin(e), f_cos(e) * f_sin(a));
        let hl = f_max(0.01, f_hypot(ux, uz));
        let (nx, nz) = (-uz / hl, ux / hl);
        let (mut px, mut py, mut pz) = (x0, y0, z0);
        for j in 0..3 {
            let rj = r * (0.4 + 0.36 * j as f32);
            let sj = r * 0.09 * (if j % 2 == 0 { 1.0 } else { -1.0 }) * (0.5 + hash01(fi + 7.0 * j as f32, dr));
            let (qx, qy, qz) = (x0 + rj * ux + sj * nx, y0 + rj * uy, z0 + rj * uz + sj * nz);
            let (ex, ey, ez) = (qx - px, qy - py, qz - pz);
            let el = f_max(0.01, f_hypot3(ex, ey, ez));
            let (mx, my, mz) = (0.5 * (px + qx), 0.5 * (py + qy), 0.5 * (pz + qz));
            let sd = 960.0 + 3.0 * fi + j as f32 + dr;
            fx_shard(c, mx, my, mz, ex / el, ey / el, ez / el, 1.15 * el, 0.045, 0.1, sd, INK_JADE, k, 0.14);
            fx_shard(c, mx, my, mz, ex / el, ey / el, ez / el, el, 0.014, 0.06, sd + 40.0, PAL_HIT, k, 0.18);
            (px, py, pz) = (qx, qy, qz);
        }
        fx_shard(c, px, py, pz, ux, uy, uz, 0.18 * r, 0.03, 0.2, 1000.0 + fi + dr, INK_JADE, k, 0.12);
    }
    let pp = jp(vjm, kn.ji.pelvis, 0.0, 0.0, 0.0);
    tring(c, pp[0], 0.0, pp[2], 1.3 * r, 0.05 * sc, INK_JADE, k, 970.0 + dr, 32);
    c.light(x0, y0, z0, 0.62, 1.0, 0.86, 4.0 * sc, 3.0 * k, 8);
}

/// port: %HS-ZAN — 餘電: ZAN frames of the residual charge on the victim (VJM): seven crawling sparks hopping between his joints,
/// fading over the last 60 frames.
pub fn zan(c: &mut Ctx, kn: &Knobs, vjm: &[Mat4; NJ], zan: i64) {
    let k = 0.95 * f_min(1.0, zan as f32 / 60.0);
    let dr = drawing_no(c.clock, 12.0);
    let dn = duel_sim::cl::floor_f32(dr);
    let ji = &kn.ji;
    for i in 0..7i64 {
        let fi = i as f32;
        let (h0, h1, h2) = (hash01(fi, dr), hash01(fi + 5.0, dr), hash01(fi + 9.0, dr));
        let j = match (3 * i + dn).rem_euclid(7) {
            0 => ji.chest,
            1 => ji.upper_arm_r,
            2 => ji.upper_arm_l,
            3 => ji.lower_arm_r,
            4 => ji.lower_arm_l,
            5 => ji.thigh_r,
            _ => ji.thigh_l,
        };
        if h2 > 0.2 {
            let p = jp(vjm, j, 0.16 * (h0 - 0.5), -0.2 * h1, 0.16 * (h1 - 0.5));
            let a = 6.2831855 * h0;
            let (vx, vy, vz) = (0.8 * f_cos(a), 0.6 * (2.0 * h2 - 1.0), 0.8 * f_sin(a));
            let ul = f_max(0.01, f_hypot3(vx, vy, vz));
            let (ux, uy, uz) = (vx / ul, vy / ul, vz / ul);
            fx_shard(c, p[0], p[1], p[2], ux, uy, uz, 0.27, 0.045, 0.12, 1100.0 + fi + dr, INK_JADE, k, 0.22);
            fx_shard(c, p[0] + 0.11 * uz, p[1] + 0.07, p[2] - 0.11 * ux, -uz, 0.3, ux, 0.2, 0.035, 0.12, 1110.0 + fi + dr, INK_JADE, k, 0.22);
            fx_shard(c, p[0], p[1], p[2], ux, uy, uz, 0.22, 0.014, 0.06, 1120.0 + fi + dr, PAL_HIT, k, 0.26);
        }
    }
}

/// port: %HS-KIN — §29's cue while a cancel's unlock is on (AGE frames since it turned on): a gold burst of eight shards on each weapon
/// hand over its first 14 frames, then three flickering glints there.
pub fn kin(c: &mut Ctx, kn: &Knobs, jm: &[Mat4; NJ], age: i64) {
    let dr = drawing_no(c.clock, 12.0);
    let burst = age < 14;
    let u = if burst { age as f32 / 14.0 } else { 0.0 };
    for hand in 0..2 {
        let p = jp(jm, if hand == 0 { kn.ji.weapon_r } else { kn.ji.weapon_l }, 0.0, 0.0, 0.0);
        for i in 0..(if burst { 8 } else { 3 }) {
            let fi = i as f32 + 8.0 * hand as f32;
            let hs = if burst { 0.0 } else { dr };
            let (h0, h1) = (hash01(fi, hs), hash01(fi + 3.0, hs));
            let a = 6.2831855 * if burst { 0.125 * i as f32 + 0.06 * h0 } else { h0 };
            let vy = if burst { 0.8 * h1 - 0.3 } else { 1.2 * h1 - 0.4 };
            let (vx, vz) = (f_cos(a), f_sin(a));
            let ul = f_max(0.01, f_hypot3(vx, vy, vz));
            let (ux, uy, uz) = (vx / ul, vy / ul, vz / ul);
            let off = if burst { 0.08 + 0.45 * u } else { 0.1 };
            if burst || hash01(fi + 7.0, dr) > 0.35 {
                fx_shard(c, p[0] + off * ux, p[1] + off * uy, p[2] + off * uz, ux, uy, uz, if burst { 0.18 + 0.3 * (1.0 - u) } else { 0.16 },
                         if burst { 0.05 } else { 0.03 }, 0.1, 1200.0 + fi + dr, INK_GOLD, if burst { 0.95 * (1.0 - u * u) } else { 0.75 }, 0.24);
            }
        }
    }
}

/// port: %HS-TSUMUJI-CUTS — AS1 旋風's four flat cuts round the victim at move frame SF (HS-CORE-SEG's far end, %HS-POINT 11): each an
/// 8 f comet arc 0.7 m round him in the tipped plane, black ink with a white edge, a white star at its head on the flash.
#[allow(clippy::too_many_arguments)]
pub fn tsumuji_cuts(c: &mut Ctx, s: &HsLook, kn: &Knobs, jm: &[Mat4; NJ], pos: [f32; 3], anchor: [f32; 2], vpos: [f32; 3], sf: i64) {
    let dr = drawing_no(c.clock, 24.0);
    if !(14..34).contains(&sf) {
        return;
    }
    let fa = s.a;
    let cp = point(c, s, kn, 11, jm, pos, &fa, anchor, vpos);
    for i in 0..4 {
        let age = sf - (14 + 4 * i);
        if !(0..8).contains(&age) {
            continue;
        }
        let (es, k, fl, ph) = envelope(age as f32 / 60.0, 1.0, 2.0, 1.0, 4.0, 0.0);
        if ph >= 5 {
            continue;
        }
        let r = 0.7 * es;
        let b0 = 1.5707964 * i as f32 + 2.0;
        let b1 = b0 + 2.4434609;
        let bm = 0.5 * (b0 + b1);
        let (a0, a1, am) = (fa[0] + b0, fa[0] + b1, fa[0] + bm);
        let rc = r * 1.64;
        let y = cp[1] + kn.tsumuji_cut_y[i as usize];
        let (y0, y1, ym) = (y + 0.404 * r * f_cos(b0), y + 0.404 * r * f_cos(b1), y + 0.404 * rc * f_cos(bm));
        let (x0, z0) = (cp[0] - r * f_sin(a0), cp[2] - r * f_cos(a0));
        let (x1, z1) = (cp[0] - r * f_sin(a1), cp[2] - r * f_cos(a1));
        let (xm, zm) = (cp[0] - rc * f_sin(am), cp[2] - rc * f_cos(am));
        let sd = 1300.0 + 7.0 * i as f32 + dr;
        fx_crescent(c, [x0, y0, z0], [x1, y1, z1], [xm, ym, zm], 0.11 * es, true, 0.03, sd, INK_CORE, k, 0.25);
        fx_crescent(c, [x0, y0, z0], [x1, y1, z1], [xm, ym, zm], 0.04 * es, true, 0.02, sd + 3.0, PAL_HIT, k, 0.3);
        if fl > 0.5 {
            fx_star(c, x1, y1, z1, 0.06, 0.3, 7, dr, 0.0, 0.0, 0.25, sd + 5.0, PAL_HIT, 0.95, 0.3);
        }
    }
}
