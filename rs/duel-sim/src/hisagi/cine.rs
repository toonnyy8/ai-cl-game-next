//! port: duel/lisp/hisagi-cine.lisp — his nine cinematics: the awakening 卍解 (HS-AWAKEN-CINE), the Shikai's Kikons (刈れ KARE, 綴雷電
//! RAIDEN, 刈 KARI, and 首掛 KUBIKAKE, whose script no kit plays), the ranged mode's (鎖雨 KUSARI-AME, 降鎖 KOSA) and the bind's (鉤刈
//! KAGI-GARI, 絞首 KOSHU): their names, lengths and the step-mode events that touch sim state (the staging, the flash steps round the
//! victim, the hauls, the heave). Every other AT form (clips, shots, lenses, impact frames, captions, cards, silhouettes, sounds,
//! shakes, freezes, held poses, afterimages, hit sparks, the Konpaku's shatter, the face beats, the stage's cracks, the model's body /
//! weapon swaps) and every DURING (the chains, the lightning, the slashes, the cameras, the grade: looks only, no TRANSFORM or fighter
//! write; the awakening has no sim event at all) is a look.
use crate::cine::{cine_place, face_each_other};
use crate::ecs::Entity;
use crate::fighter::{pos_of, yaw_of};
use crate::math::{deg, dir_yaw, fwd_x, fwd_z};
use crate::state::Match;

/// A Hisagi DEFCINE.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum HsCine {
    Awaken,
    Kare,
    Kosa,
    Koshu,
    Kubikake,
    Raiden,
    Kari,
    KagiGari,
    KusariAme,
    // hisagi-stills.lisp's held stills (M4a Task 9; no sim form but the strip's pose at frame 0)
    StripStill,
    LookStill,
    BkLookStill,
}

/// Each DEFCINE's symbol, `:len`, `:hold`.
const ALL: [(HsCine, &str, i64, i64); 12] = [
    (HsCine::Awaken, "HS-AWAKEN-CINE", 168, 150),
    (HsCine::Kare, "HS-KARE-CINE", 180, 160),
    (HsCine::Kosa, "HS-KOSA-CINE", 150, 130),
    (HsCine::Koshu, "HS-KOSHU-CINE", 180, 150),
    (HsCine::Kubikake, "HS-KUBIKAKE-CINE", 150, 125),
    (HsCine::Raiden, "HS-RAIDEN-CINE", 150, 128),
    (HsCine::Kari, "HS-KARI-CINE", 150, 128),
    (HsCine::KagiGari, "HS-KAGI-GARI-CINE", 150, 128),
    (HsCine::KusariAme, "HS-KUSARI-AME-CINE", 150, 128),
    (HsCine::StripStill, "HS-STRIP-CINE", 240, 0),
    (HsCine::LookStill, "HS-LOOK-CINE", 240, 60),
    (HsCine::BkLookStill, "HS-BK-LOOK-CINE", 240, 60),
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
    /// One of hisagi-stills.lisp's held stills (their looks: `duel_look::cine::hisagi_stills`).
    pub fn is_still(self) -> bool {
        matches!(self, HsCine::StripStill | HsCine::LookStill | HsCine::BkLookStill)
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

/// port: HS-KG-HAUL-D — a hand-over-hand haul's distance at cine frame CF: from D0 at frame C0 to D1 in N jerks of PER frames, each
/// eased out (鉤刈's reel, 絞首's beat 1).
pub fn haul_d(cf: i64, c0: i64, d0: f32, d1: f32, n: i64, per: i64) -> f32 {
    let k = crate::cl::min_f32(n as f32, crate::cl::max_f32(0.0, (cf - c0) as f32 / per as f32));
    let i = (n - 1).min(crate::cl::floor_f32(k));
    let fr = k - i as f32;
    let e = 1.0 - (1.0 - fr) * (1.0 - fr);
    d0 - (d0 - d1) * ((i as f32 + e) / n as f32)
}

/// port: HS-KUBI-ARC — 首掛's heave (step mode, f58-81): the victim hauled up 3.4 m in front of A, over his shoulder (3.3 m up at f71)
/// and slammed down 1.9 m behind him.
fn kubi_arc(m: &mut Match, a: Entity, v: Entity, cf: i64) {
    let k = crate::cl::min_f32(1.0, (cf - 58) as f32 / 23.0);
    let (p, yaw) = (pos_of(m, a), yaw_of(m, a));
    let s = 3.4 - 5.3 * k;
    let h = if k < 0.55 { (k - 0.55) / 0.55 } else { (k - 0.55) / 0.45 };
    let q = &mut m.transform.get_mut(v).expect("a transform").pos;
    (q[0], q[2], q[1]) = (p[0] + s * fwd_x(yaw), p[2] + s * fwd_z(yaw), 3.3 * (1.0 - h * h));
}

/// The step-mode events of script C at frame CF that touch sim state (its AT forms and its `(when step-p …)` forms, in script order).
pub fn script(c: HsCine, cf: i64, a: Entity, v: Entity, m: &mut Match) {
    match (c, cf) {
        (HsCine::StripStill, 0) => super::stills::strip_pose(m, a, v), // HS-STRIP-POSE
        (HsCine::Kosa | HsCine::KusariAme, 0) => cine_place(m, a, v, 7.0), // HS-CINE-STAGE
        (HsCine::Koshu, 0) => {
            cine_place(m, a, v, 0.75);
            face_each_other(m, v, a, Some(3.0));
        }
        (HsCine::Koshu, 8..=29) => face_each_other(m, v, a, Some(haul_d(cf, 8, 3.0, 0.75, 3, 7))),
        (HsCine::Koshu, 30) => round(m, a, v, 0.75, 180.0),
        (HsCine::Kubikake, 0) => cine_place(m, a, v, 3.4),
        (HsCine::Kubikake, 58..=81) => kubi_arc(m, a, v, cf),
        (HsCine::Kubikake, 100) => face_each_other(m, a, v, Some(1.4)),
        (HsCine::KagiGari, 0) => {
            cine_place(m, a, v, 1.4);
            face_each_other(m, v, a, Some(4.5));
        }
        (HsCine::KagiGari, 32..=50) => face_each_other(m, v, a, Some(haul_d(cf, 32, 4.5, 1.4, 3, 6))),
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
