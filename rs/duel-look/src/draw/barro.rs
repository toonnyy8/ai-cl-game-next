//! Lille Barro's base-form looks (DUEL_LILLE_CORE §12; the old Lisp's `%BR-AIM-LOOK`, `BR-CHARGE`, `%BR-SNIPE-LOOK`, redrawn by the hit
//! windows of his moves instead of a list of names). Diagramm's shots are instant lines (R3), so the line itself is what is drawn: the aim
//! light through the startup (the tell), then the crack at the muzzle and the line, gone in a third of a second. The jade and white shapes
//! become paint flakes by themselves (STYLE_OIL §8.2: `fx::paint::painted`). Cosmetic; no random stream, no heap.
use crate::draw::camera::Camera;
use crate::fx::shapes::{f_clamp, fx_disc, fx_shard, fx_star, h01, toon_a, toon_ribbon, Toon, PAL_HIT, PAL_INK, PAL_JADE, PAL_SMOKE};
use crate::fx::{f_hypot3, Ctx};
use crate::rig::{body_weapon_point, joint_point, Mat4, NJ};
use duel_data::{HitWin, Move};
use duel_sim::barro::state::{snipe_level, snipe_p, SNIPE_L2, SNIPE_L3};
use duel_sim::components::{Fighter, Phase};
use std::f32::consts::{FRAC_PI_2, FRAC_PI_4, TAU};
use duel_sim::math::{f_cos, f_max, f_min, f_sin, fwd_x, fwd_z};

/// Diagramm's muzzle, metres from the grip (weapons.json `diagramm` `len`).
pub const MUZZLE: f32 = 1.75;
/// A shot's look lasts this many frames from the crack.
const SHOT_F: i64 = 18;
/// The kick by level 1 / 2 / 3 (m, drawn only): thrown back over 3 frames, eased back over 14.
const KICK: [f32; 3] = [0.05, 0.14, 0.34];
/// A line is drawn at most this far (m): the arena's far wall.
const LINE_MAX: f32 = 31.0;
/// The head joint (rig.json's order) and the scope's eye in its frame.
pub const HEAD: usize = 4;
const EYE: [f32; 3] = [0.035, 0.05, -0.12];

/// Per side: where the muzzle was at the last crack (the kick throws the rifle up; the line stays) and that crack's (move start, frame).
#[derive(Clone, Copy, Debug, Default)]
pub struct BrLook {
    at: [f32; 3],
    key: (i64, i64),
}

fn ss(x: f32) -> f32 {
    let x = f_clamp(x, 0.0, 1.0);
    x * x * (3.0 - 2.0 * x)
}

/// A ranged window's reach (m): `vols` row 0 is `[1, from, length, ...]`.
fn line_len(h: &HitWin) -> f32 {
    h.vols.first().map_or(8.0, |v| f_min(LINE_MAX, v[2]))
}

/// The shot MV's window H reads as: 1 a rifle crack, 2 a heavy one, 3 the full 萬物貫通 (the snipe held 60 f); by its damage, so a
/// retuned move keeps a look its size.
fn shot_level(mv: &Move, h: &HitWin) -> usize {
    if snipe_p(&mv.name) && h.dmg >= 120 {
        3
    } else if h.dmg >= 60 {
        2
    } else {
        1
    }
}

/// The window that fires a shot: a ranged one, or the point-blank blast that ends a heavy swing (REI-KYORI, AS3's second).
fn fires(h: &HitWin, mv: &Move) -> bool {
    h.flags.iter().any(|f| f == "ranged") || matches!(mv.name.as_str(), "lb-n3c" | "lb-as3b")
}

/// The last shot window at or before frame SF.
fn last_shot(mv: &Move, sf: i64) -> Option<&HitWin> {
    mv.hits.iter().filter(|h| fires(h, mv) && h.from as i64 <= sf).max_by_key(|h| h.from)
}

/// What an awakened form's wings do at F's frame of MV: (the strike: every tip on the hit point, the spread: the fan thrown open for
/// a shot, frames since the last shot).
pub fn wing_beat(f: &Fighter, mv: Option<&Move>) -> (f32, f32, f32) {
    let Some(mv) = mv.filter(|_| f.phase == Some(Phase::Main)) else { return (0.0, 0.0, 99.0) };
    let Some(h) = mv.hits.first() else { return (0.0, ss(f.sf as f32 / 12.0), 99.0) }; // (a charge: the fan opens and stays)
    let (a, end) = ((f.sf - h.from as i64) as f32, mv.hits.last().map_or(0, |h| h.to) as f32 - h.from as f32);
    let k = if a < 0.0 { ss(1.0 + a / 5.0) } else { 1.0 - ss((a - end - 3.0) / 14.0) };
    let shot = last_shot(mv, f.sf).map_or(99.0, |h| (f.sf - h.from as i64) as f32);
    if fires(h, mv) { (0.0, if a < 0.0 { ss(f.sf as f32 / 8.0) } else { k }, shot) } else { (k, 0.0, shot) }
}

/// `BR-KICK`: how far back (m) the shot has thrown him at F's frame.
pub fn kick(f: &Fighter, mv: &Move) -> f32 {
    if f.phase != Some(Phase::Main) {
        return 0.0;
    }
    let Some(h) = last_shot(mv, f.sf) else { return 0.0 };
    let a = (f.sf - h.from as i64) as f32;
    let k = if a < 3.0 { (a + 1.0) / 3.0 } else { 1.0 - ss((a - 3.0) / 14.0) };
    KICK[shot_level(mv, h) - 1] * f_max(0.0, k)
}

/// The screen axes' point round a centre: R at angle AN on the camera plane.
fn on_screen(cam: &Camera, an: f32) -> [f32; 3] {
    let (c, s) = (f_cos(an), f_sin(an));
    [0, 1, 2].map(|j| c * cam.right[j] + s * cam.upv[j])
}

/// The aim light from the muzzle P to T: jade, wider by the level, 3 with a white core (the old level 1, grey, was lost on the plaza).
fn aim_light(c: &mut Ctx, p: [f32; 3], t: [f32; 3], lv: usize, k: f32, pal: f32) {
    let d = [0, 1, 2].map(|j| t[j] - p[j]);
    let (w0, w1) = [(0.018, 0.013), (0.028, 0.020), (0.045, 0.030)][lv - 1];
    let (k0, k1) = if lv == 1 { (0.7 * k, 0.55 * k) } else { (0.9 * k, 0.7 * k) };
    let t0 = Toon { heat: [1.0, 0.8], wob: 0.01, segs: 2, k1: toon_a(pal, k1), ..Toon::new(-730.0, toon_a(pal, k0)) };
    toon_ribbon(c, p, d, w0, w1, &t0);
    if lv == 3 {
        let t1 = Toon { heat: [1.0, 1.0], wob: 0.0, segs: 2, k1: toon_a(PAL_HIT, 0.7 * k), ..Toon::new(-731.0, toon_a(PAL_HIT, 0.9 * k)) };
        toon_ribbon(c, p, d, 0.010, 0.007, &t1);
    }
}

/// The scope's glint at his eye, size G.
fn glint(c: &mut Ctx, eye: [f32; 3], g: f32, rot: f32, seed: f32) {
    fx_star(c, eye[0], eye[1], eye[2], 0.07 * g, g, 4, rot, 0.0, 0.0, 0.02, seed, PAL_HIT, 0.95, 0.6);
}

/// Where he stands and looks this drawing, for his looks: feet, facing, the opponent's distance, the joints, the side's seed.
pub struct At<'a> {
    pub p: [f32; 3],
    pub yaw: f32,
    pub dist: f32,
    pub jm: &'a [Mat4; NJ],
    pub side: usize,
    /// Where his lines leave from (Diagramm's muzzle, or a wing's tip), and their palette.
    pub mz: [f32; 3],
    pub pal: f32,
}

impl At<'_> {
    fn u(&self) -> [f32; 3] {
        [fwd_x(self.yaw), 0.0, fwd_z(self.yaw)]
    }
    /// The point AHEAD metres along his facing at chest height.
    fn ahead(&self, d: f32) -> [f32; 3] {
        let u = self.u();
        [self.p[0] + d * u[0], self.p[1] + 1.25, self.p[2] + d * u[2]]
    }
    fn eye(&self) -> [f32; 3] {
        joint_point(&self.jm[HEAD], EYE)
    }
}

/// `BR-DRAW` (the kit's `:draw`): the snipe's charge while held, the aim light through a shot's startup, the shot from its crack on.
pub fn br_draw(c: &mut Ctx, st: &mut BrLook, f: &Fighter, mv: Option<&Move>, at: &At) {
    let Some(mv) = mv else { return };
    if f.phase == Some(Phase::Hold) && snipe_p(&mv.name) {
        return br_charge(c, f.hold, at);
    }
    if f.phase != Some(Phase::Main) {
        return;
    }
    let mz = at.mz;
    match last_shot(mv, f.sf) {
        Some(h) if f.sf - (h.from as i64) < SHOT_F => {
            let key = (f.cls_t, h.from as i64);
            if st.key != key {
                (st.key, st.at) = (key, mz);
            }
            shot(c, st.at, at, shot_level(mv, h), if h.vols[0][0] >= 1.0 { line_len(h) } else { 0.0 }, f.sf - h.from as i64);
        }
        _ => {}
    }
    // the next ranged window's tell: the light steadies on him, the scope flares over the last 3 frames (the squeeze)
    let next = mv.hits.iter().filter(|h| fires(h, mv) && h.vols[0][0] >= 1.0 && h.from as i64 > f.sf).min_by_key(|h| h.from);
    if let Some(h) = next {
        let left = h.from as i64 - f.sf;
        let from = last_shot(mv, f.sf).map_or(0, |h| h.from as i64 + 4);
        if f.sf < from {
            return;
        }
        let lv = shot_level(mv, h);
        let u = f_clamp((f.sf - from) as f32 / f_max(1.0, (h.from as i64 - from) as f32), 0.0, 1.0);
        let q = if left <= 3 { (4 - left) as f32 / 3.0 } else { 0.0 };
        let len = if lv == 3 { LINE_MAX } else { f_min(line_len(h), f_max(0.6, at.dist - 0.3)) };
        aim_light(c, mz, at.ahead(len), lv, 0.35 + 0.65 * ss(u * 1.6), at.pal);
        glint(c, at.eye(), [0.12, 0.24, 0.42][lv - 1] + 0.10 * u + 0.35 * q, FRAC_PI_4 + 0.4 * q, 881.0 + at.side as f32);
        if q > 0.0 {
            fx_disc(c, mz[0], mz[1], mz[2], 0.04 + 0.05 * q, 0.05, 883.0 + at.side as f32, PAL_HIT, 0.9 * q, 0.5);
        }
    }
}

/// The crack at the muzzle M and the line LEN metres long (0: a point-blank blast), A frames after it, by level LV.
fn shot(c: &mut Ctx, m: [f32; 3], at: &At, lv: usize, len: f32, a: i64) {
    let (fa, u) = (a as f32, at.u());
    let r = [f_cos(at.yaw), -f_sin(at.yaw)];
    let big = [1.0, 1.35, 2.0][lv - 1];
    let sd = 750.0 + 40.0 * at.side as f32;
    if a < 2 {
        fx_disc(c, m[0] + 0.15 * u[0], m[1], m[2] + 0.15 * u[2], 0.13 * big, 0.12, sd, PAL_HIT, 0.98 - 0.3 * fa, 0.5);
        fx_star(c, m[0], m[1], m[2], 0.10, 0.55 * big, if lv == 3 { 12 } else { 7 }, 0.7 * lv as f32, 0.0, 0.0, 0.12, sd + 1.0, at.pal, 0.95, 0.4);
        if lv >= 2 {
            fx_star(c, m[0], m[1], m[2], 0.14, 0.75 * big, 9, 0.3, 0.0, 0.0, 0.15, sd + 2.0, PAL_INK, 0.9, 0.3);
        }
    }
    if a < 4 {
        for i in 0..3 + 2 * lv {
            let fi = i as f32;
            let (sp, el) = (0.6 * (h01(fi, sd + 3.0) - 0.5), 0.5 * (h01(fi, sd + 4.0) - 0.5));
            let d = big * (0.3 + 0.35 * fa * (0.6 + h01(fi, sd + 5.0)));
            let v = [u[0] + sp * r[0], el, u[2] + sp * r[1]];
            let pal = if lv == 1 { PAL_HIT } else { at.pal };
            fx_shard(c, m[0] + d * v[0], m[1] + d * v[1], m[2] + d * v[2], v[0], v[1], v[2], 0.22 * big, 0.025, 0.05, sd + 10.0 + fi, pal, 1.0 - 0.22 * fa, 0.3);
        }
    }
    // the line, all of it at once (R3: nothing travels), thinning away; a white core over its first frames
    if len > 0.0 {
        let hold = [3.0, 5.0, 8.0][lv - 1];
        let k = 1.0 - ss((fa - hold) / 9.0);
        let w = 0.012 + [0.035, 0.08, 0.24][lv - 1] * (1.0 - ss(fa / (hold + 6.0)));
        if k > 0.02 {
            let (p, d) = ([m[0] + 0.2 * u[0], m[1], m[2] + 0.2 * u[2]], [(len - 0.2) * u[0], 0.0, (len - 0.2) * u[2]]);
            let band = |pal: f32, s: f32, h: f32, k: f32| Toon { heat: [1.0, h], wob: 0.03, segs: 3, k1: toon_a(pal, 0.85 * k), ..Toon::new(s - fa, toon_a(pal, k)) };
            toon_ribbon(c, p, d, w, 0.7 * w, &band(at.pal, -760.0, 0.8, 0.98 * k));
            if fa < hold {
                toon_ribbon(c, p, d, 0.35 * w, 0.25 * w, &band(PAL_HIT, -761.0, 1.0, 0.95));
            }
            // flakes torn off along the line, drifting out from it as it dies
            let n = [6, 12, 26][lv - 1];
            for i in 0..n {
                let fi = i as f32;
                let s = len * (fi + h01(fi, sd + 20.0)) / n as f32;
                let an = TAU * h01(fi, sd + 21.0);
                let off = (0.03 + w) + 0.035 * fa * (0.4 + h01(fi, sd + 22.0)) * big;
                let o = [f_cos(an) * r[0], f_sin(an), f_cos(an) * r[1]];
                let q = [0, 1, 2].map(|j| m[j] + s * u[j] + off * o[j]);
                fx_shard(c, q[0], q[1], q[2], u[0], 0.25 * o[1], u[2], (0.16 + 0.1 * h01(fi, sd + 23.0)) * big, 0.03 * big, 0.04, sd + 30.0 + fi, at.pal, k, 0.2);
            }
        }
        // 萬物貫通: rings bursting off the line where it goes through
        if lv == 3 && a < 9 {
            for (j, dd) in [1.5, 5.0, 10.0].into_iter().enumerate().filter(|x| x.1 < len) {
                let (rr, kk) = (0.25 + 0.16 * fa, 0.9 * (1.0 - fa / 9.0));
                for q in 0..8 {
                    let an = FRAC_PI_4 * q as f32 + 0.4 * j as f32;
                    let o = [f_cos(an) * r[0], f_sin(an), f_cos(an) * r[1]];
                    let p = [0, 1, 2].map(|x| m[x] + dd * u[x] + rr * o[x]);
                    fx_shard(c, p[0], p[1], p[2], o[0], o[1], o[2], 0.2, 0.03, 0.04, sd + 60.0 + (q + 8 * j) as f32, at.pal, kk, 0.3);
                }
            }
        }
    }
    if (2..=16).contains(&a) {
        let v = (fa - 2.0) / 14.0;
        for i in 0..lv {
            let fi = i as f32;
            fx_disc(c, m[0] + 0.2 * fi * u[0], m[1] + 0.4 * v + 0.08 * fi, m[2] + 0.2 * fi * u[2], big * (0.08 + 0.14 * v), 0.25, sd + 50.0 + fi, PAL_SMOKE, 0.7 * (1.0 - v), 0.2);
        }
    }
}

/// The snipe held H frames (`BR-CHARGE`, the kit's `:charge`, only keeps the generic fire charge away): the reticle closing on him over each level, the aim light, light gathering
/// into the muzzle, the scope's glint, and a flash the moment a level is reached (the player's cue to let go).
fn br_charge(c: &mut Ctx, h: i64, at: &At) {
    let lv = snipe_level(h) as usize;
    let (la, lb) = (SNIPE_L2, SNIPE_L3);
    let mz = body_weapon_point(at.jm, MUZZLE);
    let gp = body_weapon_point(at.jm, 0.0);
    let (d, fl) = ([0, 1, 2].map(|j| mz[j] - gp[j]), ((h / 2) % 2) as f32);
    let dl = f_max(1e-4, f_hypot3(d[0], d[1], d[2]));
    let b = d.map(|x| x / dl);
    let p = f_clamp((h - [0, la, lb][lv - 1]) as f32 / (lb - la) as f32, 0.0, 1.0);
    let pal = if lv == 1 { PAL_INK } else { PAL_JADE };
    let t = at.ahead(f_max(1.0, at.dist));
    // the reticle: four brackets closing in, turned 45 degrees a level; a ring of ticks from level 2; locked at the top
    let r = 0.42 + 0.9 * (1.0 - ss(p));
    for q in 0..4 {
        let o = on_screen(c.cam, FRAC_PI_4 * (lv - 1) as f32 + FRAC_PI_2 * q as f32);
        fx_shard(c, t[0] + r * o[0], t[1] + r * o[1], t[2] + r * o[2], -o[0], -o[1], -o[2], 0.5, 0.1, 0.03, 710.0 + q as f32, pal, 0.97, 0.9);
    }
    if lv >= 2 {
        for q in 0..12 {
            let an = std::f32::consts::FRAC_PI_6 * q as f32 + 0.02 * h as f32;
            let (o, g) = (on_screen(c.cam, an), on_screen(c.cam, an + FRAC_PI_2));
            let rr = r + 0.3;
            fx_shard(c, t[0] + rr * o[0], t[1] + rr * o[1], t[2] + rr * o[2], g[0], g[1], g[2], 0.2, 0.045, 0.02, 714.0 + q as f32, PAL_JADE, if lv == 3 { 0.95 } else { 0.75 }, 0.9);
        }
    }
    if lv == 3 && p >= 1.0 {
        fx_disc(c, t[0], t[1], t[2], 0.12 + 0.04 * fl, 0.03, 727.0, PAL_HIT, 0.95, 0.95);
    }
    aim_light(c, mz, if lv == 3 { at.ahead(LINE_MAX) } else { at.ahead(f_max(0.6, at.dist - 0.3)) }, lv, 0.8 + 0.2 * fl, PAL_JADE);
    for i in 0..2 + 3 * lv {
        let fi = i as f32;
        let ph = ((h + 5 * i as i64) % 16) as f32 / 16.0;
        let (o, r) = (on_screen(c.cam, 2.39996 * fi + 0.11 * h as f32), 1.2 - 1.1 * ph);
        let k = ss(4.0 * ph) * (1.0 - ss((ph - 0.82) / 0.18));
        let q = [0, 1, 2].map(|j| mz[j] + r * o[j] + 0.5 * r * b[j]);
        fx_star(c, q[0], q[1], q[2], 0.03, 0.12, 4, 0.5 * fi, 0.0, 0.0, 0.05, 700.0 + fi, pal, 0.95 * k, 0.4);
    }
    if lv >= 2 {
        fx_disc(c, mz[0], mz[1], mz[2], 0.11 + 0.08 * (lv - 2) as f32 + 0.025 * fl, 0.1, 716.0, PAL_JADE, 0.85, 0.4);
    }
    glint(c, at.eye(), [0.14, 0.28, 0.5][lv - 1] * (0.8 + 0.2 * (h % 3) as f32), FRAC_PI_4 + 0.03 * h as f32, 717.0);
    // the level reached
    let up = if (la..la + 10).contains(&h) { Some(h - la) } else if (lb..lb + 10).contains(&h) { Some(h - lb) } else { None };
    if let Some(u) = up {
        let (t1, big) = (u as f32 / 10.0, if h >= lb { 1.6 } else { 1.0 });
        if u < 2 {
            fx_disc(c, mz[0], mz[1], mz[2], 0.45 * big, 0.05, 735.0, PAL_HIT, 0.98 - 0.3 * u as f32, 0.5);
        }
        fx_star(c, mz[0], mz[1], mz[2], 0.15, big * (0.6 + 1.2 * ss(t1)), if h >= lb { 12 } else { 8 }, 0.3 * h as f32, 0.0, 0.0, 0.1, 736.0, PAL_JADE, 1.0 - t1, 0.45);
        let rr = big * (0.5 + 1.1 * ss(t1));
        for q in 0..8 {
            let o = on_screen(c.cam, 0.39 + FRAC_PI_4 * q as f32);
            fx_shard(c, t[0] + rr * o[0], t[1] + rr * o[1], t[2] + rr * o[2], o[0], o[1], o[2], 0.36, 0.07, 0.04, 740.0 + q as f32, PAL_JADE, 1.0 - t1, 0.9);
        }
    }
}

/// `BR-KICK-POSE` (the kit's `:pose`): the whole drawn body thrown back by `kick`, along his facing.
pub fn kick_pose(f: &Fighter, mv: Option<&Move>, jm: &mut [Mat4; NJ], yaw: f32) {
    let k = mv.map_or(0.0, |mv| kick(f, mv));
    if k > 0.001 {
        for j in jm.iter_mut() {
            j[12] -= k * fwd_x(yaw);
            j[14] -= k * fwd_z(yaw);
        }
    }
}

/// The left eye's centre (weapons `lb-eye-open`'s own place in the head's frame), a little out so the flare is not inside the head.
pub fn left_eye(jm: &[Mat4; NJ]) -> [f32; 3] {
    joint_point(&jm[HEAD], [-0.0374, 0.1492, -0.095])
}

/// `BR-EYE-LOOK`: the left eye (its centre P) opening AGE seconds ago: the mark on it flares into four long jade strokes.
pub fn eye_flare(c: &mut Ctx, p: [f32; 3], age: f32) {
    let k = 0.95 - 1.6 * age;
    if k <= 0.02 {
        return;
    }
    for i in 0..4 {
        let o = on_screen(c.cam, FRAC_PI_4 + FRAC_PI_2 * i as f32);
        let r = 0.10 + 0.5 * ss(3.0 * age);
        fx_shard(c, p[0] + r * o[0], p[1] + r * o[1], p[2] + r * o[2], o[0], o[1], o[2], 0.42, 0.035, 0.05, 3.0 + i as f32, PAL_JADE, k, 0.3);
    }
    fx_star(c, p[0], p[1], p[2], 0.05, 0.16, 8, 0.4, 0.0, 0.0, 0.1, 7.0, PAL_HIT, k, 0.3);
}

#[cfg(test)]
mod tests {
    use super::*;

    fn mv(name: &str) -> &'static Move {
        let d = Box::leak(Box::new(duel_data::Data::embedded()));
        d.moves.iter().find(|m| m.name == name).unwrap()
    }

    /// The look's size follows the move's own windows: every ranged move of his fires, the held snipe is the only level 3, and no swing
    /// but the two that end in a shot does.
    #[test]
    fn shots_follow_the_moves_windows() {
        let lv = |n: &str| last_shot(mv(n), 1000).map(|h| shot_level(mv(n), h));
        assert_eq!(["lb-sa", "lb-n1a", "lb-n1b", "lb-n1b2", "lb-n1b3", "lb-n1c"].map(lv), [Some(1), Some(1), Some(2), Some(2), Some(3), Some(2)]);
        assert_eq!(["lb-j1", "lb-n3a", "lb-n3b", "lb-as3", "lb-n3c", "lb-as3b"].map(lv), [None, None, None, None, Some(2), Some(2)]);
        // SANREN: three cracks, each its own window
        assert_eq!([12, 21, 22, 33].map(|sf| last_shot(mv("lb-n2c"), sf).unwrap().from), [12, 12, 22, 32]);
        assert!(last_shot(mv("lb-n1a"), 17).is_none());
    }
}
