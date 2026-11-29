//! port: duel/lisp/yama-cine.lisp — his cinematics' names, lengths and the step-mode events that touch sim state. Task 2 ports the
//! Shikai's three Kikon cinematics (不知火 SHIRANUI, 焱熱地獄 ENNETSU JIGOKU, 撫斬 NADEGIRI; 爆炎 plays the same three): the staging and
//! 撫斬's turn of his back. Every other AT form (clips, shots, lenses, captions, impact frames, holds, slow motion, the Konpaku's shatter,
//! the victim's attack clip, silhouettes, sounds, shakes, face beats) and every DURING (the fire's looks) is a look. The Bankai's five
//! (the awakening, 東 / 西 / 南, 天地灰尽) are Task 3's: not here, so starting one stops `unported!`.
use crate::cine::cine_place;
use crate::ecs::Entity;
use crate::fighter::yaw_of;
use crate::state::Match;

/// A Yamamoto DEFCINE (the ported ones).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum YaCine {
    Shiranui,
    Ennetsu,
    Nadegiri,
}

/// Each DEFCINE's symbol, `:len`, `:hold`.
const ALL: [(YaCine, &str, i64, i64); 3] = [
    (YaCine::Shiranui, "YAMA-SHIRANUI-CINE", 174, 100),
    (YaCine::Ennetsu, "YAMA-ENNETSU-CINE", 186, 120),
    (YaCine::Nadegiri, "YAMA-NADEGIRI-CINE", 156, 64),
];

impl YaCine {
    pub fn from_lisp(s: &str) -> Option<YaCine> {
        ALL.iter().find(|x| x.1 == s).map(|x| x.0)
    }
    fn row(self) -> &'static (YaCine, &'static str, i64, i64) {
        ALL.iter().find(|x| x.0 == self).unwrap()
    }
    pub fn lisp(self) -> &'static str {
        self.row().1
    }
    /// `:len`.
    pub fn frames(self) -> i64 {
        self.row().2
    }
    /// `:hold`.
    pub fn hold_frame(self) -> i64 {
        self.row().3
    }
}

/// The step-mode events of script C at frame CF that touch sim state (its AT forms, in script order).
pub fn script(c: YaCine, cf: i64, a: Entity, v: Entity, m: &mut Match) {
    match (c, cf) {
        (YaCine::Shiranui, 0) => cine_place(m, a, v, 6.0),
        (YaCine::Ennetsu, 0) => cine_place(m, a, v, 3.0),
        (YaCine::Nadegiri, 0) => cine_place(m, a, v, 2.0),
        (YaCine::Nadegiri, 44) => {
            // port: YAMA-TURN-BACK — he turns his back on the victim (CINE-END / RESET-ROUND face them again)
            let y = yaw_of(m, a);
            #[allow(clippy::approx_constant)] // (the script's own literal)
            let turn = 3.1415927_f32;
            m.transform.get_mut(a).expect("a transform").yaw = y + turn;
        }
        _ => {}
    }
}
