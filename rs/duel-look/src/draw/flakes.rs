//! PAINT FLAKES (docs/style/STYLE_OIL.md §5; the user, 2026-12-20: 「重開原型，只加粒子」, 「你的片狀粒子應該要跟身體揮動時的體表顏色一樣」):
//! a body part moving fast flings flat flakes of paint off its surface. Each flake leaves from a point sampled on the part's own mesh
//! (`BodyIds::samples`) and is drawn as the flake mesh through the body's own toon pipeline with that point's normal and colour and
//! the body's toon lanes, so it is shaded exactly as the surface it left (the same key light, shadow tone, feet gradient). The more
//! violently a part's motion changes (its tip's acceleration: the snap out of a coil, a dead stop), the more flakes it flings, from its
//! far half, out toward its tip and against its motion (the user, 2026-12-20: 「讓下一個動作變化越劇烈，就主動向尖端與行動的反方向飛散出越多顏料片」). Fixed pool, no heap; the randomness is a hash (never the cosmetic stream).
use super::frame::FrameOut;
use super::queue::{DrawOpts, draw_mesh};
use crate::fx::shapes::hash01;
use crate::mesh::BodyIds;
use crate::rig::{Mat4, NJ};
use duel_data::kits::MoveClass;
use duel_sim::components::{Burst, State};
use duel_sim::ecs::Entity;
use duel_sim::fighter::{kit_of, mv};
use duel_sim::kit::kit_class;
use duel_sim::math::{f_max, f_min, f_sqrt};
use duel_sim::state::Match;

/// How much of a fighter's motion sheds (STYLE_OIL §5.2; the user, 2026-12-22: 「我在想，如果把顏料殘影只留給 SP 是否能增加張力？」, then
/// the three tiers): OFF nothing (standing, walking, the Step, the Hoho); LIGHT the J string: the weapon alone, LIGHT_RATE of its flakes,
/// each LIGHT_LIFE at most; FULL an SP (its NS and AS segments, the SA between them), the Kikon and the cinematics: body and weapon.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Trail {
    Off,
    Light,
    Full,
}
const LIGHT_RATE: f32 = 0.5;
const LIGHT_LIFE: f32 = 0.1;

/// Fighter E's tier now.
pub fn trail_of(m: &Match, e: Entity) -> Trail {
    let Some(f) = m.fighter.get(e) else { return Trail::Off };
    // (STYLE_OIL §8.3: an ORANGE burst sheds from every motion)
    if m.cine.is_some() || m.gauges.get(e).is_some_and(|g| g.burst == Some(Burst::Orange)) {
        return Trail::Full;
    }
    match f.mv.filter(|_| f.state == State::Move) {
        None => Trail::Off,
        Some(id) => tier(kit_class(kit_of(m, e), Some(mv(m, id)))),
    }
}

/// A move's tier by its class (none: the Kikon, a wave's strike).
fn tier(cls: Option<MoveClass>) -> Trail {
    if cls == Some(MoveClass::Na) { Trail::Light } else { Trail::Full }
}

/// The parts: the joints, then the weapon.
const NP: usize = NJ + 1;
/// Flakes alive at once per pool (a fighter's; Hisagi's chains'): each a draw record, and the renderer draws at most 10240 a frame
/// (`R_MAX_DRAWS`): two fighters' pools and two chain pools (CHAIN_POOL), 1792 at worst, sit inside the frame queue's reserve
/// (`DQ_RESERVE`, the same 10240).
const POOL: usize = 384; // 512 → 256 (the user, 2026-12-21: 「請把角色跟鏈放出的顏料片再減半」); 384 for the gush's ~190 alive (「讓噴湧的數量再增加」)
const CHAIN_POOL: usize = 512; // 2048 → 1024 → 512, (the user, 2026-12-21: 「請把角色跟鏈放出的顏料片再減半」); (the user, 2026-12-20: 「通過放大鎖鏈的顏料片來讓顏料片的需求減半」: half the flakes, each √2 the size)
/// A part's tip flings flakes past this acceleration (m/s², the change of its motion); flakes per second per m/s² above it, per joint.
const A0: f32 = 30.0;
const RATE: f32 = 0.175; // 0.35 → 0.175: half the flakes, each √2 the size (the user, 2026-12-21: 「請把角色跟鏈放出的顏料片再減半」)
/// The trail: a tip faster than V_TRAIL (m/s) lays one flake every SPACING metres it travels.
const V_TRAIL: f32 = 2.5;
const SPACING: f32 = 0.08; // 0.04 → 0.08 (the user, 2026-12-21: 「請把角色跟鏈放出的顏料片再減半」)
/// The weapon sweeps an area, not a line: denser (the user, 2026-12-20: 「武器的軌跡怎麼這麼稀疏？」).
const SPACING_WEAPON: f32 = 0.03; // 0.015 → 0.03 (the user, 2026-12-21: 「請把角色跟鏈放出的顏料片再減半」)
/// A body flake leaves from a random place within this (m) of its surface sample, in the surface's plane.
const JITTER: f32 = 0.035;
/// A hit or a clash (a hitstop starting) cuts every live flake's life to this (s) (the user, 2026-12-20: 「如果打中對手或是發生相消就加速顏料塊消失的速度」).
const FADE: f32 = 0.12;
/// Hisagi's Bankai chains (the user, 2026-12-20: 「檜佐木卍解降下的鎖鏈你忘記加顏料塊了」): CHAINS chains of CS points each (his own
/// pool in `HsLook`: the eight hanging chains, up to eight strike chains, then his cinematics' chains by call order), one flake every
/// CHAIN_SPACING metres a point travels past V_TRAIL, at most one a point a frame.
pub const CHAINS: usize = 256;
/// The chains' black (the kites' near-black, as a surface colour).
pub const CHAIN_COL: [f32; 3] = [0.06, 0.06, 0.08];
pub const CS: usize = 20;

/// How a chain sheds: one flake every SPACING metres a point travels, at most PER_FRAME a point a frame; TIP: the flakes fade by where
/// they left (the last point is the tip: it lingers, the farther from it the sooner they go).
#[derive(Clone, Copy, Debug)]
pub struct Shed {
    pub spacing: f32,
    pub per_frame: u32,
    pub tip: bool,
    /// The flakes' size (× the plain 6 cm × 2.2–3.4 cm).
    pub size: f32,
    /// Their drift (× the plain ≤ 1 m/s): a wedge keeps its shape only if its flakes stay where they were laid.
    pub drift: f32,
    /// Only the chain from this place (0 its first point .. 1 the tip) sheds.
    pub from: f32,
}
/// The strike chains' and the cinematics' chains.
/// (the user, 2026-12-20: 「通過放大鎖鏈的顏料片來讓顏料片的需求減半」: half the flakes, each √2 the size): 12 → 24 cm, size 1 → 1.41.
pub const SHED: Shed = Shed {
    spacing: 0.48, // (0.24 → 0.48, size 1.41 → 2 (the user, 2026-12-21: 「請把角色跟鏈放出的顏料片再減半」))
    per_frame: 1,
    tip: false,
    size: 2.0,
    drift: 1.0,
    from: 0.0,
};
/// The Bankai's hanging chains under the orb (the user, 2026-12-20: 「我希望卍解從鐵球腳下的鎖鏈能有更密集的顏料塊，且消失速度更快（尖端最慢，
/// 離尖端越遠的鎖鏈產生的顏料塊消失越快）」), then (「垂下的鎖鏈請設定更密集的顏料塊，並讓消失的速度差異變更大，使鎖鏈的揮舞能拖曳出一個三角區塊」):
/// 3 cm, 4 a point a frame, 1.3× the size; the life by place alone (`chain`), so a swing drags a wedge from the orb to the tip.
/// Then (the user, 2026-12-20: 「通過放大鎖鏈的顏料片來讓顏料片的需求減半」: half the flakes, each √2 the size): 6 cm, 2 a point a frame, 1.84× the size.
pub const HANG: Shed = Shed {
    spacing: 0.12, // (6 → 12 cm, 2 → 1 a frame, size 1.84 → 2.6 (the user, 2026-12-21: 「請把角色跟鏈放出的顏料片再減半」))
    per_frame: 1,
    tip: true,
    size: 2.6,
    drift: 0.15,
    from: 0.75, // (0.5 → 0.75: the user, 2026-12-20: 「鏈上的粒子消失速度加倍，且範圍再次砍半」)
};
/// The same in 散 (the chains spread, not bound into the bundle): three times the flakes (the user, 2026-12-20: 「請將散的顏料塊數量乘3」).
/// Halved with the rest: 2 cm, 6 a point a frame.
pub const HANG_SPREAD: Shed = Shed { spacing: 0.04, per_frame: 3, ..HANG }; // (2 → 4 cm, 6 → 3 (the user, 2026-12-21: 「請把角色跟鏈放出的顏料片再減半」))

#[derive(Clone, Copy, Debug, Default)]
struct Flake {
    p: [f32; 3],
    v: [f32; 3],
    dir: [f32; 3],
    n: [f32; 3],
    col: [f32; 3],
    /// A flame's flake (a gush, a trail in its paints): its colour runs over them as it ages (STYLE_OIL §6.13), COL unused.
    paints: Option<crate::fx::paint::Paints>,
    len: f32,
    wid: f32,
    age: f32,
    life: f32,
    /// The shrink at the end of its life: the last TAIL seconds.
    tail: f32,
    /// Its own tilt off the flight (radians, round its face): a crowd of flakes all exactly along the motion read as combed lines.
    tw: f32,
}

/// One fighter's flakes (in its `Model`). The pool lives on the heap, allocated once with the model: 1024 flakes built inline overflowed
/// the wasm stack (the release page's `memory access out of bounds`, DEVLOG §944).
#[derive(Clone, Debug)]
pub struct Flakes {
    prev: [Mat4; NP],
    have_prev: bool,
    acc: [f32; NP],
    /// Each part's tip velocity last frame (its acceleration's base).
    pv: [[f32; 3]; NP],
    have_v: [bool; NP],
    pool: Box<[Flake]>,
    next: usize,
    n_emit: u32,
    /// The hitstop last frame (its rise is a hit or a clash).
    last_hs: i64,
    /// The blade's gush owed (`gush`).
    gacc: f32,
}

/// A kit's gush this frame (`kits::GushFn`): N blades (base, tip) gushing RATE flakes a second (0: none, the body sheds as ever), and
/// the PAINTS they gush and the weapon's trail takes meanwhile (the user, 2026-12-21: 「卍解兩段蓄力的顏料片數量改成 450 跟 600，然後月牙填充蓄力跟釋放時，刀身軌跡的顏料片顏色也使用跟刀上焰氣一樣的顏色」).
#[derive(Clone, Copy, Debug)]
pub struct Gush {
    pub segs: [[[f32; 3]; 2]; 2],
    pub n: usize,
    pub paints: crate::fx::paint::Paints,
    pub rate: f32,
}

/// Hisagi's chains' flakes (in his `HsLook`): their own pool, each chain's points when last drawn, the fx clock then, the flakes owed.
#[derive(Clone, Debug)]
pub struct ChainFlakes {
    pub flakes: Flakes,
    /// His J string's chains shed lightly (`Trail::Light`).
    pub light: bool,
    cprev: Box<[[[f32; 3]; CS]]>,
    cclock: Box<[f32]>,
    cacc: Box<[[f32; CS]]>,
}

impl Default for ChainFlakes {
    fn default() -> ChainFlakes {
        ChainFlakes {
            flakes: Flakes::with_pool(CHAIN_POOL),
            light: false,
            cprev: vec![[[0.0; 3]; CS]; CHAINS].into_boxed_slice(),
            cclock: vec![-1e9; CHAINS].into_boxed_slice(),
            cacc: vec![[0.0; CS]; CHAINS].into_boxed_slice(),
        }
    }
}

impl Default for Flakes {
    fn default() -> Flakes {
        Flakes::with_pool(POOL)
    }
}

impl Flakes {
    /// N flakes alive at once.
    pub fn with_pool(n: usize) -> Flakes {
        Flakes {
            prev: [[0.0; 16]; NP],
            have_prev: false,
            acc: [0.0; NP],
            pv: [[0.0; 3]; NP],
            have_v: [false; NP],
            pool: vec![Flake::default(); n].into_boxed_slice(),
            next: 0,
            n_emit: 0,
            last_hs: 0,
            gacc: 0.0,
        }
    }
}

fn pt(m: &Mat4, l: &[f32]) -> [f32; 3] {
    [
        m[0] * l[0] + m[4] * l[1] + m[8] * l[2] + m[12],
        m[1] * l[0] + m[5] * l[1] + m[9] * l[2] + m[13],
        m[2] * l[0] + m[6] * l[1] + m[10] * l[2] + m[14],
    ]
}
fn dirv(m: &Mat4, l: &[f32]) -> [f32; 3] {
    [
        m[0] * l[0] + m[4] * l[1] + m[8] * l[2],
        m[1] * l[0] + m[5] * l[1] + m[9] * l[2],
        m[2] * l[0] + m[6] * l[1] + m[10] * l[2],
    ]
}
fn len(a: [f32; 3]) -> f32 {
    f_sqrt(a[0] * a[0] + a[1] * a[1] + a[2] * a[2])
}
fn unit(a: [f32; 3]) -> [f32; 3] {
    let l = f_max(len(a), 1e-6);
    [a[0] / l, a[1] / l, a[2] / l]
}
fn cross(a: [f32; 3], b: [f32; 3]) -> [f32; 3] {
    [
        a[1] * b[2] - a[2] * b[1],
        a[2] * b[0] - a[0] * b[2],
        a[0] * b[1] - a[1] * b[0],
    ]
}
fn dot(a: [f32; 3], b: [f32; 3]) -> f32 {
    a[0] * b[0] + a[1] * b[1] + a[2] * b[2]
}

impl Flakes {
    /// A slot for a new flake: the first dead one of the next 32 (a burst of short-lived flakes does not wipe out the long-lived ones),
    /// else the next (the oldest written).
    fn slot(&mut self) -> usize {
        let n = self.pool.len();
        let k = (0..32).map(|i| (self.next + i) % n).find(|&k| self.pool[k].age >= self.pool[k].life).unwrap_or(self.next);
        self.next = (k + 1) % n;
        k
    }

    /// Cleared for a new model (its pool kept: no allocation).
    pub fn reset(&mut self) {
        self.pool.fill(Flake::default());
        (self.have_prev, self.next, self.last_hs, self.gacc) = (false, 0, 0, 0.0);
        self.acc = [0.0; NP];
        self.have_v = [false; NP];
    }

    /// HITSTOP the match's this frame: a rise (a hit landed, a guard, a clash) cuts every live flake to its last FADE seconds, shrinking
    /// on from the size it has.
    pub fn stop(&mut self, hitstop: i64) {
        if hitstop > self.last_hs {
            for f in self.pool.iter_mut().filter(|f| f.life - f.age > FADE) {
                let cur = f_min(1.0, (f.life - f.age) / f.tail);
                f.life = f.age + FADE;
                f.tail = FADE / f_max(cur, 0.05);
            }
        }
        self.last_hs = hitstop;
    }

    /// Part J (a joint, or the weapon at NJ) with surface samples SS posed at CUR: its tip's acceleration flings flakes.
    #[allow(clippy::too_many_arguments)]
    fn emit(
        &mut self,
        j: usize,
        ss: &[[f32; 9]],
        cur: &Mat4,
        tint: Option<[f32; 3]>,
        paint: Option<&crate::fx::paint::Paints>,
        light: bool,
        clock: f32,
        rdt: f32,
    ) {
        let (rate, cap) = if light { (LIGHT_RATE, LIGHT_LIFE) } else { (1.0, 0.2) };
        if ss.is_empty() {
            return;
        }
        // the part's tip: its sample farthest from the joint (the hand's fingers, the shin's ankle end)
        let (mut ti, mut dmax) = (0, 0.0f32);
        for (k, s) in ss.iter().enumerate() {
            let d = len([s[0], s[1], s[2]]);
            if d > dmax {
                (ti, dmax) = (k, d);
            }
        }
        let tip = pt(cur, &ss[ti]);
        let v = [0, 1, 2].map(|c| (tip[c] - pt(&self.prev[j], &ss[ti])[c]) / rdt);
        // how violently the motion changes: the tip's acceleration (the snap out of a coil, a dead stop)
        let a = if self.have_v[j] {
            len([0, 1, 2].map(|c| (v[c] - self.pv[j][c]) / rdt))
        } else {
            0.0
        };
        let moving = if len(v) > 1.0 { v } else { self.pv[j] };
        self.pv[j] = v;
        self.have_v[j] = true;
        // a continuous trail: one flake every SPACING metres the tip travels past V_TRAIL, more where the motion changes violently
        // (the user, 2026-12-20: 「增加產出的密度使其變成連續軌跡」)
        let sp = len(v);
        if sp <= V_TRAIL && a <= A0 {
            self.acc[j] = 0.0;
            return;
        }
        let before = self.acc[j];
        if sp > V_TRAIL {
            self.acc[j] += rate * sp * rdt / if j == NJ { SPACING_WEAPON } else { SPACING };
        }
        if a > A0 {
            self.acc[j] += rate * (a - A0) * RATE * rdt;
        }
        let n_this = f_max(1.0, (self.acc[j] - before).floor());
        let mut k_this = 0.0f32;
        let org = [cur[12], cur[13], cur[14]];
        let tip_dir = unit([tip[0] - org[0], tip[1] - org[1], tip[2] - org[2]]);
        let back = unit([-moving[0], -moving[1], -moving[2]]);
        while self.acc[j] >= 1.0 {
            self.acc[j] -= 1.0;
            self.n_emit = self.n_emit.wrapping_add(1);
            let ne = self.n_emit;
            let h = |k: f32| {
                hash01(
                    ne as f32 * 0.618 + j as f32 * 13.0 + k,
                    clock * 7.0 + k,
                )
            };
            // from the part's far half (toward its tip)
            let mut si = (h(1.0) * ss.len() as f32) as usize % ss.len();
            for r in 0..8 {
                if len([ss[si][0], ss[si][1], ss[si][2]]) >= 0.5 * dmax {
                    break;
                }
                si = (h(10.0 + r as f32) * ss.len() as f32) as usize % ss.len();
            }
            let s = &ss[si];
            // a random place round the sample in its own surface plane (≤ JITTER m): flakes from a dozen fixed points drew a dozen
            // separate lines (the user, 2026-12-20: 「你不要這樣讓顏料塊變成一條線一條線這樣分開來，不好看」)
            let sn = [s[3], s[4], s[5]];
            let t1 = unit(cross(sn, if sn[1].abs() < 0.9 { [0.0, 1.0, 0.0] } else { [1.0, 0.0, 0.0] }));
            let t2 = cross(sn, t1);
            let (ang, rad) = (6.2831855 * h(8.0), JITTER * if j == NJ { 0.4 } else { 1.0 } * f_sqrt(h(9.0))); // (a blade is thin)
            let (ca, sa) = (rad * duel_sim::math::f_cos(ang), rad * duel_sim::math::f_sin(ang));
            let lp = [0, 1, 2].map(|c| s[c] + t1[c] * ca + t2[c] * sa);
            // spread along the path that place took this frame (prev -> now): the trail has no gaps between frames
            let tt = (k_this + h(11.0)) / n_this;
            k_this += 1.0;
            let (p1, p0) = (pt(cur, &lp), pt(&self.prev[j], &lp));
            let p = [0, 1, 2].map(|c| p0[c] + (p1[c] - p0[c]) * tt);
            let n = unit(dirv(cur, &s[3..6]));
            // left behind where the part was: the afterimage of the drag; its spread across the path is toward the tip and off the
            // surface (the user, 2026-12-20: 「呈現如拖動遺留的殘影」)
            let out = [0, 1, 2].map(|c| tip_dir[c] * 0.8 + n[c] * 0.5);
            let perp = [0, 1, 2].map(|c| out[c] - back[c] * dot(out, back));
            let perp = if len(perp) > 0.1 { unit(perp) } else { n };
            // drifting away against the swing's path (a little spread across it), no gravity (the user, 2026-12-20:
            // 「不要讓他受重力影響飄落，讓其朝著的身體揮動軌跡的反方向飄走消失」)
            let fdir = unit([0, 1, 2].map(|c| back[c] + perp[c] * 0.25 * (h(7.0) - 0.3)));
            let fsp = f_min(1.4, 0.3 + 0.006 * a) * (0.6 + 0.8 * h(2.0));
            let t = [0, 1, 2].map(|c| fdir[c] - n[c] * dot(fdir, n));
            let dir = if len(t) > 0.2 {
                unit(t)
            } else {
                unit(cross(n, [0.0, 1.0, 0.0]))
            };
            let col = [s[6], s[7], s[8]];
            let col = tint.map_or(col, |k| [col[0] * k[0], col[1] * k[1], col[2] * k[2]]);
            let life = f_min(cap, (0.075 + 0.00875 * len(v)) * (0.8 + 0.4 * h(6.0))); // (at most 0.2 s: the user, 2026-12-22: 「幫我調整到上限是 0.2s」; halved twice before: the user, 2026-12-20: 「所有角色身上（含武器）的顏料塊消失時間也一同減半」; 2026-12-22: 「我希望減少動作軌跡產生的顏料片的殘留時間」)
            let slot = self.slot();
            self.pool[slot] = Flake {
                p: [
                    p[0] + n[0] * 0.006,
                    p[1] + n[1] * 0.006,
                    p[2] + n[2] * 0.006,
                ],
                v: [0, 1, 2].map(|c| fdir[c] * fsp),
                dir,
                n,
                col,
                paints: paint.copied(),
                len: 1.41 * f_min(0.15, 0.045 + a * 0.0006) * (0.8 + 0.4 * h(4.0)), // (×1.41 with half the flakes (the user, 2026-12-21: 「請把角色跟鏈放出的顏料片再減半」))
                wid: 1.41 * (0.024 + 0.016 * h(5.0)),
                age: 0.0,
                life,
                tail: 0.4 * life,
                tw: 0.7 * (h(12.0) - 0.5),
            };
        }
    }

    /// The blades gushing while they charge: GUSH_RATE flakes a second from the blades SEGS (base, tip), flung off them all round and
    /// up, in the charge's PAINTS (their own colour: the glow's), 0.3-0.55 s each.
    fn gush(&mut self, segs: &[[[f32; 3]; 2]], paints: &crate::fx::paint::Paints, rate: f32, clock: f32, rdt: f32) {
        if segs.is_empty() {
            return;
        }
        self.gacc += rate * rdt;
        while self.gacc >= 1.0 {
            self.gacc -= 1.0;
            self.n_emit = self.n_emit.wrapping_add(1);
            let ne = self.n_emit;
            let h = |k: f32| hash01(ne as f32 * 0.618 + 977.0 + k, clock * 7.0 + k);
            let [b, t] = segs[(h(1.0) * segs.len() as f32) as usize % segs.len()];
            let u = 0.1 + 0.9 * h(2.0);
            let p = [0, 1, 2].map(|c| b[c] + (t[c] - b[c]) * u);
            let along = unit([t[0] - b[0], t[1] - b[1], t[2] - b[2]]);
            // off the blade on every side: a unit round its axis
            let a1 = unit(cross(along, if along[1].abs() < 0.9 { [0.0, 1.0, 0.0] } else { [1.0, 0.0, 0.0] }));
            let a2 = cross(along, a1);
            let ang = 6.2831855 * h(3.0);
            let (ca, sa) = (duel_sim::math::f_cos(ang), duel_sim::math::f_sin(ang));
            let n = [0, 1, 2].map(|c| a1[c] * ca + a2[c] * sa);
            let (out, up, sl) = (1.6 + 2.2 * h(4.0), 0.6 + 1.0 * h(5.0), 0.6 * (h(6.0) - 0.3));
            let v = [0, 1, 2].map(|c| n[c] * out + [0.0, up, 0.0][c] + along[c] * sl);
            let dir = unit(v);
            let fn_ = unit(cross(dir, if dir[1].abs() < 0.9 { [0.0, 1.0, 0.0] } else { [1.0, 0.0, 0.0] }));
            let life = 0.3 + 0.25 * h(8.0);
            let slot = self.slot();
            self.pool[slot] = Flake {
                p: [0, 1, 2].map(|c| p[c] + n[c] * 0.02),
                v,
                dir,
                n: fn_,
                col: [0.0; 3],
                paints: Some(*paints),
                len: 0.1 + 0.08 * h(9.0),
                wid: 0.05 + 0.03 * h(10.0),
                age: 0.0,
                life,
                tail: 0.5 * life,
                tw: 0.7 * (h(11.0) - 0.5),
            };
        }
    }

    /// This frame's flakes for the posed JOINTS of a body (IDS its meshes and surface samples, FLAKE the flake mesh, FEET the toon
    /// feet height, TINT the model's own tint (a mirror match's P2) or none); RDT the real seconds (0: paused: nothing moves).
    #[allow(clippy::too_many_arguments)]
    pub fn draw(
        &mut self,
        out: &mut FrameOut,
        ids: &BodyIds,
        weapon: Option<(&[[f32; 9]], Mat4)>,
        trail: Trail,
        gush: Option<&Gush>,
        body: Option<&crate::fx::paint::Paints>,
        flake: u32,
        joints: &[Mat4; NJ],
        feet: f32,
        tint: Option<[f32; 3]>,
        clock: f32,
        rdt: f32,
    ) {
        // being hit sheds nothing (the user, 2026-12-20: 「受攻擊不要飄散顏料塊」); the tips' speeds start over after it
        if trail != Trail::Full {
            let n = if trail == Trail::Off { NP } else { NJ };
            self.have_v[..n].fill(false);
            self.acc[..n].fill(0.0);
        }
        if trail != Trail::Off && rdt > 0.0 && self.have_prev {
            // GUSH (a charge): the blade gushes and the body sheds nothing, so the blade alone carries it (the user, 2026-12-21: 「然後一護的月牙天衝蓄力時我希望讓刀身噴湧出顏料片（此時身體停止放出顏料片以強調刀身特效）」)
            let gushing = gush.filter(|g| g.rate > 0.0);
            if gushing.is_none() && trail == Trail::Full {
                for (j, (smp, jm)) in ids.samples.iter().zip(joints.iter()).take(NJ).enumerate() {
                    self.emit(j, smp, jm, tint, body, false, clock, rdt);
                }
            }
            if let Some((ws, wm)) = weapon {
                self.emit(NJ, ws, &wm, tint, gush.map(|g| &g.paints), trail == Trail::Light, clock, rdt);
            }
            if let Some(g) = gushing {
                self.gush(&g.segs[..g.n], &g.paints, g.rate, clock, rdt);
            }
        }
        if gush.is_none_or(|g| g.rate <= 0.0) {
            self.gacc = 0.0;
        }
        self.prev[..NJ].copy_from_slice(joints);
        if let Some((_, wm)) = weapon {
            self.prev[NJ] = wm;
        }
        self.have_prev = true;
        self.draw_pool(out, flake, feet, rdt);
    }

    /// The live flakes drawn (FLAKE the flake mesh, FEET the toon feet height) and moved on by RDT real seconds (0: paused).
    pub fn draw_pool(&mut self, out: &mut FrameOut, flake: u32, feet: f32, rdt: f32) {
        let toon = [2.0, feet, 0.2, 0.0];
        for f in self.pool.iter_mut() {
            if f.life <= 0.0 || f.age >= f.life {
                continue;
            }
            if rdt > 0.0 {
                f.p = [0, 1, 2].map(|c| f.p[c] + f.v[c] * rdt);
                let drag = f_max(0.0, 1.0 - 2.5 * rdt);
                f.v = [f.v[0] * drag, f.v[1] * drag, f.v[2] * drag];
                f.age += rdt;
            }
            let sc = f_min(1.0, (f.life - f.age) / f.tail);
            if sc <= 0.0 {
                continue;
            }
            // the long axis along the flight's tangent (the velocity, bent by drag and gravity), the face as near the surface's
            // normal as that allows (so the shading stays the surface point's)
            let sp = len(f.v);
            let dir = if sp > 1e-3 {
                [f.v[0] / sp, f.v[1] / sp, f.v[2] / sp]
            } else {
                f.dir
            };
            let nn = [0, 1, 2].map(|c| f.n[c] - dir[c] * dot(f.n, dir));
            let n = if len(nn) > 0.15 {
                unit(nn)
            } else {
                unit(cross(
                    dir,
                    if dir[1].abs() < 0.9 {
                        [0.0, 1.0, 0.0]
                    } else {
                        [1.0, 0.0, 0.0]
                    },
                ))
            };
            let side = cross(dir, n);
            let (ct, st) = (duel_sim::math::f_cos(f.tw), duel_sim::math::f_sin(f.tw));
            let (dir, side) = ([0, 1, 2].map(|c| dir[c] * ct + side[c] * st), [0, 1, 2].map(|c| side[c] * ct - dir[c] * st));
            let (l, w) = (f.len * sc, f.wid * sc);
            let m: Mat4 = [
                dir[0] * l,
                dir[1] * l,
                dir[2] * l,
                0.0,
                n[0],
                n[1],
                n[2],
                0.0,
                side[0] * w,
                side[1] * w,
                side[2] * w,
                0.0,
                f.p[0],
                f.p[1],
                f.p[2],
                1.0,
            ];
            draw_mesh(
                out,
                flake,
                &m,
                &DrawOpts {
                    tint: Some(f.paints.as_ref().map_or(f.col, |p| crate::fx::paint::ramp(p, f.age / f.life))),
                    toon: Some(toon),
                    ..DrawOpts::default()
                },
            );
        }
    }
}

/// STYLE_OIL §6.11 (the user, 2026-12-22: 「我希望讓一護卍解的分身使用顏料片組成人形火焰的風格」, then 「分身用黑色與灰白色顏料片組成，並貼在原本
/// 分身模組的表面」): a body coated in flakes of one paint and a few odd ones, one on every STRIDE-th surface sample (at most COAT_MAX a body), lying flat on
/// it (the face the surface's normal, the long axis the part's own axis twisted ±0.6 rad), each as big as the patch it stands for with a
/// little overlap. Dark surfaces take the first paint, light ones the second, COAT_ODD of them the other. Like a flame, each now and then (PEEL_FRAC of
/// its cycle, PEEL_RATE cycles a second on CLOCK) peels off: lifted off the surface, rising PEEL_RISE m and shrinking away, then lies
/// back. Stateless (hashes of SEED and the sample), K the presence (the flakes' size).
const COAT_MAX: usize = 360;
const COAT_ODD: f32 = 0.08;
const PEEL_FRAC: f32 = 0.2;
const PEEL_RATE: f32 = 0.35;
const PEEL_RISE: f32 = 0.22;

#[allow(clippy::too_many_arguments)]
pub fn coat(out: &mut FrameOut, flake: u32, samples: &[Vec<[f32; 9]>], joints: &[Mat4; NJ], cols: [[f32; 3]; 3], k: f32, clock: f32, seed: f32) {
    if k <= 0.02 || flake == 0 {
        return;
    }
    let total: usize = samples.iter().take(NJ).map(Vec::len).sum();
    let stride = total.div_ceil(COAT_MAX).max(1);
    // (the patch a flake stands for: STRIDE samples of SAMPLE_AREA, 2.2 x for overlap, the flake 0.6 as wide as long and ~0.7 filled)
    // (2.2 x: the surface covered, the phantom not showing through in grey (「看起來好凌亂」))
    let fl = f_sqrt(0.0015 * stride as f32 * 2.2 / (0.6 * 0.7)) * (0.4 + 0.6 * f_min(1.0, k));
    let toon = [2.0, -10.0, 0.2, 0.0];
    let mut idx = 0usize;
    for (j, (ss, jm)) in samples.iter().zip(joints.iter()).take(NJ).enumerate() {
        let axis = unit(dirv(jm, &[0.0, 1.0, 0.0]));
        for (q, sm) in ss.iter().enumerate() {
            idx += 1;
            if !idx.is_multiple_of(stride) {
                continue;
            }
            let h = |i: f32| hash01(j as f32 * 197.0 + q as f32 * 1.37 + i, seed);
            let n = unit(dirv(jm, &sm[3..6]));
            let lum = 0.3 * sm[6] + 0.59 * sm[7] + 0.11 * sm[8];
            // (the first paint the body's tone (the user, 2026-12-22: 「分身請以深灰色作為主基調」), only COAT_ODD of them the others, the
            // second on dark surfaces and the third on light ones (「看起來好凌亂，讓顏色整齊一點，只保留少許不同的顏料片」))
            let col = if h(1.0) < COAT_ODD { cols[if lum > 0.4 { 2 } else { 1 }] } else { cols[0] };
            // (the peel: T 0 lying on the surface .. 1 gone; it lies back fading in)
            let ph = (h(2.0) + clock * PEEL_RATE).fract();
            let t = f_max(0.0, (ph - (1.0 - PEEL_FRAC)) / PEEL_FRAC);
            let back = f_min(1.0, ph / 0.05);
            let sc = (1.0 - t) * back;
            if sc <= 0.01 {
                continue;
            }
            let p0 = pt(jm, sm);
            let lift = 0.012 + 0.05 * t;
            let p = [p0[0] + n[0] * lift, p0[1] + n[1] * lift + PEEL_RISE * t * t, p0[2] + n[2] * lift];
            // the long axis: the part's axis in the surface's plane, twisted
            let ta = [0, 1, 2].map(|c| axis[c] - n[c] * dot(axis, n));
            let ta = if len(ta) > 0.15 { unit(ta) } else { unit(cross(n, if n[1].abs() < 0.9 { [0.0, 1.0, 0.0] } else { [1.0, 0.0, 0.0] })) };
            let sd = cross(ta, n);
            let tw = 0.5 * (h(3.0) - 0.5);
            let (ct, st) = (duel_sim::math::f_cos(tw), duel_sim::math::f_sin(tw));
            let (dir, side) = ([0, 1, 2].map(|c| ta[c] * ct + sd[c] * st), [0, 1, 2].map(|c| sd[c] * ct - ta[c] * st));
            let l = fl * (0.8 + 0.4 * h(4.0)) * sc;
            let w = 0.6 * l;
            let m: Mat4 = [
                dir[0] * l, dir[1] * l, dir[2] * l, 0.0, n[0], n[1], n[2], 0.0, side[0] * w, side[1] * w, side[2] * w, 0.0, p[0], p[1], p[2], 1.0,
            ];
            draw_mesh(out, flake, &m, &DrawOpts { tint: Some(col), toon: Some(toon), ..DrawOpts::default() });
        }
    }
}

/// The frost's paints: pale ice, its shade, its glint (cold and near white: no body colour is).
const RIME: [[f32; 3]; 3] = [[0.78, 0.89, 0.97], [0.55, 0.74, 0.90], [0.95, 0.98, 1.0]];
/// How high above his feet a layer count freezes him (m): the shins, over the knees, the waist (DUEL_RUKIA_CORE §19).
const RIME_TOP: [f32; 4] = [0.0, 0.36, 0.68, 1.02];
const RIME_MAX: usize = 420;
/// Flakes a sample stands for (each a little off it): the shins have few samples.
const RIME_REPS: usize = 5;

/// One flake at P along DIR, W across by SIDE, its normal N.
fn lay(out: &mut FrameOut, flake: u32, p: [f32; 3], [dir, n]: [[f32; 3]; 2], [l, w]: [f32; 2], col: [f32; 3]) {
    let s = cross(dir, n);
    let m: Mat4 = [dir[0] * l, dir[1] * l, dir[2] * l, 0.0, n[0], n[1], n[2], 0.0, s[0] * w, s[1] * w, s[2] * w, 0.0, p[0], p[1], p[2], 1.0];
    draw_mesh(out, flake, &m, &DrawOpts { tint: Some(col), toon: Some([2.0, -10.0, 0.2, 0.0]), ..DrawOpts::default() });
}

/// LAYERS of frost on a body (SAMPLES at JOINTS, its feet at height FOOT): plates lying on the surface up to `RIME_TOP`, thinning into
/// single crystals that stand off it near the edge. Still (hashes of SEED and the sample): ice does not flow.
pub fn rime(out: &mut FrameOut, flake: u32, samples: &[Vec<[f32; 9]>], joints: &[Mat4; NJ], foot: f32, layers: usize, seed: f32) {
    let top = RIME_TOP[layers.min(3)];
    if top <= 0.0 || flake == 0 {
        return;
    }
    // (the samples low enough share RIME_MAX evenly: both legs, not the first joints)
    let low = |jm: &Mat4, sm: &[f32; 9]| pt(jm, sm)[1] - foot <= top + 0.1;
    let n: usize = samples.iter().zip(joints.iter()).take(NJ).map(|(ss, jm)| ss.iter().filter(|sm| low(jm, sm)).count()).sum();
    let keep = f_min(1.0, RIME_MAX as f32 / (RIME_REPS * n).max(1) as f32);
    for (j, (ss, jm)) in samples.iter().zip(joints.iter()).take(NJ).enumerate() {
        for (q, sm) in ss.iter().flat_map(|s| std::iter::repeat_n(s, RIME_REPS)).enumerate() {
            if hash01(j as f32 * 71.0 + q as f32 * 1.93, seed) > keep || !low(jm, sm) {
                continue;
            }
            let mut p0 = pt(jm, sm);
            let j3 = |i: f32| 0.13 * (hash01(j as f32 * 53.0 + q as f32 * 2.3 + i, seed) - 0.5);
            for (c, x) in p0.iter_mut().enumerate() {
                *x += j3(c as f32);
            }
            p0[1] = f_max(foot + 0.02, p0[1]);
            let u = (p0[1] - foot) / top;
            let h = |i: f32| hash01(j as f32 * 131.0 + q as f32 * 1.61 + i, seed);
            if u > 1.0 || h(1.0) > 1.35 - u {
                continue;
            }
            let n = unit(dirv(jm, &sm[3..6]));
            let col = RIME[if h(2.0) < 0.62 { 0 } else if h(2.0) < 0.86 { 1 } else { 2 }];
            if h(3.0) < 0.2 + 0.35 * u {
                // a crystal standing off the surface, leaning up
                let d = unit([n[0], n[1] + 0.7, n[2]]);
                let l = 0.08 + 0.10 * h(4.0);
                lay(out, flake, [0, 1, 2].map(|c| p0[c] + d[c] * 0.45 * l), [d, unit(cross(d, [n[2], 0.3, -n[0]]))], [l, 0.030 + 0.020 * h(5.0)], col);
            } else {
                let up = [0.0, 1.0, 0.0];
                let t = [0, 1, 2].map(|c| up[c] - n[c] * n[1]);
                let t = if len(t) > 0.15 { unit(t) } else { unit(cross(n, [1.0, 0.0, 0.0])) };
                let l = 0.10 + 0.06 * h(4.0);
                lay(out, flake, [0, 1, 2].map(|c| p0[c] + n[c] * 0.02), [t, n], [l, 0.62 * l], col);
            }
        }
    }
}

/// N layers of frost breaking off him (his feet at AT), T seconds after the burst: shards thrown out and falling, gone in 0.45 s.
pub fn rime_burst(out: &mut FrameOut, flake: u32, at: [f32; 3], n: usize, t: f32, seed: f32) {
    if flake == 0 || !(0.0..0.45).contains(&t) {
        return;
    }
    let u = t / 0.45;
    for i in 0..(18 * n + 10).min(64) {
        let h = |k: f32| hash01(i as f32 * 3.17 + k, seed);
        let (a, y0) = (6.2831855 * h(1.0), RIME_TOP[n.min(3)] * h(2.0));
        let (dx, dz) = (duel_sim::math::f_cos(a), duel_sim::math::f_sin(a));
        let v = 2.2 + 3.4 * h(3.0);
        let r = 0.18 + v * t * (1.0 - 0.45 * u);
        let y = f_max(0.03, y0 + (1.2 + 2.4 * h(4.0)) * t - 7.0 * t * t);
        let l = (0.07 + 0.11 * h(5.0)) * (1.0 - u * u);
        let tw = 9.0 * h(6.0) + 11.0 * t;
        let d = unit([dx, 0.8 * duel_sim::math::f_sin(tw), dz]);
        lay(out, flake, [at[0] + r * dx, at[1] + y, at[2] + r * dz], [d, unit(cross(d, [0.3, duel_sim::math::f_cos(tw), 0.5]))], [l, 0.42 * l], RIME[i % 3]);
    }
}

impl ChainFlakes {
    /// Chain J's points PTS (at most CS, the tip last) drawn this frame (CLOCK the fx clock): a fast point lays flakes of colour COL on
    /// its path as SH says, drifting against it; the same rules as a body part's trail (`emit`). A chain not drawn last frame starts
    /// over; a frozen clock (a pause, a second call this frame) changes nothing.
    pub fn chain(&mut self, j: usize, pts: &[[f32; 3]], col: [f32; 3], clock: f32, sh: Shed) {
        if j >= CHAINS {
            return;
        }
        let pts = &pts[..pts.len().min(CS)];
        let rdt = clock - self.cclock[j];
        if rdt <= 0.0 {
            return;
        }
        if rdt < 0.1 {
            // owed: the points' travel past V_TRAIL over SPACING, at most PER_FRAME a point a frame (as many as before), but each flake
            // leaves from its own random place along the chain and along the way that place moved since the last frame, so they fill
            // the area the chain swept instead of a line per point (the user, 2026-12-20: 「你不要這樣讓顏料塊變成一條線一條線這樣分開來」)
            let n = pts.len();
            let mut owed = 0.0;
            let k0 = (sh.from * (n - 1) as f32).ceil() as usize;
            for (k, &p1) in pts.iter().enumerate().skip(k0) {
                let d = len([0, 1, 2].map(|c| p1[c] - self.cprev[j][k][c]));
                if d / rdt > V_TRAIL {
                    owed += d / sh.spacing;
                }
            }
            if owed <= 0.0 {
                self.cacc[j][0] = 0.0;
            }
            self.cacc[j][0] += if self.light { LIGHT_RATE * owed } else { owed };
            let n_this = f_min(self.cacc[j][0].floor(), (sh.per_frame as usize * (n - k0.min(n - 1))) as f32) as u32;
            self.cacc[j][0] = if n_this as usize == sh.per_frame as usize * (n - k0.min(n - 1)) { 0.0 } else { self.cacc[j][0] - n_this as f32 };
            let prev = self.cprev[j];
            let at = |l: &[[f32; 3]], x: f32| -> [f32; 3] {
                let k = (x as usize).min(n - 1);
                let k1 = (k + 1).min(n - 1);
                let f = x - k as f32;
                [0, 1, 2].map(|c| l[k][c] + (l[k1][c] - l[k][c]) * f)
            };
            for q in 0..n_this {
                self.flakes.n_emit = self.flakes.n_emit.wrapping_add(1);
                let ne = self.flakes.n_emit;
                let h = |r: f32| hash01(ne as f32 * 0.618 + (j * 31) as f32 + r, clock * 7.0 + q as f32 * 0.37 + r);
                // where it leaves along the chain (u 0 its first point .. 1 the tip, its last)
                let x = (sh.from + (1.0 - sh.from) * h(1.0)) * (n - 1) as f32;
                let u = if n > 1 { x / (n - 1) as f32 } else { 1.0 };
                let (p1, p0) = (at(pts, x), at(&prev[..n], x));
                let d = [0, 1, 2].map(|c| p1[c] - p0[c]);
                let sp = len(d) / rdt;
                if sp <= V_TRAIL {
                    continue; // (a slow stretch of the chain: nothing from here)
                }
                let back = unit([-d[0], -d[1], -d[2]]);
                // the chain's own line there as the spread across the path
                let along = unit([0, 1, 2].map(|c| at(pts, (x + 0.5).min((n - 1) as f32))[c] - at(pts, (x - 0.5).max(0.0))[c]));
                let perp = [0, 1, 2].map(|c| along[c] - back[c] * dot(along, back));
                let perp = if len(perp) > 0.1 { unit(perp) } else { unit(cross(back, [0.0, 1.0, 0.0])) };
                let nn = unit(cross(back, perp));
                let fdir = unit([0, 1, 2].map(|c| back[c] + perp[c] * 0.25 * (h(7.0) - 0.5)));
                let t = h(3.0);
                // a hanging chain's by place only, no randomness (the user, 2026-12-20: 「消失是先現出的顏料先消失，遠離尖端的消失速度再次
                // 加快」): 0.8 s at the tip, falling as the square of the way back to FROM, so the trail wears away in the order it was laid
                let life = if sh.tip {
                    let v = ((u - sh.from) / f_max(1e-3, 1.0 - sh.from)).clamp(0.0, 1.0);
                    0.4 * (0.02 + 0.98 * v * v)
                } else {
                    f_min(0.35, 0.1 + 0.01 * sp) * (0.8 + 0.4 * h(6.0))
                }; // (every chain's life halved: 「鏈上的粒子消失速度加倍」)
                let life = if self.light { f_min(life, LIGHT_LIFE) } else { life };
                let slot = self.flakes.slot();
                self.flakes.pool[slot] = Flake {
                    p: [0, 1, 2].map(|c| p0[c] + d[c] * t),
                    v: [0, 1, 2].map(|c| fdir[c] * sh.drift * f_min(1.0, 0.1 * sp) * (0.6 + 0.8 * h(2.0))),
                    dir: back,
                    n: nn,
                    col,
                    paints: None,
                    len: sh.size * 0.06 * (0.8 + 0.4 * h(4.0)),
                    wid: sh.size * (0.022 + 0.012 * h(5.0)),
                    age: 0.0,
                    life,
                    tail: if sh.tip { f_min(0.4 * life, 0.12) } else { 0.4 * life }, // (a short shrink: a clean edge where it wears away)
                    tw: 0.7 * (h(12.0) - 0.5),
                };
            }
        }
        self.cprev[j][..pts.len()].copy_from_slice(pts);
        self.cclock[j] = clock;
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn only_the_j_string_sheds_lightly() {
        assert_eq!(tier(Some(MoveClass::Na)), Trail::Light);
        for c in [Some(MoveClass::Ns), Some(MoveClass::As), Some(MoveClass::Sa), None] {
            assert_eq!(tier(c), Trail::Full);
        }
    }

    #[test]
    fn a_hitstop_rise_cuts_live_flakes_to_the_fade() {
        let mut f = Flakes::default();
        f.pool[0] = Flake {
            life: 1.0,
            tail: 0.4,
            age: 0.2,
            ..Flake::default()
        };
        f.pool[1] = Flake {
            life: 1.0,
            tail: 0.4,
            age: 0.95,
            ..Flake::default()
        }; // already in its last FADE: untouched
        f.stop(0);
        assert_eq!(f.pool[0].life, 1.0);
        f.stop(9); // a hit or a clash
        assert!((f.pool[0].life - (0.2 + FADE)).abs() < 1e-6);
        assert!((f.pool[0].tail - FADE).abs() < 1e-6); // full size now, shrinking to nothing over FADE
        assert_eq!(f.pool[1].life, 1.0);
        f.pool[0].life = 1.0;
        f.stop(8); // the same hitstop running down: no new cut
        assert_eq!(f.pool[0].life, 1.0);
    }
}
