//! Rukia's cinematics: the Bankai's release, 192 f (DUEL_RUKIA_CORE §18 R21, `docs/research/rukia-awaken-anim/hakka-cine.md`), and her
//! awakening into absolute zero, 156 f (`docs/research/awaken-cines/storyboards.md`). Their sim side is the staging only: both set down about
//! the arena's centre, 6.5 m (4.5 m) apart, and given back by `cine_end`. Every shot, clip, caption,
//! flash and effect is a look (`duel_look::cine::rukia`).
use crate::cine::{cine_place, cine_stage};
use crate::ecs::Entity;
use crate::state::Match;

/// A Rukia DEFCINE.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum RuCine {
    /// 卍解 白霞罸's release.
    Hakka,
    /// 絶対零度, the awakening.
    Zero,
}

/// Each DEFCINE's symbol, `:len`, `:hold` (the pillar and its disc: the stills and the debug freeze).
const ALL: [(RuCine, &str, i64, i64); 2] = [(RuCine::Hakka, "RU-HAKKA-CINE", 192, 112), (RuCine::Zero, "RU-ZERO-CINE", 156, 108)];

impl RuCine {
    pub fn from_lisp(s: &str) -> Option<RuCine> {
        ALL.iter().find(|x| x.1 == s).map(|x| x.0)
    }
    pub fn lisp(self) -> &'static str {
        ALL.iter().find(|x| x.0 == self).unwrap().1
    }
    /// `:len`.
    pub fn frames(self) -> i64 {
        ALL.iter().find(|x| x.0 == self).unwrap().2
    }
    /// `:hold`.
    pub fn hold_frame(self) -> i64 {
        ALL.iter().find(|x| x.0 == self).unwrap().3
    }
}

/// The step-mode events of script C at frame CF that touch sim state: frame 0's staging (CINE-STAGE, then CINE-PLACE at 6.5 m).
pub fn script(c: RuCine, cf: i64, a: Entity, v: Entity, m: &mut Match) {
    if cf == 0 {
        cine_stage(m, a, v);
        cine_place(m, a, v, if c == RuCine::Hakka { 6.5 } else { 4.5 });
    }
}
