//! port: duel/lisp/yama-cine.lisp — his eight cinematics' names, lengths and the step-mode events that touch sim state: the Shikai's
//! three Kikon cinematics (不知火 SHIRANUI, 焱熱地獄 ENNETSU JIGOKU, 撫斬 NADEGIRI; 爆炎 plays the same three: the staging, 撫斬's turn of
//! his back), 天地灰尽 TENCHI KAIJIN (AS4's: the facing at 2.4 m), the awakening BANKAI (no sim event: its weapon swaps are the model's),
//! and the Bankai's 東 / 西 / 南 Kikons (旭日刃: the staging; 殘日獄衣: the staging, the victim's leap back, the walk, the pass through
//! him; 火火十万億死大葬陣: the staging, the victim dragged under by his root height, his back turned, his walk away). Every other AT form
//! (clips, shots, lenses, cameras, captions, impact frames, holds, slow motion, the Konpaku's shatter, the victim's attack clip, his
//! weapon's ash, silhouettes, sounds, shakes, the stage's cracks) and every DURING (the looks: none writes a transform or a fighter) is
//! a look.
use crate::cine::{cine_place, face_each_other};
use crate::ecs::Entity;
use crate::fighter::{pos_of, yaw_of};
use crate::math::{f_hypot, f_max, f_min};
use crate::state::Match;

/// A Yamamoto DEFCINE (the ported ones).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum YaCine {
    Shiranui,
    Ennetsu,
    Nadegiri,
    Tenchi,
    Bankai,
    Higashi,
    Nishi,
    Minami,
}

/// Each DEFCINE's symbol, `:len`, `:hold`.
const ALL: [(YaCine, &str, i64, i64); 8] = [
    (YaCine::Shiranui, "YAMA-SHIRANUI-CINE", 174, 100),
    (YaCine::Ennetsu, "YAMA-ENNETSU-CINE", 186, 120),
    (YaCine::Nadegiri, "YAMA-NADEGIRI-CINE", 156, 64),
    (YaCine::Tenchi, "YAMA-TENCHI-CINE", 168, 26),
    (YaCine::Bankai, "YAMA-BANKAI-CINE", 138, 72),
    (YaCine::Higashi, "YAMA-HIGASHI-CINE", 168, 96),
    (YaCine::Nishi, "YAMA-NISHI-CINE", 272, 232),
    (YaCine::Minami, "YAMA-MINAMI-CINE", 300, 188),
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

/// The step-mode events of script C at frame CF that touch sim state (its AT forms and STEP-P forms, in script order).
pub fn script(c: YaCine, cf: i64, a: Entity, v: Entity, m: &mut Match) {
    match (c, cf) {
        (YaCine::Shiranui, 0) => cine_place(m, a, v, 6.0),
        (YaCine::Ennetsu, 0) => cine_place(m, a, v, 3.0),
        (YaCine::Nadegiri, 0) => cine_place(m, a, v, 2.0),
        (YaCine::Nadegiri, 44) => turn_back(m, a), // port: YAMA-TURN-BACK — he turns his back on the victim
        (YaCine::Tenchi, 0) => face_each_other(m, a, v, Some(2.4)),
        (YaCine::Higashi, 0) => cine_place(m, a, v, 2.2),
        (YaCine::Nishi, 0) => cine_place(m, a, v, 1.4),
        (YaCine::Nishi, 53..=64) => nishi_leap(m, a, v, cf),
        (YaCine::Nishi, 66..=215) => nishi_walk(m, a, v, cf),
        (YaCine::Nishi, 216) => {
            // port: YAMA-NISHI-PASS — he stands 2 m beyond the victim, the two back to back (CINE-END gives the places back)
            face_each_other(m, a, v, Some(-2.0));
            turn_back(m, a);
            turn_back(m, v);
        }
        (YaCine::Minami, _) => {
            if cf == 0 {
                cine_place(m, a, v, 5.0);
            }
            // (when step-p …): dragged under by his root height, every step (given back at CINE-END); `*ya-sea*`'s height is the
            // victim's body's, the same at every frame of the cinematic
            let h = crate::hazards::body_of(m, v).1;
            m.transform.get_mut(v).expect("v transform").pos[1] = sink(h, cf as f32);
            if cf == 130 {
                turn_back(m, a); // his back to the victim
            }
            if cf > 130 {
                // port: YAMA-MINAMI-WALK — he walks away from the victim 0.02 m a frame
                let l = line(m, a, v);
                let p = &mut m.transform.get_mut(a).expect("a transform").pos;
                (p[0], p[2]) = (l.px - 0.02 * l.fx, l.pz - 0.02 * l.fz);
            }
        }
        _ => {}
    }
}

/// E's yaw + π (`(f32 (+ (yaw-of e) 3.1415927))`: YAMA-TURN-BACK, YAMA-NISHI-PASS, 南's f130).
fn turn_back(m: &mut Match, e: Entity) {
    let y = yaw_of(m, e);
    #[allow(clippy::approx_constant)] // (the script's own literal)
    let turn = 3.1415927_f32;
    m.transform.get_mut(e).expect("a transform").yaw = y + turn;
}

/// `%YA-LINE`'s bindings: A's and V's feet, the unit from A to V (D at least 0.01).
struct Line {
    px: f32,
    pz: f32,
    qx: f32,
    qz: f32,
    fx: f32,
    fz: f32,
}

fn line(m: &Match, a: Entity, v: Entity) -> Line {
    let (p, q) = (pos_of(m, a), pos_of(m, v));
    let d = f_max(0.01, f_hypot(q[0] - p[0], q[2] - p[2]));
    Line { px: p[0], pz: p[2], qx: q[0], qz: q[2], fx: (q[0] - p[0]) / d, fz: (q[2] - p[2]) / d }
}

/// `(f-clamp x lo hi)`.
fn clamp(x: f32, lo: f32, hi: f32) -> f32 {
    f_min(f_max(x, lo), hi)
}

/// port: %YA-EASE — smoothstep of U clamped to 0..1.
fn ease(u: f32) -> f32 {
    let e = clamp(u, 0.0, 1.0);
    e * e * (3.0 - 2.0 * e)
}

/// port: %YA-SINK — 南's victim's root height at cinematic frame C for his drawn height H.
fn sink(h: f32, c: f32) -> f32 {
    if c < 72.0 {
        0.0
    } else if c < 130.0 {
        -0.6 * ease((c - 72.0) / 58.0)
    } else if c < 170.0 {
        -0.6 - (0.5 * h - 0.6) * ease((c - 130.0) / 40.0)
    } else if c < 215.0 {
        -0.5 * h - 0.0667 * h * (ease((c - 175.0) / 5.0) + ease((c - 190.0) / 5.0) + ease((c - 205.0) / 5.0))
    } else if c < 240.0 {
        -0.7 * h - (0.3 * h - 0.35) * ease((c - 215.0) / 25.0)
    } else if c < 266.0 {
        0.35 - h - 0.5 * ease((c - 240.0) / 12.0)
    } else {
        0.0
    }
}

/// port: YAMA-NISHI-WALKED — the metres he has walked by cinematic frame C: 0.02 m a frame from f66 to f213.
fn nishi_walked(c: f32) -> f32 {
    0.02 * clamp(c - 66.0, 0.0, 147.0)
}

/// port: YAMA-NISHI-BACKED — the metres the victim has backed off by frame C: 0.3 m eased out over 10 frames after each of the first
/// two steps.
fn nishi_backed(c: f32) -> f32 {
    let mut s = 0.0;
    for i in 0..2 {
        let u = clamp((c - (115.0 + 49.0 * i as f32)) / 10.0, 0.0, 1.0);
        s += 0.3 * u * (2.0 - u);
    }
    s
}

/// port: YAMA-NISHI-LEAP — 西's f53-64: the weaponless victim leaps back from 1.4 m to 4 m in front of him (a 0.4 m hop).
fn nishi_leap(m: &mut Match, a: Entity, v: Entity, cf: i64) {
    let l = line(m, a, v);
    let u = clamp((cf - 52) as f32 / 12.0, 0.0, 1.0);
    let g = 1.4 + 2.6 * u * (2.0 - u);
    let q = &mut m.transform.get_mut(v).expect("v transform").pos;
    *q = [l.px + g * l.fx, 1.6 * u * (1.0 - u), l.pz + g * l.fz];
}

/// port: YAMA-NISHI-WALK — 西's walk, one step (f66-215): he moves on by YAMA-NISHI-WALKED's gain since the last frame, the victim
/// backs off by YAMA-NISHI-BACKED's, both along their line. (Its YAMA-NISHI-TRACK is a camera: a look.)
fn nishi_walk(m: &mut Match, a: Entity, v: Entity, cf: i64) {
    let l = line(m, a, v);
    let c = cf as f32;
    let dw = nishi_walked(c) - nishi_walked(c - 1.0);
    let db = nishi_backed(c) - nishi_backed(c - 1.0);
    let p = &mut m.transform.get_mut(a).expect("a transform").pos;
    (p[0], p[2]) = (l.px + dw * l.fx, l.pz + dw * l.fz);
    let q = &mut m.transform.get_mut(v).expect("v transform").pos;
    (q[0], q[2]) = (l.qx + db * l.fx, l.qz + db * l.fz);
}
