//! port: duel/lisp/hisagi-draw.lisp — Hisagi's in-match looks (docs/bevy/M4A_NOTES.md §7): HS-POSE (the J strings' short grip, the
//! sickles let out on their chains), HISAGI-DRAW and the 46 DEFUN-FASTs under it (the left sickle and its chain, the windmill, the
//! lightning, the pointer stances, 縛雷's binding chain, 放電's burst, 餘電's sparks, §29's gold; the Bankai's orb, its curtain on the
//! carousel, the lashes, the bundle, the neck ties, a bind's noose and held chain, the chain strikes), HS-TIP-FX, and the four
//! hisagi-cine.lisp helpers HISAGI-DRAW calls (HS-CINE-OF, %HS-CINE-LOOK!, HS-KARE-CODES, %HS-FR-FROM). Cosmetic: every point is
//! the sim's or the clip's; no RNG.
//!
//! The Lisp's look globals (`*hs-a*`, `*hs-lo*`, `*hs-grip-v*`, `*hs-orb-v*`, `*hs-car*` …) are one preallocated `HsLook` with the
//! Lisp's own layout: most are shared by both fighters (`*hs-grip-v*` [2], the last draw's seconds, is read by the next fighter's
//! pose), the per-side ones are side-indexed inside, as in the Lisp. The pure scratch vectors are locals.
// the Lisp's literals as written (CL single-floats: 0.7853982, 3.1415927, 4.4434609 ...), not the f32 consts
#![allow(clippy::approx_constant, clippy::excessive_precision)]
pub mod bankai;
pub mod chain;
pub mod probe;
pub mod shikai;

use crate::draw::fighter::Sides;
use crate::fx::Ctx;
use crate::kits::{DrawIn, Shake};
use crate::mesh::Ids;
use crate::rig::{joint_index, joint_point, Mat4, NJ};
use crate::scene::{Model, Scene};
use chain::Pen;
use duel_data::{Clip, Data};
use duel_sim::components::{Contact, Form, Phase, State};
use duel_sim::ecs::Entity;
use duel_sim::hisagi::state::{Hss, Sickle};
use duel_sim::math::{f_atan2, f_cos, f_hypot, f_max, f_min, f_sin};
use duel_sim::state::Match;

/// The rig's joints his looks read.
#[derive(Clone, Copy, Debug)]
pub struct HsJi {
    pub weapon_r: usize,
    pub weapon_l: usize,
    pub upper_arm_r: usize,
    pub upper_arm_l: usize,
    pub shoulder_l: usize,
    pub lower_arm_r: usize,
    pub lower_arm_l: usize,
    pub chest: usize,
    pub pelvis: usize,
    pub neck: usize,
    pub spine: usize,
    pub thigh_r: usize,
    pub thigh_l: usize,
}

/// hisagi-draw.lisp's tables and knobs (tuning.json, never retyped; the `*-V` tables as extracted, `*hs-curtain-v*` and
/// `*hs-bundle-rest-v*` flattened as the Lisp does), and his clips by address (a clip's name: CLIP-NAME).
pub struct Knobs<'d> {
    /// `*hs-letout-v*`: (clip, left, f0 f1 f2 f3 r h az bulge az-p h-p a0 a2 sweep-p h0 h2 hsweep-p).
    pub letout: Vec<(&'d str, bool, [f32; 16])>,
    pub grip: Vec<(&'d str, f32)>,
    /// `*hs-flights*`: (move, reach, throw).
    pub flights: Vec<(&'d str, f32, bool)>,
    pub kazas: Vec<&'d str>,
    /// `*hs-foe-paths*`: (clip, (f0 f1 a b spin)...).
    pub foe_paths: Vec<(&'d str, Vec<[i64; 5]>)>,
    pub pulls: Vec<&'d str>,
    pub bolts: Vec<(&'d str, f32)>,
    /// `*hs-kb-reels*`: (clip, reach, :line).
    pub kb_reels: Vec<(&'d str, f32, bool)>,
    pub kb_wraps: Vec<(&'d str, i64, i64)>,
    pub spins: Vec<(&'d str, [f32; 4])>,
    pub bundled: Vec<(&'d str, [f32; 2])>,
    pub lashes: Vec<(&'d str, Vec<Vec<f32>>)>,
    pub waves: Vec<(&'d str, Vec<[f32; 9]>)>,
    pub bk_chains: Vec<(&'d str, Vec<[f32; 12]>)>,
    pub kb_grips: Vec<(&'d str, Vec<f32>)>,
    pub lk_reach: Vec<(&'d str, f32)>,
    pub lo_trails: Vec<&'d str>,
    pub g_looks: Vec<(&'d str, i64)>,
    pub curtain: [f32; 24],
    pub bundle_rest: [f32; 3],
    pub crack_ds: [f32; 11],
    pub tsumuji_cut_y: [f32; 4],
    pub tsumuji_orbit: f32,
    pub car_w: f32,
    pub orb_scale: f32,
    pub orb_h: f32,
    pub orb_side: f32,
    pub orb_back: f32,
    pub flow_period: f32,
    pub flow_every: f32,
    pub r_tip: f32,
    pub r_j_reach: f32,
    pub r_k_reach: f32,
    pub r_link_reach: f32,
    pub hook_r: f32,
    pub anchor_up: f32,
    pub core_chain: f32,
    pub hoden_near: f32,
    pub hand_ahead: f32,
    pub hand_up: f32,
    pub charge_step: f32,
    pub charge_max: i64,
    pub return_frames: i64,
    /// `(f32 (mv-reach (find-move :hs-k1)))`: `*hs-ks*` [1]'s start.
    pub k1_reach: f32,
    pub ji: HsJi,
    /// His clips ("hs-…") by address: the clip names his tables are keyed by.
    clips: Vec<(usize, &'d str)>,
}

fn clip_addr(c: Option<&Clip>) -> usize {
    c.map_or(0, |c| c as *const Clip as usize)
}

impl<'d> Knobs<'d> {
    pub fn new(d: &'d Data) -> Knobs<'d> {
        use duel_data::tuning::Value;
        let t = |k: &str| d.tuning.get(k).unwrap_or_else(|| panic!("tuning {k}"));
        let f = |k: &str| duel_data::tuning::knob::<f32>(&d.tuning, k).unwrap();
        let i = |k: &str| duel_data::tuning::knob::<i64>(&d.tuning, k).unwrap();
        let rows = |k: &str| t(k).as_array().unwrap_or_else(|| panic!("tuning {k}")).iter().map(|r| r.as_array().unwrap().as_slice());
        let s = |v: &'d Value| v.as_str().unwrap();
        let x = |v: &Value| v.as_f64().unwrap() as f32;
        let fv = |v: &Value| -> Vec<f32> { v.as_array().unwrap().iter().map(x).collect() };
        let arr = |v: &Value| -> [f32; 16] { fv(v).try_into().unwrap() };
        let names = |k: &str| t(k).as_array().unwrap().iter().map(s).collect::<Vec<_>>();
        let flat = |k: &str| t(k).as_array().unwrap().iter().flat_map(|r| r.as_array().map_or_else(|| vec![x(r)], |a| a.iter().map(x).collect())).collect::<Vec<f32>>();
        let j = |n: &str| joint_index(&d.rig, n);
        let mut clips: Vec<(usize, &'d str)> = d.clips.iter().filter(|(n, _)| n.starts_with("hs-")).map(|(n, c)| (clip_addr(Some(c)), n.as_str())).collect();
        clips.sort_unstable();
        Knobs {
            letout: rows("*HS-LETOUT-V*").map(|r| (s(&r[0]), s(&r[1]) == "l", arr(&r[2]))).collect(),
            grip: rows("*HS-GRIP*").map(|r| (s(&r[0]), x(&r[1]))).collect(),
            flights: rows("*HS-FLIGHTS*").map(|r| (s(&r[0]), x(&r[1]), r[2].as_bool() == Some(true))).collect(),
            kazas: names("*HS-KAZAS*"),
            foe_paths: rows("*HS-FOE-PATHS*")
                .map(|r| (s(&r[0]), r[1..].iter().map(|g| <[i64; 5]>::try_from(g.as_array().unwrap().iter().map(|v| v.as_i64().unwrap()).collect::<Vec<_>>()).unwrap()).collect()))
                .collect(),
            pulls: names("*HS-PULLS*"),
            bolts: rows("*HS-BOLTS*").map(|r| (s(&r[0]), x(&r[1]))).collect(),
            kb_reels: rows("*HS-KB-REELS*").map(|r| (s(&r[0]), x(&r[1]), r.get(2).is_some_and(|v| !v.is_null()))).collect(),
            kb_wraps: rows("*HS-KB-WRAPS*").map(|r| (s(&r[0]), r[1].as_i64().unwrap(), r[2].as_i64().unwrap())).collect(),
            spins: rows("*HS-SPINS-V*").map(|r| (s(&r[0]), fv(&r[1]).try_into().unwrap())).collect(),
            bundled: rows("*HS-BUNDLED-V*").map(|r| (s(&r[0]), fv(&r[1]).try_into().unwrap())).collect(),
            lashes: rows("*HS-LASHES-V*").map(|r| (s(&r[0]), r[1..].iter().map(fv).collect())).collect(),
            waves: rows("*HS-WAVES-V*").map(|r| (s(&r[0]), r[1..].iter().map(|v| fv(v).try_into().unwrap()).collect())).collect(),
            bk_chains: rows("*HS-BK-CHAINS-V*").map(|r| (s(&r[0]), r[1..].iter().map(|v| fv(v).try_into().unwrap()).collect())).collect(),
            kb_grips: rows("*HS-KB-GRIPS-V*").map(|r| (s(&r[0]), fv(&r[1]))).collect(),
            lk_reach: rows("*HS-LK-REACH*").map(|r| (s(&r[0]), x(&r[1]))).collect(),
            lo_trails: names("*HS-LO-TRAILS*"),
            g_looks: rows("*HS-G-LOOKS*").map(|r| (s(&r[0]), r[1].as_i64().unwrap())).collect(),
            curtain: flat("*HS-CURTAIN*").try_into().unwrap(),
            bundle_rest: flat("*HS-BUNDLE-REST*").try_into().unwrap(),
            crack_ds: flat("*HS-CRACK-DS*").try_into().unwrap(),
            tsumuji_cut_y: flat("*HS-TSUMUJI-CUT-Y*").try_into().unwrap(),
            tsumuji_orbit: f("*HS-TSUMUJI-ORBIT*"),
            car_w: f("*HS-CAR-W*"),
            orb_scale: f("*HS-ORB-SCALE*"),
            orb_h: f("*HS-ORB-H*"),
            orb_side: f("*HS-ORB-SIDE*"),
            orb_back: f("*HS-ORB-BACK*"),
            flow_period: f("*HS-FLOW-PERIOD*"),
            flow_every: f("*HS-FLOW-EVERY*"),
            r_tip: f("*HS-R-TIP*"),
            r_j_reach: f("*HS-R-J-REACH*"),
            r_k_reach: f("*HS-R-K-REACH*"),
            r_link_reach: f("*HS-R-LINK-REACH*"),
            hook_r: f("*HS-HOOK-R*"),
            anchor_up: f("*HS-ANCHOR-UP*"),
            core_chain: f("*HS-CORE-CHAIN*"),
            hoden_near: f("*HS-HODEN-NEAR*"),
            hand_ahead: f("*HS-HAND-AHEAD*"),
            hand_up: f("*HS-HAND-UP*"),
            charge_step: f("*HS-CHARGE-STEP*"),
            charge_max: i("*HS-CHARGE-MAX*"),
            return_frames: i("*HS-RETURN-FRAMES*"),
            k1_reach: duel_sim::kit::find_move(d, "hs-k1").expect("hs-k1").reach,
            ji: HsJi {
                weapon_r: j("weapon-r"),
                weapon_l: j("weapon-l"),
                upper_arm_r: j("upper-arm-r"),
                upper_arm_l: j("upper-arm-l"),
                shoulder_l: j("shoulder-l"),
                lower_arm_r: j("lower-arm-r"),
                lower_arm_l: j("lower-arm-l"),
                chest: j("chest"),
                pelvis: j("pelvis"),
                neck: j("neck"),
                spine: j("spine"),
                thigh_r: j("thigh-r"),
                thigh_l: j("thigh-l"),
            },
            clips,
        }
    }

    /// CLIP-NAME of one of his clips (any other: none of his tables names it).
    fn clip_name(&self, c: Option<&Clip>) -> Option<&'d str> {
        let a = clip_addr(c);
        self.clips.binary_search_by_key(&a, |r| r.0).ok().map(|i| self.clips[i].1)
    }

    /// HS-LETOUT-OF — the let-out entry of clip NAME's side (LEFT: :l).
    fn letout_of(&self, name: Option<&str>, left: bool) -> Option<&[f32; 16]> {
        let n = name?;
        self.letout.iter().find(|r| r.0 == n && r.1 == left).map(|r| &r.2)
    }
}

/// ASSOC on a table keyed by name.
fn assoc<'a, T>(t: &'a [(&str, T)], k: Option<&str>) -> Option<&'a T> {
    let k = k?;
    t.iter().find(|r| r.0 == k).map(|r| &r.1)
}

/// hisagi-draw.lisp's look globals that outlive a call (the Lisp's layout; see the module note).
#[derive(Clone, Debug)]
pub struct HsLook {
    /// `*hs-a*`: [0] his facing, [1] the flight's reach, [2] the bolt's length, [3] the Shikai's looks.
    pub a: [f32; 4],
    /// `*hs-ml*`: the let-out left sickle's world matrix.
    pub ml: Mat4,
    /// `*hs-lo*`: the let-outs (right [0-7], left [8-15]).
    pub lo: [f32; 16],
    /// `*hs-pt*`: the point the draw placed (his opponent's chest, the windmill's grip).
    pub pt: [f32; 3],
    /// `*hs-foe-d*` [0] (debug 83902).
    pub foe_d: f32,
    /// `*hs-grip-v*`: each side's grip slide, [2] the last draw's effect seconds.
    pub grip_v: [f32; 3],
    /// `*hs-ks*`: [0] the charge's x, [1] K1's line, [2] `*hs-charge-step*`.
    pub ks: [f32; 3],
    /// `*hs-lk*`: a route link's / bind reel's stretch.
    pub lk: [f32; 5],
    /// `*hs-fr*` [0], `*hs-yaw*` [0].
    pub fr: f32,
    pub yaw: f32,
    /// `*hs-chain-black*`, `*hs-chain-ink*` (1 / 0; his cinematics' looks read them too: Task 8).
    pub chain_black: bool,
    pub chain_ink: bool,
    /// `*hs-g*`: [0] the opponent's distance, [1] how far ahead of him.
    pub g: [f32; 4],
    /// `*hs-orb-v*`, `*hs-cl*`, `*hs-tipv*`, `*hs-car*`, `*hs-car-clip*` (a clip's address, 0 for NIL), `*hs-cz*`, `*hs-wv*`, `*hs-tg*` [0].
    pub orb_v: [f32; 8],
    /// `*hs-oc*`: the centre of the orb drawn last (either side's; his cinematics' gather and rain read it: Task 8).
    pub oc: [f32; 3],
    pub cl: [f32; 5],
    pub tipv: [f32; 2],
    pub car: [f32; 10],
    pub car_clip: [usize; 2],
    pub cz: [f32; 9 * 14],
    /// PAINT FLAKES off his chains (`draw::flakes::Flakes::chain`): the setting this frame, his pool, his cinematics' chain calls this
    /// frame (their slots, from 16).
    pub flakes_on: bool,
    pub chains: crate::draw::flakes::ChainFlakes,
    /// The hanging chains lashing this frame (bit j; `bankai::curtain_draw`): only they shed, not the ones just hanging after him.
    pub lashing: u16,
    pub ccall: usize,
    pub wv: [f32; 9 * 4],
    pub tg: f32,
}

impl HsLook {
    pub fn new(kn: &Knobs) -> HsLook {
        HsLook {
            a: [0.0; 4],
            ml: [0.0; 16],
            lo: [0.0; 16],
            pt: [0.0; 3],
            foe_d: 0.0,
            grip_v: [0.0; 3],
            ks: [1.0, kn.k1_reach, kn.charge_step],
            lk: [0.0; 5],
            fr: 0.0,
            yaw: 0.0,
            chain_black: false,
            chain_ink: false,
            g: [0.0; 4],
            orb_v: [0.0; 8],
            oc: [0.0; 3],
            cl: [0.0; 5],
            tipv: [0.0; 2],
            car: [0.0; 10],
            car_clip: [0; 2],
            cz: [0.0; 9 * 14],
            flakes_on: false,
            chains: crate::draw::flakes::ChainFlakes::default(),
            lashing: 0,
            ccall: 0,
            wv: [0.0; 9 * 4],
            tg: 0.0,
        }
    }

    fn pen(&self) -> Pen {
        Pen { black: self.chain_black, ink: self.chain_ink }
    }

    /// port: %HS-KS! — `*hs-ks*` [0] := the reach x of a charge of N frames.
    fn ks_set(&mut self, kn: &Knobs, n: i64) {
        self.ks[0] = 1.0 + self.ks[2] * n.min(kn.charge_max) as f32;
    }

    /// port: %HS-FA-KS! — FA [1] grown by the charge.
    fn fa_ks(&mut self) {
        self.a[1] += self.ks[1] * (self.ks[0] - 1.0);
    }

    /// port: %HS-LK-R — R stretched for a route link (`*hs-lk*`), else as is.
    pub(crate) fn lk_r(&self, r: f32) -> f32 {
        if self.lk[2] < 0.5 {
            r
        } else {
            let rr = self.lk[1];
            let u = f_min(1.0, r / rr);
            r * (1.0 + (self.lk[0] / rr - 1.0) * u * u)
        }
    }

    /// port: HS-LK! — `*hs-lk*` for E this frame: on in the ranged mode's route links (P his drawn feet, Q his opponent's).
    fn lk_set(&mut self, kn: &Knobs, m: &Match, e: Entity, p: [f32; 3], q: Option<[f32; 3]>) {
        let f = m.fighter.get(e).expect("a fighter");
        let row = (f.state == State::Move && f.phase == Some(Phase::Main) && f.form == Form::Bankai)
            .then_some(())
            .and(q)
            .and_then(|q| assoc(&kn.lk_reach, f.mv.map(|id| duel_sim::fighter::mv(m, id).name.as_str())).map(|&rr| (rr, q)));
        match row {
            Some((rr, q)) => {
                self.lk[0] = f_min(kn.r_link_reach, f_hypot(q[0] - p[0], q[2] - p[2]));
                self.lk[1] = rr;
                self.lk[2] = 1.0;
                self.lk[3] = 0.0;
            }
            None => (self.lk[2], self.lk[3]) = (0.0, 0.0),
        }
    }

    /// port: HS-KB-LK! — after HS-LK!, a bind reel's clip CLIP turns `*hs-lk*` on (%HS-KB-LK-SET!).
    fn kb_lk(&mut self, kn: &Knobs, m: &Match, e: Entity, clip: Option<&str>, p: [f32; 3], q: Option<[f32; 3]>) {
        let (Some(row), Some(q)) = (kn.kb_reels.iter().find(|r| Some(r.0) == clip), q) else { return };
        let contact = m.fighter.get(e).is_some_and(|f| f.contact.is_some());
        let bear = !row.2 || contact;
        let (dx, dz) = (q[0] - p[0], q[2] - p[2]);
        self.lk[0] = f_min(row.1, f_hypot(dx, dz));
        self.lk[1] = row.1;
        self.lk[2] = 1.0;
        self.lk[3] = if bear { 1.0 } else { 0.0 };
        self.lk[4] = if f_hypot(dx, dz) > 0.05 { f_atan2(-dx, -dz) } else { 0.0 };
    }
}

/// The opponent's drawn feet (OPP-OF's, when he has one).
fn opp_pos(m: &Match, sides: &Sides, e: Entity) -> Option<[f32; 3]> {
    let o = duel_sim::fighter::opp_of(m, e);
    (o != Entity::NIL).then(|| sides.at(m, o).0)
}

/// What DRAW-WEAPON reads besides its key and matrix: the mesh ids, the body's tint (the mirror's P2), `*toon-body*`'s feet lane.
#[derive(Clone, Copy)]
pub struct Wpn<'a> {
    pub ids: &'a Ids,
    pub tint: Option<[f32; 3]>,
    pub toon_y: f32,
    /// body.lisp `*weapon-m*`.
    pub weapon_m: &'a Mat4,
}

impl Wpn<'_> {
    /// port: body.lisp DRAW-WEAPON KEY M :tint (alpha 1, no flash, rim or emissive).
    pub fn draw(&self, c: &mut Ctx, key: &str, m: &Mat4) {
        if let Some(p) = self.ids.weapons.get(key) {
            crate::draw::fighter::draw_weapon(c.out, p, m, 1.0, 0.0, 0.0, None, self.tint, self.toon_y);
        }
    }
}

// ---------------------------------------------------------------- the let-out (%HS-LETOUT!) and the pose hook

/// port: %HS-LETOUT! — a let-out sickle's weapon matrix (KV its entry at clip frame FR; WJ its weapon joint as the clip posed it, UPPER
/// the shoulder, POS his feet, YAW his facing), and OUT[O..O+7] := u, the fist, the butt, the point's distance from his feet.
#[allow(clippy::too_many_arguments)]
fn letout(s: &HsLook, jm: &[Mat4; NJ], wj: usize, upper: usize, pos: [f32; 3], yaw: f32, kv: &[f32; 16], f: f32, out: &mut [f32; 16], o: usize) -> Mat4 {
    let (f0, f1, f2, f3) = (kv[0], kv[1], kv[2], kv[3]);
    let x = if f < f0 || f >= f3 {
        0.0
    } else if f < f1 {
        (f - f0) / f_max(1.0, f1 - f0)
    } else if f < f2 {
        1.0
    } else {
        1.0 - (f - f2) / f_max(1.0, f3 - f2)
    };
    let u = x * x * (3.0 - 2.0 * x);
    let (w, sh) = (&jm[wj], &jm[upper]);
    let (fx, fy, fz) = (w[12], w[13], w[14]);
    let (dhx, dhy, dhz) = (-w[8], -w[9], -w[10]);
    let (px, pz) = (pos[0], pos[2]);
    let (dx, dz) = (fx - px, fz - pz);
    let rf = f_hypot(dx, dz);
    let az = if kv[12] < 0.5 {
        kv[6]
    } else if f < f1 {
        kv[10] + x * (kv[6] - kv[10])
    } else if f < f2 {
        kv[6] + ((f - f1) / f_max(1.0, f2 - f1)) * (kv[11] - kv[6])
    } else {
        kv[11]
    };
    let a = (if s.lk[3] > 0.5 { s.lk[4] } else { yaw }) + 0.017453292 * az;
    let bx = if kv[8] > 0.5 {
        -f_sin(a)
    } else if rf > 0.05 {
        dx / rf
    } else {
        -f_sin(yaw)
    };
    let bz = if kv[8] > 0.5 {
        -f_cos(a)
    } else if rf > 0.05 {
        dz / rf
    } else {
        -f_cos(yaw)
    };
    let r = s.lk_r(kv[4] * s.ks[0]);
    let shd = f_hypot(fx - sh[12], fz - sh[14]);
    let slope = crate::fx::shapes::f_clamp((fy - sh[13]) / f_max(0.05, shd), -0.8, 0.8);
    let ty = if kv[9] < 0.5 {
        fy + slope * (r - rf)
    } else if kv[15] < 0.5 {
        kv[5]
    } else if f < f1 {
        kv[13] + x * (kv[5] - kv[13])
    } else if f < f2 {
        kv[5] + ((f - f1) / f_max(1.0, f2 - f1)) * (kv[14] - kv[5])
    } else {
        kv[14]
    };
    let lift = kv[7] * f_sin(3.1415927 * u) * if f >= f2 { 0.33 } else { 1.0 };
    let k = 0.75 * (1.0 - u);
    let qx = fx + u * ((px + r * bx) - fx) + k * dhx;
    let qy = fy + u * (ty - fy) + lift + k * dhy;
    let qz = fz + u * ((pz + r * bz) - fz) + k * dhz;
    let (ex, ey, ez) = (qx - fx, qy - fy, qz - fz);
    let el = crate::fx::f_hypot3(ex, ey, ez);
    let (yx, yy, yz) = if el > 0.05 { (ex / el, ey / el, ez / el) } else { (dhx, dhy, dhz) };
    let zl = f_hypot(yz, yx);
    let hx = if zl > 0.05 { -yz / zl } else { f_cos(yaw) };
    let hz = if zl > 0.05 { yx / zl } else { -f_sin(yaw) };
    let (z0x, z0y, z0z) = (0.82 * hx, 0.57f32, 0.82 * hz);
    let dot = z0x * yx + z0y * yy + z0z * yz;
    let (z1x, z1y, z1z) = (z0x - dot * yx, z0y - dot * yy, z0z - dot * yz);
    let zn = f_max(0.001, crate::fx::f_hypot3(z1x, z1y, z1z));
    let (zx, zy, zz) = (z1x / zn, z1y / zn, z1z / zn);
    let (xx, xy, xz) = (yy * zz - yz * zy, yz * zx - yx * zz, yx * zy - yy * zx);
    let (ox, oy, oz) = (qx - 0.75 * yx, qy - 0.75 * yy, qz - 0.75 * yz);
    out[o] = u;
    (out[o + 1], out[o + 2], out[o + 3]) = (fx, fy, fz);
    (out[o + 4], out[o + 5], out[o + 6]) = (ox - 0.22 * yx, oy - 0.22 * yy, oz - 0.22 * yz);
    out[o + 7] = f_hypot(qx - px, qz - pz);
    [xx, xy, xz, 0.0, yx, yy, yz, 0.0, zx, zy, zz, 0.0, ox, oy, oz, 1.0]
}

/// port: HS-POSE (KIT-HOOK :pose, right after the FK; AT the FK origin `*pose-at*`) — the J strings' short grip (`*hs-grip*`: the right
/// rod slid back through his fist, eased at 4 m/s) and the right sickle let out on its chain (`*hs-letout*`: :weapon-r moved where it
/// flies).
pub fn hs_pose(m: &Match, e: Entity, sides: &Sides, md: &mut Model, s: &mut HsLook, kn: &Knobs, at: [f32; 4]) {
    let name = kn.clip_name(md.anim.clip);
    let side = if e == m.p1 { 0 } else { 1 };
    let target = assoc(&kn.grip, name).copied().unwrap_or(0.0);
    let cur = s.grip_v[side];
    let step = 4.0 * s.grip_v[2];
    let wr = kn.ji.weapon_r;
    let kv = kn.letout_of(name, false);
    s.ks_set(kn, m.hss.get(e).map_or(0, |h| h.charge));
    let (p, q) = (sides.at(m, e).0, opp_pos(m, sides, e));
    s.lk_set(kn, m, e, p, q);
    s.kb_lk(kn, m, e, name, p, q);
    let cur = if step <= 0.0 {
        target
    } else if cur < target {
        f_min(target, cur + step)
    } else {
        f_max(target, cur - step)
    };
    s.grip_v[side] = cur;
    s.lo[0] = 0.0;
    let jm = &mut md.joints;
    if cur > 0.0 {
        for i in 0..3 {
            jm[wr][12 + i] += cur * jm[wr][8 + i];
        }
    }
    if let Some(kv) = kv {
        s.fr = 60.0 * md.anim.time;
        s.yaw = at[3];
        let mut lo = s.lo;
        let w = letout(s, jm, wr, kn.ji.upper_arm_r, [at[0], at[1], at[2]], s.yaw, kv, s.fr, &mut lo, 0);
        s.lo = lo;
        if s.lo[0] > 0.0 {
            for i in 0..3 {
                jm[wr][i] = -w[i];
                jm[wr][4 + i] = -w[8 + i];
                jm[wr][8 + i] = -w[4 + i];
                jm[wr][12 + i] = w[12 + i];
            }
        }
    }
}

// ---------------------------------------------------------------- hisagi-cine.lisp's helpers HISAGI-DRAW reads

/// port: hisagi-cine.lisp HS-CINE-OF — the B5 cinematic E is the actor of now: 1 the awakening, 2 刈れ, 3 KOSA, 4 KOSHU, 5 首掛, 6 綴雷電,
/// 7 鎖雨, else 0 (by the script's name, so a script Task 4 / 8 registers later maps as the Lisp's).
pub fn hs_cine_of(m: &Match, e: Entity) -> i32 {
    let Some(c) = m.cine.as_ref().filter(|c| c.a == e) else { return 0 };
    let duel_sim::cine::CineName::Hisagi(h) = c.name else { return 0 };
    match h.lisp() {
        "HS-AWAKEN-CINE" => 1,
        "HS-KARE-CINE" => 2,
        "HS-KOSA-CINE" => 3,
        "HS-KOSHU-CINE" => 4,
        "HS-KUBIKAKE-CINE" => 5,
        "HS-RAIDEN-CINE" => 6,
        "HS-KUSARI-AME-CINE" => 7,
        _ => 0,
    }
}

/// port: hisagi-cine.lisp %HS-CINE-LOOK! — `*hs-cl*` at cine frame CF of cinematic CODE (0: the match's 1 1 1 0 0); the flags: 1 the
/// Shikai's look, 2 no orb, 4 the noose drawn whatever the bind.
pub fn cine_look(cl: &mut [f32; 5], code: i32, cf: i64) -> i32 {
    let f = cf as f32;
    let ramp = |a: f32, b: f32| crate::fx::shapes::f_clamp((f - a) / (b - a), 0.0, 1.0);
    *cl = [1.0, 1.0, 1.0, 0.0, if code == 0 { 0.0 } else { 1.0 }];
    match code {
        1 => {
            if cf < 70 {
                3
            } else if cf < 100 {
                2
            } else {
                let g = ramp(100.0, 116.0);
                cl[0] = g * g * (3.0 - 2.0 * g);
                cl[1] = ramp(114.0, 126.0);
                cl[2] = ramp(118.0, 130.0);
                0
            }
        }
        3 => {
            cl[1] = if cf < 30 {
                1.0
            } else if cf < 120 {
                0.0
            } else {
                ramp(122.0, 136.0)
            };
            0
        }
        4 => {
            cl[3] = -3.4 * ramp(70.0, 86.0);
            4
        }
        7 => {
            cl[1] = if cf < 136 { 0.0 } else { 1.0 };
            0
        }
        _ => 0,
    }
}

/// port: hisagi-cine.lisp HS-KARE-CODES — the left sickle in 刈れ at cine frame CF: (a b n d lo); FA[1] := the flight's reach.
pub fn kare_codes(cf: i64, fa: &mut [f32; 4], kubi: bool) -> (i32, i32, i64, i64, i32) {
    if cf < 30 {
        (0, 0, 0, 1, 0)
    } else if cf < 40 {
        fa[1] = 6.0;
        (0, 1, cf - 30, 10, 68)
    } else if cf < 58 {
        fa[1] = 6.0 + (cf - 40) as f32 / 18.0;
        (1, 1, 0, 1, 68)
    } else if cf < 68 {
        fa[1] = 7.0;
        (1, 0, cf - 58, 10, 68)
    } else {
        (0, 0, 0, 1, if kubi { 8 } else { 0 })
    }
}

// ---------------------------------------------------------------- HISAGI-DRAW

/// port: %HS-GEO! — his facing (YAW) into FA[0] and `*hs-yaw*`, FA[3] := SHIKAI, RDT kept for the next pose, the clip frame, the
/// opponent's distance and lead, his chest into `*hs-pt*`; the flags 1 2 4 8 16 32.
#[allow(clippy::too_many_arguments)]
fn geo(s: &mut HsLook, kn: &Knobs, time: f32, p: [f32; 3], q: [f32; 3], yaw: f32, shikai: bool, rdt: f32) -> i32 {
    let (dx, dz) = (q[0] - p[0], q[2] - p[2]);
    s.a[0] = yaw;
    s.a[3] = if shikai { 1.0 } else { 0.0 };
    s.grip_v[2] = rdt; // port: %HS-GEO!'s `(if (typep rdt 'single-float) rdt 0.0167f0)` fallback is dead: every caller passes a single
    s.fr = 60.0 * time;
    s.yaw = yaw;
    s.g[0] = f_hypot(dx, dz);
    s.g[1] = dx * -f_sin(yaw) - dz * f_cos(yaw);
    s.pt = [q[0], q[1] + 1.1, q[2]];
    (s.lo[0] > 0.0) as i32
        | if 0.5 < s.g[1] && s.g[1] < 5.5 { 2 } else { 0 }
        | if s.g[0] < 1.8 { 4 } else { 0 }
        | if s.fr < 24.0 { 8 } else { 0 }
        | if s.g[0] < 2.1 { 16 } else { 0 }
        | if s.g[0] <= kn.core_chain { 32 } else { 0 }
}

/// port: HS-FLIGHT-CODES — the left sickle's draw codes for move NAME at move frame SF (S, A its frames).
fn flight_codes(kn: &Knobs, st: &Hss, name: &str, sf: i64, s: i64, a: i64) -> (i32, i32, i64, i64) {
    let throw = kn.flights.iter().find(|r| r.0 == name).is_some_and(|r| r.2);
    let end = s + a;
    if sf < s - 4 {
        (0, 0, 0, 1)
    } else if sf < s {
        (0, 1, sf - (s - 4), 4)
    } else if throw && st.anchored {
        (2, 2, 0, 1)
    } else if sf < end {
        (1, 1, 0, 1)
    } else if throw {
        (2, 2, 0, 1)
    } else if sf - end < 6 {
        (1, 0, sf - end, 6)
    } else {
        (0, 0, 0, 1)
    }
}

/// port: %HS-KAZA-POINT — the Shikai windmill's sickle grip at move frame SF into OUT; FA[0] := its bearing.
fn kaza_point(ks0: f32, pos: [f32; 3], fa: &mut [f32; 4], sf: i64) -> [f32; 3] {
    let f = sf as f32;
    let k = crate::fx::shapes::f_clamp((f - 9.0) / 7.0, 0.0, 1.0);
    let e = k * k * (3.0 - 2.0 * k);
    let r = ks0 * if f < 6.0 { 0.8 + 1.2 * (f / 6.0) } else { 2.0 - 0.4 * e };
    let h = 0.95 + 1.35 * e;
    let a = fa[0] + 1.5707964 + 0.5235988 * f;
    let g = r - 0.75;
    fa[0] = a;
    [pos[0] + g * -f_sin(a), h, pos[2] + g * -f_cos(a)]
}

/// The pointer stances' and 刈's clips (HISAGI-DRAW's 8192 case).
const KARI_CLIPS: [&str; 9] = ["hs-st-kari", "hs-kr-tan", "hs-kr-ren", "hs-kr-sen", "hs-kr-ko", "hs-kr-age", "hs-cine-kr-spin", "hs-cine-kr-pass", "hs-cine-kr-chiburi"];

/// port: HISAGI-DRAW (KIT-HOOK :draw, every form) — the left sickle (in his fist, flying, out at the anchor, returning, let out), the
/// chain, the windmill, the lightning, the stances' chains, 縛雷 / 放電 / 餘電 / §29; the Bankai's orb, curtain, bundle, noose and chain
/// strikes (%HS-ORB-DRAW). Nothing while the sealed sword is in hand.
#[allow(clippy::too_many_arguments)]
pub fn hisagi_draw(c: &mut Ctx, _shake: Shake, m: &Match, e: Entity, sides: &Sides, di: &mut DrawIn, data: &Data, rdt: f32) {
    let kn = &di.kn.kits.hs;
    let s = &mut di.ks.hs;
    // PAINT FLAKES off his chains (draw::flakes; the user, 2026-12-20: 「檜佐木卍解降下的鎖鏈你忘記加顏料塊了」): this frame's setting
    // for every chain look (here and his cinematics'), and his pool drawn
    s.flakes_on = crate::draw::flakes_on(data, m);
    s.ccall = 0;
    if s.flakes_on {
        s.chains.flakes.stop(m.time.hitstop);
        s.chains.light = crate::draw::flakes::trail_of(m, e) == crate::draw::flakes::Trail::Light;
        s.chains
            .flakes
            .draw_pool(c.out, di.ids.flake, di.toon_y, rdt);
    }
    let md = &mut *di.md;
    let Some(f) = m.fighter.get(e) else { return };
    let st = duel_sim::hisagi::state::hs_ref(m, e);
    let mvo = (f.state == State::Move && f.phase == Some(Phase::Main)).then_some(f.mv).flatten().map(|id| duel_sim::fighter::mv(m, id));
    let name = mvo.map(duel_sim::hisagi::state::look_name);
    let sf = f.sf;
    let o = duel_sim::fighter::opp_of(m, e);
    let ck = hs_cine_of(m, e);
    let cf = if ck > 0 { m.cine.as_ref().map_or(0, |c| c.cf) } else { 0 };
    let cfl = cine_look(&mut s.cl, ck, cf);
    let shikai = f.form == Form::Base || cfl & 1 != 0;
    let cn = kn.clip_name(md.anim.clip);
    if !(md.alpha > 0.5 && o != Entity::NIL && m.ents.alive(o) && md.weapon == "kazeshini") {
        return;
    }
    let Some(ojm) = di.ojm else { return };
    let (p, yaw) = sides.at(m, e);
    let q = sides.at(m, o).0;
    let jm = md.joints;
    let side = if e == m.p1 { 0 } else { 1 };
    let w = Wpn { ids: di.ids, tint: md.tint_rgb(di.kn.mirror_tint), toon_y: di.toon_y, weapon_m: &di.kn.weapon_m };
    let contact_hit = f.contact == Some(Contact::Hit);
    s.ks_set(kn, st.charge);
    s.lk_set(kn, m, e, p, Some(q));
    s.kb_lk(kn, m, e, cn, p, Some(q));
    let geo = geo(s, kn, md.anim.time, p, q, yaw, shikai, rdt);
    let mut lo: i32 = if geo & 1 != 0 { 1 } else { 0 };
    match kn.letout_of(cn, true) {
        Some(kv) => {
            let mut l = s.lo;
            s.ml = letout(s, &jm, kn.ji.weapon_l, kn.ji.upper_arm_l, p, s.yaw, kv, s.fr, &mut l, 8);
            s.lo = l;
            if s.lo[8] > 0.0 {
                lo |= 2;
            }
        }
        None => s.lo[8] = 0.0,
    }
    let mut bolt = false;
    let mut volt = 0;
    {
        let bl = mvo.and(assoc(&kn.bolts, cn));
        s.a[2] = bl.copied().unwrap_or(6.5);
        if let (Some(_), Some(mv)) = (bl, mvo) {
            bolt = ((mv.s - 3) as i64) < sf && sf < (mv.s + mv.a + 5) as i64;
        }
    }
    let is = |n: &str| name == Some(n);
    let (a, b, n, d) = if ck == 1 {
        (0, 0, 0, 1)
    } else if ck == 2 {
        let kubi = cn == Some("hs-s-kubikake") && geo & 8 != 0 && geo & 4 != 0 && cf < 98;
        let (a, b, n, d, l) = kare_codes(cf, &mut s.a, kubi);
        lo |= l;
        (a, b, n, d)
    } else if shikai && f.state == State::Move && f.phase == Some(Phase::Follow) {
        lo |= 4;
        (5, 5, 0, 1)
    } else if shikai && f.follow && is("hs-kikon") {
        (0, 0, 0, 1)
    } else if let (true, Some(mv)) = (shikai && name.is_some_and(|n| kn.kazas.contains(&n)), mvo) {
        let top = (mv.s + mv.a) as i64;
        s.pt = kaza_point(s.ks[0], p, &mut s.a, sf.min(top));
        lo |= 4;
        if sf < top { (5, 5, 0, 1) } else { (5, 0, sf - top, mv.r as i64) }
    } else if let Some(mv) = mvo.filter(|mv| {
        shikai && ck == 0 && matches!(mv.name.as_str(), "hs-n3a" | "hs-n3b" | "hs-sa-hoden") && (mv.name != "hs-n3a" || (mv.s - 4) as i64 <= sf)
    }) {
        let on = geo & 32 != 0;
        let ms = mv.s as i64;
        s.a[1] = 4.85;
        lo |= 4;
        match mv.name.as_str() {
            "hs-n3a" => {
                if sf < ms {
                    lo |= 64;
                    (0, if on { 5 } else { 1 }, sf - (ms - 4), 4)
                } else if on {
                    lo |= 32 | 32768;
                    (5, 5, 0, 1)
                } else {
                    (1, 1, 0, 1)
                }
            }
            _ if !on => {
                lo |= 16384;
                (1, 1, 0, 1)
            }
            "hs-n3b" => {
                if sf < 42 {
                    lo |= 32 | 32768 | 16384;
                    volt = 1;
                    (5, 5, 0, 1)
                } else {
                    (5, 0, sf - 42, 6)
                }
            }
            _ if sf < 24 => {
                lo |= 32 | 32768 | if sf < 10 { 16384 } else { 0 };
                volt = 2;
                (5, 5, 0, 1)
            }
            _ if sf < 32 => (5, 0, sf - 24, 8),
            _ => (0, 0, 0, 1),
        }
    } else if let Some(mv) = mvo.filter(|mv| shikai && is("hs-shibari") && (mv.s - 4) as i64 <= sf && sf < 52) {
        let ms = mv.s as i64;
        s.a[1] = 4.85;
        lo |= 4;
        lo |= if f.contact.is_some() && geo & 2 != 0 { 32 } else { 64 };
        if sf < ms {
            (0, 1, sf - (ms - 4), 4)
        } else if lo & 32 != 0 {
            (5, 5, 0, 1)
        } else if sf < 50 {
            (1, 1, 0, 1)
        } else {
            (1, 0, sf - 50, 2)
        }
    } else if let (true, Some(mv), Some(paths)) = (shikai, mvo, assoc(&kn.foe_paths, cn)) {
        match paths.iter().find(|g| g[0] <= sf && sf < g[1]) {
            Some(&[f0, f1, a, b, sp]) => {
                lo |= 4 | (256 * sp) as i32;
                if mv.name == "hs-as3b" && sf >= 16 {
                    lo |= 16384;
                }
                (if a == 10 && is("hs-k2j") { 0 } else { a as i32 }, b as i32, sf - f0, f1 - f0)
            }
            None => (0, 0, 0, 1),
        }
    } else if let (Some(mv), Some(fl)) = (mvo, name.and_then(|n| kn.flights.iter().find(|r| r.0 == n))) {
        s.a[1] = fl.1;
        s.fa_ks();
        if shikai {
            lo |= if is("hs-k2s") { 196 } else { 68 };
        }
        flight_codes(kn, &st, fl.0, sf, mv.s as i64, mv.a as i64)
    } else if let Some(mv) = mvo.filter(|_| name.is_some_and(|n| kn.pulls.contains(&n))) {
        if shikai {
            lo |= 16;
        }
        let ms = mv.s as i64;
        if sf < ms { (2, 2, 0, 1) } else { (2, 4, sf - ms, (mv.a + 2) as i64) }
    } else if is("hs-modoshi") {
        if shikai {
            lo |= 4;
        }
        (2, 0, sf, 6)
    } else if st.state == Sickle::Ret {
        if shikai {
            lo |= 4;
        }
        (2, 0, kn.return_frames - st.ret_t, kn.return_frames)
    } else if st.state == Sickle::Out {
        if shikai {
            lo |= 4;
        }
        (2, 2, 0, 1)
    } else {
        if (cn == Some("hs-s-kubikake") && geo & 8 != 0 && geo & 4 != 0)
            || mvo.is_some_and(|mv| cn == Some("hs-kb-koshu") && sf >= mv.s as i64 && geo & 16 != 0)
            || (ck == 4 && cn == Some("hs-kb-koshu") && geo & 16 != 0 && fr_from(s, 8))
        {
            lo |= 8;
        }
        if shikai {
            match cn {
                Some("hs-st-bind") => lo |= 2048,
                Some("hs-st-raiden") => lo |= 4096,
                Some(x) if KARI_CLIPS.contains(&x) => lo |= 8192,
                _ => {}
            }
        }
        (0, 0, 0, 1)
    };
    s.chain_black = true;
    s.chain_ink = e != m.p1;
    if !(ck == 5 || ck == 6) {
        shikai::hs_draw(c, s, kn, &w, &jm, p, st.anchor, q, a, b, n, d, bolt, lo);
    }
    if volt > 0 {
        let pt = s.pt;
        chain::volt(c, kn, &jm, q, volt, sf, pt);
    }
    if let Some(&(_, f0, f1)) = mvo.and(kn.kb_wraps.iter().find(|r| Some(r.0) == cn)).filter(|_| contact_hit) {
        chain::kb_wrap(c, s.pen(), kn, &jm, q, f0, f1, s.fr);
    }
    if mvo.is_some_and(|mv| shikai && ck == 0 && mv.name == "hs-as1") {
        shikai::tsumuji_cuts(c, s, kn, &jm, p, st.anchor, q, sf);
        md.trail[6 * crate::fx::vfx::TRAIL_N] = 0.0;
    }
    if let Some(mv) = mvo.filter(|mv| shikai && mv.name == "hs-sa-hoden" && contact_hit && mv.s as i64 <= sf && sf < (mv.s + 18) as i64) {
        shikai::hoden_burst(c, s, kn, ojm, sf - mv.s as i64);
    }
    if st.zan > 0 {
        shikai::zan(c, kn, ojm, st.zan);
    }
    if st.kin && ck == 0 {
        shikai::kin(c, kn, &jm, m.match_tick - st.kin_t);
    }
    if !(shikai || cfl & 2 != 0) {
        s.tipv = [0.0, 0.0];
        let cmd = (ck == 0 && f.form == Form::Bankai && !st.bound && matches!(f.state, State::Idle | State::Guard | State::Run | State::Step))
            .then(|| bankai::tip_band(kn, s.g[0]))
            .flatten();
        s.tg = cmd.map_or(0.0, |x| x as f32);
        let bv = mvo.and(assoc(&kn.bundled, name)).or(assoc(&kn.bundled, cn));
        bankai::car(s, kn, clip_addr(md.anim.clip), side, assoc(&kn.spins, cn), bv);
        if mvo.is_some() && cn == Some("hs-k-jibashiri") {
            bankai::crack(c, s, kn, p);
        }
        if cn.is_some_and(|n| kn.lo_trails.contains(&n)) {
            s.chain_ink = e != m.p1;
            for left in [false, true] {
                if let Some(kv) = kn.letout_of(cn, left) {
                    chain::lo_trail(c, kv, p, s.yaw, s.fr);
                }
            }
        }
        let wave_lk = assoc(&kn.waves, cn).map(Vec::as_slice);
        let lashes_cn = assoc(&kn.lashes, cn);
        if let (Some(&gl), Some(_)) = (mvo.and(assoc(&kn.g_looks, cn)), mvo) {
            let kv = &lashes_cn.expect("a gathered clip's lashes")[0];
            bankai::g_look(c, s, kn, p, kv, gl);
        }
        let bound = if mvo.is_some_and(|mv| is("hs-b-sp2") && sf >= mv.s as i64) {
            3
        } else if st.bound || cfl & 4 != 0 {
            1
        } else if cn == Some("hs-kb-unwind") {
            2
        } else {
            0
        };
        let ks = assoc(&kn.bk_chains, cn).map_or(&[][..], Vec::as_slice);
        let lk = mvo.and(assoc(&kn.lashes, name)).or(lashes_cn).map_or(&[][..], Vec::as_slice);
        let gp = if st.bound { assoc(&kn.kb_grips, cn).map(Vec::as_slice) } else { None };
        let hk = mvo.is_some() && contact_hit;
        bankai::orb_draw(c, s, kn, &w, &jm, p, q, ojm, side, bound, ks, hk, lk, gp, wave_lk);
    }
}

/// port: hisagi-cine.lisp %HS-FR-FROM — the clip frame HISAGI-DRAW read is at least N.
fn fr_from(s: &HsLook, n: i64) -> bool {
    s.fr >= n as f32
}

/// port: HS-TIP-FX (KIT-HOOK :hit-fx, after the hit's spark) — a hit on the chain tip (HSS-TIP-HIT) adds the :tip stamp and the
/// :hs-tip sound.
#[allow(clippy::too_many_arguments)]
pub fn hs_tip_fx(sc: &mut Scene, m: &Match, att: Entity, def: Entity, x: f32, y: f32, z: f32, _hs: i64, _counter: bool, _dmg: i64, _kind: &str) {
    if m.hss.get(att).is_some_and(|st| st.tip_hit) {
        let (dx, dz) = crate::fx::feedback::hit_dir(m, att, def);
        crate::fx::stamps::stamp(&mut sc.em(), crate::fx::stamps::Kind::Tip, x, y, z, dx, 0.0, dz, 1.0, 0.0);
        sc.sfx_at("hs-tip", x, y, z, 0.8, 1.0);
    }
}

/// JOINT-POINT! of joint J of JM.
#[inline]
pub(crate) fn jp(jm: &[Mat4; NJ], j: usize, x: f32, y: f32, z: f32) -> [f32; 3] {
    joint_point(&jm[j], [x, y, z])
}

#[cfg(test)]
mod tests {
    use super::*;

    /// CLIP-NAME through his clips' addresses: every clip key of the clip-keyed tables is one of his clips ("hs-…", so `clip_name`
    /// finds it) and resolves back to its own name; a let-out row is found by its clip and side.
    #[test]
    fn clip_keyed_tables_resolve() {
        let d = Data::embedded();
        let kn = Knobs::new(&d);
        let mut keys: Vec<&str> = Vec::new();
        keys.extend(kn.letout.iter().map(|r| r.0));
        keys.extend(kn.grip.iter().map(|r| r.0));
        keys.extend(kn.bolts.iter().map(|r| r.0));
        keys.extend(kn.kb_reels.iter().map(|r| r.0));
        keys.extend(kn.kb_wraps.iter().map(|r| r.0));
        keys.extend(kn.spins.iter().map(|r| r.0));
        keys.extend(kn.waves.iter().map(|r| r.0));
        keys.extend(kn.bk_chains.iter().map(|r| r.0));
        keys.extend(kn.kb_grips.iter().map(|r| r.0));
        keys.extend(kn.foe_paths.iter().map(|r| r.0));
        keys.extend(kn.g_looks.iter().map(|r| r.0));
        keys.extend(kn.lo_trails.iter().copied());
        keys.extend(KARI_CLIPS);
        keys.extend(["hs-s-kubikake", "hs-kb-koshu", "hs-st-bind", "hs-st-raiden", "hs-k-jibashiri", "hs-kb-unwind"]);
        for k in keys {
            let c = d.clips.get(k).unwrap_or_else(|| panic!("{k}: not a clip"));
            assert_eq!(kn.clip_name(Some(c)), Some(k), "{k}");
        }
        // (the name-or-clip tables: each key a clip of his or a move)
        for k in kn.bundled.iter().map(|r| r.0).chain(kn.lashes.iter().map(|r| r.0)) {
            assert!(d.clips.get(k).is_some_and(|c| kn.clip_name(Some(c)) == Some(k)) || d.moves.iter().any(|m| m.name == k), "{k}");
        }
        assert!(kn.letout_of(Some("hs-s-sen"), false).is_some());
        assert!(kn.letout_of(Some("hs-s-sen"), true).is_none());
        assert_eq!(kn.clip_name(None), None);
    }
}
