//! port: Yamamoto's cinematics' looks (duel/lisp/yama-cine.lisp): the AT and DURING look forms of his eight DEFCINEs (天地灰尽 TENCHI
//! KAIJIN, the awakening 卍解, the Bankai's 東 旭日刃 / 西 殘日獄衣 / 南 火火十万億死大葬陣 Kikons, the Shikai's (and 爆炎's) 不知火 /
//! 焱熱地獄 / 撫斬 Kikons) and every look they call: the void, the garb's walk, the footfalls, the column, the crack web, the sea of
//! the dead, the mound, the blade's spiral, the ghost lights and columns, the tornado, the floor pattern, the pillars and the dome, the
//! seam and the V of fire; yama-vfx.lisp VFX-TENCHI-SLASH and vfx.lisp VFX-AWAKEN-BURST's :bankai / :bankai-burst (only these scripts
//! call them). The forms that move an actor (the staging, the leap, the walk, the pass, the sink, the turns) are
//! `duel_sim::yama::cine`; these run after them (ruling R9), so 南's f296 cracks read his place as it stood after the previous frame
//! (`YaCineLook.a_at`), before that frame's step of his walk.
#![allow(clippy::approx_constant, clippy::excessive_precision, clippy::too_many_arguments)] // the Lisp's literals as written: CL floats
use super::Card;
use crate::draw::yama::{bankai, lean_use, rib, shikai, vfx, ya_k, ya_seg, ya_tongue, Knobs as YaKnobs, YaLook};
use crate::draw::FrameOut;
use crate::fx::shapes::{
    away_from_eye, drawing_no, f_clamp, flow01, flow_ph, flow_ph_at, fx_crescent, fx_disc, fx_shard, ground_seg, hash01, near_cam, toon_a, toon_a_fan,
    tongue, tring, PAL_ASH, PAL_BLACK_SMOKE, PAL_DUST, PAL_EMBER, PAL_FIRE, PAL_FLAME, PAL_HIT, PAL_INK,
};
use crate::fx::vfx::{flash_light, n_of, t_blob};
use crate::fx::{vtx, Ctx, Em, Mode};
use crate::rig::{joint_index, joint_point, Mat4, NJ};
use crate::scene::{Face, Model, Scene};
use duel_sim::components::Form;
use duel_sim::ecs::Entity;
use duel_sim::fighter::pos_of;
use duel_sim::math::{f_abs, f_atan2, f_cos, f_hypot, f_max, f_min, f_mod, f_sin, f_sqrt};
use duel_sim::state::Match;
use duel_sim::yama::cine::YaCine;

/// The rig's joints his cinematics' looks read: the right weapon and hand, and 南's fifteen holds on the victim (shins, pelvis, hands,
/// arms, shoulders, chest, neck).
#[derive(Clone, Copy, Debug)]
pub struct Knobs {
    pub weapon_r: usize,
    pub hand_r: usize,
    pub holds: [usize; 15],
}

impl Knobs {
    pub fn new(d: &duel_data::Data) -> Knobs {
        let j = |n: &str| joint_index(&d.rig, n);
        let holds = [
            "shin-r", "shin-l", "pelvis", "hand-r", "lower-arm-l", "upper-arm-r", "upper-arm-l", "chest", "shoulder-l", "lower-arm-r", "shoulder-r", "chest",
            "upper-arm-l", "neck", "hand-l",
        ]
        .map(j);
        Knobs { weapon_r: j("weapon-r"), hand_r: j("hand-r"), holds }
    }
}

/// yama-cine.lisp's defvars that outlive a call: `*ya-ct*` / `*ya-cb*` (written in step mode at 西's f40 / f52 and by the looks, read
/// by 焱熱地獄's floor line whether or not the blade was drawn that frame), `*ya-cw*` (西's victim's weapon's length and blade base, kept
/// at f40), and his place after the last step's look forms (`a_at`: 南's f296).
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct YaCineLook {
    pub ct: [f32; 3],
    pub cb: [f32; 3],
    pub cw: [f32; 2],
    pub a_at: [f32; 2],
}

impl Default for YaCineLook {
    fn default() -> Self {
        YaCineLook { ct: [0.0; 3], cb: [0.0; 3], cw: [1.0, 0.25], a_at: [0.0; 2] }
    }
}

/// `%YA-LINE`: A's and V's feet, the unit from A to V, its right normal and their distance (at least 0.01).
#[derive(Clone, Copy)]
struct Line {
    px: f32,
    pz: f32,
    qx: f32,
    qz: f32,
    fx: f32,
    fz: f32,
    rx: f32,
    rz: f32,
    d: f32,
}

fn line_of(p: [f32; 3], q: [f32; 3]) -> Line {
    let (px, pz, qx, qz) = (p[0], p[2], q[0], q[2]);
    let d = f_max(0.01, f_hypot(qx - px, qz - pz));
    let (fx, fz) = ((qx - px) / d, (qz - pz) / d);
    Line { px, pz, qx, qz, fx, fz, rx: -fz, rz: fx, d }
}

fn line(m: &Match, a: Entity, v: Entity) -> Line {
    line_of(pos_of(m, a), pos_of(m, v))
}

/// `%YA-EASE`: smoothstep of U clamped to 0..1.
fn ease(u: f32) -> f32 {
    let e = f_clamp(u, 0.0, 1.0);
    e * e * (3.0 - 2.0 * e)
}

/// `%YA-CFORM`'s BL: A is in 爆炎.
fn blaze(m: &Match, a: Entity) -> bool {
    m.fighter.get(a).and_then(|f| f.kit).is_some_and(|k| k.form == Form::Blaze)
}

/// What his cinematics' draw-mode looks draw with: the frame's context, his look globals (`YaLook`: `*ya-rdt*`, `*ya-garb-args*`), the
/// cinematics' own (`YaCineLook`), his knobs, the models' last drawn joints and weapons, `*lens-fov*`.
struct Ya<'a, 'd> {
    c: Ctx<'a, 'd>,
    ya: &'a mut YaLook,
    cl: &'a mut YaCineLook,
    kn: &'a YaKnobs<'d>,
    ck: Knobs,
    models: &'a [Model<'d>],
    lens: f32,
}

impl<'a, 'd> Ya<'a, 'd> {
    fn md(&self, e: Entity) -> &'a Model<'d> {
        let models: &'a [Model<'d>] = self.models;
        models.iter().find(|md| md.e == e).expect("an actor's model")
    }
    fn jm(&self, e: Entity) -> &'a [Mat4; NJ] {
        &self.md(e).joints
    }
    fn em(&mut self) -> Em<'_, 'd> {
        self.c.em()
    }
    fn n_of(&mut self, rate: f32) -> usize {
        let dt = self.ya.rdt;
        n_of(&mut self.c.em(), rate, dt)
    }
    fn blob(&mut self, x: f32, y: f32, z: f32, vx: f32, vy: f32, vz: f32, life: f32, size: f32, grav: f32, wob: f32, pal: f32) {
        t_blob(&mut self.c.em(), x, y, z, vx, vy, vz, life, size, grav, wob, pal);
    }
    /// The camera's right and up (WITH-CAM).
    fn cam_ru(&self) -> ([f32; 3], [f32; 3]) {
        (self.c.cam.right, self.c.cam.upv)
    }
}

// ---------------------------------------------------------------- the VFX only his scripts call

/// port: yama-vfx.lisp VFX-TENCHI-SLASH — 天地灰尽's full-screen hard white slash (UI space) with an ink border, sweeping lower-left to
/// upper-right in 0.07 s, then thinning out over LIFE; AGE its seconds; a W x H window at UI scale US.
fn tenchi_slash(ui: &mut Vec<f32>, w: u32, h: u32, us: i64, age: f32, life: f32) {
    let (wf, hf) = (w as f32, h as f32);
    let v = f_min(1.0, age / f_max(life, 0.01));
    let sweep = f_min(1.0, age / 0.07);
    let th = ((hf * 0.016) * (1.0 + 2.0 * f_max(0.0, 1.0 - age / 0.17))) * (1.0 - (v * v) * v);
    let (ax, ay) = (-0.05 * wf, 0.8 * hf);
    let (bx, by) = (ax + (sweep * 1.1) * wf, ay + (sweep * -0.6) * hf);
    let (mx, my) = (0.5 * (ax + bx), 0.5 * (ay + by));
    let len = f_max(1.0, f_sqrt((bx - ax) * (bx - ax) + (by - ay) * (by - ay)));
    let (nx, ny) = ((ay - by) / len, (bx - ax) / len);
    let mut spindle = |k: f32, c: [f32; 4]| {
        crate::canvas::ui_poly4(ui, ax, ay, mx + k * nx, my + k * ny, bx, by, bx, by, c, c);
        crate::canvas::ui_poly4(ui, ax, ay, mx - k * nx, my - k * ny, bx, by, bx, by, c, c);
    };
    let a = 1.0 - v * v;
    spindle(th + (3 * us) as f32, [0.03, 0.03, 0.047, a]);
    spindle(th, [1.0, 1.0, 1.0, a]);
}

/// port: vfx.lisp VFX-AWAKEN-BURST's :bankai (BURST false: every flame drawn into the raised blade, 24 FIRE scraps from 3-5 m round him
/// flying in to its tip 2.4 m up) and :bankai-burst (the charred blade revealed: an outward ring of INK shards and ASH), at the feet.
fn awaken_burst(c: &mut Em, x: f32, y: f32, z: f32, burst: bool) {
    if !burst {
        for _ in 0..24 {
            let a = c.rr(0.0, 6.2832);
            let r = c.rr(3.0, 5.0);
            let (sx, sy, sz) = (x + r * f_cos(a), y + c.rr(0.2, 2.2), z + r * f_sin(a));
            let l = c.rr(0.5, 0.8);
            let size = c.rr(0.12, 0.22);
            t_blob(c, sx, sy, sz, (x - sx) / l, ((y + 2.4) - sy) / l, (z - sz) / l, l, size, 0.0, 0.3, PAL_FIRE);
        }
        flash_light(c, x, y + 2.4, z, 1.0, 0.45, 0.15);
    } else {
        for i in 0..28 {
            let a = 0.2244 * i as f32 + c.rr(-0.1, 0.1);
            let sp = c.rr(5.0, 8.0);
            let vy = c.rr(0.5, 2.0);
            let life = c.rr(0.5, 0.8);
            let size = c.rr(0.08, 0.16);
            super::ken::t_shard(c, x + 0.4 * f_cos(a), y + 0.3, z + 0.4 * f_sin(a), sp * f_cos(a), vy, sp * f_sin(a), life, size, 4.0, PAL_INK);
        }
        for _ in 0..20 {
            let a = c.rr(0.0, 6.2832);
            let sp = c.rr(2.0, 4.0);
            let vy = c.rr(0.2, 0.8);
            let life = c.rr(0.6, 0.9);
            let size = c.rr(0.1, 0.18);
            t_blob(c, x + 0.5 * f_cos(a), y + 0.2, z + 0.5 * f_sin(a), sp * f_cos(a), vy, sp * f_sin(a), life, size, -0.2, 0.25, PAL_ASH);
        }
    }
}

// ---------------------------------------------------------------- 東 旭日刃

/// port: YAMA-HIGASHI-LOOK — 東's void from f84 (the ragged rhombus YAMA-TEAR opening from 0.66 m ahead of him through the victim's
/// spot, its dust burst while it runs out, ash falling into it).
fn higashi_look(y: &mut Ya, l: Line, cf: i64) {
    if cf < 84 {
        return;
    }
    let tx = l.px + 0.66 * l.fx;
    let tz = l.pz + 0.66 * l.fz;
    let u = f_min(1.0, (cf - 84) as f32 / 10.0);
    let len = 13.2 * u;
    let g = f_min(1.0, (cf - 83) as f32 / 14.0);
    let w = 2.5;
    let pk = toon_a_fan(PAL_INK, 0.98);
    if len > 0.05 {
        bankai::tear(&mut y.c, tx, tz, l.fx, l.fz, len, w, g, 18, 78.0, pk);
        if cf < 114 {
            bankai::tear_dust(&mut y.c, tx, tz, l.fx, l.fz, 13.2, 0.5 * w, cf - 84, 10, 12, 0.28, 78.0);
        }
        for _ in 0..y.n_of(60.0) {
            let s = y.c.rr(0.0, len);
            let ww = (w * bankai::tent(s / len)) * y.c.rr(-0.9, 0.9);
            let py = y.c.rr(0.8, 2.4);
            let vy = y.c.rr(-1.1, -0.5);
            let life = y.c.rr(0.9, 1.4);
            let size = y.c.rr(0.04, 0.08);
            y.blob((tx + s * l.fx) + ww * l.rx, py, (tz + s * l.fz) + ww * l.rz, 0.0, vy, 0.0, life, size, 0.2, 0.2, PAL_ASH);
        }
    }
}

// ---------------------------------------------------------------- 西 殘日獄衣

/// port: YAMA-NISHI-WALKED — the metres he has walked by frame C (0.02 m a frame, f66-213).
fn nishi_walked(c: f32) -> f32 {
    0.02 * f_clamp(c - 66.0, 0.0, 147.0)
}

/// port: YAMA-NISHI-GARB-K — the garb's K at frame C: 1, then a step up as each footfall lands (1.3, 1.6, 2.0).
fn nishi_garb_k(c: f32) -> f32 {
    let mut k = 1.0f32;
    for i in 0..3 {
        let d = c - (115.0 + 49.0 * i as f32);
        if d >= 0.0 {
            k = (k + (if i == 2 { 0.4 } else { 0.3 }) * f_min(1.0, (d + 1.0) / 2.0)) + 0.15 * f_max(0.0, 1.0 - d / 6.0);
        }
    }
    k
}

/// port: YAMA-NISHI-LEAN — the garb's trailing lean the walk sets at frame C (0 outside f66-216, eased in by f90).
fn nishi_lean(c: f32) -> f32 {
    if c < 66.0 || c >= 216.0 {
        0.0
    } else {
        let u = f_clamp((c - 66.0) / 24.0, 0.0, 1.0);
        (u * u) * (3.0 - 2.0 * u)
    }
}

/// port: YAMA-NISHI-LOOK — 西's look at frame CF (see the Lisp's docstring): the victim's weapon turning to ash (f40-52), the garb
/// stepping up with the walk and its lean, the footfalls' prints and heat rings, the pass's streak, the column, the ash and smoke.
fn nishi_look(y: &mut Ya, m: &Match, a: Entity, v: Entity, cf: i64) {
    let side = m.fighter.get(a).map_or(0, |f| f.side as usize);
    lean_use(y.ya, side);
    let l = line(m, a, v);
    let (px, pz, qx, qz, fx, fz, rx, rz) = (l.px, l.pz, l.qx, l.qz, l.fx, l.fz, l.rx, l.rz);
    let seed = 37.0f32;
    let dr = flow_ph(y.c.clock);
    if (40..53).contains(&cf) {
        let md = y.md(v);
        if !md.weapon.is_empty() {
            let (wr, cw) = (y.ck.weapon_r, y.cl.cw);
            y.cl.ct = joint_point(&md.joints[wr], [0.0, 0.0, -cw[0]]);
            y.cl.cb = joint_point(&md.joints[wr], [0.0, 0.0, -cw[1]]);
            let (tp, bs) = (y.cl.ct, y.cl.cb);
            let u = f_min(1.0, (cf - 39) as f32 / 12.0);
            let (x0, y0, z0) = (tp[0], tp[1], tp[2]);
            let (ddx, ddy, ddz) = (bs[0] - x0, bs[1] - y0, bs[2] - z0);
            for i in 0..9 {
                let fi = i as f32;
                let s = u * (fi / 8.0);
                fx_disc(&mut y.c, x0 + s * ddx, y0 + s * ddy, z0 + s * ddz, 0.05 + 0.02 * hash01(fi, seed), 0.3, seed + fi, PAL_ASH, 0.95, 0.08);
            }
            fx_disc(&mut y.c, x0 + u * ddx, y0 + u * ddy, z0 + u * ddz, 0.05, 0.2, seed + 20.0, PAL_EMBER, 0.9, 0.1);
            for _ in 0..y.n_of(90.0) {
                let s = y.c.rr(0.0, u);
                let vx = y.c.rr(-0.4, 0.4);
                let vy = y.c.rr(-0.2, 0.4);
                let vz = y.c.rr(-0.4, 0.4);
                let life = y.c.rr(0.8, 1.3);
                let size = y.c.rr(0.03, 0.06);
                super::ken::t_shard(&mut y.em(), x0 + s * ddx, y0 + s * ddy, z0 + s * ddz, vx, vy, vz, life, size, 0.6, PAL_ASH);
            }
        }
    }
    let ln = nishi_lean(cf as f32);
    if ln > 0.0 {
        let ar = &mut y.ya.garb_args;
        (ar[3], ar[4], ar[5]) = ((-0.48 * ln) * fx, (-0.48 * ln) * fz, ln);
    }
    if cf < 216 {
        // (STYLE_OIL §6.4: the Kikon's garb is the robe, flying back from his walk)
        let robe = if y.c.fx.paint_mesh != 0 { 1.0 } else { 0.0 };
        bankai::ya_garb(&mut y.c, y.ya, y.kn, px, pz, nishi_garb_k(cf as f32), robe, [-fx, -fz]);
    }
    if (216..260).contains(&cf) {
        // %YA-GARB at full (G 1): the garb flared 1.9 x K, the molten ring at his soles with its white-hot core
        let k = if cf < 248 { 0.98 } else { 0.98 * ((260 - cf) as f32 / 12.0) };
        let robe = if y.c.fx.paint_mesh != 0 { 1.0 } else { 0.0 };
        bankai::ya_garb(&mut y.c, y.ya, y.kn, px, pz, k * (1.0 + 0.9 * 1.0), robe, [-fx, -fz]);
        tring(&mut y.c, px, 0.0, pz, 0.6, 0.07, PAL_FLAME, k, seed + 3.0, 32);
        tring(&mut y.c, px, 0.008, pz, 0.6, 0.02, PAL_HIT, 0.8 * k, seed + 4.0, 32);
    }
    if (115..216).contains(&cf) {
        let w = nishi_walked(cf as f32);
        for i in 0..3i64 {
            let fi = 115 + 49 * i;
            if fi <= cf {
                let age = (cf - fi) as f32;
                let ah = 0.22 - (w - nishi_walked(fi as f32));
                let fl = i as f32;
                let sd = if i == 1 { 0.15 } else { -0.15 };
                let x = (px + ah * fx) + sd * rx;
                let z = (pz + ah * fz) + sd * rz;
                let kp = f_clamp(0.98 - 0.008 * age, 0.35, 0.98);
                let kc = 0.98 - 0.07 * age;
                let c = &mut y.c;
                ground_seg(c, x - 0.24 * fx, z - 0.24 * fz, x + 0.24 * fx, z + 0.24 * fz, 0.012, 0.17, 0.8, 0.8, (seed + 66.0) + fl, 0.3, toon_a(PAL_EMBER, kp));
                ground_seg(c, x - 0.18 * fx, z - 0.18 * fz, x + 0.18 * fx, z + 0.18 * fz, 0.015, 0.11, 1.0, 0.7, (seed + 70.0) + fl, 0.25, toon_a(PAL_FLAME, kp));
                if kc > 0.0 {
                    ground_seg(c, x - 0.12 * fx, z - 0.12 * fz, x + 0.12 * fx, z + 0.12 * fz, 0.018, 0.055, 1.0, 0.6, (seed + 74.0) + fl, 0.2, toon_a(PAL_HIT, kc));
                }
                if age < 14.0 {
                    let u = age / 14.0;
                    let r = 0.2 + (1.4 + 0.4 * fl) * u;
                    tring(c, x, 0.0, z, r, 0.07 * (1.0 - 0.5 * u), PAL_FLAME, 0.98 * (1.0 - u), (seed + 80.0) + fl, 32);
                    if age < 4.0 {
                        tring(c, x, 0.008, z, r, 0.025, PAL_HIT, 0.98, (seed + 84.0) + fl, 32);
                    }
                    c.light(x, 0.3, z, 1.0, 0.55, 0.25, 4.0, 2.5 * (1.0 - u), 7);
                }
            }
        }
    }
    if (216..226).contains(&cf) {
        let k = 0.98 * ((226 - cf) as f32 / 10.0);
        let (x0, z0) = (px + 0.2 * fx, pz + 0.2 * fz);
        let (x1, z1) = (qx + 1.3 * fx, qz + 1.3 * fz);
        let bc = [0.5 * (x0 + x1), 1.15, 0.5 * (z0 + z1)];
        fx_crescent(&mut y.c, [x0, 1.0, z0], [x1, 1.1, z1], bc, 0.2, false, 0.08, seed + 30.0, PAL_FLAME, k, 0.15);
        fx_crescent(&mut y.c, [x0, 1.0, z0], [x1, 1.1, z1], bc, 0.08, false, 0.05, seed + 31.0, PAL_HIT, k, 0.2);
    }
    if (222..262).contains(&cf) {
        let g = f_min(1.0, (cf - 221) as f32 / 6.0);
        let hc = 3.0 * g;
        let k = if cf < 246 { 0.98 } else { f_clamp(0.98 * ((262 - cf) as f32 / 16.0), 0.0, 0.98) };
        let clock = y.c.clock;
        for i in 0..10 {
            let f = i as f32;
            let an = 0.6283 * f + 0.3 * hash01(f, seed);
            let (c, s) = (f_cos(an), f_sin(an));
            let hh = hc * (0.55 + 0.6 * flow01(clock, f, 5.5));
            tongue(&mut y.c, [qx + 0.55 * c, 0.04, qz + 0.55 * s], [(-0.05 * hh) * c, hh, (-0.05 * hh) * s], 0.11, PAL_FLAME, k, f + 50.0, dr + f, 0.06, 6, 0.3);
        }
        tring(&mut y.c, qx, 0.0, qz, 0.7, 0.06, PAL_FLAME, k, seed + 60.0, 32);
        y.c.light(qx, 1.5, qz, 1.0, 0.5, 0.2, 7.0, 3.0 * k, 8);
    }
    if cf >= 226 {
        for _ in 0..y.n_of(if cf < 252 { 80.0 } else { 25.0 }) {
            let x = qx + y.c.rr(-0.3, 0.3);
            let yy = y.c.rr(0.1, 1.5);
            let z = qz + y.c.rr(-0.3, 0.3);
            let vx = y.c.rr(-0.2, 0.2);
            let vy = y.c.rr(0.8, 1.8);
            let vz = y.c.rr(-0.2, 0.2);
            let life = y.c.rr(1.0, 1.6);
            let size = y.c.rr(0.04, 0.08);
            y.blob(x, yy, z, vx, vy, vz, life, size, -0.3, 0.25, PAL_ASH);
        }
        if cf >= 242 {
            smoke(y, qx, qz);
        }
    }
}

/// The black smoke off the victim (N-OF 10: a puff 0.3 m up round his spot QX QZ), as every S5 and 西's look draws it.
fn smoke(y: &mut Ya, qx: f32, qz: f32) {
    for _ in 0..y.n_of(10.0) {
        let x = qx + y.c.rr(-0.3, 0.3);
        let z = qz + y.c.rr(-0.3, 0.3);
        let vy = y.c.rr(0.5, 1.0);
        let life = y.c.rr(1.4, 2.0);
        let size = y.c.rr(0.2, 0.35);
        y.blob(x, 0.3, z, 0.0, vy, 0.0, life, size, -0.3, 0.3, PAL_BLACK_SMOKE);
    }
}

// ---------------------------------------------------------------- 南 火火十万億死大葬陣

/// port: %YA-SKULL — a skull face toward the lens: an ASH cranium of radius R, two INK sockets along the camera's right CR, an ASH jaw
/// below along its down when JAW.
fn skull(c: &mut Ctx, x: f32, y: f32, z: f32, r: f32, k: f32, sd: f32, jaw: bool, cr: [f32; 3], cu: [f32; 3]) {
    fx_disc(c, x, y, z, r, 0.06, sd, PAL_ASH, k, 0.12);
    if jaw {
        let o = 0.95 * r;
        fx_shard(c, x - o * cu[0], y - o * cu[1], z - o * cu[2], -cu[0], -cu[1], -cu[2], 0.95 * r, 0.55 * r, 0.04, sd + 3.0, PAL_ASH, k, 0.13);
    }
    for e in 0..2 {
        let o = if e == 0 { -0.4 } else { 0.4 };
        let (a, b) = (o * r, 0.05 * r);
        fx_disc(c, (x + a * cr[0]) + b * cu[0], (y + a * cr[1]) + b * cu[1], (z + a * cr[2]) + b * cu[2], 0.27 * r, 0.05, (sd + 1.0) + e as f32, PAL_INK, k, 0.2);
    }
}

/// port: %YA-BONE-HAND — a bone arm from P LEN m along the unit D, half-width W, a palm at its end and N fingers splayed along T.
fn bone_hand(c: &mut Ctx, p: [f32; 3], d: [f32; 3], len: f32, w: f32, k: f32, sd: f32, t: [f32; 3], n: usize) {
    let [x, y, z] = p;
    let [dx, dy, dz] = d;
    let (hx, hy, hz) = (x + len * dx, y + len * dy, z + len * dz);
    let o = 0.4 * len;
    fx_shard(c, x + o * dx, y + o * dy, z + o * dz, dx, dy, dz, len, w, 0.04, sd, PAL_ASH, k, 0.1);
    fx_disc(c, hx, hy, hz, 1.6 * w, 0.05, sd + 1.0, PAL_ASH, k, 0.12);
    for g in 0..n {
        let e = if n == 2 { if g == 0 { -0.35 } else { 0.35 } } else { 0.5 * (g as f32 - 1.0) };
        let (mut fx, mut fy, mut fz) = (dx + e * t[0], dy + e * t[1], dz + e * t[2]);
        let fl = f_max(0.01, f_sqrt(fx * fx + fy * fy + fz * fz));
        let f = 0.3 * len;
        (fx, fy, fz) = (fx / fl, fy / fl, fz / fl);
        let o = 0.4 * f;
        fx_shard(c, hx + o * fx, hy + o * fy, hz + o * fz, fx, fy, fz, f, 0.55 * w, 0.04, (sd + 2.0) + g as f32, PAL_ASH, k, 0.13);
    }
}

/// port: %YA-WIGHT — one of 南's dead at P (Y < 0: still coming out of the ground): its skull 0.4 SC m up, ARMS bone arms raised from
/// its shoulders leaning LEAN toward the unit (VX VZ), PH swinging them.
fn wight(c: &mut Ctx, p: [f32; 3], vx: f32, vz: f32, sc: f32, k: f32, sd: f32, ph: f32, arms: usize, ln: f32, jaw: bool, cr: [f32; 3], cu: [f32; 3]) {
    let [x, y, z] = p;
    let (tx, tz) = (-vz, vx);
    skull(c, x + (0.08 * sc) * vx, y + 0.4 * sc, z + (0.08 * sc) * vz, 0.085 * sc, k, sd, jaw, cr, cu);
    for b in 0..arms {
        let sg = if b == 0 { 1.0 } else { -1.0 };
        let w = sg * (0.25 + 0.15 * f_sin(ph + 2.1 * sg));
        let (mut dx, mut dy, mut dz) = (ln * vx + w * tx, 0.9 + 0.2 * f_sin(0.7 * ph), ln * vz + w * tz);
        let l = f_max(0.01, f_sqrt(dx * dx + dy * dy + dz * dz));
        (dx, dy, dz) = (dx / l, dy / l, dz / l);
        let o = (0.11 * sg) * sc;
        bone_hand(c, [x + o * tx, y + 0.3 * sc, z + o * tz], [dx, dy, dz], 0.38 * sc, 0.022 * sc, k, (sd + 5.0) + 4.0 * sg, [tx, 0.0, tz], 3);
    }
}

/// 南's sea: the mid tier's dead drawn while fewer toon verts than this are used, nothing more past +YA-SEA-ALL+.
const SEA_MID: i64 = 3600;
const SEA_ALL: i64 = 8000;

/// port: YAMA-MINAMI-SEA — 南's sea at frame CF: a polar grid round the victim, each spot rising as the front passes, drawn in over the
/// flow, back into the ground at the end, culled to the lens, the mid / far tiers capped by their (nominal) vertex counts.
fn minami_sea(y: &mut Ya, l: Line, cf: i64) {
    let Line { px, pz, qx, qz, fx, fz, d, .. } = l;
    let (cr, cu) = y.cam_ru();
    let c = cf as f32;
    let (e, cw) = (y.c.cam.eye, y.c.cam.forward);
    let (ex, ey, ez) = (e[0], e[1], e[2]);
    let (cfx, cfy, cfz) = (cw[0], cw[1], cw[2]);
    let tn = f_sin(0.5 * y.lens) / f_cos(0.5 * y.lens);
    let cone = 1.0 / f_sqrt(1.0 + (6.25 * tn) * tn);
    let w = ease((c - 215.0) / 45.0);
    let lean = 0.45 + 0.8 * w;
    let k = 0.98 * (1.0 - ease((c - 286.0) / 12.0));
    let dr = drawing_no(y.c.clock, 12.0);
    let mut used: i64 = 0;
    let cap = if cf >= 260 {
        3200
    } else if cf >= 240 {
        5000
    } else if cf >= 215 {
        7600
    } else {
        SEA_ALL
    };
    let close = (170..215).contains(&cf);
    let lc = if close { 1.1 } else { 5.0 };
    let vl = f_max(0.01, f_hypot(ex - qx, ez - qz));
    let (ux, uz) = ((ex - qx) / vl, (ez - qz) / vl);
    if k <= 0.02 {
        return;
    }
    let rmin = if cf < 170 {
        1.3
    } else if close || cf < 246 {
        0.8
    } else {
        0.0
    };
    for j in 0..18 {
        let fj = j as f32;
        let rj = 0.6 + 0.55 * fj;
        let mm = duel_sim::cl::floor_f32((6.2832 * rj) / 0.55);
        for i in 0..mm {
            let fi = i as f32;
            let h1 = hash01(fi + 31.0 * fj, 3.7);
            let h2 = hash01(fi + 31.0 * fj, 8.3);
            let r0 = rj + 0.36 * (h2 - 0.5);
            let fr = (62.0 + 34.0 * (1.0 - (r0 - 0.6) / 9.4)) + 5.0 * h1;
            let u = f_clamp((c - fr) / 9.0, 0.0, 1.0);
            let down = 0.75 * ease(((c - 268.0) - 18.0 * h2) / 10.0);
            if !(u > 0.0 && down < 0.74) {
                continue;
            }
            let rr = f_max(0.0, r0 - w * f_min(r0, 1.6 + 0.2 * r0));
            let an = 6.2832 * (((fi + 0.5 * (j & 1) as f32) + 0.4 * h1) / mm as f32) + (1.3 * w) / (1.0 + 0.3 * r0);
            let (ca, sa) = (f_cos(an), f_sin(an));
            let (x, z) = (qx + rr * ca, qz + rr * sa);
            let yy = -0.5 * (1.0 - u * (2.0 - u)) - down;
            let sc = (0.9 + 0.3 * h2) * f_clamp((rr - 0.35) / 0.4, 0.0, 1.0);
            let (gx, gy, gz) = (x - ex, 0.3 - ey, z - ez);
            let de = f_max(0.01, f_sqrt(gx * gx + gy * gy + gz * gz));
            let shown = sc > 0.05
                && rr > rmin
                && f_hypot(x - px, z - pz) > 1.2
                && -((x - qx) * fx + (z - qz) * fz) < d + 0.6
                && x * x + z * z < 200.0
                && de > lc
                && (!close || (x - qx) * ux + (z - qz) * uz < 0.2 || f_abs((x - qx) * uz - (z - qz) * ux) > 0.9)
                && gx * cfx + gy * cfy + gz * cfz > cone * de - 0.7;
            if !shown {
                continue;
            }
            let sd = 7.0 * fi + fj;
            if used < SEA_MID && de * tn < 2.5 {
                let arms = if h1 < 0.1 {
                    0
                } else if h1 < 0.8 {
                    1
                } else {
                    2
                };
                wight(&mut y.c, [x, yy, z], -ca, -sa, sc, k, sd, 0.8 * dr + 6.2832 * h2, arms, lean, true, cr, cu);
                used += 30 + 54 * arms as i64;
            } else if used < cap {
                skull(&mut y.c, x, yy + 0.36 * sc, z, 0.09 * sc, k, sd, false, cr, cu);
                used += 18;
                if cfy < -0.6 {
                    skull(&mut y.c, x - 0.27 * sa, yy + 0.3 * sc, z + 0.27 * ca, 0.09 * sc, k, sd + 20.0, false, cr, cu);
                    used += 18;
                }
                if h1 < 0.5 {
                    let o = (0.3 * (h2 - 0.3)) * -sa;
                    let hx = (-0.5 * ca) * lean + o;
                    let hz = (-0.5 * sa) * lean + (0.3 * (h2 - 0.3)) * ca;
                    let hl = f_sqrt((hx * hx + 0.81) + hz * hz);
                    bone_hand(&mut y.c, [x + 0.1 * sa, yy + 0.3 * sc, z - 0.1 * ca], [hx / hl, 0.9 / hl, hz / hl], 0.4 * sc, 0.024 * sc, k, sd + 9.0, [-sa, 0.0, ca], 2);
                    used += 42;
                }
            }
        }
    }
}

/// port: YAMA-MINAMI-WEB — 南's crack web from where the blade went in: 13 rays racing out in 9 f (three kinked INK segments with an
/// EMBER hairline, a branch off each kink), then the chords between neighbouring rays' kinks over 4 f; the old crack to the victim.
fn minami_web(c: &mut Ctx, l: Line, cf: i64) {
    let Line { qx, qz, fx, fz, .. } = l;
    let cc = cf as f32;
    let (bx, bz) = (qx - 4.1 * fx, qz - 4.1 * fz);
    let g = f_min(1.0, (cc - 50.0) / 9.0);
    let mut wb = [0.0f32; 13 * 4 * 2];
    let l1 = 4.1 * f_min(1.0, (cc - 49.0) / 6.0);
    let ink = toon_a(PAL_INK, 0.95);
    ground_seg(c, bx, bz, bx + l1 * fx, bz + l1 * fz, 0.012, 0.06, 1.0, 0.5, qx + 1.0, 0.35, ink);
    ground_seg(c, bx, bz, bx + l1 * fx, bz + l1 * fz, 0.016, 0.018, 0.3, 0.3, qx + 2.0, 0.3, toon_a(PAL_EMBER, 0.95));
    for i in 0..13 {
        let fi = i as f32;
        let th = 0.4833 * fi + 0.35 * hash01(fi, 2.9);
        let l = 6.0 + 7.0 * hash01(fi, 6.1);
        let (ct, st) = (f_cos(th), f_sin(th));
        let gi = 3.0 * f_clamp(1.15 * g - 0.15 * hash01(fi, 4.4), 0.0, 1.0);
        let o = 8 * i;
        let (mut x0, mut z0) = (bx, bz);
        (wb[o], wb[o + 1]) = (bx, bz);
        for q in 0..3 {
            let fk = q as f32;
            let s1 = (fk + 1.0) / 3.0;
            let jt = if q == 2 { 0.0 } else { (0.2 * l) * (hash01(fi + 3.0 * fk, 7.7) - 0.5) };
            let x1 = (bx + (s1 * l) * ct) - jt * st;
            let z1 = (bz + (s1 * l) * st) + jt * ct;
            let u = f_clamp(gi - fk, 0.0, 1.0);
            let wd = 0.055 * (1.0 - 0.28 * fk);
            let sd = (fi + 3.0 * fk) + 40.0;
            (wb[o + 2 + 2 * q], wb[o + 3 + 2 * q]) = (x1, z1);
            if u > 0.0 {
                let (xe, ze) = (x0 + u * (x1 - x0), z0 + u * (z1 - z0));
                ground_seg(c, x0, z0, xe, ze, 0.012, wd, 1.0, 0.5, sd, 0.35, ink);
                ground_seg(c, x0, z0, xe, ze, 0.016, 0.3 * wd, 0.3, 0.3, sd + 30.0, 0.3, toon_a(PAL_EMBER, 0.95));
                if u >= 1.0 && q < 2 {
                    let ba = th + if hash01(sd, 1.3) > 0.5 { 0.7 } else { -0.7 };
                    let bl = (0.18 * l) * (0.5 + hash01(sd, 2.3));
                    ground_seg(c, x1, z1, x1 + bl * f_cos(ba), z1 + bl * f_sin(ba), 0.012, 0.6 * wd, 1.0, 0.3, sd + 60.0, 0.35, ink);
                }
            }
            (x0, z0) = (x1, z1);
        }
    }
    if cc > 58.0 {
        let u = f_min(1.0, (cc - 58.0) / 4.0);
        for i in 0..13 {
            for q in 0..2 {
                let sd = (i as f32 + 13.0 * q as f32) + 90.0;
                if hash01(sd, 5.9) > 0.35 {
                    let o = 8 * i + 2 + 2 * q;
                    let o2 = 8 * ((i + 1) % 13) + 2 + 2 * q;
                    let (xa, za) = (wb[o], wb[o + 1]);
                    let (xb, zb) = (xa + u * (wb[o2] - xa), za + u * (wb[o2 + 1] - za));
                    ground_seg(c, xa, za, xb, zb, 0.012, 0.035, 1.0, 0.4, sd, 0.35, ink);
                    ground_seg(c, xa, za, xb, zb, 0.016, 0.011, 0.3, 0.3, sd + 50.0, 0.3, toon_a(PAL_EMBER, 0.9));
                }
            }
        }
    }
}

/// port: YAMA-MINAMI-LOOK — 南's look at frame CF (see the Lisp's docstring): the web, the charcoal ground and its front, the sea, the
/// bone hands on him, the dead behind him, the mound and its last hand, the Konpaku's light and cracks, the falling ash.
fn minami_look(y: &mut Ya, m: &Match, a: Entity, v: Entity, cf: i64) {
    let l = line(m, a, v);
    if cf >= 50 {
        minami_web(&mut y.c, l, cf);
    }
    let Line { qx, qz, fx, fz, rx, rz, .. } = l;
    let c = cf as f32;
    let rdt = y.ya.rdt;
    let seed = qx + 3.0 * qz;
    let dr = drawing_no(y.c.clock, 12.0);
    let sink = pos_of(m, v)[1];
    let w = ease((c - 215.0) / 45.0);
    let k = 0.98 * (1.0 - ease((c - 276.0) / 10.0));
    let rf = f_max(0.2, 10.0 - 9.4 * f_clamp((c - 62.0) / 34.0, 0.0, 1.0));
    if (62..298).contains(&cf) {
        let ri = f_max(0.0, rf - 0.3);
        let pk = toon_a(PAL_BLACK_SMOKE, 0.95 * k);
        let sd = 1061.0 + f_mod(f_abs(seed), 100.0);
        let wb = 0.3 + 0.9 * ease((c - 272.0) / 20.0);
        if let Some(s) = y.c.verts(Mode::Toon, 288) {
            for sg in 0..48 {
                let a0 = 0.1309 * sg as f32;
                let a1 = a0 + 0.1309;
                let (c0, s0, c1, s1) = (f_cos(a0), f_sin(a0), f_cos(a1), f_sin(a1));
                let (iu, ou) = (ri / 10.7, 10.4 / 10.7);
                vtx(s, qx + ri * c0, 0.03, qz + ri * s0, iu * c0, iu * s0, 1.0, sd, wb, pk);
                vtx(s, qx + 10.4 * c0, 0.03, qz + 10.4 * s0, ou * c0, ou * s0, 1.0, sd, wb, pk);
                vtx(s, qx + 10.4 * c1, 0.03, qz + 10.4 * s1, ou * c1, ou * s1, 1.0, sd, wb, pk);
                vtx(s, qx + ri * c0, 0.03, qz + ri * s0, iu * c0, iu * s0, 1.0, sd, wb, pk);
                vtx(s, qx + 10.4 * c1, 0.03, qz + 10.4 * s1, ou * c1, ou * s1, 1.0, sd, wb, pk);
                vtx(s, qx + ri * c1, 0.03, qz + ri * s1, iu * c1, iu * s1, 1.0, sd, wb, pk);
            }
        }
    }
    if 62 < cf && cf < 98 {
        tring(&mut y.c, qx, 0.03, qz, rf, 0.09, PAL_INK, 0.95, seed + 3.0, 32);
        tring(&mut y.c, qx, 0.04, qz, rf + 0.06, 0.022, PAL_EMBER, 0.9, seed + 4.0, 32);
        let n = if rf > 2.0 { y.n_of(90.0) } else { 0 };
        for _ in 0..n {
            let an = y.c.rr(0.0, 6.2832);
            let e = y.c.cam.eye;
            let (x, z) = (qx + rf * f_cos(an), qz + rf * f_sin(an));
            if f_hypot(x - e[0], z - e[2]) > 6.0 {
                let vy = y.c.rr(0.3, 1.2);
                let life = y.c.rr(0.4, 0.7);
                let size = y.c.rr(0.12, 0.22);
                y.blob(x, 0.1, z, -0.6 * f_cos(an), vy, -0.6 * f_sin(an), life, size, -0.2, 0.25, PAL_DUST);
            }
        }
    }
    if cf >= 62 {
        minami_sea(y, l, cf);
    }
    if (86..256).contains(&cf) {
        let (cr, cu) = y.cam_ru();
        let jm = y.jm(v);
        let e = y.c.cam.eye;
        let be = f_atan2(e[2] - qz, e[0] - qx);
        for i in 0..15 {
            let fi = i as f32;
            let s2 = i >= 8;
            let u = if s2 { f_clamp(((c - 172.0) - 5.0 * (fi - 8.0)) / 6.0, 0.0, 1.0) } else { f_clamp(((c - 86.0) - 6.0 * fi) / 8.0, 0.0, 1.0) };
            if u > 0.0 {
                y.cl.ct = joint_point(&jm[y.ck.holds[i]], [0.0; 3]);
                let hp = y.cl.ct;
                let an = if s2 { ((be + 1.0) + 0.61 * (fi - 8.0)) + 0.25 * hash01(fi, 2.2) } else { (be + 0.75) + 0.68 * fi };
                let ar = if s2 { 0.42 } else { 0.6 };
                let (ax, az) = (qx + ar * f_cos(an), qz + ar * f_sin(an));
                let (jx, jy, jz) = (hp[0], hp[1], hp[2]);
                let (dx, dy, dz) = (jx - ax, jy - 0.08, jz - az);
                let ll = f_max(0.05, f_sqrt(dx * dx + dy * dy + dz * dz));
                let hl = f_max(0.01, f_hypot(dx, dz));
                if jy > 0.15 {
                    skull(&mut y.c, ax, 0.07, az, 0.085, 0.98, (seed + 40.0) + fi, false, cr, cu);
                    bone_hand(&mut y.c, [ax, 0.08, az], [dx / ll, dy / ll, dz / ll], u * (ll - 0.08), 0.03, 0.98, (seed + 50.0) + 5.0 * fi, [-dz / hl, 0.0, dx / hl], 3);
                }
            }
        }
    }
    let (cr, cu) = y.cam_ru();
    if (96..246).contains(&cf) {
        let e = y.c.cam.eye;
        let (ux, uz) = (e[0] - qx, e[2] - qz);
        let ul = f_max(0.01, f_hypot(ux, uz));
        for i in 0..14i64 {
            let fi = i as f32;
            let h = hash01(fi, 5.3);
            let fr = 96.0 + 2.0 * ((5 * i) % 14) as f32;
            let u = f_clamp((c - fr) / 10.0, 0.0, 1.0);
            let an = 0.4488 * fi + 0.3 * h;
            let (ca, sa) = (f_cos(an), f_sin(an));
            if u > 0.0 && ((cf >= 130 && !(170..215).contains(&cf)) || (ca * ux + sa * uz) / ul < if cf < 130 { 0.7 } else { 0.35 }) {
                let rr = (1.0 + 0.5 * h) * (1.0 - 0.6 * w);
                let yy = ((-0.8 * (1.0 - u * (2.0 - u)) + -0.05) + -0.2 * h) + 0.3 * sink;
                wight(&mut y.c, [qx + rr * ca, yy, qz + rr * sa], -ca, -sa, 1.15 + 0.2 * h, 0.98, seed + 11.0 * fi, 0.9 * dr + 6.2832 * h, 2, 1.0, true, cr, cu);
            }
        }
    }
    if (240..290).contains(&cf) {
        let e1 = ease((c - 240.0) / 16.0);
        let crum = f_clamp((c - 266.0) / 22.0, 0.0, 1.0);
        let h = 1.6 * e1;
        let yc = h * (1.0 - 1.15 * crum);
        let ce = y.c.cam.eye;
        let (ex, ez) = (ce[0] - qx, ce[2] - qz);
        if h > 0.1 {
            for j in 0..5usize {
                let fj = j as f32;
                let y0 = h * ((fj + 0.2) / 5.0);
                let q = y0 / h;
                let r = ((1.1 * (1.0 - q)) * (1.0 + 0.3 * q)) + 0.12;
                let mm = 2.max(duel_sim::cl::floor_f32((6.2832 * r) / 0.42));
                for i in 0..mm {
                    let fi = i as f32;
                    let hs = hash01(fi + 7.0 * fj, seed + 5.0);
                    let an = 6.2832 * (((fi + 0.5 * (j & 1) as f32) + 0.3 * hs) / mm as f32) + (1.6 * (1.0 - e1)) * (1.0 - q);
                    let (ca, sa) = (f_cos(an), f_sin(an));
                    let f = if y0 > yc { f_clamp((y0 - yc) / (0.25 * h), 0.0, 1.0) } else { 0.0 };
                    if f < 0.98 && ca * ex + sa * ez > (if cf >= 260 { -0.2 } else { -0.7 }) * f_hypot(ex, ez) {
                        let p = [qx + r * ca, (y0 - 0.35 * (1.0 - q)) - 0.8 * f, qz + r * sa];
                        let arms = if hs > 0.75 { 2 } else { 1 };
                        wight(&mut y.c, p, -ca, -sa, 0.9 + 0.25 * hs, 0.98 * (1.0 - f), (seed + 13.0 * fj) + fi, 0.9 * dr + 6.2832 * hs, arms, 0.6 + 0.5 * (1.0 - q), true, cr, cu);
                    }
                }
            }
        }
        bankai::tower_ash(&mut y.c, qx, qz, h, 1.1, crum, rdt);
        if (248..266).contains(&cf) {
            bone_hand(&mut y.c, [qx + 0.1 * rx, 0.9 * h, qz + 0.1 * rz], [0.33 * rx, 0.89, 0.33 * rz], 0.6, 0.035, 0.98, seed + 60.0, [fx, 0.0, fz], 3);
        }
    }
    if (260..282).contains(&cf) {
        let g = 1.0 - (c - 260.0) / 22.0;
        bankai::crack_star(&mut y.c, qx, qz, 1.1, 0.98 * g, 0.98, seed + 9.0);
        y.c.light(qx, 0.3, qz, 1.0, 0.3, 0.12, 5.0, 2.0 * g, 6);
    }
    if cf >= 260 {
        for _ in 0..y.n_of(70.0) {
            let x = qx + y.c.rr(-7.0, 7.0);
            let yy = y.c.rr(1.5, 4.5);
            let z = qz + y.c.rr(-7.0, 7.0);
            let vx = y.c.rr(-0.2, 0.2);
            let vz = y.c.rr(-0.2, 0.2);
            let life = y.c.rr(1.4, 2.2);
            let size = y.c.rr(0.04, 0.09);
            y.blob(x, yy, z, vx, -0.35, vz, life, size, 0.08, 0.25, PAL_ASH);
        }
    }
}

// ---------------------------------------------------------------- the Shikai's (and 爆炎's) three

/// port: %YA-CPILLAR — a cinematic column of flame from the floor at (X Z) along (LX H LZ), base half-width R: an EMBER backing, two FIRE
/// masses swaying out of step, an EMBER stripe twisting up its front, the tier's white core, two licks off its sides and three off its top.
fn cpillar(c: &mut Ctx, x: f32, z: f32, lx: f32, lz: f32, r: f32, h: f32, k0: f32, ti: i64, seed: f32) {
    let k = ya_k(k0);
    let dr = flow_ph(c.clock);
    let s0 = f_abs(seed);
    let sd = -5.0 - s0;
    let (ux, uz) = (lx / f_max(0.01, h), lz / f_max(0.01, h));
    let rt = c.cam.right;
    let (rx, rz) = (rt[0], rt[2]);
    let b = away_from_eye(c.cam, [x, 0.0, z], 0.14);
    rib(c, b, [1.04 * lx, 1.06 * h, 1.04 * lz], 1.2 * r, 0.8 * r, [0.3, 0.15], sd - 20.0, 0.3, PAL_EMBER, k, dr, 0.05 * h, 6);
    for mi in 0..2 {
        let o = r * if mi == 0 { -0.3 } else { 0.3 };
        let mf = if mi == 0 { 1.0 } else { 0.82 + 0.12 * flow01(c.clock, 0.0, s0) };
        let (ox, oz) = (o * rx, o * rz);
        let fm = mi as f32;
        rib(c, [x + ox, 0.0, z + oz], [lx * mf, h * mf, lz * mf], 0.78 * r, 0.45 * r, [0.3, 0.15], sd - 7.0 * fm, 0.3, PAL_FIRE, k, dr + 2.1 * fm, 0.045 * h, 7);
    }
    let s = away_from_eye(c.cam, [x, 0.1, z], -0.06);
    rib(c, s, [0.95 * lx, 0.9 * h, 0.95 * lz], 0.16 * r, 0.1 * r, [0.3, 0.2], sd - 9.0, 0.15, PAL_EMBER, k, 2.0 * dr, 0.09 * h, 8);
    if ti > 0 {
        let cw = if ti == 1 { 0.25 } else { 0.42 };
        let p = away_from_eye(c.cam, [x, 0.0, z], -0.1);
        rib(c, p, [0.8 * lx, 0.78 * h, 0.8 * lz], cw * r, (0.45 * cw) * r, [0.3, 0.15], sd - 40.0, 0.25, PAL_HIT, k, dr + 1.0, 0.035 * h, 5);
    }
    for j in 0..5 {
        let f = j as f32;
        let hq = flow01(c.clock, f, s0);
        let top = j >= 2;
        let u = if top { 0.9 } else { 0.35 + 0.35 * hq };
        let sd2 = if top {
            0.55 * (f - 3.0)
        } else if j == 0 {
            -1.0
        } else {
            1.0
        };
        let o = (sd2 * 0.55) * r;
        let (cx, cy, cz) = ((x + u * lx) + o * rx, u * h, (z + u * lz) + o * rz);
        let tl = ((if top { 0.2 } else { 0.13 }) * h) * (0.65 + 0.5 * hq);
        let t = (sd2 * 0.45) * tl;
        ya_tongue(c, [cx, cy, cz], [tl * ux + t * rx, tl, tl * uz + t * rz], (if top { 0.32 } else { 0.22 }) * r, ti, k0, s0 + 31.0 * f, dr + f, 3, false, PAL_FIRE);
    }
}

/// port: %YA-SIGHT-BLOCKS — does a pillar at (X Z) stand on the eye E's line to an actor at (AX AZ), on the floor plane?
fn sight_blocks(x: f32, z: f32, e: [f32; 3], ax: f32, az: f32) -> bool {
    let (ex, ez) = (e[0], e[2]);
    let (dx, dz) = (ax - ex, az - ez);
    let l = f_max(0.01, f_hypot(dx, dz));
    let (vx, vz) = (x - ex, z - ez);
    let al = (vx * dx + vz * dz) / l;
    let lat = f_abs(vx * dz - vz * dx) / l;
    al > 0.5 && al < l - 0.5 && lat < 0.45 + 0.3 * (al / l)
}

/// port: YAMA-S5-BLADE — the blade's fire in an S5 cinematic at frame CF (YAMA-DRAW leaves it to the cinematic), CODE 1 不知火 (the
/// rest sheath to f62 and from f150, the spiral f10-62), CODE 2 焱熱地獄 (the rest sheath, the fire running down the edge f22-34). It
/// leaves the tip in `*ya-ct*`.
fn s5_blade(y: &mut Ya, m: &Match, a: Entity, cf: i64, code: i64) {
    let bl = blaze(m, a);
    let (ti, hs) = if bl { (2, 1.2) } else { (1, 1.0) };
    let dr = flow_ph(y.c.clock);
    let md = y.md(a);
    if md.weapon.is_empty() {
        return;
    }
    let wr = y.ck.weapon_r;
    y.cl.ct = joint_point(&md.joints[wr], [0.0, 0.0, -0.95]);
    y.cl.cb = joint_point(&md.joints[wr], [0.0, 0.0, -0.25]);
    let (tip, base) = (y.cl.ct, y.cl.cb);
    let mode = if bl { 10 } else { 0 };
    if code == 1 {
        if !(62..150).contains(&cf) {
            shikai::blade_fire(&mut y.c, tip, base, mode, ti, 0.0);
        }
        if (10..62).contains(&cf) {
            let (x0, y0, z0) = (base[0], base[1], base[2]);
            let (bx, by, bz) = (tip[0] - x0, tip[1] - y0, tip[2] - z0);
            let bl2 = f_max(0.01, f_sqrt(bx * bx + by * by + bz * bz));
            let (ax, ay, az) = (bx / bl2, by / bl2, bz / bl2);
            let (n1x, n1z) = (-az, ax);
            let nl = f_max(0.01, f_sqrt(n1x * n1x + n1z * n1z));
            let (n1x, n1z) = (n1x / nl, n1z / nl);
            let (n2x, n2y, n2z) = (n1z * ay, n1x * az - n1z * ax, -(n1x * ay));
            let cov = f_min(1.0, (cf - 10) as f32 / 24.0);
            let rr = hs * (0.17 - 0.09 * f_min(1.0, (cf - 10) as f32 / 30.0));
            let k = if cf < 58 { 0.95 } else { 0.95 * ((62 - cf) as f32 / 4.0) };
            let spin = flow_ph_at(y.c.clock, 37.699112);
            for s in 0..2 {
                for i in 0..8 {
                    let w0 = 0.125 * i as f32;
                    let w1 = w0 + 0.125;
                    let (u0, u1) = (1.0 - cov * w0, 1.0 - cov * w1);
                    let ph = 3.1416 * s as f32;
                    let (a0, a1) = ((spin + ph) + 7.0 * u0, (spin + ph) + 7.0 * u1);
                    let (c0, s0, c1, s1) = (rr * f_cos(a0), rr * f_sin(a0), rr * f_cos(a1), rr * f_sin(a1));
                    let p0 = [((x0 + u0 * bx) + c0 * n1x) + s0 * n2x, (y0 + u0 * by) + s0 * n2y, ((z0 + u0 * bz) + c0 * n1z) + s0 * n2z];
                    let p1 = [((x0 + u1 * bx) + c1 * n1x) + s1 * n2x, (y0 + u1 * by) + s1 * n2y, ((z0 + u1 * bz) + c1 * n1z) + s1 * n2z];
                    ya_seg(&mut y.c, p0, p1, 0.03 * hs, 0.024 * hs, ti, k, (400.0 + 9.0 * s as f32) + i as f32, dr + i as f32, PAL_FIRE);
                }
            }
        }
    } else {
        shikai::blade_fire(&mut y.c, tip, base, mode, ti, 0.0);
        if (22..34).contains(&cf) {
            let u = f_min(1.0, (cf - 21) as f32 / 6.0);
            let (x0, y0, z0) = (base[0], base[1], base[2]);
            let p1 = [x0 + u * (tip[0] - x0), y0 + u * (tip[1] - y0), z0 + u * (tip[2] - z0)];
            ya_seg(&mut y.c, [x0, y0, z0], p1, 0.05 * hs, 0.08 * hs, 2, 0.98, 500.0, dr, PAL_FIRE);
        }
    }
}

/// The embers rising off the victim (N-OF RATE: FIRE blobs on a ring 0.3-1.6 m round QX QZ), 不知火's from f150.
fn embers_ring(y: &mut Ya, qx: f32, qz: f32, rate: f32) {
    for _ in 0..y.n_of(rate) {
        let an = y.c.rr(0.0, 6.2832);
        let r = y.c.rr(0.3, 1.6);
        let yy = y.c.rr(0.1, 2.5);
        let vx = y.c.rr(-0.2, 0.2);
        let vy = y.c.rr(0.6, 1.4);
        let vz = y.c.rr(-0.2, 0.2);
        let life = y.c.rr(0.8, 1.4);
        let size = y.c.rr(0.03, 0.06);
        y.blob(qx + r * f_cos(an), yy, qz + r * f_sin(an), vx, vy, vz, life, size, -0.4, 0.3, PAL_FIRE);
    }
}

/// port: YAMA-SHIRANUI-LOOK — 不知火's look at frame CF: the blade (YAMA-S5-BLADE), the nine ghost lights waking round the victim, their
/// columns circling in, the tornado, its embers and the victim's smoke.
fn shiranui_look(y: &mut Ya, m: &Match, a: Entity, v: Entity, cf: i64) {
    s5_blade(y, m, a, cf, 1);
    let hs = if blaze(m, a) { 1.2 } else { 1.0 };
    let q = pos_of(m, v);
    let (qx, qz) = (q[0], q[2]);
    let clock = y.c.clock;
    let dr = flow_ph(clock);
    let seed = qx + 3.0 * qz;
    let e = y.c.cam.eye;
    if (40..126).contains(&cf) {
        let rise = f_clamp((cf - 64) as f32 / 8.0, 0.0, 1.0);
        let u = f_clamp((cf - 76) as f32 / 44.0, 0.0, 1.0);
        let rad = if cf < 120 { 4.0 - 3.2 * u } else { 0.8 - 0.07 * (cf - 120) as f32 };
        let spin = (0.15 * rise + 1.4 * u) + (3.2 * u) * u;
        let lean = 0.85 * u;
        let kc = if cf < 122 { 0.98 } else { 0.98 * ((126 - cf) as f32 / 4.0) };
        if cf >= 76 {
            tring(&mut y.c, qx, 0.0, qz, rad, 0.06, PAL_EMBER, 0.8 * kc, seed + 1.0, 24);
        }
        for i in 0..9i64 {
            if 40 + 2 * i > cf {
                continue;
            }
            let fi = i as f32;
            let an = (0.6981 * fi + 0.3 * hash01(fi, seed)) + spin;
            let (c, s) = (f_cos(an), f_sin(an));
            let (lx, lz) = (qx + rad * c, qz + rad * s);
            if cf < 64 {
                let pulse = 0.775 + 0.175 * f_cos(flow_ph_at(clock, 37.699112) + 3.1415927 * fi);
                let yy = 0.35 + 0.4 * hash01(fi + 3.0, seed);
                tring(&mut y.c, lx, 0.0, lz, 0.35, 0.06, PAL_EMBER, pulse, (seed + fi) + 2.0, 8);
                ya_tongue(&mut y.c, [lx, yy + 0.05 * f_sin(dr + fi), lz], [0.0, 0.8 * (0.7 + 0.3 * pulse), 0.0], 0.15, 0, 0.95 * pulse, (410.0 + fi) + seed, dr + fi, 3, false, PAL_HIT);
            } else {
                let h = ((hs * rise) * (3.2 + 1.6 * u)) * (0.85 + 0.25 * flow01(clock, fi, seed));
                let ws = f_max(0.2, near_cam(y.c.cam, lx, lz, 0.5, 4.0));
                cpillar(&mut y.c, lx, lz, -lean * c, -lean * s, (0.45 * ws) * (0.4 + 0.6 * rise), h * (0.3 + 0.7 * ws), kc, 2, (420.0 + fi) + seed);
            }
        }
    }
    if (124..166).contains(&cf) {
        let h = (10.0 * hs) * f_min(1.0, (cf - 123) as f32 / 6.0);
        let k = if cf < 150 { 0.98 } else { 0.98 * ((166 - cf) as f32 / 16.0) };
        let (ex, ez) = (e[0] - qx, e[2] - qz);
        tring(&mut y.c, qx, 0.0, qz, 1.3, 0.25, PAL_EMBER, 0.7 * k, seed + 5.0, 24);
        let b = away_from_eye(y.c.cam, [qx, 0.0, qz], 1.7);
        rib(&mut y.c, b, [0.0, 1.04 * h, 0.0], 0.16 * h, 0.33 * h, [0.3, 0.15], -431.0 - f_abs(seed), 0.35, PAL_EMBER, ya_k(k), dr + 1.0, 0.06 * h, 8);
        let cc = away_from_eye(y.c.cam, [qx, 0.0, qz], 1.3);
        rib(&mut y.c, cc, [0.0, h, 0.0], 0.13 * h, 0.28 * h, [0.3, 0.15], -430.0 - f_abs(seed), 0.35, PAL_FIRE, ya_k(k), dr, 0.06 * h, 8);
        for st in 0..6 {
            for i in 0..9 {
                let (u0, u1) = (i as f32 / 9.0, (i + 1) as f32 / 9.0);
                let sp = flow_ph_at(clock, 6.6) + 1.0472 * st as f32;
                let (a0, a1) = (sp + 8.17 * u0, sp + 8.17 * u1);
                let (r0, r1) = ((h / 10.0) * (1.0 + 1.6 * u0), (h / 10.0) * (1.0 + 1.6 * u1));
                let (ca0, sa0, ca1, sa1) = (f_cos(a0), f_sin(a0), f_cos(a1), f_sin(a1));
                let (w0, w1) = (h * (0.016 + 0.022 * u0), h * (0.016 + 0.022 * u1));
                let far = ex * (ca0 + ca1) + ez * (sa0 + sa1) < 0.0;
                let (p0, p1) = ([qx + r0 * ca0, h * u0, qz + r0 * sa0], [qx + r1 * ca1, h * u1, qz + r1 * sa1]);
                let sd = (seed + 12.0 * st as f32) + i as f32;
                if far {
                    ya_seg(&mut y.c, p0, p1, 0.8 * w0, 0.8 * w1, 0, k, sd, dr + i as f32, PAL_EMBER);
                } else {
                    ya_seg(&mut y.c, p0, p1, w0, w1, 2, k, sd, dr + i as f32, PAL_FIRE);
                }
            }
        }
        for j in 0..6 {
            let fj = j as f32;
            let an = flow_ph_at(clock, 3.6) + 1.0472 * fj;
            let u = 0.25 + 0.12 * fj;
            let ra = (h / 10.0) * (1.0 + 1.6 * u);
            let (c, s) = (f_cos(an), f_sin(an));
            let tl = h * (0.06 + 0.06 * flow01(clock, fj, seed));
            if ex * c + ez * s > 0.0 {
                ya_tongue(&mut y.c, [qx + ra * c, h * u, qz + ra * s], [(0.6 * tl) * c, tl, (0.6 * tl) * s], 0.04 * h, 2, k, (440.0 + fj) + seed, dr + fj, 3, false, PAL_FIRE);
            }
        }
        y.c.light(qx, 2.0, qz, 1.0, 0.45, 0.12, 7.0, 1.2 * k, 8);
    }
    if cf >= 150 {
        embers_ring(y, qx, qz, if cf < 166 { 70.0 } else { 20.0 });
        smoke(y, qx, qz);
    }
}

/// port: YAMA-ENNETSU-CINE-LOOK — 焱熱地獄's look at frame CF round the pair's midpoint M: the blade (YAMA-S5-BLADE), the floor pattern
/// (the line from the point, the spokes and the rings), the twelve marks and their pillars, the dome, the white fire inside, his hem
/// alight, the scorched ring, the ash and the smoke.
fn ennetsu_look(y: &mut Ya, m: &Match, a: Entity, v: Entity, cf: i64) {
    s5_blade(y, m, a, cf, 2);
    let bl = blaze(m, a);
    let (ti, hs) = if bl { (2, 1.2) } else { (1, 1.0) };
    let (p, q) = (pos_of(m, a), pos_of(m, v));
    let (px, pz, qx, qz) = (p[0], p[2], q[0], q[2]);
    let clock = y.c.clock;
    let dr = flow_ph(clock);
    let (mx, mz) = (0.5 * (px + qx), 0.5 * (pz + qz));
    let seed = 3.0 * mx + mz;
    let e = y.c.cam.eye;
    let kp = if cf < 160 { 0.95 } else { f_clamp(0.95 * ((186 - cf) as f32 / 26.0), 0.0, 0.95) };
    let th0 = f_atan2(qz - pz, qx - px);
    if (30..186).contains(&cf) {
        let (tx, tz) = (y.cl.ct[0], y.cl.ct[2]);
        let u = f_min(1.0, (cf - 29) as f32 / 6.0);
        ground_seg(&mut y.c, tx, tz, tx + u * (mx - tx), tz + u * (mz - tz), 0.012, 0.05, 1.0, 0.5, seed + 1.0, 0.2, toon_a(PAL_EMBER, kp));
    }
    if (34..186).contains(&cf) {
        let us = f_min(1.0, (cf - 33) as f32 / 12.0);
        for j in 0..8i64 {
            let th = th0 + 0.7854 * j as f32;
            let (c, s) = (f_cos(th), f_sin(th));
            ground_seg(&mut y.c, mx, mz, mx + (6.0 * us) * c, mz + (6.0 * us) * s, 0.012, 0.045, 1.0, 0.4, (seed + 2.0) + j as f32, 0.2, toon_a(PAL_EMBER, kp));
            for ri in 0..3i64 {
                let rr = 2.0 * (ri + 1) as f32;
                let pp = f_clamp((cf - (38 + 4 * ri)) as f32 / 12.0, 0.0, 1.0);
                if pp > 0.0 && 6.0 * us >= rr {
                    for qi in 0..4i64 {
                        let sd = if qi < 2 { 1.0 } else { -1.0 };
                        let qq = (qi % 2) as f32;
                        let b = (sd * 0.3927) * pp;
                        let (b0, b1) = (th + b * (0.5 * qq), th + b * (0.5 * (qq + 1.0)));
                        let sdd = (((seed + 10.0) + 4.0 * j as f32) + qi as f32) + 40.0 * rr;
                        ground_seg(&mut y.c, mx + rr * f_cos(b0), mz + rr * f_sin(b0), mx + rr * f_cos(b1), mz + rr * f_sin(b1), 0.012, 0.045, 1.0, 0.6, sdd, 0.2, toon_a(PAL_EMBER, kp));
                    }
                }
            }
        }
    }
    if (60..118).contains(&cf) {
        let lean = 1.5 * f_clamp((cf - 96) as f32 / 12.0, 0.0, 1.0);
        let kj = if cf < 110 { 0.98 } else { 0.98 * ((118 - cf) as f32 / 8.0) };
        for i in 0..12i64 {
            let fi = i as f32;
            let an = (th0 + 0.2618) + 0.5236 * fi;
            let (c, s) = (f_cos(an), f_sin(an));
            let (x, z) = (mx + 4.0 * c, mz + 4.0 * s);
            let g = f_clamp((cf - (66 + 3 * i)) as f32 / 6.0, 0.0, 1.0);
            if sight_blocks(x, z, e, px, pz) || sight_blocks(x, z, e, qx, qz) {
                continue;
            }
            if g <= 0.0 {
                ya_tongue(&mut y.c, [x, 0.02, z], [0.0, 0.5 * hs, 0.0], 0.1, ti, 0.95, (510.0 + fi) + seed, dr + fi, 3, false, PAL_FIRE);
            } else {
                cpillar(&mut y.c, x, z, -lean * c, -lean * s, 0.4, (6.0 * hs) * g, kj, ti, (520.0 + fi) + seed);
            }
        }
    }
    if (110..172).contains(&cf) {
        let g = f_min(1.0, (cf - 109) as f32 / 8.0);
        let fall = f_clamp((cf - 160) as f32 / 12.0, 0.0, 1.0);
        let k = if cf < 160 { 0.98 } else { 0.98 * (1.0 - fall) };
        let h = ((4.0 * hs) * (0.5 + 0.5 * g)) * (1.0 - 0.8 * fall);
        let lean = 4.2 * (0.95 * g - 1.3 * fall);
        let (ex, ez) = (e[0] - mx, e[2] - mz);
        let inside = f_hypot(ex, ez) < 5.0;
        for i in 0..20 {
            let fi = i as f32;
            let an = 0.31416 * fi + 0.1 * hash01(fi, seed);
            let (c, s) = (f_cos(an), f_sin(an));
            let (bx, bz) = (mx + 5.0 * c, mz + 5.0 * s);
            let far = ex * c + ez * s < 0.0;
            let hh = h * (0.85 + 0.25 * flow01(clock, fi, seed));
            let wd = 0.62;
            if far && !inside {
                let kk = away_from_eye(y.c.cam, [bx, 0.0, bz], 0.15);
                rib(&mut y.c, kk, [(-1.05 * lean) * c, 1.05 * hh, (-1.05 * lean) * s], 1.3 * wd, 0.0, [0.3, 0.12], (-530.0 - fi) - f_abs(seed), 0.3, PAL_INK, ya_k(k), dr + fi, 0.04, 4);
            }
            ya_tongue(&mut y.c, [bx, 0.02, bz], [-lean * c, hh, -lean * s], wd, 2, k, (540.0 + fi) + seed, dr + fi, 4, false, PAL_FIRE);
        }
        y.c.light(mx, 2.0, mz, 1.0, 0.45, 0.12, 8.0, 1.2 * k, 8);
    }
    if (128..160).contains(&cf) {
        let on_v = cf < 136;
        let (cx, cz) = if on_v { (qx, qz) } else { (px, pz) };
        let k = if cf < 154 { 0.98 } else { 0.98 * ((160 - cf) as f32 / 6.0) };
        for i in 0..10 {
            let fi = i as f32;
            let an = 0.6283 * fi + 0.4 * flow01(clock, fi, seed);
            let r = 1.2 + 0.8 * hash01(fi, seed);
            let (x, z) = (cx + r * f_cos(an), cz + r * f_sin(an));
            let hh = hs * (1.4 + 0.9 * flow01(clock, fi + 7.0, seed));
            ya_tongue(&mut y.c, [x, 0.02, z], [(-0.15 * hh) * f_cos(an), hh, (-0.15 * hh) * f_sin(an)], 0.22, 2, k, (560.0 + fi) + seed, dr + fi, 4, false, PAL_FIRE);
        }
        if !on_v {
            let (hy, hr) = if bl { (0.12, 0.26) } else { (0.55, 0.34) };
            for i in 0..7 {
                let fi = i as f32;
                let an = 0.8976 * fi + 0.3 * flow01(clock, fi, seed);
                let hh = 0.24 * (0.7 + 0.3 * flow01(clock, fi, 2.1));
                ya_tongue(&mut y.c, [px + hr * f_cos(an), hy, pz + hr * f_sin(an)], [0.0, hh, 0.0], 0.05, ti, k, (580.0 + fi) + seed, dr + fi, 3, false, PAL_FIRE);
            }
        }
    }
    if cf >= 160 {
        tring(&mut y.c, mx, 0.0, mz, 5.0, 0.3, PAL_EMBER, 0.8 * kp, seed + 7.0, 40);
    }
    if cf >= 150 {
        for _ in 0..y.n_of(if cf < 176 { 40.0 } else { 15.0 }) {
            let an = y.c.rr(0.0, 6.2832);
            let yy = y.c.rr(0.2, 2.0);
            let vx = y.c.rr(-0.3, 0.3);
            let vy = y.c.rr(0.5, 1.2);
            let vz = y.c.rr(-0.3, 0.3);
            let life = y.c.rr(1.0, 1.6);
            let size = y.c.rr(0.04, 0.08);
            y.blob(mx + 5.0 * f_cos(an), yy, mz + 5.0 * f_sin(an), vx, vy, vz, life, size, -0.3, 0.25, PAL_ASH);
        }
        smoke(y, qx, qz);
    }
}

/// port: YAMA-NADEGIRI-CINE-LOOK — 撫斬's look at frame CF: the hairline across the frame at the victim's neck (f40-41), the white seam
/// down him, the V of fire along the line through him and the scorch line, the embers.
fn nadegiri_look(y: &mut Ya, m: &Match, a: Entity, v: Entity, cf: i64) {
    let hs = if blaze(m, a) { 1.2 } else { 1.0 };
    let Line { qx, qz, fx, fz, rx, rz, .. } = line(m, a, v);
    let clock = y.c.clock;
    let dr = flow_ph(clock);
    let seed = qx + 3.0 * qz;
    if (40..=41).contains(&cf) {
        let (cx, cz) = (qx - 0.3 * fx, qz - 0.3 * fz);
        let p0 = [cx + -6.0 * rx, 1.45, cz + -6.0 * rz];
        let p1 = [cx + 6.0 * rx, 1.45, cz + 6.0 * rz];
        fx_crescent(&mut y.c, p0, p1, [cx + 0.8 * fx, 1.5, cz + 0.8 * fz], 0.025, false, 0.02, 600.0 + seed, PAL_INK, 0.98, 0.3);
    }
    if (84..122).contains(&cf) {
        let u = f_min(1.0, (cf - 83) as f32 / 4.0);
        let k = if cf < 114 { 0.98 } else { 0.98 * ((122 - cf) as f32 / 8.0) };
        let s = away_from_eye(y.c.cam, [qx, 1.9, qz], -0.4);
        rib(&mut y.c, s, [0.0, -1.9 * u, 0.0], 0.04, 0.08, [0.6, 0.3], -610.0 - f_abs(seed), 0.15, PAL_HIT, k, dr, 0.01, 4);
    }
    if (92..144).contains(&cf) {
        let g = f_min(1.0, (cf - 91) as f32 / 4.0);
        let k = if cf < 132 { 0.98 } else { 0.98 * ((144 - cf) as f32 / 12.0) };
        let sl = 8.0 * f_min(1.0, (cf - 91) as f32 / 10.0);
        for j in 0..24 {
            let sd = if j < 12 { -1.0 } else { 1.0 };
            let i = (j % 12) as f32;
            let s = -0.6 + 6.6 * ((i + 0.5) / 12.0);
            let (x0, z0) = (qx + s * fx, qz + s * fz);
            let off = sd * (0.08 + (0.45 * g) * f_min(1.0, 0.3 + 0.3 * f_abs(s)));
            let (x, z) = (x0 + off * rx, z0 + off * rz);
            let nq = f_max(0.15, near_cam(y.c.cam, x, z, 0.8, 3.5));
            let hh = (((hs * g) * nq) * (3.0 - 0.32 * f_abs(s))) * (0.8 + 0.3 * flow01(clock, i + 12.0 * sd, seed));
            let t = (sd * 0.4) * hh;
            ya_tongue(&mut y.c, [x, 0.02, z], [t * rx, hh, t * rz], 0.18 * nq, 2, k, ((620.0 + i) + 12.0 * sd) + seed, dr + i, 4, false, PAL_FIRE);
        }
        ground_seg(&mut y.c, qx, qz, qx + sl * fx, qz + sl * fz, 0.012, 0.07, 1.0, 0.6, seed + 3.0, 0.15, toon_a(PAL_INK, 0.95));
        ground_seg(&mut y.c, qx, qz, qx + sl * fx, qz + sl * fz, 0.014, 0.025, 1.0, 0.6, seed + 4.0, 0.1, toon_a(PAL_EMBER, k));
        y.c.light(qx, 1.0, qz, 1.0, 0.45, 0.12, 4.0, 0.9 * k, 7);
    }
    if cf >= 144 {
        ground_seg(&mut y.c, qx, qz, qx + 8.0 * fx, qz + 8.0 * fz, 0.012, 0.07, 1.0, 0.6, seed + 3.0, 0.15, toon_a(PAL_INK, 0.95));
    }
    if cf >= 96 {
        for _ in 0..y.n_of(if cf < 144 { 50.0 } else { 15.0 }) {
            let s = y.c.rr(0.0, 6.0);
            let x = (qx + s * fx) + y.c.rr(-0.5, 0.5);
            let yy = y.c.rr(0.1, 1.5);
            let z = (qz + s * fz) + y.c.rr(-0.5, 0.5);
            let vx = y.c.rr(-0.2, 0.2);
            let vy = y.c.rr(0.6, 1.4);
            let vz = y.c.rr(-0.2, 0.2);
            let life = y.c.rr(0.8, 1.4);
            let size = y.c.rr(0.03, 0.06);
            y.blob(x, yy, z, vx, vy, vz, life, size, -0.4, 0.3, PAL_FIRE);
        }
    }
}

// ---------------------------------------------------------------- the scripts

/// A caption's keys (CAPTION :kanji2 :mark :reading :sub :side 0 :ink :hanko).
struct Cap<'d> {
    kanji: &'d str,
    kanji2: Option<&'d str>,
    mark: Option<&'d str>,
    reading: &'d str,
    sub: &'d str,
    ink: bool,
}

impl<'d> Scene<'d> {
    /// His draw-mode looks' context on OUT.
    fn ya<'a>(&'a mut self, out: &'a mut FrameOut) -> Ya<'a, 'd> {
        let clock = self.draw.post.fx_clock;
        let fl = &mut self.fl;
        let kits = &mut fl.kits;
        Ya {
            c: Ctx { out, cam: &self.draw.camera, cos: &mut self.cos, fx: &mut self.fx, clock },
            ya: &mut kits.ya,
            cl: &mut kits.ya_cine,
            kn: &fl.kn.kits.ya,
            ck: fl.kn.kits.ya_cine,
            models: &self.models,
            lens: self.cine.lens_fov,
        }
    }

    /// CAPTION with :side 0 and the Kikon's hanko (none on an :ink card).
    fn ya_caption(&mut self, c: Cap<'d>) {
        let mut b = self.bcap(c.kanji);
        (b.kanji2, b.mark, b.reading, b.sub, b.side, b.ink, b.hanko) = (c.kanji2, c.mark, Some(c.reading), Some(c.sub), 0, c.ink, !c.ink);
        self.caption(b);
    }

    /// A shot's distance on a portrait window (PT) or a landscape one (LS): `(if (portrait-p) PT LS)`.
    fn pt(&self, pt: f32, ls: f32) -> f32 {
        if self.portrait_p() { pt } else { ls }
    }

    /// FACE-BEAT of E.
    fn ya_face(&mut self, e: Entity, f: Face, secs: f32) {
        if let Some(md) = self.model_mut(e) {
            crate::draw::fighter::face_beat(md, f, secs, false);
        }
    }

    /// A Kikon's frame 0 after the staging: A's clip, the victim's Kikon pose, both held, the ink frame (HF4: the negative is the finisher's).
    fn ya_open(&mut self, m: &Match, a: Entity, v: Entity, clip: &'d str, time: f32, speed: f32, hold: f32) {
        self.clip(m, a, clip, 2.0, speed, time);
        self.clip(m, v, "sh-kikon-victim", 4.0, 1.0, 0.0);
        self.hold_both(a, v, hold);
        self.impact("ink", 2.0);
    }

    /// The Konpaku's beat: the negative, the shatter on V, the ink splash at his feet, its sound and SHAKE.
    fn ya_shatter(&mut self, m: &Match, a: Entity, v: Entity, shake: [f32; 2]) {
        self.impact("negative", 2.0);
        self.shatter(m, v, Self::kikon_n(m, a), 1.0, 0.1);
        self.impact_splash_at(m, v, 0.0, 14.0, 0.08);
        self.sfx("konpaku-shatter", 1.0, 1.0);
        self.shake(shake[0], shake[1]);
    }

    /// port: YAMA-VICTIM-ATTACK — the victim's own first attack (his kit's :q move's clip, timed so its hit pose lands on f40 at x0.3),
    /// LATER frames of clip on and FROZEN (speed 0) for 撫斬; a generic flinch-in when his kit has none.
    fn ya_victim_attack(&mut self, m: &Match, v: Entity, later: i64, frozen: bool) {
        let kit = duel_sim::fighter::kit_of(m, v);
        match duel_sim::kit::kit_command_move(m.data, kit, "q").filter(|mv| !mv.clip.is_empty()) {
            Some(mv) => {
                let clip = duel_sim::kit::kit_move_clip(kit, &mv.clip);
                let time = ((0.max(mv.s as i64 - 9) + later) as f32 * mv.clip_speed) / 60.0;
                self.clip(m, v, clip, if frozen { 0.0 } else { 4.0 }, if frozen { 0.0 } else { mv.clip_speed }, time);
            }
            None => self.clip(m, v, "sh-clash", 4.0, if frozen { 0.0 } else { 1.0 }, 0.0),
        }
    }

    /// Yamamoto's scripts' step-mode look forms at frame CF (his place kept after them: 南's f296 reads it).
    pub(crate) fn yama_at(&mut self, m: &Match, k: YaCine, cf: i64, a: Entity, v: Entity) {
        match k {
            YaCine::Tenchi => self.ya_tenchi_at(m, cf, a, v),
            YaCine::Bankai => self.ya_bankai_at(m, cf, a, v),
            YaCine::Higashi => self.ya_higashi_at(m, cf, a, v),
            YaCine::Nishi => self.ya_nishi_at(m, cf, a, v),
            YaCine::Minami => self.ya_minami_at(m, cf, a, v),
            YaCine::Shiranui => self.ya_shiranui_at(m, cf, a, v),
            YaCine::Ennetsu => self.ya_ennetsu_at(m, cf, a, v),
            YaCine::Nadegiri => self.ya_nadegiri_at(m, cf, a, v),
        }
        let p = pos_of(m, a);
        self.fl.kits.ya_cine.a_at = [p[0], p[2]];
    }

    /// port: YAMA-TENCHI-CINE's AT forms.
    fn ya_tenchi_at(&mut self, m: &Match, cf: i64, a: Entity, v: Entity) {
        match cf {
            0 => {
                self.clip(m, a, "ya-tenchi", 2.0, 18.0 / 68.0, 0.0);
                self.clip(m, v, "sh-kikon-victim", 4.0, 1.0, 0.0);
                self.hold_both(a, v, 12.0);
                self.impact("ink", 2.0);
                self.cine_grade(Some("spot"));
            }
            12 => {
                self.card(Some(Card::Black), Some(a));
                self.back_rim(56.0, [0.91, 0.93, 0.96]);
                self.shot_on(m, a, 70.0, 3.2, 0.9, 1.2, 0.0, 0.8);
                self.lens(42.0, -8.0);
                self.silence(56.0);
                self.ya_caption(Cap { kanji: "天地灰尽", kanji2: None, mark: Some("北"), reading: "TENCHI KAIJIN", sub: "ZANKA NO TACHI", ink: false });
            }
            68 => {
                self.card(None, None);
                self.sfx("kikon-slash", 1.0, 1.0);
                self.impact("two-tone", 4.0);
                self.shot_pair(m, a, v, 1.0, 5.0, 1.4);
                self.lens(55.0, 0.0);
            }
            72 => self.impact("manga", 12.0),
            86 => {
                self.impact("negative", 2.0); // (HF4: the finishing strike's negative, after the opener's became ink)
                let q = pos_of(m, v);
                let (x, y, z) = (q[0], q[1] + 1.0, q[2]);
                let n = Self::kikon_n(m, a);
                let mut em = self.em();
                vfx::vfx_ash_burst(&mut em, x, y, z);
                crate::fx::stamps::vfx_konpaku_shatter(&mut em, x, y, z, n.max(0) as usize);
                self.impact_splash_at(m, v, 0.0, 14.0, 0.07);
                self.sfx("konpaku-shatter", 1.0, 1.0);
                self.sfx("sizzle", 1.0, 1.0);
                self.shake(0.2, 0.3);
            }
            110 => {
                self.shot_on(m, a, -35.0, 4.6, 0.5, 1.3, 0.0, 0.0);
                self.lens(48.0, 0.0);
                self.caption_exit();
            }
            _ => {}
        }
    }

    /// port: YAMA-BANKAI-CINE's AT forms.
    fn ya_bankai_at(&mut self, m: &Match, cf: i64, a: Entity, v: Entity) {
        let pa = pos_of(m, a);
        match cf {
            0 => {
                self.clip(m, a, "ya-bankai", 3.0, 2.2 / 1.8, 0.0);
                self.clip(m, v, Self::stance(m, v), 6.0, 1.0, 0.0);
                self.set_weapon(a, "ryujin-jakka");
                self.hold_both(a, v, 12.0);
                self.impact("ink", 2.0);
                self.sfx("awaken-rise", 1.0, 1.0);
            }
            12 => {
                awaken_burst(&mut self.em(), pa[0], 0.0, pa[2], false);
                self.shot_on(m, a, 25.0, 1.5, 0.45, 1.45, 0.0, 0.0);
                self.lens(88.0, 6.0);
                self.focus(36.0, None);
            }
            40 => {
                self.silence(20.0);
                self.shot_on(m, a, 200.0, 3.0, 0.8, 1.4, 0.0, 0.0);
                self.lens(50.0, 0.0);
            }
            44 => self.cine_grade(Some("spot")),
            60 => {
                self.set_weapon(a, "zanka");
                self.impact("ink", 2.0);
                self.card(Some(Card::White), Some(a));
                self.silhouette_black(a);
                self.ya_caption(Cap { kanji: "卍解", kanji2: Some("残火の太刀"), mark: None, reading: "BANKAI", sub: "ZANKA NO TACHI", ink: true });
                self.sfx("awaken-boom", 1.0, 1.0);
                self.shake(0.25, 0.4);
                self.shot_on(m, a, 15.0, 4.4, 0.6, 1.25, 0.0, 0.9);
                self.lens(40.0, 0.0);
            }
            118 => {
                self.card(None, None);
                self.unsilhouette();
                self.shot_on(m, a, -30.0, 6.5, 1.6, 1.1, 0.0, 0.0);
                self.lens(50.0, 0.0);
                let em = &mut self.em();
                awaken_burst(em, pa[0], 0.0, pa[2], true);
                crate::fx::crack::crack_add(em, pa[0], pa[2], 3.0);
                crate::fx::crack::crack_add(em, pa[0] + 3.5, pa[2] - 2.0, 2.2);
                crate::fx::crack::crack_add(em, pa[0] - 3.0, pa[2] + 2.5, 2.4);
            }
            _ => {}
        }
    }

    /// port: YAMA-HIGASHI-CINE's AT forms.
    fn ya_higashi_at(&mut self, m: &Match, cf: i64, a: Entity, v: Entity) {
        match cf {
            0 => {
                self.ya_open(m, a, v, "ya-kyoku", 15.0 / 60.0, 0.0, 12.0);
                self.cine_grade(Some("spot"));
                self.sfx("whoosh-heavy", 0.8, 1.0);
            }
            12 => {
                self.shot_on(m, a, -45.0, 2.6, 0.6, 1.5, 0.0, 0.8);
                self.lens(44.0, -6.0);
                self.silence(32.0);
                self.ya_caption(Cap { kanji: "旭日刃", kanji2: None, mark: Some("東"), reading: "KYOKUJITSUJIN", sub: "ZANKA NO TACHI", ink: false });
            }
            44 => {
                self.shot_pair(m, a, v, 1.0, self.pt(7.0, 5.0), 1.0);
                self.lens(50.0, 0.0);
                self.cine_slow(0.35);
                self.clip(m, a, "ya-kyoku", 0.0, 1.0, 15.0 / 60.0);
                self.sfx("whoosh-heavy", 0.6, 1.0);
            }
            58 => {
                self.clip(m, a, "ya-kyoku", 0.0, 0.0, 20.0 / 60.0);
                self.sfx("hs-tip", 1.4, 0.6);
                let l = line(m, a, v);
                let em = &mut self.em();
                for _ in 0..10 {
                    let x = (l.px + 1.86 * l.fx) + em.rr(-0.08, 0.08);
                    let z = (l.pz + 1.86 * l.fz) + em.rr(-0.08, 0.08);
                    let vx = em.rr(-0.3, 0.3);
                    let vy = em.rr(0.2, 0.6);
                    let vz = em.rr(-0.3, 0.3);
                    let life = em.rr(0.6, 1.0);
                    let size = em.rr(0.03, 0.06);
                    t_blob(em, x, 0.05, z, vx, vy, vz, life, size, -0.1, 0.2, PAL_ASH);
                }
            }
            62 => {
                self.cine_slow(1.0);
                self.silence(22.0);
                self.lens(70.0, 0.0);
                let l = line(m, a, v);
                let (tx, tz) = (l.px + 1.86 * l.fx, l.pz + 1.86 * l.fz);
                self.cine_cam((tx + -1.2 * l.fx) + 1.05 * l.rx, 0.15, (tz + -1.2 * l.fz) + 1.05 * l.rz, tx + 0.3 * l.fx, 0.35, tz + 0.3 * l.fz);
            }
            84 => {
                self.shot_on(m, a, 180.0, 6.5, 7.0, 0.0, 4.0, 0.0);
                self.lens(40.0, 0.0);
            }
            88 => {
                self.sfx("ground-crack", 1.0, 1.0);
                self.sfx("explode", 0.4, 1.0);
                self.shake(0.5, 0.5);
            }
            100 => {
                self.shot_on(m, v, 150.0, self.pt(5.6, 4.0), 1.0, 1.0, 0.0, 0.0);
                self.lens(50.0, 0.0);
            }
            104 => {
                self.impact("negative", 2.0);
                self.clip(m, v, "sh-crumple", 3.0, 1.0, 0.0);
                self.shatter(m, v, Self::kikon_n(m, a), 1.0, 0.1);
                self.impact_splash_at(m, v, 0.0, 14.0, 0.08);
                self.sfx("konpaku-shatter", 1.0, 1.0);
                self.shake(0.3, 0.4);
            }
            106 => self.impact("manga", 10.0),
            130 => {
                self.shot_on(m, a, 25.0, 7.0, 0.4, 1.0, 0.0, 0.0);
                self.lens(40.0, 0.0);
                self.caption_exit();
                self.clip(m, a, "ya-e-stance", 14.0, 1.0, 0.0);
            }
            _ => {}
        }
    }

    /// port: YAMA-NISHI-WIDE / -TRACK's no-subject CINE-CAM (`*cine-close*` and `*cine-subject*` cleared first).
    fn ya_cam_free(&mut self, e: [f32; 3], t: [f32; 3]) {
        (self.cine.close, self.cine.subject) = (false, None);
        self.cine_cam(e[0], e[1], e[2], t[0], t[1], t[2]);
    }

    /// port: YAMA-NISHI-FALL — 西's footfall I: the step and the heat roar growing; the victim recoils after the first two.
    fn ya_nishi_fall(&mut self, m: &Match, v: Entity, i: i64) {
        let g = 0.1 * (1 + i) as f32;
        self.sfx("step", 0.6, 1.0);
        self.sfx("sizzle", 0.7, 0.4 + g);
        self.sfx("awaken-rise", 0.5 + g, 0.3 + 2.0 * g);
        if i < 2 {
            self.clip(m, v, "sh-stagger", 3.0, 1.0, 0.0);
        }
    }

    /// port: YAMA-NISHI-CINE's AT forms and its step-mode YAMA-NISHI-TRACK (the walk's shot, f66-215, after the sim's step).
    fn ya_nishi_at(&mut self, m: &Match, cf: i64, a: Entity, v: Entity) {
        let l = line(m, a, v);
        match cf {
            0 => {
                self.ya_open(m, a, v, "ya-st-nishi", 0.0, 1.0, 10.0);
                self.cine_grade(Some("spot"));
            }
            10 => {
                self.shot_on(m, v, 145.0, self.pt(3.0, 2.2), 1.5, 1.3, 0.0, 0.0);
                self.lens(60.0, 0.0);
                self.cine_slow(0.3);
                self.ya_victim_attack(m, v, 0, false);
                self.sfx("sizzle", 0.7, 0.6);
            }
            40 => {
                self.shot_on(m, a, 70.0, 1.8, 1.35, 1.25, 0.4, 0.0);
                self.lens(80.0, 0.0);
                self.silence(12.0);
                self.cine_slow(0.5);
                // port: YAMA-WEAPON-KEEP — the victim's weapon's length and blade base, kept for the ash look
                let data: &'d duel_data::Data = self.data;
                let w = self.model(v).map_or("", |md| md.weapon);
                if !w.is_empty() {
                    let wp = &data.weapons[w];
                    self.fl.kits.ya_cine.cw = [wp.len, wp.base];
                }
                vfx::vfx_garb_block(&mut self.em(), l.px + 0.35 * l.fx, 1.2, l.pz + 0.35 * l.fz, l.fx, l.fz);
                let hand = self.fl.kn.kits.ya_cine.hand_r;
                let h = joint_point(&self.model(v).expect("the victim's model").joints[hand], [0.0; 3]);
                self.fl.kits.ya_cine.ct = h;
                vfx::vfx_scorch(&mut self.em(), h[0], h[1], h[2]);
            }
            44 => self.clip(m, v, "sh-flinch", 2.0, 1.0, 0.0),
            52 => {
                self.ya_weapon_ash(v);
                self.cine_slow(1.0);
                let mx = l.px + 2.0 * l.fx;
                let mz = l.pz + 2.0 * l.fz;
                let dd = self.pt(7.6, 5.6);
                self.ya_cam_free([mx - dd * l.rx, 1.3, mz - dd * l.rz], [mx, 1.0, mz]);
                self.lens(40.0, 0.0);
                self.sfx("sizzle", 0.8, 0.7);
            }
            53 => {
                self.clip(m, v, "sh-step-b", 2.0, 1.7, 0.0);
                self.sfx("whoosh-heavy", 0.7, 0.7);
            }
            64 => {
                self.clip(m, v, "sh-stagger", 2.0, 1.0, 0.0);
                self.sfx("land", 0.9, 0.5);
            }
            66 => {
                self.lens(50.0, 0.0);
                self.clip(m, a, "sh-walk-f", 8.0, 0.55, 0.0);
            }
            _ => {}
        }
        if (66..=215).contains(&cf) {
            // port: YAMA-NISHI-TRACK — 15 deg off straight behind him on his right, at his eye height, level along the walk
            let dd = self.pt(3.8, 4.3);
            let ds = if self.cine.draw_scale_e == Some(a) { self.cine.draw_scale } else { 1.0 };
            let ey = 1.5 * ds;
            let bx = -0.9659 * l.fx + 0.2588 * l.rx;
            let bz = -0.9659 * l.fz + 0.2588 * l.rz;
            self.ya_cam_free([l.px + dd * bx, ey, l.pz + dd * bz], [0.5 * (l.px + l.qx), ey, 0.5 * (l.pz + l.qz)]);
        }
        match cf {
            115 => {
                self.ya_nishi_fall(m, v, 0);
                self.ya_caption(Cap { kanji: "残日獄衣", kanji2: None, mark: Some("西"), reading: "ZANJITSU GOKUI", sub: "ZANKA NO TACHI", ink: false });
            }
            164 => self.ya_nishi_fall(m, v, 1),
            80 | 141 | 190 => self.clip(m, v, "sh-kikon-victim", 10.0, 1.0, 0.0),
            213 => self.ya_nishi_fall(m, v, 2),
            216 => {
                self.impact("ink", 2.0);
                self.sfx("cut-heavy", 1.2, 1.0);
                self.cine_slow(1.0);
                self.clip(m, a, "ya-st-nishi", 0.0, 1.0, 0.0);
                self.clip(m, v, "sh-kikon-victim", 0.0, 1.0, 0.0);
                self.shot_on(m, v, 0.0, 2.6, 1.4, 1.3, 0.0, 0.0);
                self.lens(50.0, 0.0);
            }
            222 => {
                self.lens(40.0, 0.0);
                self.sfx("explode", 0.7, 1.0);
                self.sfx("sizzle", 1.0, 1.0);
                self.cine_cam((l.px + -1.5 * l.fx) + 3.5 * l.rx, 0.4, (l.pz + -1.5 * l.fz) + 3.5 * l.rz, l.px + 1.2 * l.fx, 1.1, l.pz + 1.2 * l.fz);
            }
            226 => {
                self.impact("negative", 2.0);
                self.silhouette_black(v);
                self.clip(m, v, "sh-crumple", 3.0, 1.0, 0.0);
                self.shatter(m, v, Self::kikon_n(m, a), 1.0, 0.1);
                self.sfx("konpaku-shatter", 1.0, 1.0);
                self.shake(0.4, 0.4);
            }
            228 => self.impact("manga", 10.0),
            242 => {
                self.clip(m, v, "sh-down", 10.0, 1.0, 0.0);
                self.caption_exit();
            }
            252 => {
                self.shot_pair(m, a, v, 1.0, self.pt(9.0, 7.0), 1.6);
                self.lens(44.0, 0.0);
                let p = pos_of(m, a);
                vfx::vfx_burnout(&mut self.em(), p[0], p[2], true);
            }
            _ => {}
        }
    }

    /// port: YAMA-WEAPON-ASH — 西's f52: what is left of the victim's weapon falls as ash (30 shards along it) and the cinematic hides
    /// it (REFRESH-LOOK at CINE-END gives it back).
    fn ya_weapon_ash(&mut self, v: Entity) {
        let data: &'d duel_data::Data = self.data;
        let Some(md) = self.model(v) else { return };
        if md.weapon.is_empty() {
            return;
        }
        let w = &data.weapons[md.weapon];
        let tp = crate::rig::body_weapon_point(&md.joints, w.len);
        let bs = crate::rig::body_weapon_point(&md.joints, w.base);
        (self.fl.kits.ya_cine.ct, self.fl.kits.ya_cine.cb) = (tp, bs);
        let em = &mut self.em();
        for _ in 0..30 {
            let s = em.rnd();
            let vx = em.rr(-0.6, 0.6);
            let vy = em.rr(-0.3, 0.6);
            let vz = em.rr(-0.6, 0.6);
            let life = em.rr(1.0, 1.6);
            let size = em.rr(0.04, 0.08);
            super::ken::t_shard(em, tp[0] + s * (bs[0] - tp[0]), tp[1] + s * (bs[1] - tp[1]), tp[2] + s * (bs[2] - tp[2]), vx, vy, vz, life, size, 1.2, PAL_ASH);
        }
        if let Some(md) = self.model_mut(v) {
            md.weapon = "";
        }
    }

    /// port: YAMA-MINAMI-CINE's AT forms.
    fn ya_minami_at(&mut self, m: &Match, cf: i64, a: Entity, v: Entity) {
        match cf {
            0 => {
                self.ya_open(m, a, v, "ya-kaka", 16.0 / 60.0, 0.0, 12.0);
                self.cine_grade(Some("spot"));
            }
            12 => {
                self.shot_on(m, a, 15.0, 2.2, 1.0, 1.45, 0.0, 0.6);
                self.lens(50.0, 6.0);
                self.silence(38.0);
                self.sfx("awaken-rise", 0.5, 0.6);
                self.ya_caption(Cap { kanji: "火火十万億死", kanji2: Some("大葬陣"), mark: Some("南"), reading: "DAISOJIN", sub: "ZANKA NO TACHI", ink: false });
            }
            48 => self.clip(m, a, "ya-kaka", 0.0, 1.0, 19.0 / 60.0),
            50 => {
                self.shot_on(m, a, 0.0, 4.0, 4.5, 0.0, 1.5, 0.0);
                self.lens(44.0, 0.0);
            }
            51 => {
                self.sfx("ground-crack", 1.0, 1.0);
                self.shake(0.3, 0.4);
            }
            296 => {
                // (before this frame's step of his walk in the script: his place as the previous frame left it)
                let at = self.fl.kits.ya_cine.a_at;
                let q = pos_of(m, v);
                let l = line_of([at[0], 0.0, at[1]], q);
                let em = &mut self.em();
                for s in [3.4f32, 2.2, 1.0] {
                    crate::fx::crack::crack_add(em, l.qx - s * l.fx, l.qz - s * l.fz, 0.9);
                }
            }
            60 => {
                self.clip(m, a, "ya-kaka", 2.0, 0.0, 30.0 / 60.0);
                self.shot_on(m, v, 35.0, self.pt(6.6, 4.6), 0.45, 0.55, 0.0, 0.0);
                self.lens(40.0, 0.0);
                self.clip(m, v, "sh-bound", 6.0, 1.0, 0.0);
                self.sfx("ground-crack", 0.6, 0.6);
                self.sfx("bones", 1.0, 1.0);
            }
            68 => self.sfx("bones", 0.9, 1.0),
            76 => self.sfx("bones", 1.1, 1.0),
            84 => self.sfx("bones", 0.8, 1.0),
            92 => self.sfx("bones", 1.0, 1.0),
            130 => {
                self.clip(m, a, "sh-walk-f", 8.0, 0.55, 0.0);
                self.shot_on(m, a, 20.0, 9.0, 2.0, 1.0, 0.0, 0.0);
                self.lens(26.0, 0.0);
                self.sfx("step", 0.6, 1.0);
                self.sfx("bones", 0.7, 1.0);
            }
            179 | 228 | 277 => self.sfx("step", 0.6, 1.0),
            170 => {
                self.shot_on(m, v, 25.0, self.pt(3.0, 2.4), 0.6, 0.55, 0.0, 0.0);
                self.lens(45.0, 0.0);
                self.clip(m, v, "sh-struggle", 3.0, 1.0, 0.0);
                self.sfx("bones", 0.8, 1.0);
            }
            175 => {
                self.sfx("bones", 0.6, 1.0);
                self.shake(0.12, 0.15);
            }
            190 => {
                self.sfx("bones", 0.7, 1.0);
                self.shake(0.15, 0.15);
                self.sfx("ground-crack", 0.8, 0.4);
            }
            205 => {
                self.sfx("bones", 0.5, 1.0);
                self.shake(0.18, 0.2);
            }
            215 => {
                // port: YAMA-MINAMI-TOP — high over the victim, looking down 50 deg from the old man's side, no subject
                let l = line(m, a, v);
                let hh = self.pt(6.6, 5.6);
                self.ya_cam_free([l.qx - (0.84 * hh) * l.fx, hh, l.qz - (0.84 * hh) * l.fz], [l.qx, 0.3, l.qz]);
                self.lens(36.0, 0.0);
                self.clip(m, v, "sh-swallowed", 10.0, 1.0, 0.0);
                self.sfx("bones", 0.6, 1.0);
            }
            236 => self.sfx("bones", 0.5, 1.0),
            250 => self.sfx("ground-crack", 0.5, 0.7),
            260 => {
                self.impact("negative", 2.0);
                self.back_rim(6.0, [0.91, 0.93, 0.96]);
                self.caption_exit();
                let q = pos_of(m, v);
                let (qx, qz) = (q[0], q[2]);
                let n = Self::kikon_n(m, a);
                let em = &mut self.em();
                crate::fx::stamps::vfx_konpaku_shatter(em, qx, 0.9, qz, n.max(0) as usize);
                vfx::vfx_ash_burst(em, qx, 0.5, qz);
                vfx::vfx_ash_burst(em, qx + 0.5, 0.4, qz);
                vfx::vfx_ash_burst(em, qx, 0.4, qz + 0.5);
                self.sfx("konpaku-shatter", 1.0, 1.0);
                self.shake(0.35, 0.4);
            }
            262 => self.impact("manga", 10.0),
            266 => {
                self.shot_pair(m, a, v, 1.0, self.pt(13.0, 10.0), self.pt(5.0, 4.2));
                self.lens(44.0, 0.0);
                self.clip(m, v, "sh-down", 0.0, 1.0, 0.0);
                self.sfx("bones", 0.5, 0.6);
            }
            _ => {}
        }
    }

    /// port: YAMA-SHIRANUI-CINE's AT and step-mode forms.
    fn ya_shiranui_at(&mut self, m: &Match, cf: i64, a: Entity, v: Entity) {
        match cf {
            0 => {
                self.ya_open(m, a, v, "ya-shiranui", 0.0, 1.0, 10.0);
                self.sfx("whoosh-heavy", 0.8, 1.0);
            }
            10 => {
                self.shot_on(m, a, 60.0, self.pt(2.6, 1.8), 0.9, 1.1, 0.0, 0.6);
                self.lens(50.0, 5.0);
                self.silence(30.0);
                self.ya_caption(Cap { kanji: "不知火", kanji2: None, mark: None, reading: "SHIRANUI", sub: "RYUJIN JAKKA", ink: false });
            }
            40 => {
                self.shot_on(m, v, 180.0, self.pt(9.0, 7.0), 4.5, 0.4, 0.0, 0.0);
                self.lens(44.0, 0.0);
            }
            _ => {}
        }
        if (40..=56).contains(&cf) && cf % 2 == 0 {
            self.sfx("hs-tip", 1.5 + 0.02 * cf as f32, 0.3);
        }
        match cf {
            58 => {
                self.shot_pair(m, a, v, 1.0, self.pt(12.0, 9.0), 1.2);
                self.lens(46.0, 0.0);
                self.cine_slow(0.4);
                self.clip(m, a, "ya-n1a", 0.0, 1.0, 18.0 / 60.0);
            }
            63 => self.sfx("cut-heavy", 1.6, 0.6),
            66 => self.sfx("awaken-rise", 0.6, 0.8),
            76 => {
                self.cine_slow(1.0);
                self.shot_on(m, v, 0.0, 2.0, self.pt(12.0, 10.0), 0.0, 0.0, 0.0);
                self.lens(40.0, 0.0);
                self.shake(0.1, 0.4);
            }
            90 => self.shake(0.2, 0.4),
            102 => self.shake(0.3, 0.4),
            112 => self.shake(0.4, 0.4),
            120 => {
                self.shot_on(m, v, 0.0, 3.2, 0.5, 1.0, 0.0, 0.0);
                self.lens(36.0, 0.0);
            }
            122 => self.ya_shatter(m, a, v, [0.3, 0.4]),
            124 => {
                self.impact("manga", 10.0);
                self.sfx("explode", 0.5, 1.0);
            }
            126 => {
                self.shot_on(m, v, 30.0, 5.0, 0.3, 3.0, 0.0, 0.0);
                self.lens(60.0, 0.0);
                self.silhouette_black(v);
                self.clip(m, v, "sh-crumple", 3.0, 1.0, 0.0);
                self.sfx("sizzle", 1.0, 1.0);
            }
            150 => {
                self.shot_on(m, a, 160.0, self.pt(5.0, 3.5), 1.6, 1.3, 0.0, 0.0);
                self.lens(44.0, 0.0);
                self.caption_exit();
                self.clip(m, v, "sh-down", 10.0, 1.0, 0.0);
                self.clip(m, a, "ya-stance", 14.0, 1.0, 0.0);
            }
            _ => {}
        }
    }

    /// port: YAMA-ENNETSU-CINE's AT forms.
    fn ya_ennetsu_at(&mut self, m: &Match, cf: i64, a: Entity, v: Entity) {
        match cf {
            0 => {
                self.ya_open(m, a, v, "ya-st-enjo", 0.0, 1.0, 10.0);
                self.sfx("whoosh-heavy", 0.8, 1.0);
            }
            10 => {
                self.shot_on(m, a, 30.0, 2.0, 0.5, 0.8, 0.0, 0.5);
                self.lens(50.0, 0.0);
                self.silence(20.0);
                self.clip(m, a, "ya-blaze-in", 3.0, 0.6, 0.0);
                self.ya_caption(Cap { kanji: "焱熱地獄", kanji2: None, mark: None, reading: "ENNETSU JIGOKU", sub: "JOKAKU ENJO", ink: false });
            }
            24 => self.clip(m, a, "ya-blaze-in", 0.0, 0.0, 10.0 / 60.0),
            30 => self.sfx("sizzle", 0.8, 1.0),
            34 => {
                self.shot_on(m, a, 0.0, 2.0, self.pt(13.0, 10.0), 0.0, 1.5, 0.0);
                self.lens(44.0, 0.0);
            }
            60 => self.sfx("explode", 0.4, 0.6),
            66 => {
                self.shot_pair(m, a, v, 1.0, self.pt(7.5, 5.5), 0.6);
                self.lens(46.0, 0.0);
                self.clip(m, v, "sh-stagger", 4.0, 0.5, 0.0);
                self.sfx("awaken-rise", 0.7, 1.0);
                self.shake(0.2, 0.6);
            }
            96 => {
                self.sfx("explode", 0.6, 0.7);
                self.shake(0.2, 0.4);
            }
            110 => {
                self.shot_pair(m, a, v, 1.0, self.pt(15.0, 12.0), 2.5);
                self.lens(40.0, 0.0);
                self.silence(12.0);
            }
            122 => {
                self.sfx("awaken-boom", 0.6, 1.0);
                self.shake(0.3, 0.5);
            }
            130 => {
                self.shot_on(m, v, 0.0, 2.6, 1.4, 1.2, 0.0, 0.0);
                self.lens(50.0, 0.0);
            }
            132 => {
                self.impact("negative", 2.0);
                self.shatter(m, v, Self::kikon_n(m, a), 1.0, 0.1);
                self.impact_splash_at(m, v, 0.0, 14.0, 0.08);
                self.clip(m, v, "sh-crumple", 3.0, 1.0, 0.0);
                self.sfx("konpaku-shatter", 1.0, 1.0);
                self.shake(0.4, 0.4);
            }
            134 => self.impact("manga", 10.0),
            136 => {
                self.shot_on(m, a, 15.0, 2.4, 1.3, 1.2, 0.0, 0.0);
                self.lens(44.0, -4.0);
                self.silhouette_black(a);
                self.sfx("sizzle", 0.6, 1.0);
            }
            150 => self.clip(m, v, "sh-down", 10.0, 1.0, 0.0),
            160 => {
                self.unsilhouette();
                self.shot_pair(m, a, v, 1.0, self.pt(12.0, 9.0), 2.0);
                self.lens(44.0, 0.0);
                self.caption_exit();
                self.clip(m, a, "ya-st-enjo", 10.0, 1.0, 0.0);
                self.sfx("explode", 0.5, 1.0);
            }
            _ => {}
        }
    }

    /// port: YAMA-NADEGIRI-CINE's AT forms (YAMA-TURN-BACK at f44 is the sim's).
    fn ya_nadegiri_at(&mut self, m: &Match, cf: i64, a: Entity, v: Entity) {
        match cf {
            0 => {
                self.clip(m, a, "ya-nadegiri", 2.0, 0.0, 9.0 / 60.0);
                self.clip(m, v, "sh-kikon-victim", 4.0, 1.0, 0.0);
                self.ya_face(a, Face::Neutral, 2.6);
                self.hold_both(a, v, 12.0);
                self.impact("ink", 2.0);
            }
            12 => {
                self.shot_on(m, a, 35.0, self.pt(3.0, 2.2), 1.35, 1.3, 0.0, 0.25);
                self.lens(20.0, 0.0);
                self.silence(16.0);
                self.ya_caption(Cap { kanji: "撫斬", kanji2: None, mark: None, reading: "NADEGIRI", sub: "RYUJIN JAKKA", ink: false });
            }
            28 => {
                self.shot_on(m, a, 200.0, 2.4, 1.5, 1.3, 1.6, 0.0);
                self.lens(50.0, 0.0);
                self.cine_slow(0.3);
                self.ya_victim_attack(m, v, 0, false);
            }
            40 => {
                self.cine_slow(1.0);
                self.impact("ink", 2.0);
                self.sfx("hs-tip", 1.8, 0.5);
                self.ya_victim_attack(m, v, 4, true);
            }
            41 => self.clip(m, a, "ya-b-n3c", 0.0, 0.0, 16.0 / 60.0),
            44 => {
                self.shot_pair(m, a, v, 1.0, self.pt(6.0, 4.2), 1.2);
                self.lens(46.0, 0.0);
                self.clip(m, a, "ya-b-n3c", 6.0, 1.0, 19.0 / 60.0);
            }
            84 => {
                self.shot_on(m, v, 35.0, 2.6, 1.4, 1.2, 0.0, 0.0);
                self.lens(50.0, 0.0);
                self.silhouette_black(v);
            }
            86 => {
                self.ya_shatter(m, a, v, [0.2, 0.3]);
            }
            88 => self.impact("manga", 10.0),
            92 => {
                self.shot_on(m, v, 155.0, 3.6, 0.4, 1.0, 1.0, 0.0);
                self.lens(40.0, 0.0);
                self.clip(m, v, "sh-crumple", 3.0, 1.0, 0.0);
                self.sfx("sizzle", 1.0, 1.0);
            }
            96 => {
                self.sfx("explode", 0.6, 1.0);
                self.shake(0.3, 0.4);
            }
            106 => self.clip(m, v, "sh-down", 10.0, 1.0, 0.0),
            128 => {
                self.shot_pair(m, a, v, 1.0, self.pt(9.0, 7.0), 1.6);
                self.lens(44.0, 0.0);
                self.caption_exit();
            }
            _ => {}
        }
    }

    /// One of his Kikon cinematics' looks at frame CF with P1 as the actor and P2 as the victim, into OUT (debug 87448 / 87449's rows:
    /// draw/yama/probe.rs).
    pub(crate) fn yama_probe_look(&mut self, m: &Match, k: YaCine, cf: i64, out: &mut FrameOut) {
        let (a, v) = (m.p1, m.p2);
        let y = &mut self.ya(out);
        match k {
            YaCine::Higashi => higashi_look(y, line(m, a, v), cf),
            YaCine::Nishi => nishi_look(y, m, a, v, cf),
            YaCine::Minami => minami_look(y, m, a, v, cf),
            YaCine::Shiranui => shiranui_look(y, m, a, v, cf),
            YaCine::Ennetsu => ennetsu_look(y, m, a, v, cf),
            YaCine::Nadegiri => nadegiri_look(y, m, a, v, cf),
            YaCine::Tenchi | YaCine::Bankai => unreachable!("no probe row runs {k:?}"),
        }
    }

    /// Yamamoto's scripts' draw-mode look forms (their DURINGs, in script order) at frame CF, into OUT; DT is CINE-DT.
    pub(crate) fn yama_during(&mut self, m: &Match, k: YaCine, cf: i64, a: Entity, v: Entity, out: &mut FrameOut, dt: f32) {
        match k {
            YaCine::Tenchi => {
                if super::during(cf, 68, 168).is_some() {
                    let us = self.ui() as i64;
                    tenchi_slash(&mut out.ui, self.inputs.width, self.inputs.height, us, (cf - 68) as f32 / 60.0, 0.8);
                }
                if super::during(cf, 68, 86).is_some() {
                    let win = [self.inputs.width, self.inputs.height];
                    bankai::tenchi_split(&mut self.draw.post.grade_cut, win, cf - 68);
                }
            }
            YaCine::Bankai => {
                if let Some(u) = super::during(cf, 12, 60) {
                    let p = pos_of(m, a);
                    let c = &mut self.ctx(out);
                    crate::fx::stamps::vfx_charge(c, p[0], 2.4, p[2], u, dt);
                    crate::fx::vfx::vfx_aura(c, p[0], 0.0, p[2], 2.2, "hellfire", dt, 1.0 - u);
                }
            }
            YaCine::Higashi => {
                if super::during(cf, 84, 168).is_some() {
                    let l = line(m, a, v);
                    higashi_look(&mut self.ya(out), l, cf);
                }
            }
            YaCine::Nishi => {
                if super::during(cf, 0, 272).is_some() {
                    nishi_look(&mut self.ya(out), m, a, v, cf);
                }
            }
            YaCine::Minami => {
                if super::during(cf, 0, 300).is_some() {
                    minami_look(&mut self.ya(out), m, a, v, cf);
                }
            }
            YaCine::Shiranui => {
                if super::during(cf, 0, 174).is_some() {
                    shiranui_look(&mut self.ya(out), m, a, v, cf);
                }
            }
            YaCine::Ennetsu => {
                if super::during(cf, 0, 186).is_some() {
                    ennetsu_look(&mut self.ya(out), m, a, v, cf);
                }
            }
            YaCine::Nadegiri => {
                if super::during(cf, 0, 156).is_some() {
                    nadegiri_look(&mut self.ya(out), m, a, v, cf);
                }
            }
        }
    }
}
