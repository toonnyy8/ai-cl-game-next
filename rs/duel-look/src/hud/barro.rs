//! Lille's kit strip (DUEL_LILLE_CORE §12 / §13): the base form's three pips and the left eye's three openings, or the awakened forms'
//! eight wings. The tag is the strip's kind (data.rs `kit_kind`), so the counts travel in it: `LB-pe` (pips, eyes) and `LB-Wn`.
use duel_sim::barro::hooks::{eyes, pips};
use duel_sim::components::Form;
use duel_sim::ecs::Entity;
use duel_sim::state::Match;

/// The kinds' bases: `BASE_KIND` + 4 x pips + eyes, `WING_KIND` + wings.
pub const BASE_KIND: i64 = 20;
pub const WING_KIND: i64 = 40;

const BASE_TAGS: [&str; 16] = [
    "LB-00", "LB-01", "LB-02", "LB-03", "LB-10", "LB-11", "LB-12", "LB-13", "LB-20", "LB-21", "LB-22", "LB-23", "LB-30", "LB-31", "LB-32", "LB-33",
];
const WING_TAGS: [&str; 9] = ["LB-W0", "LB-W1", "LB-W2", "LB-W3", "LB-W4", "LB-W5", "LB-W6", "LB-W7", "LB-W8"];

/// `BR-HUD-TAG` (the kit's `:hud-tag`).
pub fn hud_tag(m: &Match, e: Entity) -> &'static str {
    if m.fighter.get(e).is_some_and(|f| f.form != Form::Base) {
        return WING_TAGS[m.gauges.get(e).map_or(0, |g| g.meter.clamp(0.0, 8.0) as usize)];
    }
    BASE_TAGS[(4 * pips(m, e).clamp(0, 3) + eyes(m, e).clamp(0, 3)) as usize]
}

/// TAG's kind, 0 when it is not his.
pub fn kind_of(tag: &str) -> i64 {
    match tag.strip_prefix("LB-").map(str::as_bytes) {
        Some([b'W', n @ b'0'..=b'8']) => WING_KIND + (n - b'0') as i64,
        Some([p @ b'0'..=b'3', e @ b'0'..=b'3']) => BASE_KIND + 4 * (p - b'0') as i64 + (e - b'0') as i64,
        _ => 0,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_tag_is_its_own_kind() {
        for (i, t) in BASE_TAGS.iter().enumerate() {
            assert_eq!(kind_of(t), BASE_KIND + i as i64);
        }
        for (i, t) in WING_TAGS.iter().enumerate() {
            assert_eq!(kind_of(t), WING_KIND + i as i64);
        }
        assert_eq!([kind_of("MARK 13"), kind_of("LB-W9"), kind_of("LB-4")], [0; 3]);
    }
}
