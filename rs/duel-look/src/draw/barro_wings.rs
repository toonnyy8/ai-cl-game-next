//! Lille's awakened wings in paint flakes (DUEL_LILLE_CORE R10, the user, 2026-12-25: 「然後覺醒後的羽翼我希望能改成顏料片的形式展現」):
//! eight blades, each a chain of three segments that lags its root (so a step or a swing bends them), its flakes streaming from the root
//! to the tip along a rippling spine (R12: 「利捷的翅膀要是流動的顏料片」), the trailing ones peeling off, three round holes they part round. A loaded wing is bright with its holes lit,
//! a spent one thin and dark. The front pair ends at the rig's hands (the strike points the FK test reads); the others close in on
//! them through a strike and open again. Also his halo. Cosmetic; no random stream, no heap.
use crate::fx::paint::lay_flake;
use crate::fx::shapes::{f_clamp, fx_star, hash01, PAL_HIT};
use crate::fx::{f_hypot3, Ctx};
use crate::rig::{joint_point, Mat4, NJ};
use duel_sim::math::{f_cos, f_max, f_min, f_sin, fwd_x, fwd_z};

const CHEST: usize = 2;
const HEAD: usize = 4;
const HANDS: [usize; 2] = [8, 13];
const SEGS: usize = 3;
const FLAKES: usize = 64;
/// The stream: blade lengths a second at rest, and how far past its tip a flake goes before it is gone.
const FLOW: f32 = 0.42;
const PAST: f32 = 0.16;

/// A blade: the angle over the level (degrees), length (m), sweep back (0 straight out .. 1 straight back), its sway's phase, and
/// whether its tip is the rig's hand.
struct Blade(f32, f32, f32, f32, bool);
/// Jilliel's four a side (the old `*LB-WINGS-JL*` fan) and the owl's (longer, the claws its hands).
const JILLIEL: [Blade; 4] = [Blade(46.0, 1.65, 0.42, 0.0, false), Blade(16.0, 1.80, 0.34, 1.1, false), Blade(-14.0, 1.60, 0.10, 0.5, true), Blade(-42.0, 1.50, 0.30, 2.6, false)];
const OWL: [Blade; 4] = [Blade(52.0, 1.95, 0.40, 0.7, false), Blade(26.0, 2.10, 0.34, 1.8, false), Blade(2.0, 1.95, 0.36, 3.1, false), Blade(-24.0, 1.75, 0.45, 2.2, false)];

/// The blade's half-widths (leading, trailing) at U of its length, x its length (the old outline), and its three holes (u, radius).
fn width(u: f32) -> (f32, f32) {
    const T: [(f32, f32, f32); 7] = [(0.0, 0.03, 0.03), (0.08, 0.06, 0.07), (0.2, 0.10, 0.12), (0.5, 0.13, 0.155), (0.8, 0.08, 0.10), (0.91, 0.042, 0.05), (1.0, 0.0, 0.0)];
    let i = T.iter().rposition(|r| r.0 <= u).unwrap_or(0).min(T.len() - 2);
    let f = (u - T[i].0) / (T[i + 1].0 - T[i].0);
    (T[i].1 + f * (T[i + 1].1 - T[i].1), T[i].2 + f * (T[i + 1].2 - T[i].2))
}
const HOLES: [(f32, f32); 3] = [(0.2, 0.05), (0.5, 0.058), (0.79, 0.042)];

/// A form's paints: the blade, its shade, its bright edge; a spent blade's; the glow.
pub struct WingPaint {
    pub cols: [[f32; 3]; 3],
    pub spent: [f32; 3],
    pub glow: f32,
}
pub const JADE: WingPaint = WingPaint { cols: [[0.55, 0.74, 0.63], [0.36, 0.54, 0.45], [0.90, 0.96, 0.92]], spent: [0.30, 0.42, 0.37], glow: 0.22 };
pub const GOLD: WingPaint = WingPaint { cols: [[0.82, 0.67, 0.36], [0.60, 0.46, 0.22], [1.0, 0.95, 0.80]], spent: [0.46, 0.38, 0.24], glow: 0.25 };

/// Both sides' wing chains: per blade its three joints past the root (cosmetic state).
#[derive(Clone, Copy, Debug, Default)]
pub struct Wings {
    p: [[[f32; 3]; SEGS]; 8],
    /// How far the stream has run (blade lengths): a strike or a shot runs it faster.
    flow: f32,
    live: bool,
}

/// What the wings do this drawing.
pub struct WingPose {
    pub owl: bool,
    /// The bright blades (a pip a blade).
    pub loaded: i64,
    /// 0 the open fan .. 1 every tip at the strike point.
    pub strike: f32,
    /// The fan thrown wide and forward (the judgement, the volley).
    pub spread: f32,
    /// A shot this many frames ago (its holes flash), or a large number.
    pub shot: f32,
    pub alpha: f32,
    /// How far each pair has poured out (the awakening), 0 none .. 1 whole.
    pub grow: [f32; 4],
}

fn unit(v: [f32; 3]) -> [f32; 3] {
    let l = f_max(1e-5, f_hypot3(v[0], v[1], v[2]));
    v.map(|x| x / l)
}
fn cross(a: [f32; 3], b: [f32; 3]) -> [f32; 3] {
    [a[1] * b[2] - a[2] * b[1], a[2] * b[0] - a[0] * b[2], a[0] * b[1] - a[1] * b[0]]
}

/// Step and draw the eight blades of the fighter posed at JM facing YAW, RDT seconds on.
pub fn wings(c: &mut Ctx, st: &mut Wings, jm: &[Mat4; NJ], yaw: f32, wp: &WingPose, rdt: f32) {
    let (fwd, right) = ([fwd_x(yaw), 0.0, fwd_z(yaw)], [f_cos(yaw), 0.0, -f_sin(yaw)]);
    let (table, paint) = if wp.owl { (&OWL, &GOLD) } else { (&JILLIEL, &JADE) };
    let hands = HANDS.map(|h| joint_point(&jm[h], [0.0; 3]));
    let hit = [0, 1, 2].map(|j| 0.5 * (hands[0][j] + hands[1][j]) + 0.35 * fwd[j]);
    let dt = f_clamp(rdt, 0.0, 0.05);
    st.flow += dt * FLOW * (1.0 + 1.6 * wp.strike + 0.8 * wp.spread + 2.0 * f_max(0.0, 1.0 - wp.shot / 12.0));
    for i in 0..8 {
        let (b, s) = (&table[i / 2], if i % 2 == 0 { 1.0f32 } else { -1.0 });
        let root = joint_point(&jm[CHEST], [0.09 * s, 0.22 - 0.05 * (i / 2) as f32, 0.17]);
        // the resting line: out to the side, up by its angle, swept back; swaying on its own phase
        let sway = 0.05 * f_sin(2.0 * c.clock + b.3 + 0.8 * s);
        let up = (b.0 + 14.0 * wp.spread).to_radians() + sway;
        let sweep = b.2 * (1.0 - 1.5 * wp.spread);
        let d = unit([0, 1, 2].map(|j| f_cos(up) * (s * right[j] * (1.0 - 0.5 * sweep) - sweep * fwd[j]) + if j == 1 { f_sin(up) } else { 0.0 }));
        let mut tip = [0, 1, 2].map(|j| root[j] + b.1 * d[j]);
        if b.4 {
            tip = hands[(s < 0.0) as usize];
        } else if wp.strike > 0.0 {
            // the others ring the strike point, a little apart
            let an = 0.785 * i as f32;
            let k = wp.strike;
            let q = [0, 1, 2].map(|j| hit[j] + 0.24 * (f_cos(an) * right[j] + if j == 1 { f_sin(an) } else { 0.0 }));
            tip = [0, 1, 2].map(|j| tip[j] + k * (q[j] - tip[j]));
        }
        // the chain: each joint eases to its place on the line, the tip slowest, so the blade trails its root
        let ch = &mut st.p[i];
        let far = f_hypot3(ch[0][0] - root[0], ch[0][1] - root[1], ch[0][2] - root[2]) > 2.5;
        for (n, q) in ch.iter_mut().enumerate() {
            let u = (n + 1) as f32 / SEGS as f32;
            // (bowed outward and up at the middle, straight in a strike)
            let bow = 0.13 * f_sin(std::f32::consts::PI * u) * b.1 * (1.0 - wp.strike);
            let t = [0, 1, 2].map(|j| root[j] + u * (tip[j] - root[j]) + if j == 1 { bow } else { -0.5 * bow * fwd[j] });
            let rate = if b.4 { 60.0 } else { 26.0 - 13.0 * u + 30.0 * wp.strike };
            let k = if !st.live || far { 1.0 } else { f_min(1.0, rate * dt) };
            for j in 0..3 {
                q[j] += (t[j] - q[j]) * k;
            }
        }
        blade(c, root, ch, s, paint, (i as i64) < wp.loaded, wp, i as f32, fwd, st.flow, b.4, wp.grow[i / 2]);
    }
    st.live = true;
}

/// Where an awakened form's lines leave from: before his hands.
pub fn line_from(jm: &[Mat4; NJ], yaw: f32) -> [f32; 3] {
    let h = HANDS.map(|h| joint_point(&jm[h], [0.0; 3]));
    let c = joint_point(&jm[CHEST], [0.0, 0.1, 0.0]);
    [c[0] + 0.9 * fwd_x(yaw), 0.5 * (0.5 * (h[0][1] + h[1][1]) + c[1]), c[2] + 0.9 * fwd_z(yaw)]
}

/// One blade along ROOT and its three joints.
#[allow(clippy::too_many_arguments)]
fn blade(c: &mut Ctx, root: [f32; 3], ch: &[[f32; 3]; SEGS], s: f32, ps: &WingPaint, lit: bool, wp: &WingPose, seed: f32, fwd: [f32; 3], flow: f32, held: bool, grow: f32) {
    if grow <= 0.0 {
        return;
    }
    let line = |u: f32| -> [f32; 3] {
        let x = f_clamp(u, 0.0, 1.0) * SEGS as f32;
        let n = (x as usize).min(SEGS - 1);
        let (a, b) = (if n == 0 { root } else { ch[n - 1] }, ch[n]);
        [0, 1, 2].map(|j| a[j] + (x - n as f32) * (b[j] - a[j]))
    };
    let tip = ch[SEGS - 1];
    let len = f_max(0.2, f_hypot3(tip[0] - root[0], tip[1] - root[1], tip[2] - root[2]));
    // the blade's plane: its length and the way down off it, so the fan reads from behind and from the side
    let ax = unit([0, 1, 2].map(|j| tip[j] - root[j]));
    let face = unit(cross(ax, unit([0.35 * s * fwd[0], -1.0, 0.35 * s * fwd[2]])));
    let across = unit(cross(face, ax)); // (toward the trailing edge)
    // a wave running down the spine with the stream (none at a held tip: it is the strike point)
    let ripple = 0.05 * len * (1.0 - 0.8 * wp.strike);
    let at = |u: f32| -> [f32; 3] {
        let env = if held { 4.0 * f_clamp(u, 0.0, 1.0) * f_max(0.0, 1.0 - u) } else { f_min(1.0, 1.4 * u) };
        let w = 6.3 * (0.9 * u - 1.5 * flow) + 1.7 * seed;
        let (p, o, q) = (line(u), ripple * env * f_sin(w), 0.6 * ripple * env * f_cos(w));
        [0, 1, 2].map(|j| p[j] + o * across[j] + q * face[j] + f_max(0.0, u - 1.0) * len * ax[j])
    };
    let flash = f_max(0.0, 1.0 - wp.shot / 8.0);
    let n = if lit { FLAKES } else { FLAKES * 3 / 5 };
    let span = if held { 1.0 } else { 1.0 + PAST };
    for i in 0..n {
        let h = |j: f32| hash01(i as f32 * 5.71 + j, 40.0 + seed);
        // it runs from the root to the tip and starts again, each at its own pace
        let u = span * ((i as f32 + 0.8 * h(1.0)) / n as f32 + flow * (0.8 + 0.4 * h(10.0))).fract();
        let (wl, wt) = width(f_min(u, 0.93));
        // V across: -1 the leading edge .. 1 the trailing one, three rows, weaving a little as it runs
        let v = ((i % 3) as f32 - 1.0) * 0.72 + 0.35 * (h(2.0) - 0.5) + 0.12 * f_sin(9.0 * u + 6.3 * h(3.0));
        let o = if v < 0.0 { v * wl } else { v * wt };
        // (the stream parts round a hole: a flake thins as it meets one)
        let clear = HOLES.iter().map(|q| f_clamp(4.0 * (f_hypot3(u - q.0, o, 0.0) / q.1 - 0.85), 0.0, 1.0)).fold(1.0, f_min);
        // some of the trailing row peel off on the way and drift back
        let peel = if v > 0.4 && h(11.0) < 0.55 { let x = f_max(0.0, (u - 0.35 - 0.3 * h(12.0)) / 0.45); x * x } else { 0.0 };
        let (p, q) = (at(u), at(u + 0.03));
        let pos = [0, 1, 2].map(|j| p[j] + (len * o + 0.22 * peel) * across[j] + 0.03 * (h(4.0) - 0.5) * face[j] - 0.20 * peel * fwd[j]);
        // along the stream, fanned off the spine a little, turning over as it goes
        let run = unit([0, 1, 2].map(|j| q[j] - p[j] + 0.001 * ax[j]));
        let dir = unit([0, 1, 2].map(|j| run[j] + (0.42 * v + 0.5 * f_min(1.0, peel)) * across[j]));
        let tilt = 0.55 * f_sin(7.0 * u + 6.3 * h(6.0)) + 1.2 * f_min(1.0, peel);
        let nrm = unit([0, 1, 2].map(|j| face[j] + tilt * across[j]));
        // born at the root, gone at the end of its run or as it peels
        let life = f_min(1.0, u / 0.07) * f_min(1.0, (span - u) / 0.14) * f_max(0.0, 1.0 - 0.7 * peel) * if grow < 1.0 { f_clamp(6.0 * (1.2 * grow - u / span), 0.0, 1.0) } else { 1.0 };
        let l = len * (0.10 + 0.06 * h(7.0)) * (0.55 + 0.45 * f_min(1.0, (wl + wt) / 0.2)) * life * clear * wp.alpha;
        let col = if !lit {
            ps.spent
        } else if v < -0.45 || h(8.0) > 0.88 {
            ps.cols[2]
        } else {
            ps.cols[(h(9.0) < 0.38) as usize]
        };
        lay_flake(c, pos, dir, nrm, [l, 0.36 * l], col, if lit { ps.glow + 0.5 * flash } else { 0.0 });
    }
    if lit {
        for (k, q) in HOLES.iter().enumerate() {
            let p = at(q.0);
            let r = f_clamp(6.0 * (1.2 * grow - q.0) - 1.0, 0.0, 1.0) * len * q.1 * (0.42 + 0.06 * f_sin(5.0 * c.clock + seed + k as f32) + 0.9 * flash);
            fx_star(c, p[0], p[1], p[2], r, r, 8, 0.0, 0.0, 0.0, 0.0, 20.0 + k as f32, PAL_HIT, wp.alpha * (0.55 + 0.45 * flash), 0.06);
        }
    }
}

/// The halo behind his head: Jilliel's wide and thin, the owl's small with six spikes; BROKEN: a third of it gone, tilted.
pub fn halo(c: &mut Ctx, jm: &[Mat4; NJ], yaw: f32, owl: bool, broken: bool, alpha: f32) {
    let ps = if owl { &GOLD } else { &JADE };
    let (fwd, right) = ([fwd_x(yaw), 0.0, fwd_z(yaw)], [f_cos(yaw), 0.0, -f_sin(yaw)]);
    let o = joint_point(&jm[HEAD], [0.0, 0.14, 0.0]);
    let o = [0, 1, 2].map(|j| o[j] - 0.24 * fwd[j]);
    let (r, n) = if owl { (0.30, 22) } else { (0.52, 34) };
    let lean = if broken { 0.5 } else { 0.0 };
    for i in 0..n {
        if broken && i % n < n / 3 {
            continue;
        }
        let a = std::f32::consts::TAU * (i as f32 / n as f32) + 0.15 * c.clock;
        let on = |r: f32, a: f32| [0, 1, 2].map(|j| o[j] + r * (f_cos(a) * right[j] + if j == 1 { f_sin(a) - lean * f_cos(a) * 0.4 } else { 0.0 }));
        let (p, q) = (on(r, a), on(r, a + 0.1));
        let dir = unit([0, 1, 2].map(|j| q[j] - p[j]));
        lay_flake(c, p, dir, fwd, [4.6 * r / n as f32 * alpha, 0.045 * alpha], ps.cols[if i % 5 == 0 { 0 } else { 2 }], ps.glow + 0.2);
        if owl && i % 4 == 0 {
            let e = on(r + 0.10, a);
            lay_flake(c, e, unit([0, 1, 2].map(|j| e[j] - p[j])), fwd, [0.16 * alpha, 0.05 * alpha], ps.cols[0], ps.glow);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// The outline is a leaf: nothing at the tip, widest in the middle; the holes lie inside it.
    #[test]
    fn the_blade_is_a_leaf_with_its_holes_inside() {
        assert_eq!(width(1.0), (0.0, 0.0));
        assert!(width(0.5).1 > width(0.1).1 && width(0.5).1 > width(0.9).1);
        for (u, r) in HOLES {
            let (a, b) = width(u);
            assert!(r < a && r < b, "the hole at {u}");
        }
    }
}
