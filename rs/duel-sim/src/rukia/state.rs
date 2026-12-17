//! Rukia Kuchiki's sim state (`Rus`, `Match.rus`) and pure Shikai rules (DUEL_RUKIA_CORE §8–§11):
//! plain functions of numbers and values, host-testable without a Match.
use crate::ecs::Entity;
use crate::math::{f_hypot, f_max, f_min};
use crate::state::Match;

/// Awakening gauge fill multiplier for Rukia (R11, 2026-12-17: 1.15x).
pub const AW_MULT: f32 = 1.15;
/// Opponent walk/run speed multiplier when chilled by Tsukishiro or Hyōbaku (DUEL_RUKIA_CORE §11.2 / §11.3).
pub const SLOW_MULT: f32 = 0.7;
/// Radius (m) of 初の舞・月白's circle and pillar (§11.2).
pub const TSUKISHIRO_R: f32 = 1.4;
/// Lifetime (frames) of a drawn 月白 circle before it thaws.
pub const CIRCLE_LIFE: i64 = 180;
/// Duration (frames) of the frost slow applied by 氷縛 (`ru-sw31a`).
pub const FROST_SLOW_FRAMES: i64 = 120;
/// Duration (frames) of 六杖光牢's mark before the six rods fire (placed at f2, hits at f18: §11.2).
pub const RIKUJO_DELAY: i64 = 16;

/// Per-fighter Shikai state stored in `Match.rus`. Attached lazily on first write (`ru_mut`).
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Rus {
    /// Active 初の舞・月白 circle center `(x, z)` when `circle_t > 0`.
    pub circle: Option<[f32; 2]>,
    /// Frames remaining on the active 月白 circle.
    pub circle_t: i64,
    /// Active 六杖光牢 / ice-rod mark center `(x, z)` for shatter follow-ups (`ru-sw31b -> ru-sw31c`).
    pub mark: Option<[f32; 2]>,
    /// Frames remaining of frost slow on Rukia's opponent (from 氷縛 `ru-sw31a`).
    pub slow_t: i64,
}

/// Attach `Rus` to E on first use and return a mutable reference.
pub fn ru_mut(m: &mut Match, e: Entity) -> &mut Rus {
    if !m.rus.has(e) {
        m.rus.insert(e, Rus::default());
    }
    m.rus.get_mut(e).unwrap()
}

/// Read-only `Rus` of E, if attached.
pub fn ru_ref(m: &Match, e: Entity) -> Option<&Rus> {
    m.rus.get(e)
}

/// Pure: ordered Shikai switch pair `(from, to)` -> first segment move name (DUEL_RUKIA_CORE §11.3, R10).
/// Returns `None` for same-pointer or out-of-range pairs.
pub fn switch_route_name(from: i64, to: i64) -> Option<&'static str> {
    match (from, to) {
        (1, 2) => Some("ru-sw12a"), // 雷刃
        (1, 3) => Some("ru-sw13a"), // 縛月
        (2, 1) => Some("ru-sw21a"), // 瞬閃蒼火
        (2, 3) => Some("ru-sw23a"), // 舞閃
        (3, 1) => Some("ru-sw31a"), // 氷縛
        (3, 2) => Some("ru-sw32a"), // 白刀乱舞
        _ => None,
    }
}

/// Pure: point along `(ax, az) -> (bx, bz)` clamped to `[near, far]`. Falls back to `near` along `yaw` if coincident.
pub fn bearing_clamp(ax: f32, az: f32, bx: f32, bz: f32, yaw: f32, near: f32, far: f32) -> [f32; 2] {
    let (dx, dz) = (bx - ax, bz - az);
    let d = f_hypot(dx, dz);
    let r = f_max(near, f_min(far, d));
    if d < 1e-4 {
        [ax + r * crate::math::fwd_x(yaw), az + r * crate::math::fwd_z(yaw)]
    } else {
        [ax + r * (dx / d), az + r * (dz / d)]
    }
}

/// Pure: is `(px, pz)` inside the disc centered at `c` with radius `r`?
pub fn circle_contains(c: [f32; 2], r: f32, px: f32, pz: f32) -> bool {
    let (dx, dz) = (px - c[0], pz - c[1]);
    dx * dx + dz * dz <= r * r
}

/// Pure: opponent speed multiplier given frost slow timer and whether opponent stands in the active 月白 circle.
pub fn opp_slow_mult(slow_t: i64, in_circle: bool) -> f32 {
    if slow_t > 0 || in_circle { SLOW_MULT } else { 1.0 }
}

/// Pure: advance `Rus` timers by one sim step.
pub fn tick_rus(s: &mut Rus) {
    if s.circle_t > 0 {
        s.circle_t -= 1;
        if s.circle_t == 0 {
            s.circle = None;
        }
    }
    if s.slow_t > 0 {
        s.slow_t -= 1;
    }
}
