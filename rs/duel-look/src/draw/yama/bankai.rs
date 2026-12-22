//! port: duel/lisp/yama-look.lisp art batch K1-K5, C, D — the Bankai's looks: the dead of 南 (posed :skeleton bodies, YA-DEAD), the
//! hands, the swarm, the skeleton tower, its topple and shatter, AS3b's ring, the pile; 東's ragged tear and its dust, KYOKKO's lance,
//! 西's flares, 殘日獄衣 as 西's form aura (YAMA-GARB-AT), 西's flame on a charged swing (YAMA-WEST-FLAME), 北's burn, 天地灰尽's white
//! band, the screen split along it and the victim's cinders (YAMA-AS4-LOOK), 南's stance cracks, East's smoke thread.
#![allow(clippy::approx_constant, clippy::excessive_precision, clippy::too_many_arguments)]
use super::{hz_get, Knobs, YaLook};
use crate::draw::fighter::{draw_body, BodyArgs, BodyCtx, FighterLooks, Hide};
use crate::fx::shapes::*;
use crate::fx::stamps::f_atan2;
use crate::fx::vfx::{garb_aura, n_of, t_blob};
use crate::fx::{f_hypot3, vtx, Ctx, Mode};
use crate::rig::{joint_point, pose_fk, Mat4, Proportions, NJ};
use crate::scene::Model;
use duel_data::{Clip, Data, Move};
use duel_sim::components::{Contact, Fighter, Hazard, Phase, State};
use duel_sim::ecs::Entity;
use duel_sim::math::{f_abs, f_cos, f_hypot, f_max, f_min, f_mod, f_sin, f_sqrt};
use duel_sim::state::Match;

// ---------------------------------------------------------------- the dead: posed :skeleton bodies

/// port: yama-look.lisp %YA-PLACE! — every joint matrix of JM (posed at the origin facing yaw 0) turned by AT's yaw and moved to its x y z.
fn place(jm: &mut [Mat4; NJ], at: [f32; 4]) {
    let (c, s) = (f_cos(at[3]), f_sin(at[3]));
    for m in jm.iter_mut() {
        for col in 0..4 {
            let b = 4 * col;
            let (vx, vz) = (m[b], m[b + 2]);
            (m[b], m[b + 2]) = (c * vx + s * vz, c * vz - s * vx);
        }
        m[12] += at[0];
        m[13] += at[1];
        m[14] += at[2];
    }
}

/// port: yama-look.lisp YA-DEAD — one of the dead (the :skeleton body) posed at FRAME (60 Hz, 0-127) of CLIP at AT (x y z yaw); nothing
/// past `*ya-dead-cap*` a frame.
pub fn ya_dead(c: &mut Ctx, fl: &mut FighterLooks, clip: &Clip, frame: i64, at: [f32; 4]) {
    let FighterLooks { ids, kn, toon_y, kits, .. } = fl;
    let yk = &kn.kits.ya;
    if kits.ya.dead_n >= yk.dead_cap {
        return;
    }
    kits.ya.dead_n += 1;
    let (b, pr) = (yk.skeleton.0, &yk.skeleton.1);
    let mut pose = [0.0f32; crate::anim::POSE_N];
    crate::anim::sample(clip, frame.clamp(0, 127) as f32 / 60.0, kn.key_ease, &mut pose);
    let mut jm = [[0.0f32; 16]; NJ];
    pose_fk(&pose, pr, 0.0, 0.0, 0.0, 0.0, b.scale, b.hunch, &mut jm);
    place(&mut jm, at);
    let args = BodyArgs {
        body: b,
        ids: &ids.bodies["skeleton"],
        weapon: None,
        hide: Hide { tags: &[], extra: &[], face: kn.face_hides[0] },
        tint: None,
        rim: None,
        flash: 0.0,
        alpha: 1.0,
        shadow: false,
    };
    draw_body(c.out, &mut BodyCtx { ids, weapon_m: &kn.weapon_m, weapon_r: kn.ji.weapon_r, toon_y }, &jm, 0.0, 0.0, 0.0, &args);
}

/// port: yama-look.lisp %YA-CRACK-STAR — the ground broken round a disc of radius R: an INK ring with an EMBER hairline (PULSE), six
/// radial INK cracks with ember cores.
pub(crate) fn crack_star(c: &mut Ctx, x: f32, z: f32, r: f32, k: f32, pulse: f32, seed: f32) {
    tring(c, x, 0.0, z, r, 0.08, INK + PAL_INK, k, seed + 1.0, 32);
    tring(c, x, 0.006, z, 0.94 * r, 0.022, PAL_EMBER, k * pulse, seed + 2.0, 32);
    for i in 0..6 {
        let f = i as f32;
        let a = 1.0472 * f + hash01(f, seed);
        let (cs, s) = (f_cos(a), f_sin(a));
        let r2 = r * (1.1 + 0.5 * hash01(f, 3.1));
        ground_seg(c, x + 0.3 * r * cs, z + 0.3 * r * s, x + r2 * cs, z + r2 * s, 0.01, 0.045, 1.0, 0.3, seed + f, 0.2, toon_a(INK + PAL_INK, k));
        ground_seg(c, x + 0.3 * r * cs, z + 0.3 * r * s, x + 0.8 * r2 * cs, z + 0.8 * r2 * s, 0.013, 0.012, 1.0, 0.3, seed + f + 9.0, 0.1, toon_a(PAL_EMBER, k * pulse));
    }
}

/// port: yama-look.lisp %YA-GARB-TONGUES — fire licking up a heap of the dead under 西's garb: N FLAME tongues on a heap of base radius R
/// and height H, leaning out; a warm light.
fn garb_tongues(c: &mut Ctx, x: f32, z: f32, r: f32, h: f32, k: f32, sd: f32, n: usize) {
    let fp = flow_ph(c.clock);
    for i in 0..n {
        let fi = i as f32;
        let q = 0.85 * hash01(fi + 3.0, sd);
        let an = 6.2832 * (fi / n as f32) + 0.6 * hash01(fi, sd);
        let (ca, sa) = (f_cos(an), f_sin(an));
        let rr = r * (1.0 - q) * (1.0 + 0.3 * q) + 0.22;
        let y = 0.04 + q * h;
        let ln = (0.5 + 0.45 * crate::fx::paint::tongue01(c, c.clock, fi, 3.1)) * (0.6 + 0.4 * (1.0 - q));
        tongue(c, [x + rr * ca, y, z + rr * sa], [0.4 * ln * ca, ln, 0.4 * ln * sa], 0.11, PAL_FLAME, k, 600.0 + fi, fp + fi, 0.04, 4, 0.3);
    }
    c.light(x, 0.5 * h, z, 1.0, 0.55, 0.25, 2.0 + h, 0.8 * k, 6);
}

/// port: yama-look.lisp YAMA-HANDS-LOOK — 南's hands (L1, the :ya-col): the crack star pulsing through the delay, three of the dead
/// clawing up out of it, dust as they break out, ash as they go; under 西's garb a ring of fire.
pub fn hands_look(c: &mut Ctx, fl: &mut FighterLooks, hz: &Hazard, rdt: f32) {
    let (x, z, r, d, age, life) = (hz.x, hz.z, hz.size, hz.delay, hz.age, hz.life);
    let dr = drawing_no(c.clock, 12.0);
    let seed = x + 3.0 * z;
    let k = if d > 0 { 0.98 } else { f_clamp(0.98 * ((life - age) as f32 / 12.0), 0.0, 0.98) };
    let pulse = if d > 0 {
        if (duel_sim::cl::floor_f32(dr) as i32) % 2 == 0 { 0.98 } else { 0.5 }
    } else {
        0.45
    };
    let fr = if d > 0 { 8 - d } else { 8 + age };
    crack_star(c, x, z, r, k, pulse, seed);
    if hz_get(hz, "garb") > 0 && d <= 0 {
        garb_tongues(c, x, z, 0.8 * r, 0.25, k, seed, 10);
    }
    if fr >= 0 {
        let grab = fl.kn.kits.ya.clips.sk_grab;
        for i in 0..3 {
            let f = i as f32;
            let a = 2.0944 * f + 0.6 * hash01(f, seed);
            let (cs, s) = (f_cos(a), f_sin(a));
            let sink = 0.07 * (age - 18).max(0) as f32 - 0.3;
            ya_dead(c, fl, grab, fr, [x + 0.7 * r * cs, -sink, z + 0.7 * r * s, f_atan2(cs, s)]);
        }
    }
    let c2 = &mut c.em();
    if d <= 0 && age < 5 {
        let n = n_of(c2, 40.0, rdt);
        for _ in 0..n {
            let a = c2.rr(0.0, 6.2832);
            let (vx, vy, vz) = (c2.rr(-0.6, 0.6), c2.rr(0.3, 1.0), c2.rr(-0.6, 0.6));
            let l = c2.rr(0.4, 0.7);
            let s = c2.rr(0.12, 0.22);
            t_blob(c2, x + 0.7 * r * f_cos(a), 0.1, z + 0.7 * r * f_sin(a), vx, vy, vz, l, s, -0.2, 0.25, PAL_DUST);
        }
    }
    if age > 18 {
        let n = n_of(c2, 24.0, rdt);
        for _ in 0..n {
            let px = x + c2.rr(-r, r);
            let py = c2.rr(0.1, 0.7);
            let pz = z + c2.rr(-r, r);
            let vy = c2.rr(0.4, 0.9);
            let l = c2.rr(0.6, 1.0);
            let s = c2.rr(0.04, 0.08);
            t_blob(c2, px, py, pz, 0.0, vy, 0.0, l, s, -0.1, 0.2, PAL_ASH);
        }
    }
    c.light(x, 0.3, z, 1.0, 0.25, 0.15, 2.0, 0.8 * k * pulse, 6);
}

/// port: yama-look.lisp YAMA-SWARM-LOOK — 南's swarm (L2, the :wave): four of the dead crawling abreast, an ASH strip dragged behind.
pub fn swarm_look(c: &mut Ctx, fl: &mut FighterLooks, hz: &Hazard, rdt: f32) {
    let (x, z, w, yaw, age, life) = (hz.x, hz.z, hz.size, hz.yaw, hz.age, hz.life);
    let (fx, fz) = (-f_sin(yaw), -f_cos(yaw));
    let (px, pz) = (-fz, fx);
    let k = f_clamp(0.98 * ((life - age) as f32 / 6.0), 0.0, 0.98);
    let trav = f_min(2.5, 0.1 * age as f32);
    let seed = 7.0 * yaw;
    if trav > 0.1 {
        ground_seg(c, x - trav * fx, z - trav * fz, x + -0.5 * fx, z + -0.5 * fz, 0.012, 0.55 * w, 0.2, 1.0, seed, 0.3, toon_a(INK + PAL_ASH, 0.45 * k));
    }
    let crawl = fl.kn.kits.ya.clips.sk_crawl;
    for i in 0..4 {
        let f = i as f32;
        let u = w * (0.5 * f - 0.75);
        let back = 0.75 + 0.3 * hash01(f, 7.1);
        ya_dead(c, fl, crawl, ((age & !1) + 9 * i).rem_euclid(36), [x + u * px + -back * fx, -0.04, z + u * pz + -back * fz, yaw]);
    }
    let c = &mut c.em();
    let n = n_of(c, 20.0, rdt);
    for _ in 0..n {
        let u = c.rr(-w, w);
        let vy = c.rr(0.2, 0.6);
        let l = c.rr(0.5, 0.9);
        let s = c.rr(0.06, 0.12);
        t_blob(c, x + u * px + -0.6 * fx, 0.1, z + u * pz + -0.6 * fz, 0.0, vy, 0.0, l, s, -0.1, 0.25, PAL_ASH);
    }
}

// ---------------------------------------------------------------- 南's skeleton tower, its topple, the shatter

/// The tower's look literals (yama-look.lisp defconstants with no sim number: +YA-CONE-R1/R2+, +YA-CONE-SC1/SC2+; +YA-TOWER-CUT+ checked
/// against NSc's clip by FK): pinned by tests/yama_look.rs as art.lisp pins them. The sim's (+YA-TOWER-H+, -L2+, -AHEAD+, -RAISE2+,
/// +YA-GARB-S1+ / S2+) are the Knobs' (read from the data).
pub const CONE_R1: f32 = 0.3;
pub const CONE_R2: f32 = 0.39;
pub const CONE_SC1: f32 = 0.75;
pub const CONE_SC2: f32 = 0.9;
pub const TOWER_CUT: i64 = 11;

/// %YA-GSZ: 西's garb size x of the garb level G.
fn gsz(kn: &Knobs, g: i64) -> f32 {
    match g {
        1 => kn.garb_s[0],
        2 => kn.garb_s[1],
        _ => 1.0,
    }
}
/// %YA-TOWER-HGT: the tower's height at level LV under garb level G.
pub fn tower_hgt(kn: &Knobs, lv: i64, g: i64) -> f32 {
    kn.tower_h * (if lv >= 2 { kn.tower_l2 } else { 1.0 }) * gsz(kn, g)
}

/// port: yama-look.lisp %YA-CLIMBER — one of the dead climbing at P along the unit axis A, its arms spread along the unit tangent T:
/// an INK torso with two ASH ribs, two INK arms (PH swings them), an INK skull with one BLOOD eye; HAND: splayed fingers.
fn climber(c: &mut Ctx, p: [f32; 3], a: [f32; 3], t: [f32; 3], sc: f32, k: f32, sd: f32, ph: f32, hand: bool) {
    let ([ox, oy, oz], [ax, ay, az], [tx, ty, tz]) = (p, a, t);
    let (sx, sy, sz) = (ox + 0.32 * sc * ax, oy + 0.32 * sc * ay, oz + 0.32 * sc * az);
    fx_disc(c, ox + 0.18 * sc * ax, oy + 0.18 * sc * ay, oz + 0.18 * sc * az, 0.12 * sc, 0.15, sd, INK + PAL_INK, k, 0.05);
    for b in 0..2 {
        let u = 0.13 + 0.09 * b as f32;
        fx_shard(c, ox + u * sc * ax, oy + u * sc * ay, oz + u * sc * az, tx, ty, tz, 0.22 * sc, 0.016 * sc, 0.05, sd + 1.0 + b as f32, INK + PAL_ASH, k, 0.12);
    }
    for b in 0..2 {
        let sg = if b == 0 { -1.0 } else { 1.0 };
        let w = 0.24 + 0.14 * f_sin(ph + 1.7 * sg);
        let (vx, vy, vz) = (sc * (0.5 * ax + sg * w * tx), sc * (0.5 * ay + sg * w * ty), sc * (0.5 * az + sg * w * tz));
        let l = f_max(0.01, f_sqrt(vx * vx + vy * vy + vz * vz));
        let (dx, dy, dz) = (vx / l, vy / l, vz / l);
        fx_shard(c, sx + 0.4 * vx, sy + 0.4 * vy, sz + 0.4 * vz, dx, dy, dz, l, 0.045 * sc, 0.05, sd + 2.0 + sg, INK + PAL_INK, k, 0.08);
        if hand {
            for g in 0..3 {
                let e = 0.6 * (g as f32 - 1.0);
                let (fx, fy, fz) = (dx + e * tx, dy + e * ty, dz + e * tz);
                let fl = f_max(0.01, f_sqrt(fx * fx + fy * fy + fz * fz));
                let n = 0.15 * sc;
                fx_shard(
                    c,
                    sx + vx + 0.4 * n * (fx / fl),
                    sy + vy + 0.4 * n * (fy / fl),
                    sz + vz + 0.4 * n * (fz / fl),
                    fx / fl,
                    fy / fl,
                    fz / fl,
                    n,
                    0.022 * sc,
                    0.05,
                    sd + 4.0 + sg + g as f32,
                    INK + PAL_INK,
                    k,
                    0.1,
                );
            }
        }
    }
    fx_disc(c, ox + 0.47 * sc * ax, oy + 0.47 * sc * ay, oz + 0.47 * sc * az, 0.12 * sc, 0.08, sd + 6.0, INK + PAL_INK, k, 0.16);
    fx_disc(c, ox + 0.47 * sc * ax + 0.035 * sc * tx, oy + 0.49 * sc * ay + 0.035 * sc * ty, oz + 0.47 * sc * az + 0.035 * sc * tz, 0.034 * sc, 0.0, sd + 7.0, PAL_BLOOD, k, 0.24);
}

/// `*ya-cone*`: %YA-CONE-DRAW's arguments (base x z, the lean's unit direction, the lean, height, base radius, presence, crumble, the
/// climbers' scale, seed, the swarm's swirl, core, the arms' phase, the band LO .. HI drawn, the section's GAP).
#[derive(Clone, Copy)]
struct Cone {
    bx: f32,
    bz: f32,
    ux: f32,
    uz: f32,
    th: f32,
    h: f32,
    r0: f32,
    k: f32,
    crum: f32,
    sc: f32,
    seed: f32,
    swirl: f32,
    core: f32,
    ph: f32,
    lo: f32,
    hi: f32,
    gap: f32,
}

impl Cone {
    /// %YA-CONE!'s positional arguments with LO 0, HI 1e4, GAP 0.
    fn new(bx: f32, bz: f32, ux: f32, uz: f32, th: f32, h: f32, r0: f32, k: f32, crum: f32, sc: f32, seed: f32, swirl: f32, core: f32, ph: f32) -> Cone {
        Cone { bx, bz, ux, uz, th, h, r0, k, crum, sc, seed, swirl, core, ph, lo: 0.0, hi: 1e4, gap: 0.0 }
    }
}

/// port: yama-look.lisp %YA-CONE-DRAW — the heap of the dead: rings of climbers up the leaning axis (the near half), the crown and the
/// bottom with splayed hands, a charcoal core (CORE 1); only LO .. HI drawn; the climbers above (1 - 1.15 CRUM) H fade and drop.
fn cone_draw(c: &mut Ctx, a: &Cone) {
    let Cone { bx, bz, ux, uz, th, h, r0, k, crum, sc, seed, swirl, core, ph, lo, hi, gap } = *a;
    let (s, cc) = (f_sin(th), f_cos(th));
    let (ax, ay, az) = (s * ux, cc, s * uz);
    let (ppx, ppz) = (-uz, ux);
    let (qx, qy, qz) = (cc * ux, -s, cc * uz);
    let e = c.cam.eye;
    let (ex, ez) = (e[0] - bx, e[2] - bz);
    let el = f_max(0.01, f_hypot(ex, ez));
    let dy = 0.34 * sc;
    let yc = h * (1.0 - 1.15 * crum);
    let nr = (h / dy) as i64;
    if h > 0.05 {
        if core > 0.5 && th < 0.3 {
            for j in 0..=((h / (0.4 * sc)) as i64) {
                let y = 0.4 * sc * (0.4 + j as f32);
                let q = f_min(1.0, y / h);
                let r = 0.42 * r0 * (1.0 - q) * (1.0 + 0.3 * q) + 0.06 * sc;
                let kj = if y > yc { k * f_clamp(1.0 - (y - yc) / (0.25 * h), 0.0, 1.0) } else { k };
                if y < h && y >= lo && y < hi && kj > 0.02 {
                    let yl = (y - lo) + gap;
                    fx_disc(c, bx + yl * ax, f_max(0.85 * r, lo + yl * ay), bz + yl * az, r, 0.25, seed + j as f32 + 20.0, INK + PAL_BLACK_SMOKE, kj, 0.0);
                }
            }
        }
        for j in 0..=nr {
            let fj = j as f32;
            let y0 = dy * (0.45 + fj);
            let q0 = f_min(1.0, y0 / h);
            let r = r0 * (1.0 - q0) * (1.0 + 0.3 * q0) + 0.1 * sc;
            let m = (((6.2832 * r) / (0.4 * sc)) as i64).max(1);
            let hand = j == 0 || j >= nr - 1;
            if y0 < h - 0.15 * sc && y0 >= lo && y0 < hi {
                for i in 0..m {
                    let fi = i as f32;
                    let hs = hash01(fi + 7.0 * fj, seed);
                    let an = 6.2832 * ((fi + 0.5 * (j & 1) as f32 + 0.3 * hs) / m as f32) + swirl * (1.0 - q0);
                    let (ca, sa) = (f_cos(an), f_sin(an));
                    let y = y0 + dy * 0.25 * (hs - 0.5);
                    let f = if y > yc { f_clamp((y - yc) / (0.25 * h), 0.0, 1.0) } else { 0.0 };
                    let kf = k * (1.0 - f);
                    let yy = ((y - 0.8 * f) - lo) + gap;
                    let (rx, ry, rz) = (ca * ppx + sa * qx, sa * qy, ca * ppz + sa * qz);
                    if kf > 0.02 && rx * ex + rz * ez > -0.2 * el {
                        climber(
                            c,
                            [bx + yy * ax + r * rx, f_max(0.06, lo + yy * ay + r * ry), bz + yy * az + r * rz],
                            [ax + 0.25 * rx, ay + 0.25 * ry, az + 0.25 * rz],
                            [ca * qx - sa * ppx, ca * qy, ca * qz - sa * ppz],
                            sc * (0.9 + 0.25 * hs),
                            kf,
                            seed + 13.0 * fj + fi,
                            ph + 6.2832 * hs,
                            hand,
                        );
                    }
                }
            }
        }
    }
}

/// port: yama-look.lisp %YA-TOWER-ASH — ash shed off the crumbling band of a heap.
pub(crate) fn tower_ash(c: &mut Ctx, bx: f32, bz: f32, h: f32, r0: f32, crum: f32, rdt: f32) {
    let yc = h * (1.0 - 1.15 * crum);
    let c = &mut c.em();
    let n = n_of(c, 90.0 * crum, rdt);
    for _ in 0..n {
        let y = c.rr(f_max(0.0, yc), h);
        let r = r0 * (1.0 - y / f_max(0.1, h));
        let a = c.rr(0.0, 6.2832);
        let (vx, vy, vz) = (c.rr(-0.4, 0.4), c.rr(-0.6, 0.3), c.rr(-0.4, 0.4));
        let l = c.rr(0.6, 1.1);
        let s = c.rr(0.07, 0.15);
        t_blob(c, bx + r * f_cos(a), y, bz + r * f_sin(a), vx, vy, vz, l, s, 0.3, 0.25, PAL_ASH);
    }
}

/// port: yama-look.lisp %YA-TOWER-BREAK-FX — bones and ash spitting out of the crack at height HB.
fn tower_break_fx(c: &mut Ctx, x: f32, z: f32, hb: f32, fx: f32, fz: f32, r0: f32, th: f32, rdt: f32) {
    let c = &mut c.em();
    let n = n_of(c, 120.0 * f_clamp(1.0 - 1.2 * th, 0.15, 1.0), rdt);
    for _ in 0..n {
        let a = c.rr(0.0, 6.2832);
        let (ca, sa) = (f_cos(a), f_sin(a));
        let vy = c.rr(-0.2, 0.9);
        let l = c.rr(0.5, 0.9);
        let s = c.rr(0.06, 0.13);
        let pal = if c.rnd() < 0.35 { PAL_INK } else { PAL_ASH };
        t_blob(c, x + r0 * ca, hb, z + r0 * sa, 1.4 * ca + 0.8 * fx, vy, 1.4 * sa + 0.8 * fz, l, s, 0.4, 0.25, pal);
    }
}

/// port: yama-look.lisp %YA-TOWER-CUT-FX — NSc's cut: his blade's low sweep across the tower at height HB (an INK smear with an ASH
/// band), CUT frames after the blade crossed it, and the bones spat out of the cut.
fn tower_cut_fx(c: &mut Ctx, x: f32, z: f32, hb: f32, ox: f32, oz: f32, r0: f32, cut: i64) {
    let (dx, dz) = (x - ox, z - oz);
    let r = f_max(0.3, f_hypot(dx, dz));
    let (bx, bz) = (dx / r, dz / r);
    let (rx, rz) = (-bz, bx);
    let al = 0.85f32;
    let (ca, sa) = (f_cos(al), f_sin(al));
    let hd = if cut == 0 { 0.0 } else { -al };
    let (hc, hs) = (f_cos(hd), f_sin(hd));
    let mid = 0.5 * (al + hd);
    let (cm, sm) = (f_cos(mid), f_sin(mid));
    let rm = r / f_max(0.3, f_cos(0.5 * (al - hd)));
    let k = 0.98 * f_clamp(1.0 - cut.max(0) as f32 / 8.0, 0.0, 1.0);
    let y = hb;
    let (x0, z0) = (ox + r * (ca * bx + sa * rx), oz + r * (ca * bz + sa * rz));
    let (x1, z1) = (ox + r * (hc * bx + hs * rx), oz + r * (hc * bz + hs * rz));
    let (xm, zm) = (ox + rm * (cm * bx + sm * rx), oz + rm * (cm * bz + sm * rz));
    fx_crescent(c, [x0, y - 0.06, z0], [x1, y + 0.06, z1], [xm, y, zm], 0.17, true, 0.1, 31.0, INK_CORE, k, 0.9);
    fx_crescent(c, [x0, y - 0.05, z0], [x1, y + 0.07, z1], [xm, y + 0.01, zm], 0.09, false, 0.05, 32.0, INK + PAL_ASH, k, 0.95);
    if cut >= 0 {
        let t = cut as f32 * 0.0167;
        for i in 0..10 {
            let fi = i as f32;
            let (h1, h2, h3) = (hash01(fi, 47.0), hash01(fi + 3.0, 47.0), hash01(fi + 6.0, 47.0));
            let s = 1.8 + 2.6 * h1;
            let u = 2.0 * h2 - 1.0;
            let (vx, vz) = (s * (-0.8 * rx - 0.5 * u * bx), s * (-0.8 * rz - 0.5 * u * bz));
            let vy = 0.8 + 2.2 * h3;
            let (qx, qz) = (x + -0.9 * r0 * rx + vx * t, z + -0.9 * r0 * rz + vz * t);
            let qy = f_max(0.06, (y + vy * t) - 4.9 * t * t);
            let sp = 6.2832 * h1 + 0.7 * cut as f32;
            if i % 4 == 0 {
                fx_disc(c, qx, qy + 0.04, qz, 0.1, 0.08, 40.0 + fi, INK + PAL_INK, k, 0.6);
                fx_disc(c, qx, qy + 0.06, qz, 0.028, 0.0, 41.0 + fi, PAL_BLOOD, k, 0.68);
            } else {
                fx_shard(c, qx, qy, qz, f_cos(sp), 0.4 * f_sin(sp), f_sin(sp), 0.3, 0.035, 0.05, 42.0 + fi, if i % 2 == 0 { INK + PAL_ASH } else { INK + PAL_INK }, k, 0.6);
            }
        }
    }
}

/// The tower's data: its level (absent: 1) and garb level.
fn level_garb(hz: &Hazard) -> (i64, i64) {
    (hz_get(hz, "level").max(1), hz_get(hz, "garb"))
}

/// port: yama-look.lisp YAMA-TOWER-LOOK — 南's tower (the :ya-tower ahead of him): the heap swarming up to its height, the crown's two
/// dead; in NSc his low sweep cuts it at the break and the section above leans toward the victim; crumbling over its last 14 f; under
/// 西's garb taller and on fire. POS the drawn place of a fighter.
pub fn tower_look(c: &mut Ctx, fl: &mut FighterLooks, m: &Match, hz: &Hazard, pos: &dyn Fn(Entity) -> [f32; 3], rdt: f32) {
    let (x, z, age, life) = (hz.x, hz.z, hz.age, hz.life);
    let (lv, g) = level_garb(hz);
    let kn = &fl.kn.kits.ya;
    let gs = gsz(kn, g);
    let since = if lv >= 2 { (kn.tower_raise2 - (life - age)).max(0) } else { -1 };
    let u1 = f_min(1.0, (if since >= 0 { since } else { age }) as f32 / 16.0);
    let e1 = 1.0 - (1.0 - u1) * (1.0 - u1);
    let h = if since >= 0 {
        let h0 = if since == age { 0.0 } else { tower_hgt(kn, 1, g) };
        h0 + (tower_hgt(kn, 2, g) - h0) * e1
    } else {
        tower_hgt(kn, 1, g) * e1
    };
    let big = lv >= 2;
    let (sc, r0) = (gs * if big { CONE_SC2 } else { CONE_SC1 }, gs * if big { CONE_R2 } else { CONE_R1 });
    let crum = f_clamp((14 - (life - age)) as f32 / 14.0, 0.0, 1.0);
    let seed = 3.0 * x + z + 50.0;
    let dr = drawing_no(c.clock, 12.0);
    let (mut fx, mut fz, mut th, mut cut, mut ox, mut oz) = (0.0f32, -1.0f32, 0.0f32, -99i64, x, z);
    let o = hz.owner;
    if m.ents.alive(o)
        && let Some(f) = m.fighter.get(o)
        && let Some(mv) = f.mv.map(|id| duel_sim::fighter::mv(m, id))
        && mv.name == "ya-e-n3c"
    {
        let (q, p) = (pos(duel_sim::fighter::opp_of(m, o)), pos(o));
        let (dx, dz) = (q[0] - x, q[2] - z);
        let d = f_hypot(dx, dz);
        (cut, ox, oz) = (f.sf - TOWER_CUT, p[0], p[2]);
        if cut >= 0 {
            let u = f_clamp(cut as f32 / (mv.s as i64 - TOWER_CUT).max(1) as f32, 0.0, 1.0);
            th = 1.05 * u * u + if u > 0.0 && (duel_sim::cl::floor_f32(dr) as i32) % 2 == 0 { 0.015 } else { 0.0 };
        }
        if d > 0.5 {
            (fx, fz) = (dx / d, dz / d);
        } else {
            let (px, pz) = (x - p[0], z - p[2]);
            let pl = f_max(0.01, f_hypot(px, pz));
            (fx, fz) = (px / pl, pz / pl);
        }
    }
    if cut >= 0 {
        let hb = 0.14 * h;
        cone_draw(c, &Cone { hi: hb, ..Cone::new(x, z, fx, fz, 0.0, h, r0, 0.98, crum, sc, seed, 0.0, 1.0, 0.9 * dr) });
        cone_draw(c, &Cone { lo: hb, gap: 0.15 * h * f_min(1.0, (1 + cut) as f32 / 2.0), ..Cone::new(x, z, fx, fz, th, h, r0, 0.98, crum, sc, seed, 0.0, 0.0, 0.9 * dr) });
        tower_break_fx(c, x, z, hb, fx, fz, r0, th, rdt);
        if cut < 8 {
            tower_cut_fx(c, x, z, hb, ox, oz, r0, cut);
        }
    } else {
        cone_draw(c, &Cone::new(x, z, fx, fz, th, h, r0, 0.98, crum, sc, seed, 1.4 * (1.0 - e1), 1.0, 0.9 * dr));
    }
    if cut < 0 && crum < 0.2 && e1 > 0.6 {
        let grab = fl.kn.kits.ya.clips.sk_grab;
        for b in 0..2 {
            let ya = 3.1416 * b as f32 + 6.2832 * hash01(b as f32, seed);
            ya_dead(c, fl, grab, 40.min(6 * b + if since >= 0 { since } else { age }), [x + 0.12 * f_sin(ya), h - 0.55 * sc, z + 0.12 * f_cos(ya), ya]);
        }
    }
    if age < 10 {
        let c = &mut c.em();
        let n = n_of(c, 50.0, rdt);
        for _ in 0..n {
            let a = c.rr(0.0, 6.2832);
            let vy = c.rr(0.3, 1.2);
            let l = c.rr(0.4, 0.7);
            let s = c.rr(0.12, 0.22);
            t_blob(c, x + r0 * f_cos(a), 0.1, z + r0 * f_sin(a), 0.8 * f_cos(a), vy, 0.8 * f_sin(a), l, s, -0.2, 0.25, PAL_DUST);
        }
    }
    tower_ash(c, x, z, h, r0, crum, rdt);
    c.light(x, 0.5 * h, z, 1.0, 0.2, 0.12, 3.0, 0.6 * (1.0 - crum), 6);
    if g > 0 && cut < 0 && h > 0.3 {
        garb_tongues(c, x, z, r0, h, 0.95 * (1.0 - crum), seed, 22);
    }
}

/// port: yama-look.lisp YAMA-TOPPLE-LOOK — 南's topple (:ya-fall, a line from the tower's base): the heap carried down onto the line,
/// then broken along it: whole dead lying, skulls and bones bouncing, two crawling on, an ASH bed and cloud, an INK crack; fire when
/// fired under the garb.
pub fn topple_look(c: &mut Ctx, fl: &mut FighterLooks, hz: &Hazard, rdt: f32) {
    let (x, z, half, yaw, age) = (hz.x, hz.z, hz.size, hz.yaw, hz.age);
    let (fx, fz) = (-f_sin(yaw), -f_cos(yaw));
    let (px, pz) = (-fz, fx);
    let ll = 2.0 * half;
    let (bx, bz) = (x - half * fx, z - half * fz);
    let big = hz_get(hz, "level").max(1) >= 2;
    let gs = gsz(&fl.kn.kits.ya, hz_get(hz, "tower-garb"));
    let (sc, r0) = (gs * if big { CONE_SC2 } else { CONE_SC1 }, gs * if big { CONE_R2 } else { CONE_R1 });
    let seed = 2.0 * x + z + 70.0;
    let dr = drawing_no(c.clock, 12.0);
    let k = f_clamp(0.98 * ((30 - age) as f32 / 12.0), 0.0, 0.98);
    let hb = 0.14 * ll;
    let crum = 0.6 + 0.4 * f_clamp((age - 2) as f32 / 18.0, 0.0, 1.0);
    cone_draw(c, &Cone { hi: hb, ..Cone::new(bx, bz, fx, fz, 0.0, ll, r0, 0.98, crum, sc, seed, 0.0, 1.0, 0.9 * dr) });
    if age < 2 {
        let th = if age == 0 { 1.25 } else { 1.5 };
        cone_draw(c, &Cone { lo: hb, gap: 0.15 * ll, ..Cone::new(bx, bz, fx, fz, th, ll, r0, 0.98, 0.0, sc, seed, 0.0, 0.0, 0.9 * dr) });
        return;
    }
    let t1 = (age - 2) as f32 / 60.0;
    ground_seg(c, bx, bz, bx + ll * fx, bz + ll * fz, 0.01, 0.95, 1.0, 0.4, seed, 0.3, toon_a(INK + PAL_ASH, 0.6 * k));
    ground_seg(c, bx, bz, bx + ll * fx, bz + ll * fz, 0.014, 0.09, 1.0, 0.3, seed + 1.0, 0.25, toon_a(INK + PAL_INK, k));
    let nb = if big { 6 } else { 4 };
    for i in 0..nb {
        let fi = i as f32;
        let u = ll * (0.12 + 0.8 * (fi / if big { 6.0 } else { 4.0 }) + 0.08 * hash01(fi, seed));
        let v = 0.7 * (2.0 * hash01(fi + 3.0, seed) - 1.0);
        climber(c, [bx + u * fx + v * px, 0.12, bz + u * fz + v * pz], [fx, 0.15, fz], [px, 0.0, pz], 1.1 * sc, k, seed + 9.0 * fi, 0.9 * dr + fi, true);
    }
    for i in 0..(if big { 22 } else { 14 }) {
        let fi = i as f32;
        let u = ll * hash01(fi, seed);
        let v = 0.9 * (2.0 * hash01(fi + 5.0, seed) - 1.0);
        let vy = 1.2 + 2.2 * hash01(fi + 9.0, seed);
        let y0 = 0.1 + 0.6 * r0 * (1.0 - u / ll);
        let y = f_max(0.07, (y0 + vy * t1) - 4.9 * t1 * t1);
        let (cx, cz) = (bx + u * fx + v * px, bz + u * fz + v * pz);
        let sp = 6.2832 * hash01(fi + 2.0, seed) + 0.5 * age.min(14) as f32;
        if i % 3 == 0 {
            fx_disc(c, cx, y + 0.05, cz, 0.12 * sc, 0.08, seed + fi + 30.0, INK + PAL_INK, k, 0.12);
            fx_disc(c, cx + 0.03 * px, y + 0.07, cz + 0.03 * pz, 0.032 * sc, 0.0, seed + fi + 31.0, PAL_BLOOD, k, 0.2);
        } else {
            fx_shard(c, cx, y, cz, f_cos(sp) * fx, 0.3 * f_sin(sp), f_cos(sp) * fz, 0.36 * sc, 0.04 * sc, 0.05, seed + fi + 32.0, if i % 3 == 1 { INK + PAL_INK } else { INK + PAL_ASH }, k, 0.1);
        }
    }
    if age < 26 {
        let crawl = fl.kn.kits.ya.clips.sk_crawl;
        for b in 0..2i64 {
            let (s, side) = (ll * (0.45 + 0.35 * b as f32), if b == 0 { 0.4 } else { -0.35 });
            ya_dead(c, fl, crawl, ((age & !1) + 11 * b).rem_euclid(36), [bx + s * fx + side * px, -0.03 * (age - 16).max(0) as f32, bz + s * fz + side * pz, yaw]);
        }
    }
    if age < 9 {
        let c = &mut c.em();
        let n = n_of(c, 90.0, rdt);
        for _ in 0..n {
            let u = c.rr(0.0, ll);
            let v = c.rr(-1.0, 1.0);
            let vy = c.rr(0.4, 1.8);
            let l = c.rr(0.6, 1.1);
            let s = c.rr(0.1, 0.2);
            t_blob(c, bx + u * fx + v * px, 0.15, bz + u * fz + v * pz, 1.2 * v * px, vy, 1.2 * v * pz, l, s, -0.2, 0.25, PAL_ASH);
        }
    }
    if hz_get(hz, "garb") > 0 {
        let fp = flow_ph(c.clock);
        for i in 0..14 {
            let fi = i as f32;
            let u = ll * (0.04 + 0.065 * fi + 0.03 * hash01(fi, seed));
            let v = 0.8 * (2.0 * hash01(fi + 7.0, seed) - 1.0);
            let ln = (0.6 + 0.4 * crate::fx::paint::tongue01(c, c.clock, fi, 2.3)) * f_min(1.0, 2.0 * k);
            tongue(c, [bx + u * fx + v * px, 0.08, bz + u * fz + v * pz], [0.15 * ln * fx, ln, 0.15 * ln * fz], 0.12, PAL_FLAME, k, 620.0 + fi, fp + fi, 0.04, 4, 0.3);
        }
        c.light(bx + 0.5 * ll * fx, 0.5, bz + 0.5 * ll * fz, 1.0, 0.55, 0.25, 1.0 + ll, 0.8 * k, 6);
    }
}

/// port: yama-look.lisp YAMA-SHATTER-LOOK — 南's shatter (the SA's :fx): the heap bursting, its dead flung forward over the fan, streaks
/// behind them, down by age 14, ash from 18 to 30.
pub fn shatter_look(c: &mut Ctx, kn: &Knobs, hz: &Hazard, rdt: f32) {
    let (x, z, sz, yaw, age) = (hz.x, hz.z, hz.size, hz.yaw, hz.age);
    let (fx, fz) = (-f_sin(yaw), -f_cos(yaw));
    let (ox, oz) = (x - sz * fx, z - sz * fz);
    let rng = 2.0 * sz;
    let (bx, bz) = (ox + kn.tower_ahead * fx, oz + kn.tower_ahead * fz);
    let seed = 5.0 * x + z + 90.0;
    let dr = drawing_no(c.clock, 12.0);
    let tt = f_min(1.0, (1 + age) as f32 / 7.0);
    let e = 1.0 - (1.0 - tt) * (1.0 - tt) * (1.0 - tt);
    let tp = f_min(1.0, age as f32 / 7.0);
    let ep = 1.0 - (1.0 - tp) * (1.0 - tp) * (1.0 - tp);
    let land = f_clamp((age - 8) as f32 / 6.0, 0.0, 1.0);
    let k = f_clamp(0.98 * ((30 - age) as f32 / 12.0), 0.0, 0.98);
    let (lv, g) = level_garb(hz);
    let gs = gsz(kn, g);
    if age < 4 {
        let u = 0.25 * age as f32;
        let (r0, sc) = (gs * if lv >= 2 { CONE_R2 } else { CONE_R1 }, gs * if lv >= 2 { CONE_SC2 } else { CONE_SC1 });
        cone_draw(c, &Cone::new(bx, bz, fx, fz, 0.0, tower_hgt(kn, lv, g) * (1.0 - u), r0, 0.98, 0.35 + 0.65 * u, sc, seed, 0.0, 1.0, 0.9 * dr));
    }
    for i in 0..24 {
        let fi = i as f32;
        let an = 0.5 * (2.0 * hash01(fi, seed) - 1.0);
        let (ca, sa) = (f_cos(an), f_sin(an));
        let (dx, dz) = (ca * fx - sa * fz, sa * fx + ca * fz);
        let r1 = 3.4 + (rng - 3.6) * hash01(fi + 4.0, seed);
        let (r, rp) = (2.1 + (r1 - 2.1) * e, 2.1 + (r1 - 2.1) * ep);
        let y0 = 0.4 + 2.2 * hash01(fi + 7.0, seed);
        let yf = y0 * (1.0 - 0.5 * e) + 0.9 * f_sin(3.1416 * e);
        let y = yf * (1.0 - land) + 0.08 * land;
        let (cx, cz) = (ox + r * dx, oz + r * dz);
        let sp = 6.2832 * hash01(fi + 2.0, seed) + 0.45 * age.min(14) as f32;
        if age < 6 && (r - rp) > 0.05 {
            fx_shard(c, ox + 0.5 * (r + rp) * dx, y, oz + 0.5 * (r + rp) * dz, dx, 0.0, dz, 1.6 * (r - rp), 0.02, 0.05, seed + fi + 40.0, INK + PAL_INK, 0.7 * k, 0.05);
        }
        if i < 6 {
            climber(c, [cx, y, cz], [f_cos(sp) * dx, f_sin(sp), f_cos(sp) * dz], [-dz, 0.0, dx], 1.0, k, seed + 9.0 * fi, 0.9 * dr + fi, true);
        } else if i < 14 {
            fx_disc(c, cx, y + 0.05, cz, 0.12, 0.08, seed + fi + 30.0, INK + PAL_INK, k, 0.12);
            fx_disc(c, cx - 0.03 * dz, y + 0.07, cz + 0.03 * dx, 0.032, 0.0, seed + fi + 31.0, PAL_BLOOD, k, 0.2);
        } else {
            fx_shard(c, cx, y, cz, f_cos(sp) * dx, f_sin(sp), f_cos(sp) * dz, 0.36, 0.04, 0.05, seed + fi + 32.0, if i % 2 == 0 { INK + PAL_INK } else { INK + PAL_ASH }, k, 0.1);
        }
    }
    let c = &mut c.em();
    if age < 4 {
        let n = n_of(c, 160.0, rdt);
        for _ in 0..n {
            let an = c.rr(-0.5, 0.5);
            let (ca, sa) = (f_cos(an), f_sin(an));
            let sp = c.rr(2.0, 7.0);
            let py = c.rr(0.3, 2.4);
            let vy = c.rr(-0.3, 1.0);
            let l = c.rr(0.4, 0.8);
            let s = c.rr(0.1, 0.22);
            t_blob(c, bx, py, bz, sp * (ca * fx - sa * fz), vy, sp * (sa * fx + ca * fz), l, s, -0.2, 0.25, PAL_ASH);
        }
    }
    if (18..30).contains(&age) {
        let n = n_of(c, 40.0, rdt);
        for _ in 0..n {
            let an = c.rr(-0.5, 0.5);
            let rr = c.rr(3.4, rng);
            let vy = c.rr(0.3, 0.8);
            let l = c.rr(0.6, 1.0);
            let s = c.rr(0.05, 0.1);
            t_blob(c, ox + rr * (f_cos(an) * fx - f_sin(an) * fz), 0.1, oz + rr * (f_sin(an) * fx + f_cos(an) * fz), 0.0, vy, 0.0, l, s, -0.1, 0.2, PAL_ASH);
        }
    }
}

/// port: yama-look.lisp YAMA-AS3B-LOOK — AS3b's tower round him (the :ya-col at the victim): the crack star and a hollow heap swarming
/// up round him, crumbling; under 西's garb, fire up it.
pub fn as3b_look(c: &mut Ctx, hz: &Hazard, rdt: f32) {
    let (x, z, r, age, life) = (hz.x, hz.z, hz.size, hz.age, hz.life);
    let u = f_min(1.0, (2 + age) as f32 / 7.0);
    let h = 2.4 * (1.0 - (1.0 - u) * (1.0 - u));
    let crum = f_clamp((10 - (life - age)) as f32 / 10.0, 0.0, 1.0);
    let seed = x + 3.0 * z + 110.0;
    let dr = drawing_no(c.clock, 12.0);
    crack_star(c, x, z, r, 0.98 * (1.0 - crum), 0.45, seed);
    cone_draw(c, &Cone::new(x, z, 0.0, -1.0, 0.0, h, 0.75 * r, 0.98, crum, 0.8, seed, 1.4 * (1.0 - u), 0.0, 0.9 * dr));
    tower_ash(c, x, z, h, 0.75 * r, crum, rdt);
    if hz_get(hz, "garb") > 0 {
        garb_tongues(c, x, z, 0.75 * r, h, 0.95 * (1.0 - crum), seed, 16);
    }
}

/// port: yama-look.lisp YAMA-PILE-LOOK — 南's pile (AS3c): three of the dead clawing in, three charcoal heaps sliding in and climbing,
/// the crest with a skull, the mound bursting to ash from 16 f.
pub fn pile_look(c: &mut Ctx, fl: &mut FighterLooks, hz: &Hazard, rdt: f32) {
    let (x, z, r, age) = (hz.x, hz.z, hz.size, hz.age);
    let seed = x + 5.0 * z;
    let u = f_min(1.0, (2 + age) as f32 / 8.0);
    let k = f_clamp(0.98 * ((30 - age) as f32 / 14.0), 0.0, 0.98);
    tring(c, x, 0.0, z, r, 0.07, INK + PAL_INK, k, seed + 1.0, 32);
    if age < 6 {
        tring(c, x, 0.006, z, 0.95 * r, 0.02, PAL_EMBER, 0.9, seed + 2.0, 32);
    }
    if hz_get(hz, "garb") > 0 {
        garb_tongues(c, x, z, 0.6 * r, 1.5 * u, k, seed, 12);
    }
    let grab = fl.kn.kits.ya.clips.sk_grab;
    for i in 0..3 {
        let f = i as f32;
        let a = 0.5 + 2.0944 * f;
        let (cs, s) = (f_cos(a), f_sin(a));
        let rr = r * (1.0 - 0.6 * u);
        if age < 18 {
            ya_dead(c, fl, grab, 8 + age, [x + 0.85 * r * cs, -0.05 * (age - 10).max(0) as f32, z + 0.85 * r * s, f_atan2(cs, s)]);
        }
        for j in 0..3 {
            let g = j as f32;
            let hh = u * (0.3 + 0.5 * g);
            fx_disc(c, x + (rr - 0.25 * g) * cs, hh, z + (rr - 0.25 * g) * s, 0.34 - 0.06 * g, 0.2, seed + f + g, if j % 2 == 0 { INK + PAL_BLACK_SMOKE } else { INK + PAL_INK }, k, -1.0);
        }
    }
    if u > 0.7 {
        fx_disc(c, x, 1.35 * u, z, 0.36, 0.2, seed + 7.0, INK + PAL_INK, k, -1.0);
        fx_disc(c, x, 1.68 * u, z, 0.13, 0.08, seed + 8.0, INK + PAL_INK, k, 0.2);
        fx_disc(c, x - 0.045, 0.02 + 1.68 * u, z, 0.022, 0.0, seed + 9.0, PAL_BLOOD, k, 0.35);
        fx_disc(c, x + 0.045, 0.02 + 1.68 * u, z, 0.022, 0.0, seed + 10.0, PAL_BLOOD, k, 0.35);
    }
    if (16..24).contains(&age) {
        let c = &mut c.em();
        let n = n_of(c, 120.0, rdt);
        for _ in 0..n {
            let a = c.rr(0.0, 6.2832);
            let sp = c.rr(1.0, 3.0);
            let py = c.rr(0.3, 1.6);
            let vy = c.rr(0.3, 1.5);
            let l = c.rr(0.6, 1.0);
            let s = c.rr(0.08, 0.16);
            t_blob(c, x, py, z, sp * f_cos(a), vy, sp * f_sin(a), l, s, -0.2, 0.25, PAL_ASH);
        }
    }
}

// ---------------------------------------------------------------- 殘日獄衣 and the moves' own looks

/// STYLE_OIL §6.4 (the user, 2026-12-21: 「殘日獄衣減少平常跟 NS2a 的火焰大小」, 「縮成 0.7 倍」): with PAINT FLAKES on, the garb's sizes at
/// levels 0 and 1 x this (`*YA-GARB-SIZES*` [0.6, 1.0, 1.4] → [0.42, 0.7, 1.4]); off, the key's sizes.
const GARB_SMALL: f32 = 0.7;

/// port: yama-look.lisp YAMA-GARB-K — 西's garb K now for fighter F: through NSa level 0 -> 1, through NSb 1 -> 2, NSc 2, else the charge
/// his string carries; never under GARB, his garb level. Returns (K, the level 0 .. 2); SMALL: `GARB_SMALL` at levels 0 and 1.
fn garb_k(m: &Match, kn: &Knobs, f: &Fighter, garb: i64, small: bool) -> (f32, f32) {
    let mv = duel_sim::fighter::current_move(f).map(|id| duel_sim::fighter::mv(m, id));
    let cm = f.charge_mult;
    let fr = |mv: &Move| f_min(1.0, f.sf as f32 / mv.s.max(1) as f32);
    let lv = f_max(
        garb as f32,
        match mv {
            Some(mv) if mv.name == "ya-e-n2a" => fr(mv),
            Some(mv) if mv.name == "ya-e-n2b" => 1.0 + fr(mv),
            Some(mv) if mv.name == "ya-e-n2c" => 2.0,
            _ => {
                if cm >= 1.65 {
                    2.0
                } else if cm >= 1.35 {
                    1.0
                } else {
                    0.0
                }
            }
        },
    );
    let s = if small { GARB_SMALL } else { 1.0 };
    let sz = [s * kn.garb_sizes[0], s * kn.garb_sizes[1], kn.garb_sizes[2]];
    (if lv <= 1.0 { sz[0] + lv * (sz[1] - sz[0]) } else { sz[1] + (lv - 1.0) * (sz[2] - sz[1]) }, lv)
}

/// port: yama-look.lisp YA-GARB / YA-GARB-DRAW — 殘日獄衣 at his feet (X Z), K its presence or flare, bent back by the trailing lean
/// in `*ya-garb-args*` [3] [4], the wings flat by [5]; ROBE (0 .. 1) how far it is the robe (STYLE_OIL §6.4), BACK the unit behind him.
#[allow(clippy::too_many_arguments)]
pub fn ya_garb(c: &mut Ctx, ya: &mut YaLook, kn: &Knobs, x: f32, z: f32, k: f32, robe: f32, back: [f32; 2]) {
    (ya.garb_args[0], ya.garb_args[1], ya.garb_args[2]) = (x, z, k);
    let a = ya.garb_args;
    garb_aura(c, a[0], 0.0, a[1], kn.garb_h, a[2], ya.rdt, Some([a[3], a[4]]), Some(a[5]), Some((robe, back)));
}

/// port: yama-look.lisp YAMA-GARB-AT — 西's form aura: 殘日獄衣 on the floor under his pelvis (JM), its K by 西's charge or GARB level.
/// STYLE_OIL §6.4: smaller with PAINT FLAKES on; from level 1 (NSb, the user: 「NS2b 跟毀魂技不再以束狀，而是增大面積並向後飛散變成類似袍子的造型」)
/// turning into the robe, a whole robe at level 2 (NSc, the second charge carried, GARB 2: 「也維持袍子」), YAW his facing; on his side's
/// aura clock (calm, or full in a moment of force).
#[allow(clippy::too_many_arguments)]
pub fn garb_at(c: &mut Ctx, m: &Match, ya: &mut YaLook, kn: &Knobs, jm: &[Mat4; NJ], f: &Fighter, garb: i64, yaw: f32) {
    let v = joint_point(&jm[kn.ji.pelvis], [0.0; 3]);
    let flakes = c.fx.paint_mesh != 0;
    let (k, lv) = garb_k(m, kn, f, garb, flakes);
    let robe = if flakes { f_max(0.0, f_min(1.0, lv - 1.0)) } else { 0.0 };
    let real = c.clock;
    if flakes {
        c.clock = c.fx.flow_clock[(f.side as usize).min(1)];
    }
    ya_garb(c, ya, kn, v[0], v[2], k, robe, [-duel_sim::math::fwd_x(yaw), -duel_sim::math::fwd_z(yaw)]);
    c.clock = real;
}

/// port: yama-look.lisp %YA-FLARE — 西's flare at his feet: the molten ring on the burn's 2 m edge and a white-hot ring on the pulse's
/// first two frames.
fn flare(c: &mut Ctx, x: f32, z: f32, u: f32, k: f32, seed: f32) {
    tring(c, x, 0.0, z, 2.0, 0.06, PAL_FLAME, k, seed + 3.0, 32);
    if u < 2.0 {
        tring(c, x, 0.01, z, 2.0, 0.025, PAL_HIT, 0.98, seed + 4.0, 32);
        tring(c, x, 0.01, z, 0.45, 0.05, PAL_HIT, 0.98, seed + 5.0, 32);
    }
}

/// %YA-TENT: 東's tear's rhombus profile at C (0 at both ends, 1 at the middle).
pub(crate) fn tent(c: f32) -> f32 {
    f_max(0.0, 1.0 - f_abs(2.0 * c - 1.0))
}

/// port: yama-look.lisp YAMA-TEAR — 東's void as a ragged rhombus of flat ink on the floor from (AX AZ) LEN m along (FX FZ), W m to each
/// side at its widest, G opening it out; a pure function of SEED (one toon fan shape, presence lane PK).
pub fn tear(c: &mut Ctx, ax: f32, az: f32, fx: f32, fz: f32, len: f32, w: f32, g: f32, n: usize, seed: f32, pk: f32) {
    let (px, pz) = (-fz, fx);
    let nn = 2 * n;
    let dn = nn as f32;
    let e = w * (1.0 - (1.0 - g) * (1.0 - g));
    let ns = 1.0 + f_mod(f_abs(seed), 900.0);
    let side_pt = |j: usize, sk: usize, cp: f32| -> (f32, f32) {
        let f = j as f32 + 53.0 * sk as f32;
        let t = if 0 < j && j < nn { j as f32 / dn + ((if j.is_multiple_of(2) { 0.6 } else { 0.9 }) * (hash01(f, seed) - 0.5)) / dn } else { j as f32 / dn };
        let h = hash01(f + 211.0, seed);
        let wv = e * (if t < cp { t / cp } else { f_max(0.0, (1.0 - t) / (1.0 - cp)) }) * (0.9 + 0.1 * f_sin(14.0 * t + seed + 2.1 * sk as f32));
        let s = len * t;
        let l = if j == 0 || j == nn {
            0.0
        } else if j.is_multiple_of(2) {
            wv * (0.92 - 0.45 * h * h * h)
        } else {
            wv * (1.0 + 0.25 * h * h * h)
        };
        (s, l)
    };
    // (N at most 18: the 東 Kikon's YAMA-HIGASHI-LOOK; the moves' tears use 16 or fewer)
    let mut pts = [(0.0f32, 0.0f32); 2 * (2 * 18 + 1)];
    let cps = [0usize, 1].map(|sk| 0.44 + 0.12 * hash01(700.0 + sk as f32, seed));
    for sk in 0..2 {
        for j in 0..=nn {
            pts[sk * (nn + 1) + j] = side_pt(j, sk, cps[sk]);
        }
    }
    let Some(v) = c.verts(Mode::Toon, 24 * n) else { return };
    let mut put = |s: f32, l: f32, h: f32, u: f32| vtx(v, ax + s * fx + l * px, 0.012, az + s * fz + l * pz, u - 2.0, 2.0 + 0.7 * s, h, ns, 0.14, pk);
    for sk in 0..2 {
        let sg = if sk == 0 { 1.0 } else { -1.0 };
        for j in 0..nn {
            let ((s0, l0), (s1, l1)) = (pts[sk * (nn + 1) + j], pts[sk * (nn + 1) + j + 1]);
            put(s0, 0.0, 0.0, 0.0);
            put(s0, sg * l0, 1.0, 0.4 * sg);
            put(s1, sg * l1, 1.0, 0.4 * sg);
            put(s0, 0.0, 0.0, 0.0);
            put(s1, sg * l1, 1.0, 0.4 * sg);
            put(s1, 0.0, 0.0, 0.0);
        }
    }
}

/// port: yama-look.lisp %YA-TEAR-DUST — the dust kicked up as 東's tear splits the floor: N low DUST puffs thrown out sideways, two
/// grains of grit each; a pure function of AGE and SEED.
pub fn tear_dust(c: &mut Ctx, ax: f32, az: f32, fx: f32, fz: f32, len: f32, w: f32, age: i64, run: i64, n: usize, sz: f32, sd: f32) {
    let q = sz / 0.16;
    let (age, run, dn) = (age as f32, run as f32, n as f32);
    let (nx, nz) = (-fz, fx);
    for i in 0..n {
        let fi = i as f32;
        let (h1, h2, h3, h4) = (hash01(fi, sd), hash01(fi + 31.0, sd), hash01(fi + 57.0, sd), hash01(fi + 83.0, sd));
        let cc = 0.06 + 0.88 * ((fi + h1) / dn);
        let sg = if i % 2 == 0 { 1.0 } else { -1.0 };
        let a = age - run * cc;
        let life = 12.0 + 6.0 * h2;
        let t = (a + 1.0) / life;
        if a >= 0.0 && t < 1.0 {
            let m = 1.0 - t;
            let e = 1.0 - m * m * m;
            let lat = sg * (w * tent(cc) * (0.5 + 0.5 * h3) + q * (0.35 + 0.55 * h4) * e);
            let u = cc * len + q * 0.4 * (h3 - 0.5) * e;
            let r = sz * (0.7 + 0.8 * e) * (0.55 + 0.9 * h1);
            let y = 0.04 + q * (0.15 + 0.35 * h2) * e + 0.6 * r;
            let k = 0.92 * f_clamp(m / 0.45, 0.0, 1.0);
            fx_disc(c, ax + u * fx + lat * nx, y, az + u * fz + lat * nz, r, 0.25, sd + 100.0 + fi, INK + PAL_DUST, k, -1.0);
        }
        for j in 0..2 {
            let fj = 2.0 * fi + j as f32;
            let (g1, g2) = (hash01(fj + 7.0, sd), hash01(fj + 13.0, sd));
            let ts = a / 60.0;
            let vo = sg * q * (2.5 + 2.0 * g1);
            let va = 0.8 * (g2 - 0.5) * q;
            let vy = q * (2.0 + 1.5 * g2);
            let gy = 0.05 + (vy * ts - 4.9 * ts * ts);
            if a >= 0.0 && ts < 0.4 && gy > 0.03 {
                let l0 = sg * w * tent(cc) * 0.8;
                let lat = l0 + vo * ts;
                let u = cc * len + va * ts;
                let dy = vy - 9.8 * ts;
                let dl = f_max(1e-3, f_sqrt(vo * vo + va * va + dy * dy));
                fx_shard(
                    c,
                    ax + u * fx + lat * nx,
                    gy,
                    az + u * fz + lat * nz,
                    (vo * nx + va * fx) / dl,
                    dy / dl,
                    (vo * nz + va * fz) / dl,
                    q * (0.08 + 0.06 * g1),
                    0.022 * q,
                    0.05,
                    sd + 200.0 + fj,
                    if j % 2 == 0 { INK + PAL_INK } else { INK + PAL_ASH },
                    0.95 * f_clamp((0.4 - ts) / 0.1, 0.0, 1.0),
                    0.1,
                );
            }
        }
    }
}

/// port: yama-look.lisp YAMA-BK-CODE — YAMA-BK-MOVES's code for the Bankai move MV, or 0.
pub fn bk_code(mv: &Move) -> i64 {
    match mv.name.as_str() {
        "ya-e-n1a" => 1,
        "ya-e-n1c" => 2,
        "ya-e-as1" => 3,
        "ya-e-n2a" => 4,
        "ya-e-n2b" => 5,
        "ya-e-as2b" => 6,
        _ => 0,
    }
}

/// port: yama-look.lisp YAMA-BK-MOVES — the Bankai moves' own looks at his feet POS facing YAW, frame SF of the move CODE: 1 KYOKKO's
/// lance, 2 KYOKUJITSUJIN's slit and ragged void (to the hit capsule's end of MV), 3 AS1's notch (x1.2 / x1.4 at the charge level LV),
/// 4 / 5 NSa / NSb's white-hot flash, 6 the throw's flare. RDT: the ash.
pub fn bk_moves(c: &mut Ctx, pos: [f32; 3], yaw: f32, code: i64, sf: i64, rdt: f32, mv: &Move, lv: i64) {
    let (x, z) = (pos[0], pos[2]);
    let (fx, fz) = (-f_sin(yaw), -f_cos(yaw));
    let (px, pz) = (-fz, fx);
    let dr = drawing_no(c.clock, 12.0);
    let sd = ((duel_sim::cl::floor_f32(dr) as i32).rem_euclid(5)) as f32;
    let seed = 3.0 * x + z;
    match code {
        1 => {
            if (20..=25).contains(&sf) {
                let k = if sf <= 22 { 0.98 } else { 0.98 * ((26 - sf) as f32 / 4.0) };
                let (x0, z0, x1, z1) = (x + 0.2 * fx, z + 0.2 * fz, x + 4.6 * fx, z + 4.6 * fz);
                let bc = [0.5 * (x0 + x1), 1.12, 0.5 * (z0 + z1)];
                fx_crescent(c, [x0, 1.1, z0], [x1, 1.1, z1], bc, 0.1, false, 0.06, 30.0 + sd, PAL_EMBER, k, 0.2);
                fx_crescent(c, [x0, 1.1, z0], [x1, 1.1, z1], bc, 0.03, false, 0.03, 35.0 + sd, PAL_HIT, k, 0.24);
                fx_disc(c, x1, 1.1, z1, 0.3, 0.1, 40.0 + sd, INK + PAL_INK, k, 0.1);
                fx_disc(c, x1, 1.1, z1, 0.2, 0.1, 41.0 + sd, PAL_EMBER, k, 0.14);
                c.light(x1, 1.1, z1, 1.0, 0.4, 0.25, 4.0, 1.6 * k, 7);
            }
        }
        2 | 3 => {
            let s = if code == 2 { 18 } else { 10 };
            let v = (code == 2).then(|| mv.hits[0].vols[0]);
            let gk = match lv {
                1 => 1.2,
                2 => 1.4,
                _ => 1.0,
            };
            let (len, hw) = match v {
                Some(v) => (v[2], v[4]),
                None => (gk * 1.6, gk * 0.3),
            };
            if sf >= s && sf < s + 4 {
                fx_crescent(c, [x + 0.5 * fx, 2.3, z + 0.5 * fz], [x + 1.6 * fx, 0.05, z + 1.6 * fz], [x + 1.5 * fx, 1.6, z + 1.5 * fz], 0.1, false, 0.1, 50.0 + sd, PAL_HIT, 0.98, 0.3);
            }
            if sf >= s {
                let k = if sf < s + 20 { 0.98 } else { f_clamp(0.98 * ((s + 31 - sf) as f32 / 11.0), 0.0, 0.98) };
                let g = f_min(1.0, (1 + sf - s) as f32 / 4.0);
                let w = (if v.is_some() { 0.95 } else { 1.05 }) * hw;
                let (n, tseed) = if code == 2 { (14, 32.0) } else { (5, 46.0) };
                tear(c, x + 0.2 * fx, z + 0.2 * fz, fx, fz, len - 0.2, w, g, n, tseed, toon_a_fan(INK + PAL_INK, k));
                if sf < s + 20 {
                    tear_dust(c, x + 0.2 * fx, z + 0.2 * fz, fx, fz, len - 0.2, w, sf - s, 0, if code == 2 { 14 } else { 4 }, 0.16, tseed);
                }
                let c = &mut c.em();
                let n = n_of(c, if sf < s + 20 { 18.0 } else { 60.0 }, rdt);
                for _ in 0..n {
                    let u = c.rr(0.2, len);
                    let v = w * tent((u - 0.2) / (len - 0.2)) * c.rr(-0.9, 0.9);
                    let py = c.rr(0.6, 1.6);
                    let vy = c.rr(-0.9, -0.4);
                    let l = c.rr(0.8, 1.2);
                    let s = c.rr(0.04, 0.08);
                    t_blob(c, x + u * fx + v * px, py, z + u * fz + v * pz, 0.0, vy, 0.0, l, s, 0.2, 0.2, PAL_ASH);
                }
            }
        }
        4 | 5 => {
            let u = sf - if code == 4 { 16 } else { 14 };
            if (0..=1).contains(&u) {
                tring(c, x, 0.01, z, 2.0, 0.025, PAL_HIT, 0.98, seed + 4.0, 32);
                tring(c, x, 0.01, z, 0.45, 0.05, PAL_HIT, 0.98, seed + 5.0, 32);
            }
        }
        6 if (12..=21).contains(&sf) => flare(c, x, z, (sf - 12) as f32, f_clamp(0.98 * ((22 - sf) as f32 / 6.0), 0.0, 0.98), seed),
        _ => {}
    }
}

// ---------------------------------------------------------------- 天地灰尽's band, split and ash (art batch D)

/// +YA-AS4-LIFE+, +YA-BAND-AHEAD+.
const AS4_LIFE: i64 = 66;
const BAND_AHEAD: f32 = 1.9;

/// port: yama-look.lisp YA-ASH-LEVEL — the victim's ash level 0-7 AGE frames after the hit.
pub fn ash_level(age: i64) -> i64 {
    if !(2..AS4_LIFE).contains(&age) {
        0
    } else if age < 9 {
        age - 1
    } else if age < 54 {
        7
    } else {
        (7 - (7 * (age - 53)).div_euclid(12)).max(0)
    }
}

/// port: yama-look.lisp YA-AS4-AGE — frames since side SIDE's last noted 天地灰尽 hit, or -1.
pub fn as4_age(m: &Match, ya: &YaLook, side: usize) -> i64 {
    let tk = ya.as4_hit[1 + 2 * side];
    if tk < 0 {
        -1
    } else {
        let a = m.match_tick - tk;
        if a < 0 { -1 } else { a }
    }
}

/// port: yama-look.lisp %YA-BAND — a flat toon band standing across the line (X Z) -+ W (UX UZ), its lower edge rising from Y0 by RISE,
/// BW tall; 8 panels.
fn band(c: &mut Ctx, x: f32, z: f32, ux: f32, uz: f32, w: f32, y0: f32, rise: f32, bw: f32, pal: f32, k: f32, seed: f32) {
    let (pk, sd) = (toon_a(pal, k), -1.0 - f_abs(seed));
    let Some(v) = c.verts(Mode::Toon, 48) else { return };
    for i in 0..8 {
        let u0 = 0.125 * i as f32;
        let u1 = u0 + 0.125;
        let (a, b) = (w * (2.0 * u0 - 1.0), w * (2.0 * u1 - 1.0));
        let (x0, z0, x1, z1) = (x + a * ux, z + a * uz, x + b * ux, z + b * uz);
        let (ya, yb) = (y0 + u0 * rise, y0 + u1 * rise);
        let (h0, h1) = (1.0 - 0.6 * u0, 1.0 - 0.6 * u1);
        vtx(v, x0, ya, z0, -1.0, 0.0, h0, sd, 0.12, pk);
        vtx(v, x1, yb, z1, -1.0, 0.0, h1, sd, 0.12, pk);
        vtx(v, x1, yb + bw, z1, 1.0, 0.0, h1, sd, 0.12, pk);
        vtx(v, x0, ya, z0, -1.0, 0.0, h0, sd, 0.12, pk);
        vtx(v, x1, yb + bw, z1, 1.0, 0.0, h1, sd, 0.12, pk);
        vtx(v, x0, ya + bw, z0, 1.0, 0.0, h0, sd, 0.12, pk);
    }
}

/// port: yama-look.lisp YAMA-AS4-BAND — 天地灰尽's white band (AGE frames after the hit; AT where he stood): across his front, rising
/// from his right to his left, on an ink edge with an ember hairline; it runs out over 3 f, holds 12, erodes by 44.
pub(crate) fn as4_band(c: &mut Ctx, at: &[f32], age: i64) {
    if !(-1 < age && age < 44) {
        return;
    }
    let (x, z, yaw) = (at[0], at[1], at[2]);
    let (fx, fz) = (-f_sin(yaw), -f_cos(yaw));
    let (ux, uz) = (-f_cos(yaw), f_sin(yaw));
    let g = f_min(1.0, (age + 1) as f32 / 3.0);
    let hw = 1.5 * g;
    let k = if age < 12 { 0.98 } else { 0.98 * ((44 - age) as f32 / 32.0) };
    let (rx, rz) = (x + BAND_AHEAD * fx + -1.5 * ux, z + BAND_AHEAD * fz + -1.5 * uz);
    let (cx, cz) = (rx + hw * ux, rz + hw * uz);
    let ri = 2.2 * g;
    band(c, cx + 0.015 * fx, cz + 0.015 * fz, ux, uz, hw + 0.04, -0.05, ri, 0.82, INK + PAL_INK, k, 41.0);
    band(c, cx, cz, ux, uz, hw, 0.0, ri, 0.72, PAL_HIT, k, 51.0);
    band(c, cx - 0.02 * fx, cz - 0.02 * fz, ux, uz, hw, -0.01, ri, 0.035, PAL_EMBER, k, 46.0);
    c.light(cx, 1.2, cz, 1.0, 0.95, 0.85, 5.0, 1.4 * k, 7);
}

/// port: yama-look.lisp YAMA-AS4-CINDERS — the victim's cinders and ash (AGE frames after the hit; JM his posed joints): 18 ember
/// streaks and 10 ash flakes, each born at a hashed frame by one of his joints, falling slowly; a pure function of AGE.
pub(crate) fn as4_cinders(c: &mut Ctx, kn: &Knobs, jm: &[Mat4; NJ], age: i64) {
    if !(3 < age && age < AS4_LIFE) {
        return;
    }
    for i in 0..28usize {
        let f = i as f32;
        let b = 4 + (26.0 * hash01(f, 1.3)) as i64;
        let tt = age - b;
        let flake = i >= 18;
        let life = if flake { 44 } else { 36 };
        if -1 < tt && tt < life {
            let o = &jm[kn.ash_joints[i % 9]];
            let t1 = tt as f32;
            let u = t1 / life as f32;
            let k = 0.95 * (1.0 - u * u);
            let x = o[12] + 0.3 * (hash01(f, 2.9) - 0.5) + 0.05 * f_sin(0.2 * t1 + f);
            let y = (o[13] + 0.2 * (hash01(f, 4.1) - 0.5)) - (if flake { 0.0067 } else { 0.01 }) * t1;
            let z = o[14] + 0.3 * (hash01(f, 6.7) - 0.5);
            if y > 0.02 {
                if flake {
                    fx_disc(c, x, y, z, 0.03 + 0.025 * hash01(f, 7.3), 0.3, 110.0 + f, INK + PAL_ASH, k, 0.1);
                } else {
                    let l = 0.1 + 0.08 * hash01(f, 8.9);
                    let cv = 0.04 * (hash01(f, 9.7) - 0.5);
                    let kk = if (i as i64 + age.div_euclid(4)) % 2 == 0 { k } else { 0.6 * k };
                    fx_crescent(c, [x, y, z], [x + 0.3 * cv, y + l, z], [x + cv, y + 0.5 * l, z + cv], 0.022, true, 0.05, 120.0 + f, PAL_EMBER, kk, 0.12);
                    if i % 3 == 0 {
                        fx_disc(c, x, y, z, 0.022, 0.1, 130.0 + f, PAL_HIT, k, 0.14);
                    }
                }
            }
        }
    }
}

/// +YA-CUT-SLIDE+, +YA-CUT-OPEN+, +YA-CUT-TILT+.
const CUT_SLIDE: f32 = 0.035;
const CUT_OPEN: f32 = 0.012;
const CUT_TILT: f32 = 0.6;

/// port: yama-look.lisp YA-CUT-K — how far the split is open AGE frames after the cut.
fn cut_k(age: i64) -> f32 {
    if !(0..18).contains(&age) {
        0.0
    } else if age < 3 {
        (age + 1) as f32 / 3.0
    } else if age < 10 {
        1.0
    } else {
        let u = (18 - age) as f32 / 8.0;
        u * u * (3.0 - 2.0 * u)
    }
}

/// port: yama-look.lisp YA-CUT-SPLIT — open the screen split K along the line through window point (X Y) at angle A: writes the
/// composite's one-frame latch `*grade-cut*` (WIN the window's size).
fn cut_split(cut: &mut [f32; 5], win: [u32; 2], x: f32, y: f32, a: f32, k: f32) {
    if k > 0.0 {
        let h = win[1] as f32;
        let m = CUT_SLIDE * h * k * 0.70710677;
        let a2 = if f_cos(a) > 0.0 { a } else { a + 3.1415927 };
        let (dx, dy) = (f_cos(a2), f_sin(a2));
        let (nx, ny) = (dy, -dx);
        let sh = 0.0 - m * dx - m * dy;
        let op = f_max(0.0 - m * nx - m * ny, CUT_OPEN * h * k);
        *cut = [x, y, a2, sh, op];
    }
}

/// port: yama-look.lisp YAMA-AS4-SPLIT — 天地灰尽's split in play: the line through the band's middle, slanting as the band reads on
/// the screen.
pub(crate) fn as4_split(c: &Ctx, cut: &mut [f32; 5], win: [u32; 2], at: &[f32], age: i64) {
    let k = cut_k(age);
    if k <= 0.0 {
        return;
    }
    let (x, z, yaw) = (at[0], at[1], at[2]);
    let (fx, fz) = (-f_sin(yaw), -f_cos(yaw));
    let (ux, uz) = (-f_cos(yaw), f_sin(yaw));
    let (cx, cz) = (x + BAND_AHEAD * fx, z + BAND_AHEAD * fz);
    let (w, h) = (win[0] as f32, win[1] as f32);
    let ws = |px: f32, py: f32, pz: f32| crate::cine::world_to_screen(&c.cam.view_proj, win[0], win[1], px, py, pz);
    let (mut sx, mut sy, mut lx, mut rx) = (0.5 * w, 0.5 * h, 0.0f32, 1.0f32);
    if let Some(s) = ws(cx, 1.1, cz) {
        (sx, sy) = (s[0], s[1]);
    }
    if let Some(s) = ws(cx + 1.5 * ux, 2.2, cz + 1.5 * uz) {
        lx = s[0];
    }
    if let Some(s) = ws(cx - 1.5 * ux, 0.0, cz - 1.5 * uz) {
        rx = s[0];
    }
    cut_split(cut, win, sx, sy, if lx < rx { CUT_TILT } else { -CUT_TILT }, k);
}

/// port: yama-look.lisp YAMA-TENCHI-SPLIT — 天地灰尽's Kikon (YAMA-TENCHI-CINE): the split along VFX-TENCHI-SLASH's line, CF frames
/// after its cut, opened twice as far as in play (Task 7's cinematic calls it).
pub fn tenchi_split(cut: &mut [f32; 5], win: [u32; 2], cf: i64) {
    let (w, h) = (win[0] as f32, win[1] as f32);
    cut_split(cut, win, -0.05 * w, 0.8 * h, f_atan2(-0.6 * h, 1.1 * w), 2.0 * cut_k(cf));
}

/// port: yama-look.lisp YAMA-AS4-NOTE — note fighter F's 天地灰尽 hit once (AS4's last segment, its contact :hit, a CLS-T not yet noted
/// or a store from before this battle); P / YAW his drawn place.
fn as4_note(m: &Match, ya: &mut YaLook, f: &Fighter, p: [f32; 3], yaw: f32) {
    let Some(mv) = f.mv.map(|id| duel_sim::fighter::mv(m, id)) else { return };
    if f.state == State::Move && mv.name == "ya-e-as4" && f.contact == Some(Contact::Hit) {
        let sd = f.side as usize;
        let o = 2 * sd;
        if ya.as4_hit[o] != f.cls_t || as4_age(m, ya, sd) < 0 {
            (ya.as4_hit[o], ya.as4_hit[o + 1]) = (f.cls_t, m.match_tick);
            (ya.as4_at[3 * sd], ya.as4_at[3 * sd + 1], ya.as4_at[3 * sd + 2]) = (p[0], p[2], yaw);
        }
    }
}

/// port: yama-look.lisp YAMA-AS4-LOOK — every frame: note 天地灰尽's hit, then while its look lasts the white band, the screen split and
/// the cinders off the victim (OJM his drawn joints); a held Kikon follow-up or any cinematic ends it at once.
pub fn as4_look(c: &mut Ctx, m: &Match, ya: &mut YaLook, kn: &Knobs, e: Entity, f: &Fighter, p: [f32; 3], yaw: f32, ojm: Option<&[Mat4; NJ]>, cut: &mut [f32; 5], win: [u32; 2]) {
    let side = f.side as usize;
    if m.cine.is_some() || f.phase == Some(Phase::Follow) {
        ya.as4_hit[1 + 2 * side] = -1;
        return;
    }
    as4_note(m, ya, f, p, yaw);
    let age = as4_age(m, ya, side);
    if (0..AS4_LIFE).contains(&age) {
        let at = ya.as4_at;
        let q = 3 * side;
        as4_band(c, &at[q..q + 3], age);
        as4_split(c, cut, win, &at[q..q + 3], age);
        if m.ents.alive(duel_sim::fighter::opp_of(m, e))
            && let Some(jm) = ojm
        {
            as4_cinders(c, kn, jm, age);
        }
    }
}

// ---------------------------------------------------------------- the stances, 西's flame, 北's burn, East's smoke

/// port: yama-look.lisp YAMA-STANCE-LOOK — 南's stance (:ya-st-minami): six faint ember cracks out from under his feet, breathing.
pub fn stance_look(c: &mut Ctx, kn: &Knobs, pos: [f32; 3], clip: Option<&Clip>) {
    if !clip.is_some_and(|cl| std::ptr::eq(cl, kn.clips.st_minami)) {
        return;
    }
    let (x, z) = (pos[0], pos[2]);
    let seed = 3.0 * x + z;
    let b = 0.5 + 0.5 * f_sin(2.618 * c.clock);
    for i in 0..6 {
        let f = i as f32;
        let a = 1.0472 * f + hash01(f, seed);
        let (co, si) = (f_cos(a), f_sin(a));
        let r2 = 0.45 + 0.25 * hash01(f, 3.1);
        ground_seg(c, x + 0.18 * co, z + 0.18 * si, x + r2 * co, z + r2 * si, 0.01, 0.022, 1.0, 0.3, seed + f, 0.2, toon_a(INK + PAL_INK, 0.6));
        ground_seg(c, x + 0.18 * co, z + 0.18 * si, x + 0.85 * r2 * co, z + 0.85 * r2 * si, 0.013, 0.008, 0.3, 0.3, seed + f + 9.0, 0.1, toon_a(PAL_EMBER, 0.6 * (0.45 + 0.4 * b)));
    }
}

/// port: yama-look.lisp YA-FLAME-OUT! — 西's flame edge for a striking point V (FK at the origin): ADD m further out from his axis, raised
/// or lowered along the cut's lean from his chest, kept 0.1 m off the floor.
pub fn flame_out(v: [f32; 3], add: f32) -> [f32; 3] {
    let [vx, vy, vz] = v;
    let q = f_hypot(vx, vz);
    let (ux, uz) = if q > 0.05 { (vx / q, vz / q) } else { (0.0, -1.0) };
    let e = f_clamp((0.6 * (vy - 1.25)) / f_max(q, 0.3), -1.0, 1.0);
    [vx + add * ux, f_max(0.1, vy + add * e), vz + add * uz]
}

/// +YA-ARC-N+: the most samples of one arc.
const ARC_N: usize = 24;

/// port: yama-look.lisp YA-WEST-ARC — 西's flame arc for E's charged swing MV (its CLIP at move frame SF): the path sampled every half
/// frame by FK from S-2 to his drawn clip's time, a camera-facing tongue at every smoothed point, the newest blade sheathed, a light.
/// HAND: the free hand strikes (AS2a's grab), else the blade's tip (WLEN the weapon's length). BODY / PR the drawn body and its
/// proportions; AN his anim.
#[allow(clippy::needless_range_loop)] // (the Lisp's index loops over the samples and their neighbours)
pub(crate) fn west_arc(c: &mut Ctx, kn: &Knobs, key_ease: u8, p: [f32; 3], yaw: f32, clip: &Clip, mv: &Move, sf: i64, add: f32, hand: bool, body: &duel_data::Body, pr: &Proportions, wlen: f32, an: &crate::anim::Anim) {
    let (s, a, sp) = (mv.s as i64, mv.a as i64, mv.clip_speed);
    let cur = if an.clip.is_some_and(|cl| std::ptr::eq(cl, clip)) { (60.0 * an.time) / sp } else { sf as f32 };
    let (lo, top) = (s - 2, s + a + 1);
    let hi2 = (duel_sim::cl::floor_f32(0.5 + 2.0 * cur) as i64).min(2 * top);
    let fade = if cur > top as f32 { 1.0 - (cur - top as f32) / 6.0 } else { 1.0 };
    if !(cur >= lo as f32 && fade > 0.0) {
        return;
    }
    let (cc, sn) = (f_cos(yaw), f_sin(yaw));
    let [px, py, pz] = p;
    let wl = if hand { 0.0 } else { wlen };
    let mut pts = [[0.0f32; 9]; ARC_N];
    let mut n = 0usize;
    let mut h = 2 * lo.max(0);
    let mut pose = [0.0f32; crate::anim::POSE_N];
    let mut jm = [[0.0f32; 16]; NJ];
    while h <= hi2 && n < ARC_N {
        let ti = duel_sim::cl::floor_f32(0.5 + sp * h as f32) as i64;
        crate::anim::sample(clip, ti.clamp(0, 255) as f32 / 120.0, key_ease, &mut pose);
        pose_fk(&pose, pr, 0.0, 0.0, 0.0, 0.0, body.scale, body.hunch, &mut jm);
        let put = |pt: &mut [f32; 9], k: usize, v: [f32; 3]| {
            pt[k] = px + cc * v[0] + sn * v[2];
            pt[k + 1] = py + v[1];
            pt[k + 2] = pz + (cc * v[2] - sn * v[0]);
        };
        let ji = kn.ji;
        let v = if hand { joint_point(&jm[ji.lower_arm_r], [0.0, -0.1, 0.0]) } else { joint_point(&jm[ji.weapon_r], [0.0, 0.0, -0.55 * wl]) };
        put(&mut pts[n], 0, v);
        let v = if hand { joint_point(&jm[ji.hand_r], [0.0; 3]) } else { joint_point(&jm[ji.weapon_r], [0.0, 0.0, -wl]) };
        let o = flame_out(v, add);
        put(&mut pts[n], 3, v);
        put(&mut pts[n], 6, o);
        n += 1;
        h += 1;
    }
    let k = 0.95 * fade;
    let pk = toon_a(PAL_FLAME, k);
    let fp = flow_ph(c.clock);
    let wt = 0.07 + 0.05 * add;
    let m = 2 * n as i64 - 1;
    let im = 1.0 / (m - 1).max(1) as f32;
    let pt = |j: usize, i: usize| pts[j][i];
    let mut sm = [[0.0f32; 6]; 2 * ARC_N];
    for kk in 0..m.max(0) as usize {
        let j = kk / 2;
        let (j0, j1, j2) = (j.saturating_sub(1), (j + 1).min(n - 1), (j + 2).min(n - 1));
        for i in 0..3 {
            if kk % 2 == 0 {
                sm[kk][i] = pt(j, 3 + i);
                sm[kk][3 + i] = pt(j, 6 + i) - pt(j, 3 + i);
            } else {
                sm[kk][i] = 0.5625 * (pt(j, 3 + i) + pt(j1, 3 + i)) - 0.0625 * (pt(j0, 3 + i) + pt(j2, 3 + i));
                sm[kk][3 + i] = 0.5 * ((pt(j, 6 + i) - pt(j, 3 + i)) + (pt(j1, 6 + i) - pt(j1, 3 + i)));
            }
        }
    }
    for kk in 0..m.max(0) as usize {
        let b = sm[kk];
        let ba = sm[kk.saturating_sub(2)];
        let u = im * kk as f32;
        let (sx, sy, sz) = (b[3], b[4], b[5]);
        let r = [b[0] + 0.3 * sx, b[1] + 0.3 * sy, b[2] + 0.3 * sz];
        let lk = 0.7 * (if (m - kk as i64) % 2 != 0 { 1.0 } else { 0.7 }) * (0.85 + 0.3 * crate::fx::paint::tongue01(c, c.clock, kk as f32, 3.3));
        let (ax, ay, az) = (lk * sx, lk * sy, lk * sz);
        let al = f_hypot3(ax, ay, az);
        let (tx, ty, tz) = (ba[0] - b[0], ba[1] - b[1], ba[2] - b[2]);
        let tl = f_max(1e-3, f_hypot3(tx, ty, tz));
        let cu = if kk == 0 { 0.0 } else { (0.4 * al) / tl };
        let w = wt * (0.45 + 0.55 * u);
        let pq = toon_a(PAL_FLAME, k * (0.55 + 0.45 * u));
        let kf = kk as f32;
        crate::fx::paint::flame_ribbon(c, r, [ax, ay, az], w, 0.0, &Toon { heat: [1.0, 0.1 + 0.15 * u], wob: 0.3, ph: fp + kf, sway: 0.05, segs: 5, bend: [cu * tx, cu * ty + 0.25 * al, cu * tz], ..Toon::new(-530.0 - kf, pq) });
        crate::fx::paint::flame_ribbon(c, r, [-0.38 * sx, -0.38 * sy, -0.38 * sz], 0.8 * w, 0.0, &Toon { heat: [1.0, 0.3], wob: 0.25, ph: fp + kf + 0.5, sway: 0.03, segs: 3, ..Toon::new(-590.0 - kf, pq) });
    }
    let j = n - 1;
    let i0 = [pt(j, 0), pt(j, 1), pt(j, 2)];
    crate::fx::paint::flame_ribbon(c, i0, [pt(j, 6) - i0[0], pt(j, 7) - i0[1], pt(j, 8) - i0[2]], 1.2 * wt, 0.0, &Toon { wob: 0.25, ph: fp, sway: 0.04, segs: 6, ..Toon::new(-560.0, pk) });
    c.light(pt(j, 3), pt(j, 4), pt(j, 5), 1.0, 0.58, 0.28, 3.5, k, 7);
}

/// port: yama-look.lisp YA-WEST-RING — 西's flame for AS2b's charged throw: a ring of curled tongues on the floor whose tips stand at the
/// copy's reach, the molten ring inside it.
pub(crate) fn west_ring(c: &mut Ctx, p: [f32; 3], mv: &Move, sf: i64) {
    let (s, a) = (mv.s as i64, mv.a as i64);
    let top = s + a + 1;
    let r = mv.reach;
    let g = f_clamp((sf - (s - 2)) as f32 / 3.0, 0.0, 1.0);
    let fade = if sf > top { 1.0 - (sf - top) as f32 / 6.0 } else { 1.0 };
    if sf >= s - 1 && fade > 0.0 {
        let (x, z) = (p[0], p[2]);
        let rr = r * (0.6 + 0.4 * g);
        let k = 0.95 * fade;
        let pk = toon_a(PAL_FLAME, k);
        let fp = flow_ph(c.clock);
        let b0 = rr - 0.45;
        tring(c, x, 0.0, z, rr - 0.3, 0.12, PAL_FLAME, k, 7.0, 48);
        for i in 0..20 {
            let f = i as f32;
            let an = 0.31416 * f + 0.2 * hash01(f, 5.3);
            let (co, si) = (f_cos(an), f_sin(an));
            let lk = 0.8 + 0.4 * crate::fx::paint::tongue01(c, c.clock, f, 2.7);
            crate::fx::paint::flame_ribbon(c, [x + b0 * co, 0.04, z + b0 * si], [0.45 * co, 0.6 * lk, 0.45 * si], 0.1, 0.0, &Toon { wob: 0.3, ph: fp + f, sway: 0.05, segs: 5, bend: [-0.18 * si, 0.15 * lk, 0.18 * co], ..Toon::new(-570.0 - f, pk) });
        }
        c.light(x, 0.6, z, 1.0, 0.58, 0.28, r + 1.0, 0.9 * k, 7);
    }
}

/// port: yama-look.lisp YAMA-WEST-FLAME — 西's flame for E's Bankai move MV: the charge level the swing carries, then YA-WEST-RING for
/// AS2b, YA-WEST-ARC from the free hand for AS2a, from the blade for the rest; nothing at level 0 or out of the main phase.
pub fn west_flame(c: &mut Ctx, m: &Match, kn: &Knobs, key_ease: u8, d: &Data, e: Entity, f: &Fighter, md: &Model, mv: &Move, p: [f32; 3], yaw: f32) {
    let n = mv.name.as_str();
    let lv = match mv.params.charge_mult {
        Some(cm) => duel_sim::yama::state::charge_level(cm),
        None if n == "ya-e-n2c" => 2,
        None if kn.reach_moves.contains(&n) => {
            let cm = f.charge_mult;
            if cm >= 1.65 {
                2
            } else if cm >= 1.35 {
                1
            } else {
                0
            }
        }
        None => 0,
    };
    if lv > 0 && f.state == State::Move && f.phase == Some(Phase::Main) && md.alpha > 0.5 {
        let add = kn.charge_reach[(lv - 1) as usize];
        let w = md.weapon;
        if n == "ya-e-as2b" {
            west_ring(c, p, mv, f.sf);
        } else if !w.is_empty() || n == "ya-e-as2" {
            let kit = duel_sim::fighter::kit_of(m, e);
            let clip = &d.clips[duel_sim::kit::kit_move_clip(kit, &mv.clip)];
            let body = &d.bodies[md.body];
            let pr = &kn.bodies.iter().find(|b| b.0 == md.body).expect("his body's proportions").1;
            let wlen = if w.is_empty() { 0.0 } else { d.weapons[w].len };
            west_arc(c, kn, key_ease, p, yaw, clip, mv, f.sf, add, n == "ya-e-as2", body, pr, wlen, &md.anim);
        }
    }
}

/// port: yama-look.lisp %YA-BLADE-BURN — 北's NS gather: five FLAME tongues rising off the blade BASE .. TIP, building over f0-15, gone
/// through the coil (SF the move frame, x2 for AS4).
pub fn blade_burn(c: &mut Ctx, tip: [f32; 3], base: [f32; 3], sf: i64) {
    if sf > 20 {
        return;
    }
    let k = if sf <= 15 { f_min(0.98, 0.35 + 0.045 * sf as f32) } else { 0.98 * ((20 - sf) as f32 / 5.0) };
    let fp = flow_ph(c.clock);
    let [bx, by, bz] = base;
    let (dx, dy, dz) = (tip[0] - bx, tip[1] - by, tip[2] - bz);
    for i in 0..5 {
        let f = i as f32;
        let u = 0.2 + 0.19 * f;
        let h = (0.32 + 0.08 * f) * (0.75 + 0.5 * crate::fx::paint::tongue01(c, c.clock, f, 7.7));
        tongue(c, [bx + u * dx, by + u * dy, bz + u * dz], [-0.25 * dx * h, h, -0.25 * dz * h], 0.08, PAL_FLAME, k, 80.0 + f, fp + f, 0.03, 4, 0.3);
    }
}

/// port: yama-art.lisp %YA-SMOKE — Bankai East's blade: a thin 7-segment SMOKE thread 1.1 m up from P, its lean and sway wobbling.
pub fn smoke(c: &mut Ctx, p: [f32; 3]) {
    let cl = c.clock;
    let d3 = drawing_no(cl, 8.0);
    let sd = -11.0 - ((duel_sim::cl::floor_f32(d3) as i32).rem_euclid(3)) as f32;
    let lean = 0.09 * f_sin(0.7 * cl);
    let lz = 0.05 * f_sin(1.1 + 0.53 * cl);
    toon_ribbon(c, p, [lean, 1.1, lz], 0.011, 0.03, &Toon { heat: [0.9, 0.25], wob: 0.12, ph: 2.2 * cl, sway: 0.07, segs: 7, ..Toon::new(sd, toon_a(INK + PAL_SMOKE, 0.85)) });
}
