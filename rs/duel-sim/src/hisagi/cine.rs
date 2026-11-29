//! port: duel/lisp/hisagi-cine.lisp — the Shikai's three Kikon cinematics (刈れ KARE, 綴雷電 RAIDEN, 刈 KARI): their names, lengths and
//! the step-mode AT events that touch sim state (the staging, the flash steps round the victim). Every other AT form (clips, shots,
//! lenses, impact frames, captions, cards, silhouettes, sounds, shakes, freezes, held poses, afterimages, hit sparks, the Konpaku's
//! shatter, the face beats) and every DURING (the chain, the lightning, the slashes, the cameras: looks only, no TRANSFORM write) is a
//! look. The Bankai's cinematics and the awakening's are Task 4's (unregistered until then: `unported!` names them).
use crate::cine::{cine_place, face_each_other};
use crate::ecs::Entity;
use crate::fighter::{pos_of, yaw_of};
use crate::math::{deg, dir_yaw, fwd_x, fwd_z};
use crate::state::Match;

/// A Hisagi DEFCINE.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum HsCine {
    Kare,
    Raiden,
    Kari,
}

const ALL: [(HsCine, &str, i64, i64); 3] = [
    (HsCine::Kare, "HS-KARE-CINE", 180, 160),
    (HsCine::Raiden, "HS-RAIDEN-CINE", 150, 128),
    (HsCine::Kari, "HS-KARI-CINE", 150, 128),
];

impl HsCine {
    pub fn from_lisp(s: &str) -> Option<HsCine> {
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

/// port: HS-ROUND — put A D m from V, ANG degrees round V's facing, facing him (HS-FACE).
fn round(m: &mut Match, a: Entity, v: Entity, d: f32, ang: f32) {
    let q = pos_of(m, v);
    let yaw = yaw_of(m, v) + deg(ang);
    let p = [q[0] + d * fwd_x(yaw), 0.0, q[2] + d * fwd_z(yaw)];
    let t = m.transform.get_mut(a).expect("a transform");
    t.pos = p;
    t.yaw = dir_yaw(q[0] - p[0], q[2] - p[2]);
}

/// port: HS-KARI-BEARING — 刈's orbit bearing at cine frame CF, degrees.
fn kari_bearing(cf: i64) -> f32 {
    70.0 - 3.5 * (cf - 25) as f32
}

/// The step-mode AT events of script C at frame CF that touch sim state.
pub fn script(c: HsCine, cf: i64, a: Entity, v: Entity, m: &mut Match) {
    match (c, cf) {
        (HsCine::Kare, 0) => cine_place(m, a, v, 3.0), // HS-CINE-STAGE
        (HsCine::Kare, 84) => face_each_other(m, a, v, Some(1.4)),
        (HsCine::Kare, 120) => round(m, a, v, 1.6, 60.0),
        (HsCine::Kare, 124) => round(m, a, v, 1.6, 120.0),
        (HsCine::Kare, 128) => round(m, a, v, 1.4, 180.0),
        (HsCine::Raiden, 0) => cine_place(m, a, v, 4.0),
        (HsCine::Kari, 0) => cine_place(m, a, v, 2.2),
        (HsCine::Kari, 70) => {
            round(m, a, v, 1.7, 180.0);
            let t = m.transform.get_mut(a).expect("a transform");
            #[allow(clippy::approx_constant)] // (the script's own literal)
            {
                t.yaw += 3.1415927;
            }
        }
        (HsCine::Kari, _) => {
            // HS-KARI-CUT: the flash step round the victim at each `*hs-kari-cuts*` row's frame (its side, its distance; the clip and its
            // start frame are looks)
            let cuts = std::sync::Arc::clone(&m.knobs);
            let c = &cuts.hs_kari_cuts;
            if let Some(i) = (0..c.0.len()).find(|&i| c.int(i, 0) == cf) {
                let (f, side, d) = (c.int(i, 0), c.int(i, 1), c.real(i, 2));
                round(m, a, v, d, kari_bearing(f) - (side * 90) as f32);
            }
        }
        _ => {}
    }
}
