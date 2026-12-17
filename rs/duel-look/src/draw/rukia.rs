//! Rukia Kuchiki's Shikai hazard looks (DUEL_RUKIA_CORE §11.2, §11.3; zero per-frame heap allocations).
//! Bound in `kits::LOOKS`: RU-BYAKURAI-LOOK, RU-SOKATSUI-LOOK, RU-RIKUJO-LOOK, RU-TSUKISHIRO-LOOK, RU-PILLAR-LOOK, RU-HAKUREN-LOOK.
use crate::fx::hazard::HzBodies;
use crate::fx::shapes::{
    f_clamp, fx_disc, fx_line, fx_shard, fx_star, fx_wall, tring, INK_CORE, PAL_BLUE, PAL_GOLD, PAL_HIT, PAL_STEEL,
};
use crate::fx::{Ctx, Mode};
use duel_sim::components::{Hazard, HzData};
use duel_sim::ecs::Entity;
use duel_sim::math::{f_cos, f_sin, fwd_x, fwd_z};
use duel_sim::state::Match;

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
