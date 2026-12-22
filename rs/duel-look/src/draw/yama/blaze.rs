//! port: duel/lisp/yama-look.lisp art batch S4 — 爆炎's looks: the scars by heat (YAMA-SCAR-GLOW), ENNETSU's ground fire round him
//! (YAMA-ENNETSU-LOOK), NS2b's ring closing before its dome (YAMA-RING-CLOSE), the entry pose's fire (YAMA-BLAZE-IN-LOOK) and IKKOTSU's
//! fist (%YA-FIST-FIRE). Every 爆炎 fire is T2.
#![allow(clippy::approx_constant, clippy::excessive_precision, clippy::too_many_arguments)]
use super::{hf, hz_tier, ya_seg, ya_tongue, ya_tongue4, Knobs};
use crate::draw::fighter::Sides;
use crate::fx::shapes::*;
use crate::fx::stamps::f_atan2;
use crate::fx::vfx::n_of;
use crate::fx::{Ctx, Mode};
use crate::rig::{joint_point, Mat4, NJ};
use duel_sim::components::{Hazard, HazardKind};
use duel_sim::ecs::Entity;
use duel_sim::math::{f_cos, f_hypot, f_min, f_sin, f_sqrt};
use duel_sim::state::Match;

/// port: yama-look.lisp YAMA-SCAR-GLOW — over each of the 12 glowing scars (posed by JM) an additive fire hairline by HEAT: full at 100,
/// gone by 25, white-cored from 70; in the last 10 a dull ember pulse.
pub fn scar_glow(c: &mut Ctx, kn: &Knobs, jm: &[Mat4; NJ], heat: f32) {
    let g = f_clamp((heat - 25.0) / 75.0, 0.0, 1.0);
    let on = f_sin(18.85 * c.clock) > 0.0;
    let (mut w, mut gg, mut bb) = (0.005 + 0.006 * g, 0.4 + 0.3 * g, 0.12 + 0.1 * g);
    let mut al = if heat >= 70.0 { 0.5 + 0.5 * g } else { -(0.3 + 0.6 * g) };
    if g > 0.0 || (heat <= 10.0 && on) {
        if g == 0.0 {
            (w, gg, bb, al) = (0.008, 0.25, 0.08, -0.85);
        }
        for &(j, [x, y, z, hx, hy]) in &kn.scar_v {
            let a = joint_point(&jm[j], [x - hx, y - hy, z]);
            let b = joint_point(&jm[j], [x + hx, y + hy, z]);
            let col = [1.0, gg, bb, al];
            fx_ribbon(c, &Ribbon { p: a, a: [b[0] - a[0], b[1] - a[1], b[2] - a[2]], w0: w, w1: w, c0: col, c1: col, ph: 0.0, sway: 0.0, bend: [0.0; 3] }, 1, Mode::Add);
        }
    }
}

/// port: yama-look.lisp YAMA-ENNETSU-LOOK — 爆炎 NS2c's ground fire round him (the :ya-col r 2.5): a bed of low tongues, the rim's curtain,
/// six fountains (%YA-PILLAR) throwing sparks, a FIRE line on the rim over the EMBER footprint ring, a patchy scorch.
pub fn ennetsu_look(c: &mut Ctx, kn: &Knobs, m: &Match, hz: &Hazard, rdt: f32) {
    let (x, z, r, age, life) = (hz.x, hz.z, hz.size, hz.age, hz.life);
    let ti = hz_tier(m, hz);
    let (hf, dr) = (hf(ti), flow_ph(c.clock));
    let seed = 3.0 * x + z;
    let rise = f_min(1.0, 0.7 + 0.1 * age as f32);
    let die = f_clamp((life - age) as f32 / 16.0, 0.0, 1.0);
    let k = 0.98 * die;
    let hs = hf * rise * (0.3 + 0.7 * die);
    tring(c, x, 0.0, z, 0.5 * r, 0.5 * r, PAL_EMBER, 0.3 * k, seed + 2.0, 32);
    tring(c, x, 0.0, z, r - 0.08, 0.08, PAL_EMBER, duel_sim::math::f_max(0.6, k), seed + 1.0, 32);
    tring(c, x, 0.03, z, r - 0.1, 0.03, PAL_FIRE, k, seed + 3.0, 48);
    for i in 0..32 {
        let f = i as f32;
        let an = 6.2832 * hash01(f, seed + 4.1);
        let rr = 0.7 + (r - 0.9) * f_sqrt(hash01(f, seed + 7.3));
        let (bx, bz) = (x + rr * f_cos(an), z + rr * f_sin(an));
        let hh = hs * (0.35 + 0.5 * crate::fx::paint::tongue01(c, c.clock, f, 3.3));
        let lx = 0.3 * hh * (flow01(c.clock, f, 5.1) - 0.5);
        let lz = 0.3 * hh * (flow01(c.clock, f, 6.7) - 0.5);
        if hash01(f, 5.9) <= hf {
            ya_tongue(c, [bx, 0.02, bz], [lx, hh, lz], 0.2, ti, k, 400.0 + f, dr + f, 3, false, PAL_FIRE);
        }
    }
    for i in 0..24 {
        let f = i as f32;
        let an = 0.2618 * f + 0.12 * hash01(f, seed + 1.7);
        let (cs, s) = (f_cos(an), f_sin(an));
        let (bx, bz) = (x + (r - 0.15) * cs, z + (r - 0.15) * s);
        let q = near_cam(c.cam, bx, bz, 2.0, 6.0);
        let hh = hs * (0.15 + 0.85 * q) * kn.fire_h * (0.3 + 0.45 * crate::fx::paint::tongue01(c, c.clock, f, 4.7));
        if hash01(f, 8.9) <= hf {
            ya_tongue(c, [bx, 0.02, bz], [0.22 * hh * cs, hh, 0.22 * hh * s], 0.22, ti, k, 430.0 + f, dr + f, 4, false, PAL_FIRE);
        }
    }
    let (as_, ls, ph) = (age as f32 / 60.0, life as f32 / 60.0, kn.fire_h * hf * (0.3 + 0.7 * die));
    for i in 0..6 {
        let an = 0.2618 + 1.0472 * i as f32;
        let (cs, s) = (f_cos(an), f_sin(an));
        let (bx, bz) = (x + (r - 0.3) * cs, z + (r - 0.3) * s);
        let q = near_cam(c.cam, bx, bz, 2.0, 8.0);
        super::shikai::pillar(c, bx, bz, as_, ls, ph, 0.3, ti, rdt);
        if age < 15 {
            let c = &mut c.em();
            let n = n_of(c, 60.0 * q, rdt);
            for _ in 0..n {
                let py = ph * c.rr(0.4, 0.9);
                let vx = cs * c.rr(0.5, 2.0) + c.rr(-0.8, 0.8);
                let vy = c.rr(5.0, 9.0);
                let vz = s * c.rr(0.5, 2.0) + c.rr(-0.8, 0.8);
                let l = c.rr(0.6, 1.0);
                let sz = c.rr(0.1, 0.16);
                crate::cine::ken::t_shard(c, bx, py, bz, vx, vy, vz, l, sz, 7.0, PAL_FIRE);
            }
        }
    }
    c.light(x, 1.0, z, 1.0, 0.45, 0.12, 5.5, 1.1 * k, 7);
}

/// port: yama-look.lisp YAMA-RING-CLOSE — 爆炎 NS2b, the ring coiling in (f12-15) round the spot its dome will take (his live ring's,
/// else the victim's bearing 0-3 m inside the arena), low T2 tongues on SL5's band. (The live ring's place is the sim's: SLOW-DRAW's
/// drawn place of a hazard differs only while the sim is slowed.)
pub fn ring_close(c: &mut Ctx, kn: &Knobs, m: &Match, e: Entity, sides: &Sides, sf: i64) {
    let ring = duel_sim::yama::fire::live_hz(m, e, HazardKind::YaRing).and_then(|r| m.hazard.get(r));
    let (p, _) = sides.at(m, e);
    let (q, _) = sides.at(m, duel_sim::fighter::opp_of(m, e));
    let (x, z) = match ring {
        Some(h) => (h.x, h.z),
        None => {
            let (dx, dz) = (q[0] - p[0], q[2] - p[2]);
            let d = f_hypot(dx, dz);
            let rr = f_clamp(d, kn.dome_near, kn.dome_far);
            let (ux, uz) = if d > 1e-4 { (dx / d, dz / d) } else { (0.0, 1.0) };
            let (cx, cz) = (p[0] + rr * ux, p[2] + rr * uz);
            let cd = f_hypot(cx, cz);
            if cd <= kn.arena_in { (cx, cz) } else { (cx * (kn.arena_in / cd), cz * (kn.arena_in / cd)) }
        }
    };
    let coil = f_min(1.0, (sf - 11) as f32 / 4.0);
    let (dr, seed) = (flow_ph(c.clock), 3.7);
    let a0 = f_atan2(p[2] - z, p[0] - x);
    tring(c, x, 0.0, z, 1.6, kn.ring_band, PAL_EMBER, 0.8, seed + 1.0, 32);
    for i in 0..24 {
        let f = i as f32;
        let u = f / 24.0;
        let an = a0 + 6.2832 * if i % 2 == 0 { 0.5 * u } else { 1.0 - 0.5 * u };
        let (cs, s) = (f_cos(an), f_sin(an));
        let hh = 0.55 * (0.7 + 0.3 * crate::fx::paint::tongue01(c, c.clock, f, seed));
        if u <= coil {
            ya_tongue4(c, [x + 1.6 * cs, 0.02, z + 1.6 * s], [0.1 * hh * cs, hh, 0.1 * hh * s], 0.8 * kn.ring_band, 2, 0.95, 100.0 + f + seed, dr + f);
        }
    }
    c.light(x, 0.6, z, 1.0, 0.45, 0.12, 3.0, 0.7, 6);
}

/// port: yama-look.lisp YAMA-BLAZE-IN-LOOK — 爆炎's entry pose: the fire down the edge (f7-10), then a ring of fire running out from
/// the point to 2.5 m by f16, guttering by f21.
pub fn blaze_in_look(c: &mut Ctx, tip: [f32; 3], base: [f32; 3], sf: i64) {
    if !(7..=21).contains(&sf) {
        return;
    }
    let [x0, y0, z0] = base;
    let (tx, tz) = (tip[0], tip[2]);
    let (bx, by, bz) = (tx - x0, tip[1] - y0, tz - z0);
    let (dr, seed) = (flow_ph(c.clock), 3.0 * tx + tz);
    let u = f_min(1.0, (sf - 6) as f32 / 4.0);
    let k = if sf <= 16 { 0.98 } else { 0.98 * ((22 - sf) as f32 / 6.0) };
    if sf <= 16 {
        ya_seg(c, base, [x0 + u * bx, y0 + u * by, z0 + u * bz], 0.05, 0.08, 2, 0.98, 230.0 + seed, dr, PAL_FIRE);
    }
    if sf >= 10 {
        let rr = 0.3 + 2.2 * f_min(1.0, (sf - 10) as f32 / 6.0);
        tring(c, tx, 0.0, tz, rr, 0.07, PAL_EMBER, k, seed + 1.0, 32);
        for i in 0..16 {
            let f = i as f32;
            let an = 0.3927 * f + 0.2 * hash01(f, seed);
            let (cs, s) = (f_cos(an), f_sin(an));
            let hh = (0.75 - 0.15 * rr) * (0.7 + 0.3 * crate::fx::paint::tongue01(c, c.clock, f, seed));
            ya_tongue4(c, [tx + rr * cs, 0.02, tz + rr * s], [0.25 * hh * cs, hh, 0.25 * hh * s], 0.12, 2, k, 240.0 + f + seed, dr + f);
        }
        c.light(tx, 0.5, tz, 1.0, 0.45, 0.12, 3.5, 0.8 * k, 7);
    }
}

/// port: yama-look.lisp %YA-FIST-FIRE — 爆炎 IKKOTSU's fist: a short FIRE burst on the fist V driven along YAW (f9-13).
pub fn fist_fire(c: &mut Ctx, v: [f32; 3], yaw: f32, sf: i64) {
    if !(9..=13).contains(&sf) {
        return;
    }
    let dr = flow_ph(c.clock);
    let k = if sf <= 11 { 0.98 } else { 0.98 * ((14 - sf) as f32 / 3.0) };
    let (fx, fz) = (-f_sin(yaw), -f_cos(yaw));
    for j in 0..6 {
        let f = j as f32;
        let an = 1.0472 * f;
        let l = 0.32 * (0.6 + 0.4 * crate::fx::paint::tongue01(c, c.clock, f, 3.9));
        let (cs, s) = (f_cos(an), f_sin(an));
        ya_tongue(c, v, [l * (fx + 0.45 * cs * fz), l * 0.45 * s, l * (fz - 0.45 * cs * fx)], 0.06, 2, k, 250.0 + f, dr + f, 3, true, PAL_FIRE);
    }
    c.light(v[0], v[1], v[2], 1.0, 0.5, 0.15, 2.5, 0.8 * k, 7);
}
