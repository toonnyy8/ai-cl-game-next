//! Lille Barro's sim state (`Match.brs`) and pure base-form rules (DUEL_LILLE_CORE §12): plain functions of numbers and names,
//! host-testable without a Match. Every number is a starting knob [G].
use crate::ecs::Entity;
use crate::state::Match;

/// The pip meter's cap (`Gauges.meter`, 0..=PIP_MAX).
pub const PIP_MAX: i64 = 3;
/// A segment's damage x for the pip it spent: +40 % (§12.2; one pip a segment).
pub const PIP_DMG: f32 = 0.4;
/// The snipe loads +2 pips instead of +1 within this distance (m).
pub const NEAR_M: f32 = 3.0;
/// Pointer 2 "restores": the flash step a landed hit gives (a / AS2), and what a spent pip adds on TAISHA.
pub const FS_HIT: f32 = 10.0;
pub const FS_SPEND: f32 = 20.0;
/// The snipe's charge (R2): frames held at the release for level 2 / level 3, and the hold's end (the shot fires by itself).
pub const SNIPE_L2: i64 = 30;
pub const SNIPE_L3: i64 = 60;
pub const SNIPE_END: i64 = 90;
/// The snipe's hold phase lasts at least this many frames before a let-go fires it (a tap is a few frames: level 1).
pub const SNIPE_MIN: i64 = 2;
/// The back-slides' (m, frames): TAISHA's and HIRENKYAKU's.
pub const BACK_3: (f32, i64) = (3.0, 12);
pub const BACK_6: (f32, i64) = (6.0, 14);

/// Per-fighter state in `Match.brs` (attached on first write, `br_mut`).
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Brs {
    /// The `cls_t` of the segment that spent a pip: its damage carries `PIP_DMG`.
    pub spent_t: Option<i64>,
}

pub fn br_mut(m: &mut Match, e: Entity) -> &mut Brs {
    if !m.brs.has(e) {
        m.brs.insert(e, Brs::default());
    }
    m.brs.get_mut(e).unwrap()
}

pub fn br_ref(m: &Match, e: Entity) -> Option<&Brs> {
    m.brs.get(e)
}

/// The snipe's level after the button was held HELD frames: 1 (a tap), 2 from `SNIPE_L2`, 3 from `SNIPE_L3`.
pub fn snipe_level(held: i64) -> i64 {
    if held >= SNIPE_L3 {
        3
    } else if held >= SNIPE_L2 {
        2
    } else {
        1
    }
}

/// The move that plays level LEVEL of the snipe (the base move is level 1; the copies share its frames, 90 / 120 damage, level 3
/// knocks down).
pub fn snipe_move(level: i64) -> &'static str {
    match level {
        3 => "lb-n1b3",
        2 => "lb-n1b2",
        _ => "lb-n1b",
    }
}

/// Is NAME a snipe (any level)?
pub fn snipe_p(name: &str) -> bool {
    matches!(name, "lb-n1b" | "lb-n1b2" | "lb-n1b3")
}

/// The pips a landed hit of move NAME loads; NEAR: the target stood within `NEAR_M` (the snipe's +2).
pub fn pip_load(name: &str, near: bool) -> i64 {
    match name {
        "lb-sa" | "lb-n1a" | "lb-n1c" | "lb-as1" => 1,
        n if snipe_p(n) => 1 + i64::from(near),
        _ => 0,
    }
}

/// Does move NAME restore flash step on a landed hit (pointer 2's a and AS2)?
pub fn restores_p(name: &str) -> bool {
    matches!(name, "lb-n2a" | "lb-as2")
}

/// TAISHA's spend gives the flash step `FS_SPEND` more.
pub fn restores_more_p(name: &str) -> bool {
    name == "lb-n2b"
}

/// The pips after loading N onto HAVE (capped), and after spending one (none at 0: no bonus, no cost): (pips, spent).
pub fn pips_load(have: i64, n: i64) -> i64 {
    (have + n).clamp(0, PIP_MAX)
}
pub fn pips_spend(have: i64) -> (i64, bool) {
    if have > 0 { (have - 1, true) } else { (0, false) }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn levels_and_pips() {
        assert_eq!([0, 29, 30, 59, 60, 90].map(snipe_level), [1, 1, 2, 2, 3, 3]);
        assert_eq!((pips_load(2, 2), pips_spend(0), pips_spend(2)), (3, (0, false), (1, true)));
        assert_eq!((pip_load("lb-n1b", true), pip_load("lb-n1b3", false), pip_load("lb-n2c", true)), (2, 1, 0));
    }
}
