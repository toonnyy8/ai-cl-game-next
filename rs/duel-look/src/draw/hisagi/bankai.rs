//! port: hisagi-draw.lisp's Bankai 風死絞縄 look (DUEL_HISAGI §21.6, §21.8, §24.2-§24.3, §25.26-§25.28, §28.11-§28.24): the orb
//! (%HS-ORB-DRAW), its curtain on the carousel (%HS-CAR!, %HS-REST-POLAR!, %HS-CURTAIN-DRAW), the lashes (%HS-LASH-OF, %HS-LASH-TIP!,
//! %HS-CURVE!, %HS-CUBIC-CHAIN, %HS-TRAIL, %HS-WAVE-SET!), the K tip's flow and the J tip's glints (HS-TIP-BAND, %HS-GLINT), the neck
//! bundle (%HS-BUNDLE, %HS-TIE), the chain strikes (%HS-BK-MASK, %HS-BK-STRIKE), a bind's held chain (%HS-GRIP-CHAIN), AS2b's crack
//! (%HS-CRACK) and the gathered route's trails (%HS-G-LOOK).
use super::chain::{chain2, kite, stroke, vfx_hs_chain, wrist_coil, Pen};
use super::{jp, HsLook, Knobs, Wpn};
use crate::fx::shapes::{drawing_no, f_clamp, fx_shard, fx_star, hash01, sector_verts, PAL_HIT};
use crate::fx::{f_hypot3, Ctx, Mode};
use crate::rig::{Mat4, NJ};
use duel_sim::math::{f_abs, f_cos, f_hypot, f_max, f_min, f_mod, f_sin};

/// port: HS-TIP-BAND — the chain tip holding the opponent at distance D: 1 K1's tip, 2 J1's, else none.
pub fn tip_band(kn: &Knobs, d: f32) -> Option<i32> {
    let (tip, jr, kr) = (kn.r_tip, kn.r_j_reach, kn.r_k_reach);
    if jr - tip <= d && d <= jr + 0.2 {
        Some(2)
    } else if kr - tip <= d && d <= kr + 0.2 {
        Some(1)
    } else {
        None
    }
}

/// port: %HS-CAR! — the carousel for SIDE at the clip frame: the orb's phase turned `*hs-car-w*` x the draw's seconds plus his strike
/// clip's jerk (SV, banked into the phase when his clip CLIP changes) -> `*hs-car*` [6]; the bundle weight (BV's ramp) -> [7].
pub fn car(s: &mut HsLook, kn: &Knobs, clip: usize, side: usize, sv: Option<&[f32; 4]>, bv: Option<&[f32; 2]>) {
    let (f, dt) = (s.fr, s.grip_v[2]);
    let cv = &mut s.car;
    let mut off = 0.0f32;
    let mut tb = 0.0f32;
    if let Some(v) = sv {
        let (f0, f1, f2) = (v[0], v[1], v[2]);
        let e = if f <= f0 {
            0.0
        } else if f < f1 {
            let x = (f - f0) / f_max(1.0, f1 - f0);
            0.35 * x * x
        } else if f < f2 {
            let y = 1.0 - (f - f1) / f_max(1.0, f2 - f1);
            1.0 - 0.65 * y * y
        } else {
            1.0
        };
        off = 6.2831855 * v[3] * e;
    }
    if let Some(v) = bv {
        tb = f_clamp((f - v[0]) / f_max(0.5, v[1] - v[0]), 0.0, 1.0);
    }
    if clip != s.car_clip[side] {
        cv[side] += cv[2 + side];
        s.car_clip[side] = clip;
    }
    cv[side] = f_mod(cv[side] + kn.car_w * f_max(0.0, dt), 6.2831855);
    cv[2 + side] = off;
    cv[6] = cv[side] + off;
    cv[4 + side] = if dt > 0.0 { f_max(tb, cv[4 + side] - 4.0 * dt) } else { tb };
    cv[7] = cv[4 + side];
}

/// port: %HS-REST-POLAR! — hanging chain J's rest (0-7: `*hs-curtain*` on the carousel, lifted and drawn in ahead of him or behind) or
/// the bundle's (8, swaying): r, h, az (degrees off his facing), the sway.
pub fn rest_polar(c: &Ctx, s: &HsLook, kn: &Knobs, j: usize) -> [f32; 4] {
    let tm = c.clock;
    if j < 8 {
        let cv = &kn.curtain;
        let b = cv[3 * j];
        let az = b + 57.29578 * s.car[6];
        let sn = f_abs(f_sin(0.017453292 * az));
        let x = f_clamp((sn - 0.3) / 0.4, 0.0, 1.0);
        let wf = 1.0 - x * x * (3.0 - 2.0 * x);
        [cv[1 + 3 * j] * (1.0 - 0.35 * wf), cv[2 + 3 * j] + 2.4 * wf, az, 0.05 * f_sin(1.1 * tm + b)]
    } else {
        let br = &kn.bundle_rest;
        [br[1], br[2], br[0] + 4.0 * f_sin(0.7 * tm), 0.0]
    }
}

/// port: %HS-LASH-OF — LK's entry moving chain J at the clip frame F.
fn lash_of(lk: &[Vec<f32>], j: usize, f: f32) -> Option<&[f32]> {
    lk.iter().map(Vec::as_slice).find(|kv| duel_sim::cl::floor_f32(kv[0]) >> j & 1 == 1 && f >= kv[3] && f < kv[4])
}

/// %HS-WRAP180.
fn wrap180(mut a: f32) -> f32 {
    while a > 180.0 {
        a -= 360.0;
    }
    while a < -180.0 {
        a += 360.0;
    }
    a
}

/// port: %HS-LASH-TIP! — chain J's free end (rank RANK in KV) at clip frame FR less RANK x its stagger, blended from / to its rest:
/// [0-2] the end, [3] the bend, [4] the lash weight, [5] r, [6] az.
#[allow(clippy::too_many_arguments)]
pub fn lash_tip(c: &Ctx, s: &HsLook, kn: &Knobs, kv: &[f32], fr: f32, rank: i64, j: usize, pos: [f32; 3], yaw: f32) -> [f32; 7] {
    let rk = rank as f32;
    let f = fr - rk * kv[1];
    let (fs, fe) = (kv[3], kv[4]);
    let n = duel_sim::cl::floor_f32(kv[5]) as usize;
    let kl = 6 + 6 * (n - 1);
    let rp = rest_polar(c, s, kn, j);
    let (r, h, az, bd, lw);
    if f < kv[6] {
        let x = f_clamp((f - fs) / f_max(1.0, kv[6] - fs), 0.0, 1.0);
        let u = x * x * (3.0 - 2.0 * x);
        let a1 = kv[9] + rk * kv[10];
        r = rp[0] + u * (kv[7] - rp[0]);
        h = rp[1] + u * (kv[8] - rp[1]);
        az = rp[2] + u * wrap180(a1 - rp[2]);
        bd = u * kv[11];
        lw = u;
    } else if f >= kv[kl] {
        let x = f_clamp((f - kv[kl]) / f_max(1.0, fe - kv[kl]), 0.0, 1.0);
        let u = x * x * (3.0 - 2.0 * x);
        let a1 = kv[kl + 3] + rk * kv[kl + 4];
        r = kv[kl + 1] + u * (rp[0] - kv[kl + 1]);
        h = kv[kl + 2] + u * (rp[1] - kv[kl + 2]);
        az = a1 + u * wrap180(rp[2] - a1);
        bd = (1.0 - u) * kv[kl + 5];
        lw = 1.0 - u;
    } else {
        let mut i = 6;
        while i + 6 < kl && f >= kv[i + 6] {
            i += 6;
        }
        let (f0, f1) = (kv[i], kv[i + 6]);
        let x = (f - f0) / f_max(0.001, f1 - f0);
        let u = if f1 - f0 >= 4.0 { x * x * (3.0 - 2.0 * x) } else { x };
        let a0 = kv[i + 3] + rk * kv[i + 4];
        let a1 = kv[i + 9] + rk * kv[i + 10];
        r = kv[i + 1] + u * (kv[i + 7] - kv[i + 1]);
        h = kv[i + 2] + u * (kv[i + 8] - kv[i + 2]);
        az = a0 + u * wrap180(a1 - a0);
        bd = kv[i + 5] + u * (kv[i + 11] - kv[i + 5]);
        lw = 1.0;
    }
    let r = s.lk_r(r);
    let a = yaw + 0.017453292 * az;
    [pos[0] + r * -f_sin(a), h, pos[2] + r * -f_cos(a), bd, lw, r, az]
}

/// port: %HS-CURVE! — CZ[O..O+12] := a chain's cubic from TP (its top) to E (its free end): straight at rest, lashing down past a knee
/// near him and out, its middle lifted by the bend and dragged back toward E2 (the lag); [O+12] the lash weight.
fn curve(cz: &mut [f32], o: usize, tp: [f32; 3], e: &[f32; 7], e2: &[f32; 7], pos: [f32; 3]) {
    let lw = e[4];
    let (ex, ey, ez) = (e[0], e[1], e[2]);
    let (tx, ty, tz) = (tp[0], tp[1], tp[2]);
    let (lx, ly, lz) = (0.45 * (e2[0] - ex), 0.45 * (e2[1] - ey), 0.45 * (e2[2] - ez));
    let ll = f_hypot3(lx, ly, lz);
    let lk = if ll > 1.8 { 1.8 / ll } else { 1.0 };
    let kx = pos[0] + 0.3 * (ex - pos[0]);
    let kz = pos[2] + 0.3 * (ez - pos[2]);
    let ky = f_max(1.3, ey + 0.5);
    let (s1x, s1y, s1z) = (tx + 0.333 * (ex - tx), ty + 0.333 * (ey - ty), tz + 0.333 * (ez - tz));
    let (s2x, s2y, s2z) = (tx + 0.667 * (ex - tx), ty + 0.667 * (ey - ty), tz + 0.667 * (ez - tz));
    let q2x = 0.5 * (kx + ex) + lk * lx;
    let q2y = 0.5 * (ky + ey) + e[3] + lk * ly;
    let q2z = 0.5 * (kz + ez) + lk * lz;
    cz[o..o + 3].copy_from_slice(&[tx, ty, tz]);
    cz[o + 3] = s1x + lw * (kx - s1x);
    cz[o + 4] = f_max(0.0, s1y + lw * ((ky + 0.9 + f_min(0.0, e[3])) - s1y));
    cz[o + 5] = s1z + lw * (kz - s1z);
    cz[o + 6] = s2x + lw * (q2x - s2x);
    cz[o + 7] = f_max(0.0, s2y + lw * (q2y - s2y));
    cz[o + 8] = s2z + lw * (q2z - s2z);
    cz[o + 9..o + 12].copy_from_slice(&[ex, ey, ez]);
    cz[o + 12] = lw;
}

/// port: %HS-CUBIC-CHAIN — hanging chain J's cubic CZ[O..] link by link in black, tapered by its lash weight, bent into its body path
/// (`*hs-wv*`), drawn onto the bundle's cubic by the bundle weight; on K1's tip a resting chain carries the flow.
fn cubic_chain(c: &mut Ctx, s: &mut HsLook, kn: &Knobs, o: usize, j: usize) {
    let cz = &s.cz;
    let bw = s.car[7];
    let ob = 112;
    let cw = 1.0 - bw;
    let seg = |o: usize| {
        f_hypot3(cz[o + 3] - cz[o], cz[o + 4] - cz[o + 1], cz[o + 5] - cz[o + 2])
            + f_hypot3(cz[o + 6] - cz[o + 3], cz[o + 7] - cz[o + 4], cz[o + 8] - cz[o + 5])
            + f_hypot3(cz[o + 9] - cz[o + 6], cz[o + 10] - cz[o + 7], cz[o + 11] - cz[o + 8])
    };
    let len = cw * seg(o) + bw * seg(ob);
    let wv = &s.wv;
    let (wk, wa) = (wv[4 * j], wv[1 + 4 * j]);
    let wl = 0.7 * len * wv[2 + 4 * j];
    let wph = wv[3 + 4 * j];
    let wg = 6.2831855 * wa * wv[2 + 4 * j];
    let kf = if wk > 0.5 { f_min(2.5, 1.0 + 0.25 * wg * wg) } else { 1.0 };
    let n = duel_sim::cl::floor_f32((kf * len) / 0.12).clamp(2, 120);
    let tp = cw * cz[o + 12] + bw * cz[ob + 12];
    let wx = cz[o + 13];
    let jp = 0.7853982 * j as f32;
    let flow = s.tg == 1.0 && ((tp < 0.01 && bw < 0.01) || bw > 0.99);
    let pu = 0.35 + 0.65 * ((kn.flow_every * f_mod(c.clock / kn.flow_every + 0.37 * j as f32, 1.0)) / kn.flow_period);
    let ink = s.chain_ink;
    // the chain's point and tangent at U along it
    let at = |u: f32| -> ([f32; 3], [f32; 3]) {
        let v = 1.0 - u;
        let (a, b, cc, d) = (v * v * v, 3.0 * v * v * u, 3.0 * v * u * u, u * u * u);
        let (da, db, dc) = (3.0 * v * v, 6.0 * v * u, 3.0 * u * u);
        let bz = |o: usize, k: usize| a * cz[o + k] + b * cz[o + 3 + k] + cc * cz[o + 6 + k] + d * cz[o + 9 + k];
        let bt = |o: usize, k: usize| da * (cz[o + 3 + k] - cz[o + k]) + db * (cz[o + 6 + k] - cz[o + 3 + k]) + dc * (cz[o + 9 + k] - cz[o + 6 + k]);
        let (mut px, mut py, mut pz) = (bz(o, 0), bz(o, 1), bz(o, 2));
        let (mut tx, mut ty, mut tz) = (bt(o, 0), bt(o, 1), bt(o, 2));
        if wk > 0.5 {
            let gl = f_max(1e-4, f_hypot3(tx, ty, tz));
            let hl = f_hypot(tx, tz);
            let n1x = if hl > 1e-3 { -tz / hl } else { 1.0 };
            let n1z = if hl > 1e-3 { tx / hl } else { 0.0 };
            let (n2x, n2y, n2z) = ((ty * n1z) / gl, (tz * n1x - tx * n1z) / gl, (-(ty * n1x)) / gl);
            let wab = |uu: f32| -> (f32, f32) {
                let s = f_clamp((uu - 0.3) / 0.7, 0.0, 1.0);
                let ph = 6.2831855 * s * wl - wph;
                if wk < 1.5 {
                    (wa * f_sin(3.1415927 * s) * f_sin(ph), 0.0)
                } else if wk < 2.5 {
                    (0.0, wa * f_sin(3.1415927 * s) * f_sin(ph))
                } else {
                    let rr = wa * f_min(1.0, s / 0.12) * (1.0 - s);
                    let q = ph + jp;
                    (rr * f_cos(q), rr * f_sin(q))
                }
            };
            let (a0, b0) = wab(u);
            let (a1, b1) = wab(u + 0.01);
            px = px + a0 * n1x + b0 * n2x;
            py += b0 * n2y;
            pz = pz + a0 * n1z + b0 * n2z;
            tx += 100.0 * ((a1 - a0) * n1x + (b1 - b0) * n2x);
            ty += 100.0 * (b1 - b0) * n2y;
            tz += 100.0 * ((a1 - a0) * n1z + (b1 - b0) * n2z);
        }
        if bw > 0.001 {
            let (bx, by, bzz) = (bz(ob, 0), bz(ob, 1), bz(ob, 2));
            let (gx, gy, gz) = (bt(ob, 0), bt(ob, 1), bt(ob, 2));
            let gl = f_max(1e-4, f_hypot3(gx, gy, gz));
            let hl = f_hypot(gx, gz);
            let n1x = if hl > 1e-3 { -gz / hl } else { 1.0 };
            let n1z = if hl > 1e-3 { gx / hl } else { 0.0 };
            let (n2x, n2y, n2z) = ((gy * n1z) / gl, (gz * n1x - gx * n1z) / gl, (-(gy * n1x)) / gl);
            let rr = 0.05 + 0.45 * v * v * v * v;
            let ph = 25.132741 * u + jp;
            let ox = rr * (f_cos(ph) * n1x + f_sin(ph) * n2x);
            let oy = rr * f_sin(ph) * n2y;
            let oz = rr * (f_cos(ph) * n1z + f_sin(ph) * n2z);
            px = cw * px + bw * (bx + ox);
            py = cw * py + bw * (by + oy);
            pz = cw * pz + bw * (bzz + oz);
            tx = cw * tx + bw * gx;
            ty = cw * ty + bw * gy;
            tz = cw * tz + bw * gz;
        }
        ([px, f_max(0.03, py), pz], [tx, ty, tz])
    };
    for i in 0..n {
        let u = (0.5 + i as f32) / n as f32;
        let ([px, py, pz], [tx, ty, tz]) = at(u);
        let tl = f_max(1e-4, f_hypot3(tx, ty, tz));
        let w = if i % 2 == 0 { 0.028 } else { 0.013 };
        kite(c, ink, px, py, pz, tx / tl, ty / tl, tz / tl, 0.13, w * wx * (1.0 - 0.55 * tp * u), 0.1);
        if flow {
            let dd = f_abs(u - pu);
            if dd < 0.07 {
                let fw = 0.045 * (1.0 - dd / 0.07);
                if ink {
                    kite(c, false, px, py, pz, tx / tl, ty / tl, tz / tl, 0.18, 1.5 * fw, 0.14);
                } else {
                    fx_shard(c, px, py, pz, tx / tl, ty / tl, tz / tl, 0.16, fw, 0.02, jp + u, PAL_HIT, 0.95, 0.14);
                }
            }
        }
    }
    // PAINT FLAKES: its points at fixed places along it, for draw::flakes (`hisagi_draw` feeds them)
    let mut pts = [[0.0f32; 3]; crate::draw::flakes::CS];
    for (k, q) in pts.iter_mut().enumerate() {
        *q = at((0.5 + k as f32) / crate::draw::flakes::CS as f32).0;
    }
    // (only a lashing chain: the user, 2026-12-20: 「我希望上半部不要飄出顏料塊」; one just hanging after him as he moves sheds nothing)
    // (in 聚 the chains are bound into the bundle and the lash is the bundle's, slot 8: it counts for each of them; the user,
    // 2026-12-20: 「怎麼聚的時候沒有顏料塊了？」)
    if s.flakes_on && (s.lashing >> j & 1 != 0 || (bw > 0.001 && s.lashing >> 8 & 1 != 0)) {
        s.chains.chain(
            j,
            &pts,
            crate::draw::flakes::CHAIN_COL,
            c.clock,
            if bw < 0.5 { crate::draw::flakes::HANG_SPREAD } else { crate::draw::flakes::HANG },
        );
    }
}

/// port: %HS-TRAIL — a lash's trail: chain J's free end E (rank RANK in KV) back over the last 2 frames, a tapered black ribbon, when it
/// moves faster than 1.2 m a frame (the bundle's twice as wide); an ink stroke since STYLE_INKWASH (`chain::stroke`).
#[allow(clippy::too_many_arguments)]
fn trail(c: &mut Ctx, s: &HsLook, kn: &Knobs, kv: &[f32], rank: i64, j: usize, pos: [f32; 3], yaw: f32, e: &[f32; 7]) {
    let f = s.fr;
    let w0 = if j == 8 { 0.06 } else { 0.03 };
    let e2 = lash_tip(c, s, kn, kv, f - 1.0, rank, j, pos, yaw);
    if !(e[4] > 0.5 && f_hypot3(e[0] - e2[0], e[1] - e2[1], e[2] - e2[2]) > 1.2) {
        return;
    }
    let mut q = [e[0], e[1], e[2]];
    for k in 1..=8 {
        let e2 = lash_tip(c, s, kn, kv, f - 0.25 * k as f32, rank, j, pos, yaw);
        let (dx, dy, dz) = (q[0] - e2[0], q[1] - e2[1], q[2] - e2[2]);
        let l = f_max(1e-3, f_hypot3(dx, dy, dz));
        let u = 1.0 - k as f32 / 9.0;
        stroke(c, 0.5 * (q[0] + e2[0]), f_max(0.03, 0.5 * (q[1] + e2[1])), 0.5 * (q[2] + e2[2]), dx / l, dy / l, dz / l, 1.15 * l, w0 * u, 0.1, u, 10.0 * j as f32 + k as f32);
        q = [e2[0], e2[1], e2[2]];
    }
}

/// port: %HS-GLINT — a chain-tip glint at P: a small 4-point white star twinkling on the drawings, glint J's own phase and spikes.
pub(crate) fn glint(c: &mut Ctx, p: &[f32], j: usize) {
    let jf = j as f32;
    let dr = drawing_no(c.clock, 12.0);
    let tw = f_abs(f_sin(0.7 * jf + 0.5 * dr));
    let r = 0.15 * (0.45 + 0.55 * tw);
    fx_star(c, p[0], p[1], p[2], 0.12 * r, r, 4, 0.3 * hash01(jf, 4.7), 0.0, 0.0, 0.02, jf + dr, PAL_HIT, 0.95, 0.3);
}

/// port: %HS-WAVE-SET! — `*hs-wv*`'s slot for chain J from the first of LK (his clip's `*hs-waves-v*`) moving it at the clip frame.
fn wave_set(s: &mut HsLook, lk: &[[f32; 9]], j: usize) {
    let f = s.fr;
    if j >= 8 {
        return;
    }
    if let Some(v) = lk.iter().find(|v| duel_sim::cl::floor_f32(v[0]) >> j & 1 == 1 && f >= v[2] && f < v[5]) {
        let (f1, f2) = (v[3], v[4]);
        let x = if f < f1 {
            (f - v[2]) / f_max(0.5, f1 - v[2])
        } else if f < f2 {
            1.0
        } else {
            1.0 - (f - f2) / f_max(0.5, v[5] - f2)
        };
        let e = x * x * (3.0 - 2.0 * x);
        s.wv[4 * j..4 * j + 4].copy_from_slice(&[v[1], e * v[6], v[7], f * v[8]]);
    }
}

/// port: %HS-CURTAIN-DRAW — the eight hanging chains (not in MASK) on the carousel, lashing on LK or at rest (a cinematic's drop
/// `*hs-cl*` [1]), bound into the bundle by `*hs-car*` [7]; their farthest free end on the keys into `*hs-tipv*`.
#[allow(clippy::too_many_arguments)]
fn curtain_draw(c: &mut Ctx, s: &mut HsLook, kn: &Knobs, pos: [f32; 3], yaw: f32, cc: [f32; 3], lk: &[Vec<f32>], mask: i64, waves: Option<&[[f32; 9]]>) {
    let (bot, cl1, bw) = (s.car[8], s.cl[1], s.car[7]);
    s.lashing = 0;
    for jj in 0..9 {
        let j = if jj == 0 { 8 } else { jj - 1 };
        let kv = lash_of(lk, j, s.fr);
        let o = 14 * j;
        s.wv[4 * j] = 0.0;
        if kv.is_some() {
            wave_set(s, waves.unwrap_or(&[]), j);
        }
        if !(j < 8 || kv.is_some() || bw > 0.001) {
            continue;
        }
        let rp = rest_polar(c, s, kn, j);
        let a = yaw + 0.017453292 * rp[2];
        let r = rp[0];
        let (gx, gz) = (pos[0] + r * -f_sin(a), pos[2] + r * -f_cos(a));
        let tp = if j == 8 { [cc[0], bot, cc[2]] } else { [cc[0] + 0.6 * (gx - cc[0]), bot, cc[2] + 0.6 * (gz - cc[2])] };
        match kv {
            Some(kv) => {
                let rank = if j == 8 { 0 } else { (duel_sim::cl::floor_f32(kv[0]) & ((1 << j) - 1)).count_ones() as i64 };
                let e2 = lash_tip(c, s, kn, kv, s.fr - 2.0, rank, j, pos, yaw);
                let e = lash_tip(c, s, kn, kv, s.fr, rank, j, pos, yaw);
                s.cz[o + 13] = kv[2];
                s.lashing |= 1 << j;
                if e[4] >= 0.99 {
                    s.tipv[0] = f_max(s.tipv[0], e[5]);
                    s.tipv[1] = f_max(s.tipv[1], e[5] * f_cos(0.017453292 * e[6]));
                }
                curve(&mut s.cz, o, tp, &e, &e2, pos);
                if j == 8 && bw > 0.5 && s.tg == 2.0 {
                    glint(c, &e, 0);
                }
                trail(c, s, kn, kv, rank, j, pos, yaw, &e);
            }
            None => {
                let mut e = [gx + rp[3], rp[1], gz, 0.0, 0.0, 0.0, 0.0];
                s.cz[o + 13] = 1.0;
                if cl1 < 1.0 {
                    for i in 0..3 {
                        e[i] = tp[i] + cl1 * (e[i] - tp[i]);
                    }
                }
                if j < 8 && bw < 0.5 && s.tg == 2.0 {
                    glint(c, &e, j);
                }
                curve(&mut s.cz, o, tp, &e, &e, tp);
            }
        }
    }
    for j in 0..8 {
        if mask >> j & 1 == 0 {
            cubic_chain(c, s, kn, 14 * j, j);
        }
    }
}

/// port: %HS-BUNDLE — N chains twisted round each other from TOP down to BOT: a helix of TW turns, radius R0 at the bottom to R1 at
/// the top (as u^3), 14 straight pieces a chain.
#[allow(clippy::too_many_arguments)]
pub fn bundle(c: &mut Ctx, pen: Pen, top: [f32; 3], bot: [f32; 3], n: i64, tw: f32, r0: f32, r1: f32) {
    let (dx, dy, dz) = (top[0] - bot[0], top[1] - bot[1], top[2] - bot[2]);
    let l = f_max(0.1, f_hypot3(dx, dy, dz));
    let (ux, uy, uz) = (dx / l, dy / l, dz / l);
    let hl = f_hypot(ux, uz);
    let ax = if hl > 0.01 { uz / hl } else { 1.0 };
    let az = if hl > 0.01 { -ux / hl } else { 0.0 };
    let (bx, by, bz) = (uy * az, uz * ax - ux * az, -(uy * ax));
    let mut p = [0.0f32; 3];
    for ci in 0..n {
        for i in 0..15 {
            let u = i as f32 / 14.0;
            let ph = 6.2831855 * tw * u + (6.2831855 * ci as f32) / n as f32;
            let r = r0 + (r1 - r0) * u * u * u;
            let (cp, sp) = (r * f_cos(ph), r * f_sin(ph));
            let q = [bot[0] + u * dx + cp * ax + sp * bx, bot[1] + u * dy + sp * by, bot[2] + u * dz + cp * az + sp * bz];
            if i > 0 {
                vfx_hs_chain(c, pen, p, q, 0.0, 0.9);
            }
            p = q;
        }
    }
}

/// port: %HS-TIE — a neck bundle: four chains twisted together from TOP down to a knot behind and above the neck of JM, then each
/// from the knot to one side of the neck.
fn tie(c: &mut Ctx, pen: Pen, kn: &Knobs, top: [f32; 3], jm: &[Mat4; NJ]) {
    let nk = kn.ji.neck;
    let w = jp(jm, nk, 0.0, 0.24, 0.2);
    bundle(c, pen, top, w, 4, 3.0, 0.05, 0.45);
    vfx_hs_chain(c, pen, w, jp(jm, nk, 0.075, 0.07, 0.0), 0.03, 0.9);
    vfx_hs_chain(c, pen, w, jp(jm, nk, -0.075, 0.07, 0.0), 0.03, 0.9);
    vfx_hs_chain(c, pen, w, jp(jm, nk, 0.0, 0.07, 0.075), 0.02, 0.9);
    vfx_hs_chain(c, pen, w, jp(jm, nk, 0.0, 0.07, -0.075), 0.03, 0.9);
}

/// port: %HS-BK-MASK — the hanging chains (bits 0-7) and the neck bundle's tail (bit 8) the chain strikes KS use at clip frame F.
fn bk_mask(ks: &[[f32; 12]], f: f32) -> i64 {
    ks.iter().filter(|kv| f >= kv[1] && f < kv[5]).fold(0, |m, kv| m | 1 << duel_sim::cl::floor_f32(kv[0]))
}

/// port: %HS-BK-STRIKE — one Bankai chain strike (KV) at the clip frame: the hanging chain, the neck bundle's tail or a chain dropped out
/// of the orb (CC its centre); hauled up taut or whirled in the windup, snapped out on S to its strike point, hooked in the victim's neck
/// (OJM) on a hit when HK and the strike hooks; its farthest end on the strike / hold frames into `*hs-tipv*`.
#[allow(clippy::too_many_arguments)]
fn bk_strike(c: &mut Ctx, s: &mut HsLook, kn: &Knobs, kv: &[f32; 12], pos: [f32; 3], yaw: f32, cc: [f32; 3], jm: &[Mat4; NJ], ojm: &[Mat4; NJ], hk: bool, slot: usize) {
    let f = s.fr;
    let (f0, f1, f2, f3, f4) = (kv[1], kv[2], kv[3], kv[4], kv[5]);
    if !(f >= f0 && f < f4) {
        return;
    }
    let pen = s.pen();
    let src = duel_sim::cl::floor_f32(kv[0]);
    let fl = duel_sim::cl::floor_f32(kv[11]);
    let (px, pz) = (pos[0], pos[2]);
    let r = s.lk_r(kv[6]);
    let h = kv[7];
    let k = f_clamp((f - f1) / f_max(1.0, f2 - f1), 0.0, 1.0);
    let a = yaw + 0.017453292 * (kv[8] + k * (kv[9] - kv[8]));
    let (tx, tz) = (px + r * -f_sin(a), pz + r * -f_cos(a));
    let bot = cc[1] - 0.75 * kn.orb_scale;
    let (mut rx, mut ry, mut rz, mut ax, mut ay, mut az) = (tx, 7.0f32, tz, tx, 7.0f32, tz);
    if src < 8 {
        let rp = rest_polar(c, s, kn, src as usize);
        let cr = rp[0];
        let ca = yaw + 0.017453292 * rp[2];
        let (gx, gz) = (px + cr * -f_sin(ca), pz + cr * -f_cos(ca));
        (rx, ry, rz) = (gx + rp[3], rp[1], gz);
        (ax, ay, az) = (cc[0] + 0.6 * (gx - cc[0]), bot, cc[2] + 0.6 * (gz - cc[2]));
    } else if src == 8 {
        [ax, ay, az] = jp(jm, kn.ji.neck, 0.0, 0.07, 0.06);
        [rx, ry, rz] = jp(jm, kn.ji.spine, 0.12, -0.05, 0.2);
    }
    let mut e;
    if f < f1 {
        let x = f_clamp((f - f0) / f_max(1.0, 0.6 * (f1 - f0)), 0.0, 1.0);
        let u = x * x * (3.0 - 2.0 * x);
        e = if src == 9 {
            [tx, 7.0 + f_clamp((f - (f1 - 3.0)) / 3.0, 0.0, 1.0) * (h - 7.0), tz]
        } else if fl & 2 != 0 {
            let wa = yaw + 0.45 * f;
            [rx + u * ((px + 0.9 * -f_sin(wa)) - rx), ry + u * (2.6 - ry), rz + u * ((pz + 0.9 * -f_cos(wa)) - rz)]
        } else if fl & 12 != 0 {
            let q = jp(jm, if fl & 4 != 0 { kn.ji.weapon_r } else { kn.ji.weapon_l }, 0.0, 0.0, 0.0);
            [rx + u * (q[0] - rx), ry + u * (q[1] - ry), rz + u * (q[2] - rz)]
        } else {
            [rx + u * 0.35 * (px - rx), ry + u * kv[10] + 0.03 * u * f_sin(2.7 * f), rz + u * 0.35 * (pz - rz)]
        };
    } else {
        e = if hk && fl & 1 != 0 { jp(ojm, kn.ji.neck, 0.0, 0.07, 0.0) } else { [tx, h, tz] };
        if f >= f3 {
            let x = f_clamp((f - f3) / f_max(1.0, f4 - f3), 0.0, 1.0);
            let u = x * x * (3.0 - 2.0 * x);
            e = [e[0] + u * (rx - e[0]), e[1] + u * (ry - e[1]), e[2] + u * (rz - e[2])];
        } else {
            let (dx, dz) = (e[0] - px, e[2] - pz);
            s.tipv[0] = f_max(s.tipv[0], f_hypot(dx, dz));
            s.tipv[1] = f_max(s.tipv[1], dx * -f_sin(yaw) - dz * f_cos(yaw));
        }
    }
    let kn3 = [ax, ay, az];
    let mid = if src == 9 {
        if e[1] >= 6.9 {
            return;
        }
        None
    } else if f < f1 {
        None
    } else if src == 8 {
        Some(jp(jm, kn.ji.upper_arm_r, 0.0, 0.1, 0.0))
    } else {
        Some([rx, e[1], rz])
    };
    match mid {
        None => chain2(c, pen, kn3, e),
        Some(q) => {
            chain2(c, pen, kn3, q);
            chain2(c, pen, q, e);
        }
    }
    // PAINT FLAKES: its points (half on each piece when bent), for draw::flakes in chain slot SLOT
    if s.flakes_on {
        let n = crate::draw::flakes::CS;
        let lerp = |a: [f32; 3], b: [f32; 3], u: f32| [0, 1, 2].map(|i| a[i] + u * (b[i] - a[i]));
        let mut pts = [[0.0f32; 3]; crate::draw::flakes::CS];
        for (k, p) in pts.iter_mut().enumerate() {
            let u = (0.5 + k as f32) / n as f32;
            *p = match mid {
                None => lerp(kn3, e, u),
                Some(q) if u < 0.5 => lerp(kn3, q, 2.0 * u),
                Some(q) => lerp(q, e, 2.0 * u - 1.0),
            };
        }
        s.chains.chain(
            slot,
            &pts,
            crate::draw::flakes::CHAIN_COL,
            c.clock,
            crate::draw::flakes::SHED,
        );
    }
}

/// port: %HS-GRIP-CHAIN — the bind's held chain from his fist A to the opponent's noose B (GV his clip's grip entry) at clip frame F:
/// nothing from F1 on; sagging 0.5 m eased to taut by FT, then trembling while FT > 0.
fn grip_chain(c: &mut Ctx, pen: Pen, a: [f32; 3], b: [f32; 3], gv: &[f32], f: f32) {
    let (f1, ft) = (gv[0], gv[1]);
    let x = if ft > 0.0 { f_clamp(1.0 - f / ft, 0.0, 1.0) } else { 0.0 };
    let sag = 0.5 * x * x;
    let tr = if ft > 0.0 && f >= ft { 0.03 * f_sin(2.9 * f) } else { 0.0 };
    if f >= f1 {
        return;
    }
    if sag <= 0.0 && tr == 0.0 {
        chain2(c, pen, a, b);
        return;
    }
    let mut g = a;
    for k in 0..4 {
        let u = 0.25 * (k + 1) as f32;
        let s = 4.0 * sag * u * (1.0 - u) + tr * f_sin(3.1415927 * u);
        let h = [a[0] + u * (b[0] - a[0]), (a[1] + u * (b[1] - a[1])) - s, a[2] + u * (b[2] - a[2])];
        vfx_hs_chain(c, pen, g, h, 0.0, 0.9);
        g = h;
    }
}

/// port: %HS-ORB-DRAW — the Bankai's orb high to his right (BOUND 1, a bind: over the pair's midpoint), eased there; its inverted shadow;
/// the curtain (%HS-CURTAIN-DRAW); the neck bundle and its tail; the chain strikes KS (HK: his move hit); BOUND 2 UNWIND's sliding ring,
/// 1 the noose (and GP's held chains), 3 KAIBAKU's noose reeled up. JM his joints, POS his feet, OPOS / OJM the opponent's.
#[allow(clippy::too_many_arguments)]
pub fn orb_draw(c: &mut Ctx, s: &mut HsLook, kn: &Knobs, wp: &Wpn, jm: &[Mat4; NJ], pos: [f32; 3], opos: [f32; 3], ojm: &[Mat4; NJ], side: usize, bound: i32,
                ks: &[[f32; 12]], hk: bool, lk: &[Vec<f32>], gp: Option<&[f32]>, waves: Option<&[[f32; 9]]>) {
    let tm = c.clock;
    let yaw = s.a[0];
    let (fx, fz, rx, rz) = (-f_sin(yaw), -f_cos(yaw), f_cos(yaw), -f_sin(yaw));
    let gr = s.cl[0];
    let (sd, bk) = (kn.orb_side, kn.orb_back);
    let sc = f_max(0.05, gr) * kn.orb_scale;
    let tx = if bound == 1 { 0.5 * (pos[0] + opos[0]) + sd * rx } else { pos[0] + sd * rx + -(bk * fx) };
    let tz = if bound == 1 { 0.5 * (pos[2] + opos[2]) + sd * rz } else { pos[2] + sd * rz + -(bk * fz) };
    let tx = tx + 0.1 * f_sin(0.6 * tm + 2.0 * side as f32);
    let ty = kn.orb_h + s.cl[3] + 0.08 * f_sin(0.9 * tm);
    let o = 3 * side;
    let dt = s.grip_v[2];
    let ov = &mut s.orb_v;
    let (ex, ey, ez) = (tx - ov[o], ty - ov[o + 1], tz - ov[o + 2]);
    let k = if dt <= 0.0 || ov[6 + side] < 0.5 || ex * ex + ey * ey + ez * ez > 64.0 || s.cl[4] > 0.5 { 1.0 } else { f_min(1.0, 2.5 * dt) };
    let car = s.car[6];
    let (cs, ss) = (sc * f_cos(car), sc * f_sin(car));
    ov[o] += k * ex;
    ov[o + 1] += k * ey;
    ov[o + 2] += k * ez;
    ov[6 + side] = 1.0;
    let cc = [ov[o], ov[o + 1], ov[o + 2]];
    s.oc = cc;
    let bot = cc[1] - 0.75 * sc;
    s.car[8] = bot;
    let m = [cs, 0.0, -ss, 0.0, 0.0, sc, 0.0, 0.0, ss, 0.0, cs, 0.0, cc[0], cc[1], cc[2], 1.0];
    wp.draw(c, "hs-orb", &m);
    s.chain_black = true;
    let mask = bk_mask(ks, s.fr);
    sector_verts(c, Mode::Add, 20, cc[0], 0.0, cc[2], 0.0, 1.1 * sc, 0.0, 3.1415927, [0.2 * gr, 0.21 * gr, 0.2 * gr, 0.5]);
    curtain_draw(c, s, kn, pos, yaw, cc, lk, mask, waves);
    let pen = s.pen();
    let top = [cc[0], bot, cc[2]];
    if s.cl[2] < 1.0 {
        let w0 = jp(jm, kn.ji.neck, 0.0, 0.24, 0.2);
        let w = [top[0] + s.cl[2] * (w0[0] - top[0]), top[1] + s.cl[2] * (w0[1] - top[1]), top[2] + s.cl[2] * (w0[2] - top[2])];
        if s.cl[2] > 0.02 {
            bundle(c, pen, top, w, 4, 3.0, 0.05, 0.45);
        }
    } else {
        tie(c, pen, kn, top, jm);
    }
    if !(mask & 256 != 0 || s.cl[2] < 1.0) {
        let w = jp(jm, kn.ji.neck, 0.0, 0.07, 0.06);
        let v = jp(jm, kn.ji.spine, 0.12, -0.05, 0.2);
        vfx_hs_chain(c, pen, w, v, 0.15, 0.9);
    }
    for (i, kv) in ks.iter().enumerate() {
        bk_strike(c, s, kn, kv, pos, yaw, cc, jm, ojm, hk, 8 + i);
    }
    let ink = pen.ink;
    if bound == 2 {
        let u = f_clamp(s.fr / 20.0, 0.0, 1.0);
        let w = jp(ojm, kn.ji.neck, 0.0, 0.07, 0.0);
        for i in 0..20 {
            let a = 0.62831855 * i as f32;
            let (ca, sa) = (f_cos(a), f_sin(a));
            let rr = 0.085 + 0.3 * u;
            let y = (if i < 10 { -0.015 } else { 0.02 }) - 1.4 * u * u;
            kite(c, ink, w[0] + rr * ca, w[1] + y, w[2] + rr * sa, -sa, 0.0, ca, 0.075, if i % 2 == 0 { 0.026 } else { 0.012 }, 0.1);
        }
    }
    if bound == 1 {
        tie(c, pen, kn, top, ojm);
        let w = jp(ojm, kn.ji.neck, 0.0, 0.07, 0.0);
        for i in 0..20 {
            let a = 0.62831855 * i as f32;
            let (ca, sa) = (f_cos(a), f_sin(a));
            let y = if i < 10 { -0.015 } else { 0.02 };
            kite(c, ink, w[0] + 0.085 * ca, w[1] + y, w[2] + 0.085 * sa, -sa, 0.0, ca, 0.075, if i % 2 == 0 { 0.026 } else { 0.012 }, 0.1);
        }
        if let Some(gp) = gp {
            let w = jp(jm, kn.ji.weapon_l, 0.0, 0.0, 0.0);
            let q = jp(ojm, kn.ji.neck, 0.0, 0.24, 0.2);
            grip_chain(c, pen, w, q, gp, s.fr);
            if gp.len() > 2 {
                let fl = duel_sim::cl::floor_f32(gp[2]);
                let w = jp(jm, kn.ji.weapon_r, 0.0, 0.0, 0.0);
                if fl & 1 != 0 {
                    grip_chain(c, pen, w, q, gp, s.fr);
                }
                if fl & 2 != 0 {
                    chain2(c, pen, w, top);
                    wrist_coil(c, ink, jm, kn.ji.lower_arm_r);
                }
            }
        }
    }
    if bound == 3 {
        let u = f_clamp((s.fr - 18.0) / 12.0, 0.0, 1.0);
        let k = u * u;
        let rr = 0.085 + 0.4 * u;
        if u < 1.0 {
            let w0 = jp(ojm, kn.ji.neck, 0.0, 0.07, 0.0);
            let w = [
                w0[0] + k * (top[0] - w0[0]) + 1.2 * u * (1.0 - u) * rx,
                w0[1] + k * (top[1] - w0[1]) + 1.6 * u * (1.0 - u),
                w0[2] + k * (top[2] - w0[2]) + 1.2 * u * (1.0 - u) * rz,
            ];
            for i in 0..20 {
                let a = 0.31415927 * i as f32;
                let (ca, sa) = (f_cos(a), f_sin(a));
                kite(c, ink, w[0] + rr * ca, w[1] + 0.3 * rr * sa, w[2] + rr * sa, -sa, 0.0, ca, 0.08 * (1.0 + 3.0 * u), if i % 2 == 0 { 0.026 } else { 0.012 }, 0.1);
            }
            bundle(c, pen, top, w, 4, 3.0, 0.05, 0.45);
        }
    }
    s.chain_black = false;
}

/// port: %HS-CRACK — AS2b 地走's crack: from clip frame 34 a black zigzag on the floor runs out along his facing from POS to 4.4 m by
/// frame 37, held, then fades by frame 62 (an ink stroke drying as it fades, STYLE_INKWASH).
pub fn crack(c: &mut Ctx, s: &HsLook, kn: &Knobs, pos: [f32; 3]) {
    let f = s.fr;
    let yaw = s.a[0];
    let (fx, fz, rx, rz) = (-f_sin(yaw), -f_cos(yaw), f_cos(yaw), -f_sin(yaw));
    let front = 0.9 + 1.2 * (f - 34.0);
    let w = 0.05 * f_clamp((62.0 - f) / 14.0, 0.0, 1.0);
    if !(34.0..62.0).contains(&f) {
        return;
    }
    let (mut px, mut pz) = (0.0f32, 0.0f32);
    for i in 0..11 {
        let d = kn.crack_ds[i];
        let off = (if i % 2 == 0 { 0.12 } else { -0.12 }) * (0.6 + 0.4 * hash01(i as f32, 3.1));
        let (x, z) = (pos[0] + d * fx + off * rx, pos[2] + d * fz + off * rz);
        if i > 0 && d <= front {
            let (dx, dz) = (x - px, z - pz);
            let l = f_max(1e-3, f_hypot3(dx, 0.0, dz));
            stroke(c, 0.5 * (x + px), 0.02, 0.5 * (z + pz), dx / l, 0.0, dz / l, 1.1 * l, w, 0.02, f_clamp((62.0 - f) / 14.0, 0.0, 1.0), i as f32);
        }
        (px, pz) = (x, z);
    }
}

/// port: %HS-G-LOOK — the gathered route's trails (CODE 1 直刺's speed lines and blunt head, 2 上撈's groove and rising smear, 3 繞身連枷's
/// coil round his waist and its curl; KV the clip's bundle row) at the clip frame. Ink strokes since STYLE_INKWASH (`chain::stroke`:
/// wet at the head, dry along the trail).
pub fn g_look(c: &mut Ctx, s: &HsLook, kn: &Knobs, pos: [f32; 3], kv: &[f32], code: i64) {
    let f = s.fr;
    let yaw = s.a[0];
    let tip = |c: &Ctx, x: f32| lash_tip(c, s, kn, kv, x, 0, 8, pos, yaw);
    // the end's path from F back over N steps of STEP frames (not before BACK); SP > 0: each step's width x its speed / SP m a frame
    let ribbon = |c: &mut Ctx, back: f32, step: f32, n: i64, w0: f32, floor: bool, sp: f32| {
        let mut a = tip(c, f);
        for k in 0..n {
            let x = f - step * (k + 1) as f32;
            if x < back {
                continue;
            }
            let b = tip(c, x);
            let (dx, dy, dz) = (a[0] - b[0], if floor { 0.0 } else { a[1] - b[1] }, a[2] - b[2]);
            let l = f_hypot3(dx, dy, dz);
            let w = w0 * (1.0 - k as f32 / n as f32) * if sp > 0.0 { f_min(1.0, l / (step * sp)) } else { 1.0 };
            if l > 0.01 && a[4] > 0.99 && b[4] > 0.99 && (!floor || (a[1] < 0.3 && b[1] < 0.3)) {
                let y = if floor { 0.02 } else { f_max(0.03, 0.5 * (a[1] + b[1])) };
                stroke(c, 0.5 * (a[0] + b[0]), y, 0.5 * (a[2] + b[2]), dx / l, dy / l, dz / l, 1.15 * l, w, if floor { 0.02 } else { 0.1 }, 1.0 - k as f32 / n as f32, k as f32);
            }
            a[..3].copy_from_slice(&b[..3]);
            a[4] = b[4];
        }
    };
    match code {
        1 => {
            if !(12.0..17.0).contains(&f) {
                return;
            }
            let a = tip(c, f);
            let u = f_clamp((f - 13.0) / 4.0, 0.0, 1.0);
            let az = yaw + 0.017453292 * a[6];
            let (fx, fz, rx, rz) = (-f_sin(az), -f_cos(az), f_cos(az), -f_sin(az));
            for k in 0..3 {
                let off = [-0.24, 0.2, 0.04][k];
                let up = [0.1, -0.08, 0.22][k];
                let len = 1.9 - 0.45 * k as f32;
                let back = 0.5 + 0.5 * len + 0.25 * k as f32;
                stroke(c, a[0] + -back * fx + off * rx, a[1] + up, a[2] + -back * fz + off * rz, fx, 0.0, fz, len, 0.016 * (1.0 - 0.8 * u), 0.1, 1.0 - u, k as f32);
            }
            stroke(c, a[0], a[1], a[2], fx, 0.0, fz, 0.34, 0.075 * (1.0 - 0.5 * u), 0.1, 1.0, 5.0);
        }
        2 => {
            if (4.0..17.0).contains(&f) {
                ribbon(c, 0.0, 0.5, 8, 0.024, true, 0.0);
            } else if (17.0..27.0).contains(&f) {
                ribbon(c, 16.0, 0.25, 24, 0.18 * (1.0 - (f - 17.0) / 10.0), false, 1.7);
            }
        }
        3 => {
            let a = tip(c, f);
            let cw = if f < 7.0 {
                0.0
            } else if f < 13.0 {
                f_clamp((a[6] - 140.0) / 360.0, 0.0, 1.0)
            } else if f < 16.0 {
                1.0
            } else if f < 18.5 {
                1.0 - (f - 16.0) / 2.5
            } else {
                0.0
            };
            let tr = if (13.0..16.0).contains(&f) {
                if duel_sim::cl::floor_f32(f) % 2 == 0 { 0.02 } else { -0.02 }
            } else {
                0.0
            };
            let rr = 0.88 + tr;
            if cw > 0.01 {
                let n = duel_sim::cl::floor_f32(36.0 * cw).max(1);
                for i in 0..n {
                    let d0 = cw * (i as f32 / n as f32);
                    let d1 = cw * ((i + 1) as f32 / n as f32);
                    let a0 = yaw + 0.017453292 * (140.0 + 360.0 * d0);
                    let a1 = yaw + 0.017453292 * (140.0 + 360.0 * d1);
                    let (s0, c0) = (f_sin(a0), f_cos(a0));
                    let (x0, z0) = (pos[0] + -rr * s0, pos[2] + -rr * c0);
                    let (x1, z1) = (pos[0] + -rr * f_sin(a1), pos[2] + -rr * f_cos(a1));
                    let (y0, y1) = (1.0 + tr + 0.04 * d0, 1.0 + tr + 0.04 * d1);
                    let (dx, dy, dz) = (x1 - x0, y1 - y0, z1 - z0);
                    let l = f_max(1e-3, f_hypot3(dx, dy, dz));
                    let ph = 37.699112 * (0.5 * (d0 + d1));
                    let (mx, my, mz) = (0.5 * (x0 + x1), 0.5 * (y0 + y1), 0.5 * (z0 + z1));
                    stroke(c, mx, my, mz, dx / l, dy / l, dz / l, 1.25 * l, 0.06, 0.12, 0.9, i as f32);
                    for k in 0..2 {
                        let q = ph + 3.1415927 * k as f32;
                        let (ro, yo) = (0.045 * f_cos(q), 0.045 * f_sin(q));
                        stroke(c, mx - ro * s0, my + yo, mz - ro * c0, dx / l, dy / l, dz / l, 1.25 * l, 0.03, 0.12, 0.7, i as f32 + 50.0 * (k + 1) as f32);
                    }
                }
            }
            if (17.0..26.0).contains(&f) {
                ribbon(c, 15.0, 0.125, 32, 0.1 * (1.0 - (f - 17.0) / 9.0), false, 5.0);
            }
        }
        _ => {}
    }
}
