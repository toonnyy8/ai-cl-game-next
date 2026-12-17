//! Rukia Kuchiki's Shikai looks (DUEL_RUKIA_CORE §11.2, §11.3, "Ribbon (look)"; zero per-frame heap allocations).
//! Bound in `kits::LOOKS`: RU-DRAW (Sode no Shirayuki's pommel ribbon), RU-BYAKURAI-LOOK, RU-SOKATSUI-LOOK, RU-RIKUJO-LOOK,
//! RU-TSUKISHIRO-LOOK, RU-PILLAR-LOOK, RU-HAKUREN-LOOK.
use crate::fx::hazard::HzBodies;
use crate::fx::shapes::{
    f_clamp, fx_disc, fx_line, fx_shard, fx_star, fx_wall, toon_a, toon_ribbon, tring, Toon, INK, INK_CORE, PAL_ASH, PAL_BLUE,
    PAL_GOLD, PAL_HIT, PAL_STEEL,
};
use crate::fx::{f_hypot3, Ctx, Mode};
use crate::rig::{body_weapon_point, Mat4, NJ};
use duel_sim::components::{Hazard, HzData};
use duel_sim::ecs::Entity;
use duel_sim::math::{f_cos, f_max, f_min, f_sin, fwd_x, fwd_z};
use duel_sim::state::Match;

// ---------------------------------------------------------------- Sode no Shirayuki's ribbon (DEVLOG §909)

/// The ribbon's segments, its rest length (m), its half-widths at the pommel and the tail, where it is tied (along the blade's axis:
/// the pommel cap ends at mesh y -0.257), the anchor's low-pass time (s), the trailing gain on the anchor's motion and its cap (m).
pub const RIB_N: usize = 8;
const RIB_LEN: f32 = 0.8;
const RIB_W: [f32; 2] = [0.026, 0.008];
const RIB_TIED: f32 = -0.25;
const RIB_TAU: f32 = 0.4;
const RIB_GAIN: f32 = 7.0;
const RIB_CAP: f32 = 0.5;

/// One side's ribbon: its points from the pommel to the tail and the anchor's low-pass (cosmetic state, never read by the sim).
#[derive(Clone, Copy, Debug, Default)]
pub struct RibbonTrail {
    pub p: [[f32; 3]; RIB_N + 1],
    pub lp: [f32; 3],
    pub live: bool,
}

/// Both sides' ribbons (`KitState.ru`).
pub type RuLook = [RibbonTrail; 2];

/// The ribbon's rest point at S (0 the pommel .. 1 the tail): a short rise along the hilt AXIS and toward her BACK, then a fall.
fn rib_rest(a: [f32; 3], axis: [f32; 3], back: [f32; 3], s: f32) -> [f32; 3] {
    let l = RIB_LEN * s;
    [0, 1, 2].map(|j| a[j] + l * (0.3 * axis[j] + 0.3 * back[j]) - if j == 1 { 0.9 * l * s } else { 0.0 })
}

/// One step of the ribbon (pure but for R): the tail trails the anchor's motion (its high-pass, x -GAIN, capped), each point eases to
/// its target slower toward the tail (a lag, not simulated cloth), and no segment stretches past 1.25 of its rest length.
pub fn ribbon_step(r: &mut RibbonTrail, a: [f32; 3], axis: [f32; 3], back: [f32; 3], dt: f32) {
    if !r.live || f_hypot3(a[0] - r.p[0][0], a[1] - r.p[0][1], a[2] - r.p[0][2]) > 1.0 {
        r.lp = a;
        for (i, p) in r.p.iter_mut().enumerate() {
            *p = rib_rest(a, axis, back, i as f32 / RIB_N as f32);
        }
        r.live = true;
        return;
    }
    let dt = f_clamp(dt, 0.0, 0.05);
    let kl = f_min(1.0, dt / RIB_TAU);
    let mut hp = [0.0f32; 3];
    for j in 0..3 {
        r.lp[j] += (a[j] - r.lp[j]) * kl;
        hp[j] = -RIB_GAIN * (a[j] - r.lp[j]);
    }
    let hl = f_hypot3(hp[0], hp[1], hp[2]);
    if hl > RIB_CAP {
        hp = hp.map(|x| x * (RIB_CAP / hl));
    }
    r.p[0] = a;
    let smax = 1.25 * RIB_LEN / RIB_N as f32;
    for i in 1..=RIB_N {
        let s = i as f32 / RIB_N as f32;
        let t = rib_rest(a, axis, back, s);
        let k = f_min(1.0, (30.0 - 24.0 * s) * dt);
        let q = r.p[i - 1];
        let mut p = [0, 1, 2].map(|j| r.p[i][j] + (t[j] + s * hp[j] - r.p[i][j]) * k);
        let (dx, dy, dz) = (p[0] - q[0], p[1] - q[1], p[2] - q[2]);
        let d = f_hypot3(dx, dy, dz);
        if d > smax {
            p = [q[0] + dx * (smax / d), q[1] + dy * (smax / d), q[2] + dz * (smax / d)];
        }
        p[1] = f_max(p[1], 0.02);
        r.p[i] = p;
    }
}

/// The ribbon's anchor (the pommel) and the hilt's outward axis from the posed joints.
pub fn ribbon_anchor(jm: &[Mat4; NJ]) -> ([f32; 3], [f32; 3]) {
    let (a, b) = (body_weapon_point(jm, RIB_TIED), body_weapon_point(jm, 0.0));
    let (dx, dy, dz) = (a[0] - b[0], a[1] - b[1], a[2] - b[2]);
    let l = f_max(1e-4, f_hypot3(dx, dy, dz));
    (a, [dx / l, dy / l, dz / l])
}

/// `RU-DRAW` (the kit's `:draw`): step side SIDE's ribbon from the posed model and draw it as tapered paper-white ink strokes, one
/// TOON-RIBBON per segment (each 8 % long so the joints overlap), the load drying from 1 at the pommel to 0.5 at the tail.
pub fn ru_draw(c: &mut Ctx, r: &mut RibbonTrail, jm: &[Mat4; NJ], yaw: f32, rdt: f32) {
    let (a, axis) = ribbon_anchor(jm);
    ribbon_step(r, a, axis, [-fwd_x(yaw), 0.0, -fwd_z(yaw)], rdt);
    let pk = toon_a(INK + PAL_ASH, 0.9);
    for i in 0..RIB_N {
        let (s0, s1) = (i as f32 / RIB_N as f32, (i + 1) as f32 / RIB_N as f32);
        let (p, q) = (r.p[i], r.p[i + 1]);
        let d = [0, 1, 2].map(|j| 1.08 * (q[j] - p[j]));
        let w = |s: f32| RIB_W[0] + (RIB_W[1] - RIB_W[0]) * s;
        toon_ribbon(c, p, d, w(s0), w(s1), &Toon { heat: [1.0 - 0.5 * s0, 1.0 - 0.5 * s1], wob: 0.12, segs: 1, ..Toon::new(-811.0, pk) });
    }
}

fn fade(hz: &Hazard) -> f32 {
    let t = hz.age as f32 / hz.life.max(1) as f32;
    f_clamp(1.0 - t, 0.05, 0.96)
}

fn is_frost(hz: &Hazard) -> bool {
    matches!(hz.data, HzData::Ru(r) if r.frost != 0)
}

/// `RU-BYAKURAI-LOOK`: thin pale-blue (or ice-white) lightning beam along the wave's heading.
pub fn hz_byakurai(c: &mut Ctx, _: &mut HzBodies, _: &Match, hz: &Hazard, _: &dyn Fn(Entity) -> [f32; 3], _: f32) {
    let k = fade(hz);
    let (fx, fz) = (fwd_x(hz.yaw), fwd_z(hz.yaw));
    let tail = [hz.x - 1.6 * fx, 1.15, hz.z - 1.6 * fz];
    let head = [hz.x + 0.6 * fx, 1.15, hz.z + 0.6 * fz];
    let pal = if is_frost(hz) { PAL_STEEL } else { PAL_BLUE };
    fx_line(c, tail, head, 0.22, 0.72, 0.90, 1.0, 0.9 * k, Mode::Add, 0.14, 0.95 * k);
    fx_shard(c, hz.x, 1.15, hz.z, fx, 0.0, fz, 1.8, 0.26, 0.08, 11.0, pal, k, 0.05);
    fx_star(c, hz.x, 1.15, hz.z, 0.12, 0.42, 4, hz.age as f32 * 0.3, 0.0, 0.0, 0.05, 7.0, PAL_HIT, k, 0.05);
}

/// `RU-SOKATSUI-LOOK`: blue kidō flame cone burst in front of her palm.
pub fn hz_sokatsui(c: &mut Ctx, _: &mut HzBodies, _: &Match, hz: &Hazard, _: &dyn Fn(Entity) -> [f32; 3], _: f32) {
    let k = fade(hz);
    let (fx, fz) = (fwd_x(hz.yaw), fwd_z(hz.yaw));
    let r = hz.size * (0.55 + 0.45 * (1.0 - k));
    fx_disc(c, hz.x, 1.05, hz.z, r * 0.65, 0.14, 17.0, PAL_BLUE, k, 0.08);
    fx_shard(c, hz.x, 1.05, hz.z, fx, 0.05, fz, r * 1.1, r * 0.45, 0.12, 23.0, PAL_BLUE, k, 0.06);
    tring(c, hz.x, 0.08, hz.z, r, 0.22, PAL_BLUE, k * 0.85, 19.0, 16);
}

/// `RU-RIKUJO-LOOK`: warning mark during delay, then six rods of light (or frost) snapping around the target.
pub fn hz_rikujo(c: &mut Ctx, _: &mut HzBodies, _: &Match, hz: &Hazard, _: &dyn Fn(Entity) -> [f32; 3], _: f32) {
    let pal = if is_frost(hz) { PAL_STEEL } else { PAL_GOLD };
    if hz.delay > 0 {
        let p = f_clamp(1.0 - hz.delay as f32 / 16.0, 0.2, 0.92);
        tring(c, hz.x, 0.06, hz.z, hz.size * (1.15 - 0.15 * p), 0.14, pal, p, 31.0, 18);
        return;
    }
    let k = fade(hz);
    tring(c, hz.x, 0.08, hz.z, hz.size, 0.2, pal, k, 33.0, 18);
    for i in 0..6 {
        let a = i as f32 * (std::f32::consts::TAU / 6.0) + 0.2;
        let (dx, dz) = (f_cos(a), f_sin(a));
        let rx = hz.x + hz.size * 0.85 * dx;
        let rz = hz.z + hz.size * 0.85 * dz;
        fx_shard(c, rx, 1.05, rz, -dx, 0.0, -dz, hz.size * 0.95, 0.18, 0.04, 40.0 + i as f32, pal, k, 0.04);
    }
}

/// `RU-TSUKISHIRO-LOOK`: persistent pale-white frost ring drawn on the ground under the opponent.
pub fn hz_tsukishiro(c: &mut Ctx, _: &mut HzBodies, _: &Match, hz: &Hazard, _: &dyn Fn(Entity) -> [f32; 3], _: f32) {
    let k = f_clamp(fade(hz) * 1.3, 0.18, 0.92);
    tring(c, hz.x, 0.05, hz.z, hz.size, 0.24, PAL_STEEL, k, 51.0, 24);
    tring(c, hz.x, 0.06, hz.z, hz.size * 0.72, 0.10, INK_CORE, k * 0.8, 53.0, 20);
}

/// `RU-PILLAR-LOOK`: tall pillar of light/ice rising out of the 月白 circle.
pub fn hz_pillar(c: &mut Ctx, _: &mut HzBodies, _: &Match, hz: &Hazard, _: &dyn Fn(Entity) -> [f32; 3], _: f32) {
    let k = fade(hz);
    let r = hz.size;
    let h = 4.6 * (0.65 + 0.35 * (1.0 - k));
    let mut xs = [0.0f32; 13];
    let mut zs = [0.0f32; 13];
    for i in 0..=12 {
        let a = i as f32 * (std::f32::consts::TAU / 12.0);
        xs[i] = hz.x + r * f_cos(a);
        zs[i] = hz.z + r * f_sin(a);
    }
    fx_wall(c, &xs, &zs, 13, h, 6, 0.12, 61.0, PAL_STEEL, k);
    tring(c, hz.x, 0.07, hz.z, r * 1.15, 0.26, PAL_HIT, k, 63.0, 20);
}

/// `RU-HAKUREN-LOOK`: expanding white-cyan cold fan wave sweeping across the arena.
pub fn hz_hakuren(c: &mut Ctx, _: &mut HzBodies, _: &Match, hz: &Hazard, _: &dyn Fn(Entity) -> [f32; 3], _: f32) {
    let k = fade(hz);
    let (fx, fz) = (fwd_x(hz.yaw), fwd_z(hz.yaw));
    let (rx, rz) = (-fz, fx);
    let half = hz.size;
    let mut xs = [0.0f32; 7];
    let mut zs = [0.0f32; 7];
    for i in 0..7 {
        let u = (i as f32 / 6.0) * 2.0 - 1.0;
        let bow = (1.0 - u * u) * 0.55;
        xs[i] = hz.x + half * u * rx + bow * fx;
        zs[i] = hz.z + half * u * rz + bow * fz;
    }
    fx_wall(c, &xs, &zs, 7, 1.9, 4, 0.14, 71.0, PAL_STEEL, k);
    fx_shard(c, hz.x, 1.0, hz.z, fx, 0.0, fz, 1.4, half * 0.7, 0.12, 73.0, PAL_HIT, k * 0.85, 0.05);
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::anim::{sample, Pose, POSE_N};
    use crate::rig::{pose_fk, Proportions};

    /// Stance 3 (`ru-s-stance-3`, blade point-down, the pommel circling a few cm) played three times at 60 Hz: over the last loop the
    /// ribbon's tail sweeps a loop many times the pommel's (both horizontal axes and the height), and stays finite.
    #[test]
    fn stance_3_loops_the_ribbon() {
        let d = duel_data::Data::embedded();
        let (body, clip) = (&d.bodies["rukia"], &d.clips["ru-s-stance-3"]);
        let props = Proportions::of(&d.rig, body);
        let (mut pose, mut jm): (Pose, [Mat4; NJ]) = ([0.0; POSE_N], [[0.0; 16]; NJ]);
        let mut r = RibbonTrail::default();
        let n = (clip.dur * 60.0) as usize;
        let (mut lo, mut hi, mut alo, mut ahi) = ([f32::MAX; 3], [f32::MIN; 3], [f32::MAX; 3], [f32::MIN; 3]);
        for f in 0..3 * n {
            sample(clip, (f % n) as f32 / 60.0, d.rig.key_ease as u8, &mut pose);
            pose_fk(&pose, &props, 0.0, 0.0, 0.0, 0.0, body.scale, body.hunch, &mut jm);
            let (a, axis) = ribbon_anchor(&jm);
            ribbon_step(&mut r, a, axis, [0.0, 0.0, -1.0], 1.0 / 60.0);
            if f >= 2 * n {
                for j in 0..3 {
                    (lo[j], hi[j]) = (lo[j].min(r.p[RIB_N][j]), hi[j].max(r.p[RIB_N][j]));
                    (alo[j], ahi[j]) = (alo[j].min(a[j]), ahi[j].max(a[j]));
                }
            }
        }
        let (tail, anchor) = ([0, 1, 2].map(|j| hi[j] - lo[j]), [0, 1, 2].map(|j| ahi[j] - alo[j]));
        println!("stance 3: the pommel's extent {anchor:?} m, the tail's {tail:?} m");
        assert!(tail.iter().all(|x| x.is_finite()));
        assert!(tail[0] > 0.12 && tail[2] > 0.12, "the tail loops in both horizontal axes: {tail:?}");
        assert!(tail[0] > 2.0 * anchor[0] && tail[2] > 2.0 * anchor[2], "the loop is larger than the pommel's: {tail:?} vs {anchor:?}");
    }
}
