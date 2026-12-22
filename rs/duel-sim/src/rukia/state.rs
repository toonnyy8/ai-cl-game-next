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

/// R19 (§18): a J move of absolute zero holds at its tell frame `S - TELL_LEAD` while J is down, up to `TELL_MAX` frames (a tap, up
/// before the tell frame, is the fast blade); the CPU's hold chance by EASY / NORMAL / HARD and its 15..44 extra frames.
pub const TELL_LEAD: i64 = 3;
pub const TELL_MAX: i64 = 60;
pub const CPU_HOLD_P: [f32; 3] = [0.15, 0.30, 0.50];
/// The frame of a move with startup S where the hold freezes.
pub fn tell_frame(s: i64) -> i64 {
    s - TELL_LEAD
}
/// The CPU's hold, from ONE draw R in [0,1): none when R >= P, else 15 + a spread over 30 more frames.
pub fn cpu_hold_extra(r: f32, p: f32) -> i64 {
    if p > 0.0 && r < p { 15 + (30.0 * r / p) as i64 } else { 0 }
}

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
    /// Last pointer seen (0 = none yet): an AS that writes another one cools her (§15.1).
    pub ptr: i64,
    /// Last temporary pointer seen: a switch is a `tmp` that was 0.
    pub tmp: i64,
    /// Start tick of the last SP segment the cold gauge counted (once per segment).
    pub seg: Option<i64>,
    /// `Gauges.kikons` at her last reset: a higher count at the next one means that Kikon / Soul Break was hers (R7).
    pub kikons: i64,
    /// The release cinematic has played this match (R22: later Bankais use the 23 f pose); a reset keeps it.
    pub hakka_seen: bool,
    /// R30 (§19.2): frost layers on her opponent, 0..=FROST_MAX; thawed one every `FROST_THAW` steps without a new one.
    pub frost: i64,
    /// The last burst's tick and how many layers it broke (read by the look only).
    pub burst_t: i64,
    pub burst_n: i64,
    pub frost_t: i64,
    /// The segment (its `cls_t`, a hazard's `sp_src`) that last built a layer: one layer a segment.
    pub frost_seg: Option<i64>,
    /// An AS1 that burst a layer: its `on_land` leaps back instead of pulling (cleared every step).
    pub leap: bool,
    /// Cold-wager bookkeeping, read off her own state: the exchange a cancel last cooled for, whether she was in a Hoho, her Reishi.
    pub xch: i64,
    pub was_hoho: bool,
    pub hp: i64,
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
pub fn opp_slow_mult(slow_t: i64, in_circle: bool, layers: i64) -> f32 {
    f_min(if slow_t > 0 || in_circle { SLOW_MULT } else { 1.0 }, frost_slow(layers))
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
    s.leap = false;
    if s.frost > 0 {
        s.frost_t -= 1;
        if s.frost_t <= 0 {
            s.frost -= 1;
            s.frost_t = if s.frost > 0 { FROST_THAW } else { 0 };
        }
    }
}

// ---------------------------------------------------------------- the Shikai's frost layers (§19.2, R30-R31)

/// Most layers on him. (new, 2026-12-23, R30)
pub const FROST_MAX: i64 = 3;
/// Steps a layer lasts without a new one: one layer thaws every 150. (new, 2026-12-23, R30)
pub const FROST_THAW: i64 = 150;
/// His walk / run x by layers 0..=3. (new, 2026-12-23, R30)
pub const FROST_SLOWS: [f32; 4] = [1.0, 0.85, 0.70, 0.55];
/// Layers the pillar of 月白 (`ru-n3b`) builds; every other landed NS / switch segment builds one. (new, 2026-12-23, R30)
pub const FROST_PILLAR: i64 = 2;
/// AS1's burst: damage added to the hit, and the leap back (m, frames) in place of the rope. (new, 2026-12-23, R30)
pub const BURST_AS1_DMG: f32 = 20.0;
pub const LEAP_BACK: f32 = 2.5;
pub const LEAP_FRAMES: i64 = 8;
/// AS2's burst: at most this many layers, each paying this much flash step. (new, 2026-12-23, R30)
pub const BURST_AS2_MAX: i64 = 2;
pub const BURST_AS2_FS: f32 = 10.0;
/// AS3's second hit bursts every layer, +35 damage each. (new, 2026-12-23, R30)
pub const BURST_AS3_DMG: f32 = 35.0;

/// Pure: his speed x with N layers.
pub fn frost_slow(n: i64) -> f32 {
    FROST_SLOWS[n.clamp(0, FROST_MAX) as usize]
}

/// Pure: layers after a segment that built B (clamped); the thaw restarts whenever he carries one.
pub fn frost_add(n: i64, b: i64) -> i64 {
    (n + b).clamp(0, FROST_MAX)
}

/// Pure: damage x of a hit of base damage D that bursts N layers for BONUS each.
pub fn burst_mult(d: f32, n: i64, bonus: f32) -> f32 {
    if d <= 0.0 || n <= 0 { 1.0 } else { (d + bonus * n as f32) / d }
}

// ---------------------------------------------------------------- the cold gauge (§15.1; the gauge is `Gauges.meter`, 0..=COLD_MAX)

/// The gauge's top: the Bankai at this value (273 for -273 C).
pub const COLD_MAX: f32 = 273.0;
/// Cooling by an AS that writes a new pointer.
pub const COOL_AS: f32 = 45.0;
/// Cooling by a temporary pointer switch (net +51 after the segment's own warming).
pub const COOL_SWITCH: f32 = 55.0;
/// Warming by every SP segment started and paid. 12 -> 4, 2026-12-23, R30.
pub const WARM_SP: f32 = 4.0;
/// Cooling by a cancel she takes part in, once an exchange. 0 -> 30, 2026-12-23, R30.
pub const COOL_CANCEL: f32 = 30.0;
/// Cooling by a Hoho she makes. 0 -> 20, 2026-12-23, R30.
pub const COOL_HOHO: f32 = 20.0;
/// Cooling a step of J held past its tell, and the most one hold gives (R32; `TELL_MAX` x 0.7 = 42). 0 -> 0.7 / 42, 2026-12-23.
pub const COOL_HOLD: f32 = 0.7;
pub const COOL_HOLD_MAX: f32 = 42.0;
/// Warming a second with no cinematic running, in form `zero` only (a step is a 60th). 0 -> 3, 2026-12-23, R30.
pub const WARM_PASSIVE: f32 = 3.0;
/// Warming by a hit she takes: this x its damage. 0 -> 0.1, 2026-12-23, R30.
pub const WARM_HIT: f32 = 0.1;
/// Her own walk / run x by rung 0..=3 (colder is slower). New, 2026-12-23, R30.
pub const SELF_SLOWS: [f32; 4] = [1.0, 0.95, 0.88, 0.80];
/// An opponent within `RETREAT_R` m who moves away from her, x by rung 0..=3. New, 2026-12-23, R30.
pub const RETREAT_SLOWS: [f32; 4] = [1.0, 0.85, 0.75, 0.65];
pub const RETREAT_R: f32 = 4.0;
/// The rungs (cold at least, SP damage x): -18 / -50 / -150 C.
pub const RUNGS: [(f32, f32); 3] = [(18.0, 1.10), (50.0, 1.20), (150.0, 1.35)];
/// SP damage x in the Bankai.
pub const BANKAI_X: f32 = 1.50;
/// Rung 2's cold: the Kikon takes one more Konpaku from here.
pub const KIKON_PLUS_AT: f32 = 50.0;
/// The most Konpaku her Kikon takes (§15.1 "cap 5").
pub const KIKON_CAP: i64 = 5;
/// Frames of invulnerability in the Bankai's entry pose (`ru-hakka-in`'s length).
pub const BANKAI_INVULN: i64 = 23;
/// The melee moves that chill the opponent (§15.2 / §16: frost slow x0.7 for `FROST_SLOW_FRAMES`).
pub const FROST_MELEE: [&str; 4] = ["ru-z-n1a", "ru-z-as1", "ru-z-n3b", "ru-b-n3a"];

/// Pure: the cold after an SP segment started: cooled by COOL (0 for a plain segment), then warmed WARM_SP if it was paid; 0..=COLD_MAX.
pub fn cold_after(cold: f32, cool: f32, paid: bool) -> f32 {
    f_max(0.0, f_min(COLD_MAX, cold + cool - if paid { WARM_SP } else { 0.0 }))
}

/// Pure: the cold after `d` more (cooling positive, warming negative), 0..=COLD_MAX.
pub fn cold_add(cold: f32, d: f32) -> f32 {
    f_max(0.0, f_min(COLD_MAX, cold + d))
}

/// Pure: the cooling of a held J's step number HOLD (1 = the first step past the tell): 0.7 a step, 42 at most a hold.
pub fn hold_cool(hold: i64) -> f32 {
    f_max(0.0, f_min(COOL_HOLD, COOL_HOLD_MAX - COOL_HOLD * (hold - 1) as f32))
}

/// Pure: her own walk / run x at COLD.
pub fn self_slow(cold: f32) -> f32 {
    SELF_SLOWS[rung(cold)]
}

/// Pure: the x on an opponent at COLD, D m away, who RETREATS (moves away from her).
pub fn retreat_slow(cold: f32, d: f32, retreats: bool) -> f32 {
    if retreats && d <= RETREAT_R { RETREAT_SLOWS[rung(cold)] } else { 1.0 }
}

/// Pure: the rung (0..=3) COLD has reached.
pub fn rung(cold: f32) -> usize {
    RUNGS.iter().filter(|(at, _)| cold >= *at).count()
}

/// Pure: her SP damage factor: the Bankai's, else the rung's (1.0 below rung 1).
pub fn sp_mult(bankai: bool, cold: f32) -> f32 {
    if bankai {
        BANKAI_X
    } else {
        rung(cold).checked_sub(1).map_or(1.0, |i| RUNGS[i].1)
    }
}

/// Pure: the Konpaku her Kikon takes given the core's count N: +1 from rung 2 in `zero`, never past the cap (the Bankai's base 4 is data).
pub fn kikon_n_for(bankai: bool, cold: f32, n: i64) -> i64 {
    let plus = i64::from(!bankai && cold >= KIKON_PLUS_AT);
    (n + plus).min(KIKON_CAP)
}
