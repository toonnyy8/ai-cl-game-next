//! port: duel/lisp/yama-vfx.lisp — the calls that start his effects (their stamp drawings, %ST-*, are fx/stamps.rs'): the garb's block
//! and scorch (YAMA-ARMORED-FX; his cinematics), the burnout and Tenchi Kaijin's ash (his cinematics: Task 7). The wrappers no live
//! code calls (VFX-BLADE-EMBERS, -FIREBALL, -FIRE-CONE, -KYOKU-SLIT, -NISHI, -PARRY-UP, -GARB-FLARE, -SKELETON-DUST, -NADEGIRI) are not
//! ported; VFX-TENCHI-SLASH (UI space) is his Tenchi cinematic's (Task 7).
use crate::cine::ken::t_shard;
use crate::fx::shapes::{PAL_ASH, PAL_BLACK_SMOKE};
use crate::fx::stamps::{stamp, Kind};
use crate::fx::vfx::{flash_light, t_blob};
use crate::fx::Em;

/// port: yama-vfx.lisp VFX-GARB-BLOCK — a hit 西's garb guard blocks at (x y z), (DX DZ) toward the attacker: the fire hexagon.
pub fn vfx_garb_block(c: &mut Em, x: f32, y: f32, z: f32, dx: f32, dz: f32) {
    stamp(c, Kind::GarbGuard, x, y, z, dx, 0.0, dz, 1.0, 0.0);
    flash_light(c, x, y, z, 1.0, 0.5, 0.2);
}

/// port: yama-vfx.lisp VFX-SCORCH — the garb scorching an attacker's sword arm at (x y z).
pub fn vfx_scorch(c: &mut Em, x: f32, y: f32, z: f32) {
    stamp(c, Kind::Scorch, x, y, z, 0.0, 0.0, -1.0, 1.0, 0.0);
}

/// port: yama-vfx.lisp VFX-BURNOUT — a Bankai stance burning out at the feet (x z): the :gutter stamp (GARB: West's flames gutter
/// first), 5 BLACK SMOKE puffs off the shoulders, 12 ASH shards falling.
pub fn vfx_burnout(c: &mut Em, x: f32, z: f32, garb: bool) {
    stamp(c, Kind::Gutter, x, 0.0, z, 0.0, 0.0, -1.0, 1.0, if garb { 1.0 } else { 0.0 });
    for _ in 0..5 {
        let px = x + c.rr(-0.3, 0.3);
        let py = c.rr(1.1, 1.5);
        let pz = z + c.rr(-0.3, 0.3);
        let (vx, vy, vz) = (c.rr(-0.4, 0.4), c.rr(0.8, 1.6), c.rr(-0.4, 0.4));
        let l = c.rr(0.8, 1.2);
        let s = c.rr(0.18, 0.3);
        t_blob(c, px, py, pz, vx, vy, vz, l, s, -0.4, 0.3, PAL_BLACK_SMOKE);
    }
    for _ in 0..12 {
        let px = x + c.rr(-0.4, 0.4);
        let py = c.rr(0.8, 1.7);
        let pz = z + c.rr(-0.4, 0.4);
        let (vx, vy, vz) = (c.rr(-1.0, 1.0), c.rr(0.0, 1.0), c.rr(-1.0, 1.0));
        let l = c.rr(0.8, 1.3);
        let s = c.rr(0.06, 0.12);
        t_shard(c, px, py, pz, vx, vy, vz, l, s, 1.5, PAL_ASH);
    }
}

/// port: yama-vfx.lisp VFX-ASH-BURST — Tenchi Kaijin's victim flaking into ash (x y z the feet): 44 ASH shards, 16 flakes, 6 smoke puffs.
pub fn vfx_ash_burst(c: &mut Em, x: f32, y: f32, z: f32) {
    let sd = if c.rnd() < 0.5 { -1.0 } else { 1.0 };
    for _ in 0..44 {
        let px = x + c.rr(-0.3, 0.3);
        let py = y + c.rr(0.1, 1.8);
        let pz = z + c.rr(-0.3, 0.3);
        let vx = sd * c.rr(0.8, 2.2);
        let (vy, vz) = (c.rr(0.2, 0.9), c.rr(-0.6, 0.6));
        let l = c.rr(1.2, 2.2);
        let s = c.rr(0.06, 0.14);
        t_shard(c, px, py, pz, vx, vy, vz, l, s, -0.15, PAL_ASH);
    }
    for _ in 0..16 {
        let px = x + c.rr(-0.3, 0.3);
        let py = y + c.rr(0.2, 1.7);
        let pz = z + c.rr(-0.3, 0.3);
        let vx = sd * c.rr(0.5, 1.5);
        let (vy, vz) = (c.rr(0.3, 1.0), c.rr(-0.4, 0.4));
        let l = c.rr(1.0, 1.8);
        let s = c.rr(0.04, 0.08);
        t_blob(c, px, py, pz, vx, vy, vz, l, s, -0.1, 0.2, PAL_ASH);
    }
    for _ in 0..6 {
        let px = x + c.rr(-0.25, 0.25);
        let py = y + c.rr(0.3, 1.5);
        let pz = z + c.rr(-0.25, 0.25);
        let vy = c.rr(0.4, 0.9);
        let l = c.rr(0.9, 1.3);
        let s = c.rr(0.2, 0.35);
        t_blob(c, px, py, pz, sd * 0.6, vy, 0.0, l, s, -0.3, 0.3, PAL_BLACK_SMOKE);
    }
}
