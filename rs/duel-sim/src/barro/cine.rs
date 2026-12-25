//! Lille's cinematic: 神の裁き, the awakening into Jilliel, 204 f (`docs/research/awaken-cines/storyboards.md`; the user, 2026-12-25:
//! 「另外利捷跟露琪亞現在覺醒都沒有動畫，之後請為他們添加」). The owl enters with none (DUEL_LILLE_CORE R9). The sim side is the staging only; the
//! rest is a look (`cines.json` `lb-jilliel-cine`, `duel_look::draw::barro_wings`' unfolding).
use crate::cine::{cine_place, cine_stage};
use crate::ecs::Entity;
use crate::state::Match;

/// A Lille cinematic.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum LbCine {
    Jilliel,
}

impl LbCine {
    pub fn from_lisp(s: &str) -> Option<LbCine> {
        (s == "LB-JILLIEL-CINE").then_some(LbCine::Jilliel)
    }
    /// The symbol, `:len`, `:hold` (the open fan).
    pub fn info(self) -> (&'static str, i64, i64) {
        ("LB-JILLIEL-CINE", 204, 142)
    }
}

/// The staging: both about the arena's centre, 9 m apart while the camera draws back before him; from the last shot (f146, over the
/// opponent's shoulder) 3.4 m. Off the ground from the change (f95): he hangs in the air.
pub fn script(cf: i64, a: Entity, v: Entity, m: &mut Match) {
    match cf {
        0 => {
            cine_stage(m, a, v);
            cine_place(m, a, v, 9.0);
        }
        146 => cine_place(m, a, v, 3.4),
        _ => {}
    }
    if let (95..=203, Some(p)) = (cf, m.transform.get_mut(a)) {
        p.pos[1] = if cf < 146 { 0.5 * ((cf - 95) as f32 / 40.0).min(1.0) } else { 1.25 };
    }
}
