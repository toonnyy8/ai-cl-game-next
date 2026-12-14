//! DUEL_HITFEEL §7 (batch 2, B): the damage pose, a look-only overlay on the victim's drawn pose. A hit is classified from what the
//! look drew (the attacker's striker against the victim's drawn height and sides: the sim has no hit height), then one of 9 rows
//! (height x strength) is added to the victim's pose, mirrored for a hit on his left, at weight 1 through the hitstop and eased out.
//! Pure functions of their inputs; the state is the small `Dmg` on the victim's model (`Model::dmg`).
use crate::anim::{Pose, POSE_N, ROOT};
use crate::rig::{joint_point, Mat4, Vec3, NJ, WEAPON_R};

/// Where the hit lands on the victim's drawn height.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Height {
    High,
    #[default]
    Mid,
    Low,
}

/// Which of the victim's sides (his own right / left: the rig's r / l joints) the hit lands on.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Side {
    #[default]
    Right,
    Left,
}

/// HF1's strength tiers: light (cut / quick / bind), heavy (every other kind), big (breaker, counter, 150 damage and more).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Tier {
    Light,
    #[default]
    Heavy,
    Big,
}

/// The damage pose running on a model: the row, the effect seconds of the hold left, of the ease-out left, and its whole length.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Dmg {
    pub height: Height,
    pub side: Side,
    pub tier: Tier,
    pub hold: f32,
    pub t: f32,
    pub out: f32,
}

/// The knobs (`*HF-DMG-*`, tuning.json): the height cut-offs as shares of the victim's drawn height, the amplitude and the out
/// seconds by tier (light, heavy, big).
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct DmgKnobs {
    pub high: f32,
    pub low: f32,
    pub amp: [f32; 3],
    pub out: [f32; 3],
}

// The rig's joints the rows name (rig.json's order: `tests::the_joint_numbers_are_the_rigs` holds them to it).
const PELVIS: usize = 0;
const SPINE: usize = 1;
const CHEST: usize = 2;
const NECK: usize = 3;
const HEAD: usize = 4;
const UPPER_ARM_R: usize = 6;
const LOWER_ARM_R: usize = 7;
const HAND_R: usize = 8;
const UPPER_ARM_L: usize = 11;
const LOWER_ARM_L: usize = 12;
const HAND_L: usize = 13;
const THIGH_R: usize = 15;
const SHIN_R: usize = 16;
const FOOT_R: usize = 17;
const THIGH_L: usize = 18;
const SHIN_L: usize = 19;
const FOOT_L: usize = 20;
/// rig.json `mirror_pairs` (r, l).
const PAIRS: [(usize, usize); 8] = [(5, 10), (6, 11), (7, 12), (8, 13), (9, 14), (15, 18), (16, 19), (17, 20)];

/// Damage 150 and more is a big hit (as the stage's crack mark and HF2's top tier).
const BIG_DMG: i64 = 150;
/// A striker further than this from the victim's axis (m) is no melee contact: a wave, fire, a thrown weapon (HF9's 1.2 m gate plus
/// a lunge's last drawing before contact). Such a hit takes mid.
const MELEE_REACH: f32 = 1.5;
/// Less sideways motion than this over the last drawing (m) is a thrust: the side comes from the striker's offset.
const SWING_MIN: f32 = 0.02;

/// The tier of a hit of KIND (the `Hit` event's), COUNTER and DMG.
pub fn tier(kind: &str, counter: bool, dmg: i64) -> Tier {
    if counter || kind == "breaker" || dmg >= BIG_DMG {
        Tier::Big
    } else if matches!(kind, "cut" | "quick" | "bind") {
        Tier::Light
    } else {
        Tier::Heavy
    }
}

/// The attacker's striker candidates on joints JM: the drawn weapon's tip (WLEN: its length, when one is drawn) and the hands (a
/// fist; Ichigo's left blade by its hand).
pub fn strikers(jm: &[Mat4; NJ], wlen: Option<f32>) -> [Option<Vec3>; 3] {
    let o = |j: usize| Some([jm[j][12], jm[j][13], jm[j][14]]);
    [wlen.map(|l| joint_point(&jm[WEAPON_R], [0.0, 0.0, -l])), o(HAND_R), o(HAND_L)]
}

/// The candidate of `strikers` nearest the victim's vertical axis AXIS (x z): its index, its point, its horizontal distance.
pub fn striker(jm: &[Mat4; NJ], wlen: Option<f32>, axis: [f32; 2]) -> (usize, Vec3, f32) {
    let mut best = (0, [0.0; 3], f32::INFINITY);
    for (i, p) in strikers(jm, wlen).into_iter().enumerate() {
        if let Some(p) = p {
            let d = duel_sim::math::hypot(p[0] - axis[0], p[2] - axis[1]);
            if d < best.2 {
                best = (i, p, d);
            }
        }
    }
    best
}

/// A hit's striker this far from the victim's axis (m) or more is no melee contact (a wave, fire, a thrown weapon): mid.
pub fn hazard_p(dist: f32) -> bool {
    dist >= MELEE_REACH
}

/// The hit's height and side. NOW / PREV: the attacker's striker on his last two drawings (the same candidate on both); VJ: the
/// victim's drawn joints, GROUND his place's height; MID_ONLY: a hazard's hit or an airborne victim (mid, the side still read).
/// High from `high` x the victim's drawn height (his head joint over GROUND) up, low under `low` x it. The victim's right is his
/// drawn pelvis' +X. A swing crossing toward his left hits his right; a thrust's side is the striker's offset; neither: right.
pub fn classify(now: Vec3, prev: Vec3, vj: &[Mat4; NJ], ground: f32, mid_only: bool, k: &DmgKnobs) -> (Height, Side) {
    let h = (now[1] - ground) / (vj[HEAD][13] - ground).max(0.1);
    let height = if mid_only {
        Height::Mid
    } else if h >= k.high {
        Height::High
    } else if h < k.low {
        Height::Low
    } else {
        Height::Mid
    };
    let (rx, rz) = (vj[PELVIS][0], vj[PELVIS][2]); // (the pelvis' local +X: his right, the root's yaw and the pelvis' twist in it)
    let rl = duel_sim::math::hypot(rx, rz).max(1e-4);
    let along = |x: f32, z: f32| (x * rx + z * rz) / rl;
    let swing = along(now[0] - prev[0], now[2] - prev[2]);
    let off = along(now[0] - vj[PELVIS][12], now[2] - vj[PELVIS][14]);
    let side = if swing.abs() >= SWING_MIN {
        if swing < 0.0 { Side::Right } else { Side::Left }
    } else if off < 0.0 {
        Side::Left
    } else {
        Side::Right
    };
    (height, side)
}

/// Start (or restart) the damage pose on D: the row, held HOLD seconds (the running hitstop), eased out over the tier's seconds.
pub fn dmg_start(d: &mut Dmg, height: Height, side: Side, tier: Tier, hold: f32, k: &DmgKnobs) {
    let out = k.out[tier as usize];
    *d = Dmg { height, side, tier, hold, t: out, out };
}

/// This drawing's weight (1 through the hold, then (time left / out)² down to 0: an ease-out back to the clip), then the clocks run
/// down by RDT (a frozen drawing, RDT 0, keeps them).
pub fn dmg_step(d: &mut Dmg, rdt: f32) -> f32 {
    let w = if d.hold > 0.0 {
        1.0
    } else if d.t > 0.0 {
        let u = d.t / d.out;
        u * u
    } else {
        0.0
    };
    let left = |t: f32| if t - rdt > 1e-5 { t - rdt } else { 0.0 }; // (a float residue is no drawing)
    if d.hold > 0.0 {
        d.hold = left(d.hold);
    } else if d.t > 0.0 {
        d.t = left(d.t);
    }
    w
}

/// One row's joints for a hit on the right: (joint, flex, twist, side) in radians, as the clip's pose channels.
type Row = &'static [(usize, f32, f32, f32)];

// Channel signs, read by FK (`tests::print_channel_signs`; the fighter faces -Z, +X his right): flex + folds the centre chain forward
// (the head's - throws it back, as BEAT-POSE), raises an upper arm forward, bends an elbow, lifts a thigh forward, bends a knee;
// twist + turns the chain toward his left (his right shoulder forward); side + leans the chain to his left and lifts either upper
// arm outward. So for a hit on his right, "away from the hit" is twist + for the head and side + for the chain; the torso's twist
// - pushes his struck (right) side back.

/// High: head and chest thrown back and away, the struck (right) arm flung up and back, the other drawn in.
const HIGH: Row = &[
    (HEAD, -0.20, 0.30, 0.25),
    (NECK, -0.05, 0.0, 0.10),
    (CHEST, -0.20, -0.20, 0.15),
    (SPINE, -0.10, -0.10, 0.08),
    (UPPER_ARM_R, -0.55, 0.0, 0.85),
    (LOWER_ARM_R, 0.15, 0.0, 0.0),
    (UPPER_ARM_L, 0.35, 0.0, -0.15),
    (LOWER_ARM_L, 0.70, 0.0, 0.0),
];
/// Mid: spine and chest folded forward, twisted away (the struck side back), both arms drawn in, the struck side's more; the
/// knees give a little.
const MID: Row = &[
    (HEAD, 0.20, 0.10, 0.05),
    (NECK, 0.15, 0.0, 0.0),
    (CHEST, 0.30, -0.15, 0.05),
    (SPINE, 0.25, -0.20, 0.06),
    (UPPER_ARM_R, 0.35, 0.0, -0.10),
    (LOWER_ARM_R, 0.90, 0.0, 0.0),
    (UPPER_ARM_L, 0.20, 0.0, -0.05),
    (LOWER_ARM_L, 0.50, 0.0, 0.0),
    (THIGH_R, 0.10, 0.0, 0.0),
    (SHIN_R, 0.15, 0.0, 0.0),
    (THIGH_L, 0.05, 0.0, 0.0),
    (SHIN_L, 0.10, 0.0, 0.0),
];
/// Low: the knees buckled, the struck (right) leg's more (`plant` drops the pelvis onto them), the spine pitched forward and
/// turned a little away, the head held up, the arms flung out for balance, unevenly.
const LOW: Row = &[
    (HEAD, -0.15, 0.10, 0.0),
    (CHEST, 0.10, -0.05, 0.0),
    (SPINE, 0.30, -0.10, 0.05),
    (UPPER_ARM_R, 0.10, 0.0, 0.70),
    (LOWER_ARM_R, 0.20, 0.0, 0.0),
    (UPPER_ARM_L, -0.15, 0.0, 0.50),
    (LOWER_ARM_L, 0.35, 0.0, 0.0),
    (THIGH_R, 0.60, 0.0, 0.0),
    (SHIN_R, 1.05, 0.0, 0.0),
    (THIGH_L, 0.40, 0.0, 0.0),
    (SHIN_L, 0.75, 0.0, 0.0),
];
/// The big tier's lean away from a hit on the right, at the weight alone. The root has no roll: the pelvis tips the body, the thighs
/// tip back so the legs stay upright and the feet stay put (the near hip rises, its foot lifts ~2.5 cm, `plant` keeps the far one
/// down); the spine leans further.
const BIG_LEAN: Row = &[(PELVIS, 0.0, 0.0, 0.12), (THIGH_R, 0.0, 0.0, -0.12), (THIGH_L, 0.0, 0.0, 0.12), (SPINE, 0.0, 0.0, 0.10)];

/// The additive row of D at weight W x the tier's amplitude, for a hit on the right, then mirrored for one on the left.
pub fn dmg_delta(d: &Dmg, w: f32, k: &DmgKnobs) -> Pose {
    let mut out = [0.0; POSE_N];
    let a = w * k.amp[d.tier as usize];
    let rows: [Row; 2] = [
        match d.height {
            Height::High => HIGH,
            Height::Mid => MID,
            Height::Low => LOW,
        },
        if d.tier == Tier::Big { BIG_LEAN } else { &[] },
    ];
    for (i, row) in rows.into_iter().enumerate() {
        let s = if i == 0 { a } else { w };
        for &(j, fl, tw, sd) in row {
            out[3 * j] += s * fl;
            out[3 * j + 1] += s * tw;
            out[3 * j + 2] += s * sd;
        }
    }
    if d.side == Side::Left {
        mirror(&mut out);
    }
    out
}

/// A pose delta for a hit on the right mirrored to the left: the r / l limbs swap (the rig mirrors their twist and side already:
/// rig.json `mirror` -1 on the l joints), the centre chain's twist and side and the root's sideways shift and yaw negate.
fn mirror(p: &mut Pose) {
    for (r, l) in PAIRS {
        for c in 0..3 {
            p.swap(3 * r + c, 3 * l + c);
        }
    }
    for j in [PELVIS, SPINE, CHEST, NECK, HEAD] {
        p[3 * j + 1] = -p[3 * j + 1];
        p[3 * j + 2] = -p[3 * j + 2];
    }
    p[ROOT] = -p[ROOT];
    p[ROOT + 3] = -p[ROOT + 3];
}

/// POSE with D's row added at its weight W (0: POSE as it is).
pub fn dmg_pose(pose: &Pose, d: &Dmg, w: f32, k: &DmgKnobs) -> Pose {
    let mut out = *pose;
    if w > 0.0 {
        let dd = dmg_delta(d, w, k);
        for c in 0..POSE_N {
            out[c] += dd[c];
        }
    }
    out
}

/// The feet back on the ground: every joint of JM moved up or down so its lower foot stands at BASE_FOOT (the clip's own lower foot
/// before the overlay). A bent knee drops the pelvis instead of lifting the feet.
pub fn plant(jm: &mut [Mat4; NJ], base_foot: f32) {
    let dy = base_foot - low_foot(jm);
    for m in jm.iter_mut() {
        m[13] += dy;
    }
}

/// The lower of the two feet (ankle joints) on JM.
pub fn low_foot(jm: &[Mat4; NJ]) -> f32 {
    jm[FOOT_R][13].min(jm[FOOT_L][13])
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::rig::{joint_index, pose_fk, Proportions};

    fn data() -> &'static duel_data::Data {
        static D: std::sync::OnceLock<duel_data::Data> = std::sync::OnceLock::new();
        D.get_or_init(duel_data::Data::embedded)
    }

    /// POSE's joints for Ichigo's body at the origin facing -Z (so +X is his right, +Z his back).
    fn fk(p: &Pose) -> [Mat4; NJ] {
        let d = data();
        let b = &d.bodies["ichigo"];
        let mut jm = [[0.0; 16]; NJ];
        pose_fk(p, &Proportions::of(&d.rig, b), 0.0, 0.0, 0.0, 0.0, b.scale, b.hunch, &mut jm);
        jm
    }

    /// BASE with D at weight 1, through the FK and the planting the draw does.
    fn posed(base: &Pose, d: &Dmg) -> [Mat4; NJ] {
        let foot = low_foot(&fk(base));
        let mut jm = fk(&dmg_pose(base, d, 1.0, &KN));
        plant(&mut jm, foot);
        jm
    }

    const KN: DmgKnobs = DmgKnobs { high: 0.85, low: 0.5, amp: [0.6, 1.0, 1.3], out: [0.12, 0.2, 0.3] };
    const HEIGHTS: [Height; 3] = [Height::High, Height::Mid, Height::Low];
    const TIERS: [Tier; 3] = [Tier::Light, Tier::Heavy, Tier::Big];

    fn row(height: Height, side: Side, tier: Tier) -> Dmg {
        Dmg { height, side, tier, hold: 0.1, t: 0.2, out: 0.2 }
    }

    fn at(jm: &[Mat4; NJ], j: usize) -> Vec3 {
        [jm[j][12], jm[j][13], jm[j][14]]
    }

    #[test]
    fn the_joint_numbers_are_the_rigs() {
        let rig = &data().rig;
        for (j, n) in [(PELVIS, "pelvis"), (SPINE, "spine"), (CHEST, "chest"), (NECK, "neck"), (HEAD, "head"), (UPPER_ARM_R, "upper-arm-r"), (LOWER_ARM_R, "lower-arm-r"), (HAND_R, "hand-r"), (UPPER_ARM_L, "upper-arm-l"), (LOWER_ARM_L, "lower-arm-l"), (HAND_L, "hand-l"), (THIGH_R, "thigh-r"), (SHIN_R, "shin-r"), (FOOT_R, "foot-r"), (THIGH_L, "thigh-l"), (SHIN_L, "shin-l"), (FOOT_L, "foot-l")] {
            assert_eq!(joint_index(rig, n), j, "{n}");
        }
        assert_eq!(rig.mirror_pairs.iter().map(|p| (p[0], p[1])).collect::<Vec<_>>(), PAIRS.to_vec());
        for (r, l) in PAIRS {
            let (jr, jl) = (&rig.joints[r], &rig.joints[l]);
            assert_eq!((jr.mirror, jl.mirror, jr.flex_sign), (1.0, -1.0, jl.flex_sign), "{} / {}: the swap alone mirrors them", jr.name, jl.name);
        }
        for j in [PELVIS, SPINE, CHEST, NECK, HEAD] {
            assert_eq!(rig.joints[j].mirror, 1.0);
        }
    }

    #[test]
    fn tiers_follow_hf1() {
        assert_eq!([tier("quick", false, 40), tier("cut", false, 40), tier("bind", false, 40)], [Tier::Light; 3]);
        assert_eq!([tier("heavy", false, 80), tier("fire", false, 80), tier("flash", false, 80)], [Tier::Heavy; 3]);
        assert_eq!([tier("breaker", false, 10), tier("quick", true, 10), tier("quick", false, 150)], [Tier::Big; 3]);
    }

    #[test]
    fn the_overlay_is_nothing_at_weight_zero() {
        let mut base = [0.0; POSE_N];
        base[3 * SPINE] = 0.2;
        for h in HEIGHTS {
            for t in TIERS {
                assert_eq!(dmg_pose(&base, &row(h, Side::Left, t), 0.0, &KN), base);
                assert_eq!(dmg_delta(&row(h, Side::Right, t), 0.0, &KN), [0.0; POSE_N]);
            }
        }
    }

    /// A hit on the left draws the mirror image of one on the right: every joint's place mirrored across the body's middle (x -> -x),
    /// its r / l pair swapped.
    #[test]
    fn a_hit_on_the_left_mirrors_one_on_the_right() {
        let base = [0.0; POSE_N];
        let pair = |j: usize| PAIRS.iter().find_map(|&(r, l)| if j == r { Some(l) } else if j == l { Some(r) } else { None }).unwrap_or(j);
        for h in HEIGHTS {
            for t in TIERS {
                let (r, l) = (posed(&base, &row(h, Side::Right, t)), posed(&base, &row(h, Side::Left, t)));
                for j in 0..NJ {
                    let (a, b) = (at(&r, j), at(&l, pair(j)));
                    assert!((a[0] + b[0]).abs() < 1e-4 && (a[1] - b[1]).abs() < 1e-4 && (a[2] - b[2]).abs() < 1e-4, "{h:?} {t:?} joint {j}: {a:?} vs {b:?}");
                }
                let mut p = dmg_delta(&row(h, Side::Right, t), 1.0, &KN);
                let once = p;
                mirror(&mut p);
                mirror(&mut p);
                assert_eq!(p, once, "mirroring twice is the identity");
            }
        }
    }

    /// Never symmetric: in every row the two hands end up in places that are not each other's mirror, and the row twists.
    #[test]
    fn every_rows_arms_differ() {
        let base = [0.0; POSE_N];
        for h in HEIGHTS {
            for t in TIERS {
                let jm = posed(&base, &row(h, Side::Right, t));
                let (r, l) = (at(&jm, HAND_R), at(&jm, HAND_L));
                let asym = (r[0] + l[0]).abs().max((r[1] - l[1]).abs()).max((r[2] - l[2]).abs());
                assert!(asym > 0.05, "{h:?} {t:?}: the hands {r:?} {l:?} mirror each other");
                let d = dmg_delta(&row(h, Side::Right, t), 1.0, &KN);
                assert!([SPINE, CHEST, HEAD].iter().any(|&j| d[3 * j + 1] != 0.0), "{h:?} {t:?}: no twist");
            }
        }
    }

    /// Each row moves the body the way §7 says, read by FK, on a hit on his right (+X): high throws the head back (+Z) and away (-X)
    /// and flings the right hand up; mid folds the head forward (-Z); low drops the pelvis on bent knees, his right knee more, the
    /// spine forward. The feet stay where the clip put them (the lower foot exactly, `plant`). Big leans further away than heavy.
    #[test]
    fn each_row_moves_the_way_the_spec_says() {
        let base = [0.0; POSE_N];
        let b = fk(&base);
        let dv = |jm: &[Mat4; NJ], j: usize| [0, 1, 2].map(|c| at(jm, j)[c] - at(&b, j)[c]);
        let hi = posed(&base, &row(Height::High, Side::Right, Tier::Heavy));
        let (head, hand) = (dv(&hi, HEAD), dv(&hi, HAND_R));
        assert!(head[2] > 0.04 && head[0] < -0.03 && hand[1] > 0.15, "high: head {head:?} hand-r {hand:?}");
        let (head, chest) = (dv(&posed(&base, &row(Height::Mid, Side::Right, Tier::Heavy)), HEAD), dv(&posed(&base, &row(Height::Mid, Side::Right, Tier::Heavy)), CHEST));
        assert!(head[2] < -0.1 && chest[2] < -0.03, "mid: head {head:?} chest {chest:?}");
        let lo = posed(&base, &row(Height::Low, Side::Right, Tier::Heavy));
        let (pelvis, head) = (dv(&lo, PELVIS), dv(&lo, HEAD));
        assert!(pelvis[1] < -0.05 && pelvis[1] > -0.25 && head[2] < -0.05, "low: pelvis {pelvis:?} head {head:?}");
        assert!(at(&lo, FOOT_R)[1] > at(&lo, FOOT_L)[1] + 0.01, "low: the struck leg bends more, its foot lifts");
        let big = posed(&base, &row(Height::Mid, Side::Right, Tier::Big));
        let heavy = posed(&base, &row(Height::Mid, Side::Right, Tier::Heavy));
        assert!(at(&big, HEAD)[0] < at(&heavy, HEAD)[0] - 0.05, "big leans away (-X) further: {:?} {:?}", at(&big, HEAD), at(&heavy, HEAD));
        for h in HEIGHTS {
            for t in TIERS {
                for s in [Side::Right, Side::Left] {
                    let jm = posed(&base, &row(h, s, t));
                    let lowest = at(&jm, FOOT_R)[1].min(at(&jm, FOOT_L)[1]);
                    assert!((lowest - low_foot(&b)).abs() < 1e-5, "{h:?} {s:?} {t:?}: the feet {lowest} vs {}", low_foot(&b));
                }
            }
        }
    }

    /// The same on the reaction clips' first keys (the pose the hit snaps to): the feet held, the pelvis never sunk more than the
    /// knees can take (0.25 m).
    #[test]
    fn the_feet_hold_on_the_reaction_clips() {
        let d = data();
        for c in ["sh-flinch", "sh-stagger", "sh-knockback", "sh-crumple", "sh-guard-break"] {
            let mut base = [0.0; POSE_N];
            crate::anim::sample(&d.clips[c], 0.0, d.rig.key_ease as u8, &mut base);
            let b = fk(&base);
            for h in HEIGHTS {
                for t in TIERS {
                    for s in [Side::Right, Side::Left] {
                        let jm = posed(&base, &row(h, s, t));
                        assert!((low_foot(&jm) - low_foot(&b)).abs() < 1e-5, "{c} {h:?} {s:?} {t:?}");
                        let drop = at(&b, PELVIS)[1] - at(&jm, PELVIS)[1];
                        assert!(drop < 0.25, "{c} {h:?} {s:?} {t:?}: the pelvis sinks {drop}");
                    }
                }
            }
        }
    }

    /// The bands by the striker's height over the victim's drawn height (his head joint), the side by the swing, the offset, else right.
    #[test]
    fn the_classifier_reads_height_and_side() {
        let vj = fk(&[0.0; POSE_N]); // (his head joint at y = vj[HEAD][13], his right +X, facing -Z)
        let hh = vj[HEAD][13];
        let p = |share: f32, x: f32| [x, share * hh, -0.5];
        let c = |now: Vec3, prev: Vec3, mid: bool| classify(now, prev, &vj, 0.0, mid, &KN);
        assert_eq!(c(p(0.9, 0.0), p(0.9, 0.0), false).0, Height::High);
        assert_eq!(c(p(0.85, 0.0), p(0.85, 0.0), false).0, Height::High);
        assert_eq!(c(p(0.84, 0.0), p(0.84, 0.0), false).0, Height::Mid);
        assert_eq!(c(p(0.5, 0.0), p(0.5, 0.0), false).0, Height::Mid);
        assert_eq!(c(p(0.49, 0.0), p(0.49, 0.0), false).0, Height::Low);
        assert_eq!(c(p(0.2, 0.0), p(0.2, 0.0), true).0, Height::Mid, "a hazard or an airborne victim: mid");
        assert_eq!(c(p(0.7, 0.1), p(0.7, 0.4), false).1, Side::Right, "a swing toward his left (-X) hits his right");
        assert_eq!(c(p(0.7, 0.1), p(0.7, -0.3), false).1, Side::Left, "toward his right hits his left");
        assert_eq!(c(p(0.7, -0.2), p(0.7, -0.2), false).1, Side::Left, "a thrust on his left");
        assert_eq!(c(p(0.7, 0.2), p(0.7, 0.21), false).1, Side::Right, "a thrust (1 cm sideways) on his right");
        assert_eq!(c(p(0.7, 0.0), p(0.7, 0.0), false).1, Side::Right, "neither: the right");
        assert!(hazard_p(1.5) && !hazard_p(1.2));
    }

    #[test]
    fn the_envelope_holds_through_the_hitstop_then_eases_out() {
        let mut d = Dmg::default();
        assert_eq!(dmg_step(&mut d, 1.0 / 60.0), 0.0, "none running");
        dmg_start(&mut d, Height::High, Side::Left, Tier::Heavy, 4.0 / 60.0, &KN);
        assert_eq!((d.out, d.t), (0.2, 0.2));
        let ws: Vec<f32> = (0..20).map(|_| dmg_step(&mut d, 1.0 / 60.0)).collect();
        assert_eq!(&ws[..4], &[1.0; 4], "the extreme from the first drawing through the hitstop: {ws:?}");
        assert!((ws[4] - 1.0).abs() < 1e-6 && ws[5] < 1.0 && ws[5] > 0.8, "{ws:?}");
        assert!(ws[4..].windows(2).all(|w| w[1] <= w[0]), "falls: {ws:?}");
        let drop1 = ws[4] - ws[5];
        let drop_last = ws[14] - ws[15];
        assert!(drop1 > drop_last, "an ease-out: fast first, settling: {ws:?}");
        assert_eq!(ws[16], 0.0, "0 after 0.2 s");
        let mut f = d;
        dmg_start(&mut f, Height::Low, Side::Right, Tier::Light, 0.1, &KN);
        assert_eq!(dmg_step(&mut f, 0.0), 1.0, "a new hit restarts it");
        assert_eq!(dmg_step(&mut f, 0.0), dmg_step(&mut f, 0.0), "a frozen drawing holds");
        assert_eq!(f.out, 0.12);
    }

    /// Facing -Z at yaw 0, so +X is the fighter's right: each channel's push on the points the rows aim (x right, y up, z back).
    #[test]
    #[ignore]
    fn print_channel_signs() {
        let base = fk(&[0.0; POSE_N]);
        let pts = [("head", HEAD), ("chest", CHEST), ("hand-r", HAND_R), ("hand-l", HAND_L), ("foot-r", FOOT_R), ("foot-l", FOOT_L)];
        for (jn, j) in [("pelvis", PELVIS), ("spine", SPINE), ("chest", CHEST), ("head", HEAD), ("upper-arm-r", UPPER_ARM_R), ("lower-arm-r", LOWER_ARM_R), ("upper-arm-l", UPPER_ARM_L), ("thigh-r", THIGH_R), ("shin-r", SHIN_R)] {
            for (cn, c) in [("flex", 0), ("twist", 1), ("side", 2)] {
                let mut p = [0.0; POSE_N];
                p[3 * j + c] = 0.5;
                let jm = fk(&p);
                let s: Vec<String> = pts.iter().map(|(n, k)| format!("{n} {:+.2} {:+.2} {:+.2}", jm[*k][12] - base[*k][12], jm[*k][13] - base[*k][13], jm[*k][14] - base[*k][14])).collect();
                println!("{jn:12} {cn:5} +0.5: {}", s.join(" | "));
            }
        }
        for h in HEIGHTS {
            for t in TIERS {
                let jm = posed(&[0.0; POSE_N], &row(h, Side::Right, t));
                let s: Vec<String> = pts.iter().map(|(n, k)| format!("{n} {:+.2} {:+.2} {:+.2}", jm[*k][12] - base[*k][12], jm[*k][13] - base[*k][13], jm[*k][14] - base[*k][14])).collect();
                println!("{h:?} {t:?} right: {}", s.join(" | "));
            }
        }
    }
}
