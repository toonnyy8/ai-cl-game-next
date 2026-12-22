//! Rukia Kuchiki's Shikai looks (DUEL_RUKIA_CORE §11.2, §11.3, "Ribbon (look)"; zero per-frame heap allocations).
//! Bound in `kits::LOOKS`: RU-DRAW (Sode no Shirayuki's pommel ribbon), RU-BYAKURAI-LOOK, RU-SOKATSUI-LOOK, RU-RIKUJO-LOOK,
//! RU-TSUKISHIRO-LOOK, RU-PILLAR-LOOK, RU-HAKUREN-LOOK (the six hazard looks are fx.json's: `hz_fx`).
use crate::fx::hazard::HzBodies;
use crate::fx::shapes::{f_clamp, toon_a, toon_ribbon, Toon, INK, PAL_ASH};
use crate::fx::{f_hypot3, Ctx};
use crate::fxjson;
use crate::rig::{body_weapon_point, Mat4, NJ};
use duel_sim::components::{Hazard, HzData};
use duel_sim::ecs::Entity;
use duel_sim::math::{f_abs, f_cos, f_max, f_min, f_sin, fwd_x, fwd_z};
use duel_sim::state::Match;

// ---------------------------------------------------------------- Sode no Shirayuki's ribbon (DEVLOG §909)

/// The ribbon's segments, its rest length (m), its half-widths at the pommel and the tail, where it is tied (along the blade's axis:
/// the pommel cap ends at mesh y -0.257), the anchor's low-pass time (s), the trailing gain on the anchor's motion and its cap (m).
pub const RIB_N: usize = 8;
const RIB_LEN: f32 = 0.8;
const RIB_W: [f32; 2] = [0.026, 0.008];
const RIB_TIED: f32 = -0.25;
const RIB_TAU: f32 = 0.4;
const RIB_GAIN: f32 = 7.0;
const RIB_CAP: f32 = 0.5;

/// One side's ribbon: its points from the pommel to the tail and the anchor's low-pass (cosmetic state, never read by the sim).
#[derive(Clone, Copy, Debug, Default)]
pub struct RibbonTrail {
    pub p: [[f32; 3]; RIB_N + 1],
    pub lp: [f32; 3],
    pub live: bool,
    /// The updraft (0..1) asked for this drawing (cines.json `ribbon_lift`); one-shot: the next drawing must ask again.
    pub lift: f32,
}

/// Both sides' ribbons (`KitState.ru`).
pub type RuLook = [RibbonTrail; 2];

/// The ribbon's rest point at S (0 the pommel .. 1 the tail): a short rise along the hilt AXIS and toward her BACK, then a fall.
fn rib_rest(a: [f32; 3], axis: [f32; 3], back: [f32; 3], s: f32) -> [f32; 3] {
    let l = RIB_LEN * s;
    [0, 1, 2].map(|j| a[j] + l * (0.3 * axis[j] + 0.3 * back[j]) - if j == 1 { 0.9 * l * s } else { 0.0 })
}

/// One step of the ribbon (pure but for R): the tail trails the anchor's motion (its high-pass, x -GAIN, capped), each point eases to
/// its target slower toward the tail (a lag, not simulated cloth), and no segment stretches past 1.25 of its rest length.
pub fn ribbon_step(r: &mut RibbonTrail, a: [f32; 3], axis: [f32; 3], back: [f32; 3], lift: f32, dt: f32) {
    if !r.live || f_hypot3(a[0] - r.p[0][0], a[1] - r.p[0][1], a[2] - r.p[0][2]) > 1.0 {
        r.lp = a;
        for (i, p) in r.p.iter_mut().enumerate() {
            *p = rib_rest(a, axis, back, i as f32 / RIB_N as f32);
        }
        r.live = true;
        return;
    }
    let dt = f_clamp(dt, 0.0, 0.05);
    let kl = f_min(1.0, dt / RIB_TAU);
    let mut hp = [0.0f32; 3];
    for j in 0..3 {
        r.lp[j] += (a[j] - r.lp[j]) * kl;
        hp[j] = -RIB_GAIN * (a[j] - r.lp[j]);
    }
    let hl = f_hypot3(hp[0], hp[1], hp[2]);
    if hl > RIB_CAP {
        hp = hp.map(|x| x * (RIB_CAP / hl));
    }
    r.p[0] = a;
    let smax = 1.25 * RIB_LEN / RIB_N as f32;
    for i in 1..=RIB_N {
        let s = i as f32 / RIB_N as f32;
        let mut t = rib_rest(a, axis, back, s);
        // the updraft: the fall turned into a climb, curling over toward her back at the tail
        t[1] += lift * RIB_LEN * s * (0.9 * s + 0.9);
        t[0] += lift * RIB_LEN * 0.3 * s * s * back[0];
        t[2] += lift * RIB_LEN * 0.3 * s * s * back[2];
        let k = f_min(1.0, (30.0 - 24.0 * s) * dt);
        let q = r.p[i - 1];
        let mut p = [0, 1, 2].map(|j| r.p[i][j] + (t[j] + s * hp[j] - r.p[i][j]) * k);
        let (dx, dy, dz) = (p[0] - q[0], p[1] - q[1], p[2] - q[2]);
        let d = f_hypot3(dx, dy, dz);
        if d > smax {
            p = [q[0] + dx * (smax / d), q[1] + dy * (smax / d), q[2] + dz * (smax / d)];
        }
        p[1] = f_max(p[1], 0.02);
        r.p[i] = p;
    }
}

/// The ribbon's anchor (the pommel) and the hilt's outward axis from the posed joints.
pub fn ribbon_anchor(jm: &[Mat4; NJ]) -> ([f32; 3], [f32; 3]) {
    let (a, b) = (body_weapon_point(jm, RIB_TIED), body_weapon_point(jm, 0.0));
    let (dx, dy, dz) = (a[0] - b[0], a[1] - b[1], a[2] - b[2]);
    let l = f_max(1e-4, f_hypot3(dx, dy, dz));
    (a, [dx / l, dy / l, dz / l])
}

/// `RU-DRAW` (the kit's `:draw`): step side SIDE's ribbon from the posed model and draw it as tapered paper-white ink strokes, one
/// TOON-RIBBON per segment (each 8 % long so the joints overlap), the load drying from 1 at the pommel to 0.5 at the tail.
pub fn ru_draw(c: &mut Ctx, r: &mut RibbonTrail, jm: &[Mat4; NJ], yaw: f32, rdt: f32) {
    let (a, axis) = ribbon_anchor(jm);
    let lift = std::mem::take(&mut r.lift);
    ribbon_step(r, a, axis, [-fwd_x(yaw), 0.0, -fwd_z(yaw)], lift, rdt);
    let pk = toon_a(INK + PAL_ASH, 0.9);
    for i in 0..RIB_N {
        let (s0, s1) = (i as f32 / RIB_N as f32, (i + 1) as f32 / RIB_N as f32);
        let (p, q) = (r.p[i], r.p[i + 1]);
        let d = [0, 1, 2].map(|j| 1.08 * (q[j] - p[j]));
        let w = |s: f32| RIB_W[0] + (RIB_W[1] - RIB_W[0]) * s;
        toon_ribbon(c, p, d, w(s0), w(s1), &Toon { heat: [1.0 - 0.5 * s0, 1.0 - 0.5 * s1], wob: 0.12, segs: 1, ..Toon::new(-811.0, pk) });
    }
}

// ---------------------------------------------------------------- the Bankai's cloth (DUEL_RUKIA_CORE §18.8)
// The 白霞罸 kimono is drawn as cosmetic cloth on the posed body (the old `ru-bk-gore` / `ru-bk-sleeve` of the Lisp, as camera-facing
// toon strips): a bell of GORES hinged round the waist and opened by the hem spring (`hem.rs`, Yamamoto's and Ichigo's), two knee-long
// SLEEVE panels hanging from the forearms (damped pendulums), and three RIBBONS from the bow at her back (verlet chains on the plaza).
// A look: no random number, the sim reads none of it, no heap (fixed arrays).
pub const GORES: usize = 8;
const GORE_LEN: f32 = 0.9;
const GORE_W: [f32; 2] = [0.06, 0.125];
const GORE_HINGE: [f32; 2] = [-0.03, 0.15];
const GORE_REST: f32 = 0.1;
const GORE_FLARE: f32 = 1.6;
const SLEEVE_DROP: f32 = 0.56;
const SLEEVE_HALF_W: f32 = 0.135;
const SLEEVE_MID: f32 = 0.12;
const SLEEVE_KEEP: f32 = 0.959; // (0.92 a step at ~60 Hz; per 1/120 s substep since the fixed step: 0.92^0.5)
const LOWER_ARM: [usize; 2] = [7, 12];
pub const BK_RIB_N: usize = 10;
const BK_RIB_SEG: f32 = 0.22;
const BK_RIB_W: f32 = 0.03;
const BK_RIB_DRAG: f32 = 0.03;
const BK_RIB_PINS: [[f32; 3]; 3] = [[-0.07, 0.08, 0.15], [0.0, 0.05, 0.16], [0.07, 0.08, 0.15]];
const FLOOR: f32 = 0.03;
/// The cloth's fixed substep (s). Verlet keeps the last step's displacement as the velocity, so a substep that changes length (the
/// browser's frame dt jitters around 16.7 ms and `floor(0.999 + 60 dt)` flipped between 1 and 2 substeps) pumps energy in: the
/// ribbons bounced on the page (the user, 2026-12-20: 「卍解後的緞帶一直來回彈」). A time accumulator steps at this fixed length.
const CLOTH_SUB: f32 = 1.0 / 120.0;
/// At most this many substeps a frame (a long hitch drops the rest of the time, not the cloth's stability).
const CLOTH_MAX_SUBS: u32 = 8;

/// The fixed substeps owed after a frame of DT, from the accumulator ACC (kept below one substep).
fn cloth_subs(acc: &mut f32, dt: f32) -> u32 {
    *acc += f_max(0.0, dt);
    let mut n = 0;
    while *acc >= CLOTH_SUB && n < CLOTH_MAX_SUBS {
        *acc -= CLOTH_SUB;
        n += 1;
    }
    if n == CLOTH_MAX_SUBS {
        *acc = 0.0;
    }
    n
}

/// One chain: a point's position and its last (verlet), the pin first.
#[derive(Clone, Copy, Debug, Default)]
pub struct Chain {
    pub p: [[f32; 6]; BK_RIB_N + 1],
    pub live: bool,
    /// Time not yet stepped (s), below one `CLOTH_SUB`.
    pub acc: f32,
}

/// One side's Bankai cloth state: the hem spring (hem.rs's layout), the sleeves' feet (x y z, last x y z, primed) and the ribbons.
#[derive(Clone, Copy, Debug, Default)]
pub struct BkCloth {
    pub hem: [f32; 16],
    pub pend: [[f32; 8]; 2],
    pub rib: [Chain; 3],
}

fn col(m: &Mat4, k: usize) -> [f32; 3] {
    [m[4 * k], m[4 * k + 1], m[4 * k + 2]]
}

/// One verlet substep of a chain pinned at PIN: gravity, drag, three length passes, the plaza (a point on it loses half its speed).
fn chain_step(ch: &mut Chain, pin: [f32; 3], back: [f32; 3], dt: f32) {
    if !ch.live || f_hypot3(pin[0] - ch.p[0][0], pin[1] - ch.p[0][1], pin[2] - ch.p[0][2]) > 1.5 {
        for (i, q) in ch.p.iter_mut().enumerate() {
            let d = 0.9 * BK_RIB_SEG * i as f32;
            let at = [pin[0] + back[0] * d, if i == 0 { pin[1] } else { FLOOR }, pin[2] + back[2] * d];
            *q = [at[0], at[1], at[2], at[0], at[1], at[2]];
        }
        ch.live = true;
        return;
    }
    let n = cloth_subs(&mut ch.acc, dt);
    let sdt = CLOTH_SUB;
    let keep = 1.0 - BK_RIB_DRAG * 60.0 * sdt;
    ch.p[0][..3].copy_from_slice(&pin);
    for _ in 0..n {
        ch.p[0][..3].copy_from_slice(&pin);
        for q in ch.p.iter_mut().skip(1) {
            for j in 0..3 {
                let x = q[j];
                q[j] += keep * (x - q[3 + j]);
                q[3 + j] = x;
            }
            q[1] -= 9.8 * sdt * sdt;
        }
        // Symmetric length passes (each segment's error split between its ends; the pin never moves). The old one-sided pass dragged
        // each point to its parent, and verlet kept that drag as speed: the chain overshot and swung for ever.
        for _ in 0..4 {
            for i in 1..=BK_RIB_N {
                let (a, b) = (ch.p[i - 1], ch.p[i]);
                let (dx, dy, dz) = (b[0] - a[0], b[1] - a[1], b[2] - a[2]);
                let l = f_max(1e-5, f_hypot3(dx, dy, dz));
                let e = (l - BK_RIB_SEG) / l;
                let (wa, wb) = if i == 1 { (0.0, 1.0) } else { (0.5, 0.5) };
                for (j, d) in [dx, dy, dz].into_iter().enumerate() {
                    ch.p[i - 1][j] += wa * e * d;
                    ch.p[i][j] -= wb * e * d;
                }
            }
            for q in ch.p.iter_mut().skip(1) {
                if q[1] < FLOOR {
                    q[1] = FLOOR;
                    for j in [0, 2] {
                        q[3 + j] = q[j] - 0.5 * (q[j] - q[3 + j]);
                    }
                }
            }
        }
    }
}

/// One step of the sleeve at joint J's pendulum: its foot hangs SLEEVE_DROP (x the body scale) from the forearm's middle. Returns
/// (middle, foot).
fn pend_step(st: &mut [f32; 8], jm: &[Mat4; NJ], j: usize, dt: f32) -> ([f32; 3], [f32; 3]) {
    let ax = col(&jm[j], 1);
    let s = f_max(1e-5, f_hypot3(ax[0], ax[1], ax[2]));
    let len = s * SLEEVE_DROP;
    let mid = [0, 1, 2].map(|k| jm[j][12 + k] - SLEEVE_MID * ax[k]);
    let fix = |st: &mut [f32; 8]| {
        let d = [0, 1, 2].map(|k| st[k] - mid[k]);
        let l = f_max(1e-5, f_hypot3(d[0], d[1], d[2]));
        for k in 0..3 {
            st[k] = mid[k] + len * d[k] / l;
        }
    };
    let far = f_hypot3(st[0] - mid[0], st[1] - mid[1], st[2] - mid[2]) > 3.0 * len;
    if st[6] < 0.5 || far {
        *st = [mid[0], mid[1] - len, mid[2], mid[0], mid[1] - len, mid[2], 1.0, 0.0];
    }
    if dt > 0.0 {
        let mut acc = st[7];
        let n = cloth_subs(&mut acc, dt);
        st[7] = acc;
        let sdt = CLOTH_SUB;
        for _ in 0..n {
            for k in 0..3 {
                let x = st[k];
                st[k] += SLEEVE_KEEP * (x - st[3 + k]);
                st[3 + k] = x;
            }
            st[1] -= 9.8 * sdt * sdt;
            fix(st);
        }
    }
    fix(st);
    (mid, [st[0], st[1], st[2]])
}

/// The Bankai's cloth for one side from the posed joints (the pelvis swing is not applied: the hem spring only follows the obi).
pub fn bk_cloth(c: &mut Ctx, cl: &mut BkCloth, jm: &mut [Mat4; NJ], hem: &super::hem::HemKnobs, clock: f32, rdt: f32) {
    let pk = toon_a(INK + PAL_ASH, 1.0);
    let paper = |seed: f32, h: f32| Toon { heat: [h, h], wob: 0.05, segs: 1, ..Toon::new(seed, pk) };
    super::hem::hem_pose(jm, &mut cl.hem, 0, false, clock);
    super::hem::hem_step(&mut cl.hem, 0, rdt, hem);
    let (px, py, pz) = (col(&jm[0], 0), col(&jm[0], 1), col(&jm[0], 2));
    let o = [jm[0][12], jm[0][13], jm[0][14]];
    let lag = cl.hem[8];
    for i in 0..GORES {
        let a = lag + 6.2831855 / GORES as f32 * i as f32;
        let (sa, ca) = (f_sin(a), f_cos(a));
        let phi = f_clamp(GORE_REST + GORE_FLARE * f_abs(lag) + cl.hem[6] * sa + cl.hem[4] * ca, 0.0, 1.15);
        let (sp, cp) = (f_sin(phi), f_cos(phi));
        let r = [0, 1, 2].map(|k| sa * px[k] + ca * pz[k]);
        let hinge = [0, 1, 2].map(|k| o[k] + GORE_HINGE[0] * py[k] + GORE_HINGE[1] * r[k]);
        let down = [0, 1, 2].map(|k| GORE_LEN * (-cp * py[k] + sp * r[k]));
        let s = f_hypot3(py[0], py[1], py[2]);
        toon_ribbon(c, hinge, down, GORE_W[0] * s, GORE_W[1] * s, &paper(-821.0 - i as f32, 1.0));
    }
    for (side, &j) in LOWER_ARM.iter().enumerate() {
        let (mid, foot) = pend_step(&mut cl.pend[side], jm, j, rdt);
        let s = f_hypot3(jm[j][4], jm[j][5], jm[j][6]);
        let d = [0, 1, 2].map(|k| foot[k] - mid[k]);
        toon_ribbon(c, mid, d, SLEEVE_HALF_W * s, SLEEVE_HALF_W * s * 1.05, &paper(-831.0 - side as f32, 0.9));
    }
    let hz = f_hypot3(pz[0], 0.0, pz[2]);
    let back = if hz > 1e-4 { [pz[0] / hz, 0.0, pz[2] / hz] } else { [0.0, 0.0, -1.0] };
    for (b, pin) in BK_RIB_PINS.iter().enumerate() {
        let at = [0, 1, 2].map(|k| o[k] + pin[0] * px[k] + pin[1] * py[k] + pin[2] * pz[k]);
        chain_step(&mut cl.rib[b], at, back, f_clamp(rdt, 0.0, 0.05));
        for i in 0..BK_RIB_N {
            let (p, q) = (cl.rib[b].p[i], cl.rib[b].p[i + 1]);
            let d = [0, 1, 2].map(|k| 1.08 * (q[k] - p[k]));
            let h = 1.0 - 0.4 * i as f32 / BK_RIB_N as f32;
            toon_ribbon(c, [p[0], p[1], p[2]], d, BK_RIB_W, BK_RIB_W * 0.9, &paper(-841.0 - b as f32, h));
        }
    }
}

fn is_frost(hz: &Hazard) -> bool {
    matches!(hz.data, HzData::Ru(r) if r.frost != 0)
}

/// Her hazard looks are data (fx.json, docs/style/FX_JSON.md): the effect NAME played at HZ with the kit's one variable, `frost`.
fn hz_fx(c: &mut Ctx, name: &str, hz: &Hazard) {
    let mut env = fxjson::hazard_env(hz);
    env.0[fxjson::FROST] = is_frost(hz) as i32 as f32;
    fxjson::play_hz(c, name, env);
}

macro_rules! hz_look {
    ($(#[$m:meta])* $f:ident, $name:literal) => {
        $(#[$m])*
        pub fn $f(c: &mut Ctx, _: &mut HzBodies, _: &Match, hz: &Hazard, _: &dyn Fn(Entity) -> [f32; 3], _: f32) {
            hz_fx(c, $name, hz)
        }
    };
}

hz_look!(/// `RU-BYAKURAI-LOOK`: thin pale-blue (or ice-white) lightning beam along the wave's heading.
    hz_byakurai, "ru-byakurai");
hz_look!(/// `RU-SOKATSUI-LOOK`: blue kidō flame cone burst in front of her palm.
    hz_sokatsui, "ru-sokatsui");
hz_look!(/// `RU-RIKUJO-LOOK`: warning mark during delay, then six rods of light (or frost) snapping around the target.
    hz_rikujo, "ru-rikujo");
hz_look!(/// `RU-TSUKISHIRO-LOOK`: persistent pale-white frost ring drawn on the ground under the opponent.
    hz_tsukishiro, "ru-tsukishiro");
hz_look!(/// `RU-PILLAR-LOOK`: tall pillar of light/ice rising out of the 月白 circle.
    hz_pillar, "ru-pillar");
hz_look!(/// `RU-HAKUREN-LOOK`: expanding white-cyan cold fan wave sweeping across the arena.
    hz_hakuren, "ru-hakuren");

/// `victim-draw` RU-RIME: the frost layers she has put on him, and their shards when an AS bursts them (DUEL_RUKIA_CORE §19).
pub fn rime(c: &mut Ctx, m: &duel_sim::state::Match, att: duel_sim::ecs::Entity, e: duel_sim::ecs::Entity, samples: &[Vec<[f32; 9]>], jm: &[Mat4; NJ]) {
    let Some(r) = duel_sim::rukia::state::ru_ref(m, att) else { return };
    let (at, seed) = (duel_sim::fighter::pos_of(m, e), e.0 as f32);
    super::flakes::rime(c.out, c.fx.paint_mesh, samples, jm, at[1], r.frost.max(0) as usize, seed);
    if r.burst_n > 0 {
        super::flakes::rime_burst(c.out, c.fx.paint_mesh, at, r.burst_n as usize, (m.match_tick - r.burst_t) as f32 / 60.0, r.burst_t as f32);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::anim::{sample, Pose, POSE_N};
    use crate::rig::{pose_fk, Proportions};

    /// Stance 3 (`ru-s-stance-3`, blade point-down, the pommel circling a few cm) played three times at 60 Hz: over the last loop the
    /// ribbon's tail sweeps a loop many times the pommel's (both horizontal axes and the height), and stays finite.
    /// DUEL_RUKIA_CORE §18.8: a ribbon chain pinned at a moving point keeps its segment lengths and never sinks under the plaza.
    #[test]
    fn bankai_ribbon_chain_stays_finite_on_the_plaza() {
        let mut ch = Chain::default();
        for f in 0..600 {
            let x = 3.0 * (f as f32 / 60.0 * 2.0).sin();
            chain_step(&mut ch, [x, 1.0, 0.0], [0.0, 0.0, 1.0], 1.0 / 60.0);
        }
        for q in &ch.p {
            assert!(q[..3].iter().all(|v| v.is_finite()) && q[1] >= FLOOR - 1e-4);
        }
        let seg = f_hypot3(ch.p[3][0] - ch.p[2][0], ch.p[3][1] - ch.p[2][1], ch.p[3][2] - ch.p[2][2]);
        assert!((seg - BK_RIB_SEG).abs() < 0.05, "segment {seg}");
    }

    /// The page's frame dt jitters around 16.7 ms: with a still pin the ribbons settle and stay still (they bounced while the substep
    /// count followed dt: 「卍解後的緞帶一直來回彈」, 2026-12-20).
    #[test]
    fn bankai_ribbon_settles_under_a_jittery_frame_rate() {
        let mut ch = Chain::default();
        let mut motion = 0.0f32;
        for f in 0..360 {
            let dt = if f % 2 == 0 { 0.0165 } else { 0.0169 } + if f % 7 == 0 { 0.0167 } else { 0.0 };
            let before = ch.p;
            chain_step(&mut ch, [0.0, 1.0, 0.0], [0.0, 0.0, 1.0], dt);
            if f >= 180 {
                let m = (1..=BK_RIB_N).map(|i| f_hypot3(ch.p[i][0] - before[i][0], ch.p[i][1] - before[i][1], ch.p[i][2] - before[i][2]));
                motion = motion.max(m.fold(0.0, f32::max));
            }
        }
        assert!(motion < 0.002, "the ribbon still moves {motion} m a frame after 3 s");
        let mut st = [0.0f32; 8];
        let mut jm: [Mat4; NJ] = [[0.0; 16]; NJ];
        for m in jm.iter_mut() {
            *m = [1.0, 0.0, 0.0, 0.0, 0.0, 1.0, 0.0, 0.0, 0.0, 0.0, 1.0, 0.0, 0.0, 1.2, 0.0, 1.0];
        }
        let mut last = [0.0f32; 3];
        let mut sleeve = 0.0f32;
        for f in 0..360 {
            let dt = if f % 2 == 0 { 0.0165 } else { 0.0169 };
            let (_, foot) = pend_step(&mut st, &jm, LOWER_ARM[0], dt);
            if f >= 180 {
                sleeve = sleeve.max(f_hypot3(foot[0] - last[0], foot[1] - last[1], foot[2] - last[2]));
            }
            last = foot;
        }
        assert!(sleeve < 0.002, "the sleeve still moves {sleeve} m a frame after 3 s");
    }

    #[test]
    fn stance_3_loops_the_ribbon() {
        let d = duel_data::Data::embedded();
        let (body, clip) = (&d.bodies["rukia"], &d.clips["ru-s-stance-3"]);
        let props = Proportions::of(&d.rig, body);
        let (mut pose, mut jm): (Pose, [Mat4; NJ]) = ([0.0; POSE_N], [[0.0; 16]; NJ]);
        let mut r = RibbonTrail::default();
        let n = (clip.dur * 60.0) as usize;
        let (mut lo, mut hi, mut alo, mut ahi) = ([f32::MAX; 3], [f32::MIN; 3], [f32::MAX; 3], [f32::MIN; 3]);
        for f in 0..3 * n {
            sample(clip, (f % n) as f32 / 60.0, d.rig.key_ease as u8, &mut pose);
            pose_fk(&pose, &props, 0.0, 0.0, 0.0, 0.0, body.scale, body.hunch, &mut jm);
            let (a, axis) = ribbon_anchor(&jm);
            ribbon_step(&mut r, a, axis, [0.0, 0.0, -1.0], 0.0, 1.0 / 60.0);
            if f >= 2 * n {
                for j in 0..3 {
                    (lo[j], hi[j]) = (lo[j].min(r.p[RIB_N][j]), hi[j].max(r.p[RIB_N][j]));
                    (alo[j], ahi[j]) = (alo[j].min(a[j]), ahi[j].max(a[j]));
                }
            }
        }
        let (tail, anchor) = ([0, 1, 2].map(|j| hi[j] - lo[j]), [0, 1, 2].map(|j| ahi[j] - alo[j]));
        println!("stance 3: the pommel's extent {anchor:?} m, the tail's {tail:?} m");
        assert!(tail.iter().all(|x| x.is_finite()));
        assert!(tail[0] > 0.12 && tail[2] > 0.12, "the tail loops in both horizontal axes: {tail:?}");
        assert!(tail[0] > 2.0 * anchor[0] && tail[2] > 2.0 * anchor[2], "the loop is larger than the pommel's: {tail:?} vs {anchor:?}");
    }
}
