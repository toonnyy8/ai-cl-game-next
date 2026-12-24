//! Lille Barro's sim state (`Match.brs`) and pure base-form rules (DUEL_LILLE_CORE §12): plain functions of numbers and names,
//! host-testable without a Match. Every number is a starting knob [G].
use crate::ecs::Entity;
use crate::state::Match;

/// The pip meter's cap (`Gauges.meter`, 0..=PIP_MAX).
pub const PIP_MAX: i64 = 3;
/// The awakened forms' wing cap (DUEL_LILLE_CORE 13: the pips carry in as wings).
pub const WING_MAX: i64 = 8;
/// A wing back every this many frames in the owl (2 s, `*br-owl-wing-every*`).
pub const OWL_WING_EVERY: i64 = 120;
/// The 4-wing armour's price [G]: (Jilliel, the owl) for a segment, and pointer 2's half price.
pub const ARMOR_COST: (i64, i64) = (4, 2);
pub const ARMOR_COST_P2: (i64, i64) = (2, 1);
/// Trompete's reflect: the share of its damage that returns to him (L13).
pub const REFLECT_SHARE: f32 = 0.5;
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

/// White Reishi (R5, §7.2): the share of the cancelled line's damage he loses at once and holds as white [G].
pub const WHITE_SHARE: f32 = 0.5;
/// Frames without real damage before the white starts to return [G: 2 s].
pub const WHITE_WAIT: i64 = 120;
/// The white's return a second, as a share of `reishi_max` [G].
pub const WHITE_RATE: f32 = 0.05;
/// The left eye (R4, §7.1): the openings that unlock the awakening, and the invulnerability of an opening (frames, at least the burst's).
pub const EYE_MAX: i64 = 3;
pub const EYE_INVULN: i64 = 40;

/// Per-fighter state in `Match.brs` (attached on first write, `br_mut`). Everything here is in the state-hash line.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Brs {
    /// The `cls_t` of the segment that spent a pip: its damage carries `PIP_DMG`.
    pub spent_t: Option<i64>,
    /// White Reishi outstanding (already taken off his Reishi; `white <= reishi_max - reishi`).
    pub white: i64,
    /// The snipe has fired and SP was let go since: a new press holds for the Kikon (`hooks::snipe_rearm`).
    pub rearm: bool,
    /// Frames since the last real damage (or since the white began): the return starts past `WHITE_WAIT`.
    pub quiet: i64,
    /// Steps the return has run (`rules::burn_amount`'s step: the per-second share's fractions carry exactly).
    pub back_n: i64,
    /// His Reishi as the last check saw it: a drop below it is real damage (a hit, a chip, a hazard, a burn).
    pub last_r: i64,
    /// The cancel that charged white last: (his `cls_t`, the other's `cls_t`); one cancel charges once.
    pub charged: Option<(i64, i64)>,
    /// The left eye: openings so far (0..=`EYE_MAX`, kept through a Kikon / Soul Break reset; a new match clears it), and the
    /// frames of the opening's invulnerability left.
    pub eyes: i64,
    pub eye_left: i64,
    /// The owl: frames since he turned (the wing every `OWL_WING_EVERY`), Trompete sealed for the rest of this owl form, and the burst
    /// has ended (he turns back to Jilliel as soon as no move is in play).
    pub owl_t: i64,
    pub sealed: bool,
    pub out: bool,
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
    if let Some((p, stem)) = name.split_once('-')
        && matches!(p, "lbw" | "lbo")
    {
        return i64::from(matches!(stem, "sa" | "n1a" | "n1b" | "n1c" | "as1" | "as1x"));
    }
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
pub fn pips_load(have: i64, n: i64, cap: i64) -> i64 {
    (have + n).clamp(0, cap)
}

/// Is NAME one of pointer 2's segments of an awakened form (the armour's half price, the owl's x1.75)?
pub fn pointer2_p(name: &str) -> bool {
    name.split_once('-').is_some_and(|(p, s)| matches!(p, "lbw" | "lbo") && (s.starts_with("n2") || s.starts_with("as2")))
}

/// The armour's price in wings for move NAME in the owl (OWL) or Jilliel.
pub fn armor_cost(owl: bool, name: &str) -> i64 {
    let (j, o) = if pointer2_p(name) { ARMOR_COST_P2 } else { ARMOR_COST };
    if owl { o } else { j }
}

/// The full volley's tier (0..=4) for WINGS: 0 / 1-2 / 3-4 / 5-7 / 8.
pub fn volley_tier(wings: i64) -> usize {
    match wings {
        i64::MIN..=0 => 0,
        1..=2 => 1,
        3..=4 => 2,
        5..=7 => 3,
        _ => 4,
    }
}

/// Pointer 3 a's charge cut by wings: the frames skipped of its 24 (8 wings: all but one, 4-7: half, fewer: none).
pub fn charge_skip(wings: i64) -> i64 {
    match wings {
        8.. => 23,
        4..=7 => 12,
        _ => 0,
    }
}
pub fn pips_spend(have: i64) -> (i64, bool) {
    if have > 0 { (have - 1, true) } else { (0, false) }
}

/// What a cancelled line of window damage DMG costs him now: `WHITE_SHARE` of it, never below 1 Reishi (R5: white cannot start a
/// Soul Break).
pub fn white_charge(reishi: i64, dmg: i64) -> i64 {
    white_charge_raw(reishi, crate::cl::round_f32(dmg as f32 * WHITE_SHARE))
}

/// TAKE Reishi of white, held to leave 1.
pub fn white_charge_raw(reishi: i64, take: i64) -> i64 {
    take.min(reishi - 1).max(0)
}

/// The white that returns on step N of the return (`rules::burn_amount`'s per-second share of the bar: whole numbers, no fraction lost).
pub fn white_back(reishi_max: i64, n: i64) -> i64 {
    crate::rules::burn_amount(reishi_max, WHITE_RATE, n)
}

/// The white that may stay outstanding: never more than what the bar lacks (a heal that fills it ends the white).
pub fn white_cap(white: i64, reishi: i64, reishi_max: i64) -> i64 {
    white.min(reishi_max - reishi).max(0)
}

/// Is the eye open: during an opening's invulnerability, and for good after the third.
pub fn eye_open_p(eyes: i64, left: i64) -> bool {
    left > 0 || eyes >= EYE_MAX
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn levels_and_pips() {
        assert_eq!([0, 29, 30, 59, 60, 90].map(snipe_level), [1, 1, 2, 2, 3, 3]);
        assert_eq!((pips_load(2, 2, PIP_MAX), pips_spend(0), pips_spend(2)), (3, (0, false), (1, true)));
        assert_eq!((pip_load("lb-n1b", true), pip_load("lb-n1b3", false), pip_load("lb-n2c", true)), (2, 1, 0));
    }

    #[test]
    fn white_rules() {
        // half the line's damage, never below 1 Reishi
        assert_eq!((white_charge(1300, 90), white_charge(1300, 30), white_charge(1300, 15)), (45, 15, 8));
        assert_eq!((white_charge(20, 90), white_charge(1, 90), white_charge(0, 90)), (19, 0, 0));
        // 5 % of 1300 a second = 65 over the 60 steps of a second, to the unit
        assert_eq!((0..60).map(|n| white_back(1300, n)).sum::<i64>(), 65);
        assert_eq!((0..120).map(|n| white_back(1300, n)).sum::<i64>(), 130);
        // the white never exceeds what the bar lacks
        assert_eq!((white_cap(45, 800, 1300), white_cap(45, 1280, 1300), white_cap(45, 1300, 1300)), (45, 20, 0));
    }

    #[test]
    fn wing_rules() {
        assert_eq!([0, 1, 2, 3, 4, 5, 7, 8].map(volley_tier), [0, 1, 1, 2, 2, 3, 3, 4]);
        assert_eq!([0, 3, 4, 7, 8].map(charge_skip), [0, 0, 12, 12, 23]);
        assert_eq!((armor_cost(false, "lbw-n1a"), armor_cost(false, "lbw-n2b"), armor_cost(true, "lbo-n1a"), armor_cost(true, "lbo-as2")), (4, 2, 2, 1));
        assert_eq!((pips_load(7, 2, WING_MAX), pip_load("lbw-as1x", false), pip_load("lbo-n3b", false), pip_load("lbo-j1", false)), (8, 1, 0, 0));
    }

    #[test]
    fn the_eye() {
        assert_eq!([(0, 0), (1, 0), (2, 39), (2, 0), (3, 0), (3, 12)].map(|(e, l)| eye_open_p(e, l)), [false, false, true, false, true, true]);
    }
}
