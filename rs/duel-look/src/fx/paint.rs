//! PAINT FLAMES (docs/style/STYLE_OIL.md §6; the user, 2026-12-21: 「你能把焰氣特效也都改成用這種顏料片呈現嗎？讓每種特效由 1~3 種顏料組成」):
//! every flame and aura stroke (a toon ribbon of a flame / aura palette) drawn as PAINT FLAKES instead of its ribbon. Stateless: a
//! strip's flakes are placed from its seed and the fx clock alone, each flowing from the base to the tip and shrinking as it goes, so
//! there is no pool, no state and nothing allocated; the flakes are draw records of the flake mesh (one instanced draw a run).
//! `FxState::paint_mesh` 0 (PAINT FLAKES off in the settings, or no mesh) draws the ribbon as before.
use super::shapes::{ffloor, hash01, toon_ribbon, toward_eye, Toon, PAL_ASH, PAL_BLACK_SMOKE, PAL_BLOOD, PAL_BLUE, PAL_DUST, PAL_EMBER, PAL_FIRE, PAL_FLAME, PAL_GOLD, PAL_HIT, PAL_INK, PAL_JADE, PAL_REIATSU, PAL_SMOKE, PAL_SOUL, PAL_STEEL};
use super::{f_hypot3, Ctx};
use crate::draw::queue::{draw_mesh, DrawOpts};
use duel_sim::math::{f_cos, f_max, f_min, f_mod, f_sin, f_sqrt};

/// An effect's paints (sRGB), the first at the strip's base and the last at its tip, and how much they glow (the toon shader's
/// emissive: fire and energy read lit on the dark side too, ink does not).
#[derive(Clone, Copy, Debug)]
pub struct Paints {
    pub cols: [[f32; 3]; 3],
    pub n: usize,
    pub glow: f32,
}

const fn p3(a: [f32; 3], b: [f32; 3], c: [f32; 3], glow: f32) -> Paints {
    Paints { cols: [a, b, c], n: 3, glow }
}
const fn p2(a: [f32; 3], b: [f32; 3], glow: f32) -> Paints {
    Paints { cols: [a, b, b], n: 2, glow }
}

/// The paints of a flame / aura palette (fx-toon-pal.wgsl's core, body and shade; the ink flag, the flame flag and the glass level
/// stripped): 1 to 3 a palette.
pub fn paints_of(pal: f32) -> Paints {
    let q = f_mod(f_mod(f_mod(pal, 256.0), 128.0), 32.0);
    let p = f_mod(q, 16.0);
    match p as i32 {
        // (STYLE_OIL §6.3, the user, 2026-12-21: 「山本的火焰焰氣跟殘日獄衣的火焰根基太亮的，我希望使用更加深沉濃烈的顏色來替代」: no
        // pale yellow at the base; deep orange, crimson, a maroon tip; less glow. Was [1, .894, .514] [1, .353, .118] [.722, .102, .047], .45; §6.13: glow .3 → .1, the base all one paint now)
        x if x == PAL_FIRE as i32 => p3([0.93, 0.36, 0.06], [0.72, 0.1, 0.035], [0.34, 0.03, 0.025], 0.1),
        x if x == PAL_EMBER as i32 => p2([0.91, 0.188, 0.102], [0.416, 0.039, 0.024], 0.35),
        // (STYLE_OIL §8.1: deep gold, amber, bronze; no pale yellow and less glow at the base. Was [1, .957, .78] [1, .847, .227]
        // [.784, .541, .039], .35)
        x if x == PAL_REIATSU as i32 => p3([0.84, 0.59, 0.08], [0.72, 0.45, 0.05], [0.42, 0.25, 0.03], 0.02),
        x if x == PAL_INK as i32 => p2([0.047, 0.047, 0.071], [0.149, 0.157, 0.2], 0.0),
        x if x == PAL_STEEL as i32 => p2([0.784, 0.831, 0.894], [0.478, 0.549, 0.659], 0.25),
        x if x == PAL_HIT as i32 => p2([1.0, 1.0, 1.0], [0.784, 0.8, 0.839], 0.4),
        x if x == PAL_SMOKE as i32 => p2([0.769, 0.784, 0.816], [0.478, 0.502, 0.565], 0.0),
        x if x == PAL_DUST as i32 => p2([0.651, 0.667, 0.714], [0.416, 0.431, 0.486], 0.0),
        x if x == PAL_ASH as i32 => p2([0.816, 0.824, 0.847], [0.541, 0.557, 0.604], 0.1),
        x if x == PAL_SOUL as i32 => p2([0.902, 0.925, 0.957], [0.604, 0.659, 0.745], 0.3),
        // (§6.13: every flake at the base is the first paint now, so it went deeper and lost its glow. Was [.816, .063, .11]
        // [.416, 0, .031] [.04, 0, .008], .2)
        x if x == PAL_BLOOD as i32 => p3([0.66, 0.04, 0.07], [0.36, 0.0, 0.03], [0.04, 0.0, 0.008], 0.05),
        x if x == PAL_BLACK_SMOKE as i32 => p2([0.063, 0.063, 0.094], [0.228, 0.243, 0.298], 0.0),
        x if x == PAL_BLUE as i32 => p3([1.0, 1.0, 1.0], [0.38, 0.639, 1.0], [0.122, 0.314, 0.722], 0.4),
        x if x == PAL_JADE as i32 => p3([0.918, 0.957, 0.933], [0.612, 0.769, 0.675], [0.431, 0.604, 0.502], 0.3),
        x if x == PAL_GOLD as i32 => p3([1.0, 0.965, 0.863], [0.847, 0.753, 0.502], [0.722, 0.604, 0.353], 0.3),
        // (STYLE_OIL §6.3: 殘日獄衣, deeper too. Was [.98, .859, .647] [.945, .514, .286] [.557, .278, .216], .45; §6.13: glow .3 → .1)
        x if x == PAL_FLAME as i32 => p3([0.85, 0.3, 0.07], [0.58, 0.1, 0.05], [0.28, 0.04, 0.035], 0.1),
        _ => p2([1.0, 1.0, 1.0], [0.784, 0.8, 0.839], 0.3),
    }
}

/// STYLE_OIL §6.7: a flame tongue's length noise (FLOW01 of I SEED on CLOCK); as flakes a fixed length per tongue (HASH01 of I SEED: the
/// tongues still differ), because a tongue that pumps carries every flake on it up and back down (the user, 2026-12-21:
/// 「顏料片實際上會上衝後又往下縮，而不是一直向上流動後消失」).
pub fn tongue01(c: &Ctx, clock: f32, i: f32, seed: f32) -> f32 {
    if c.fx.paint_mesh != 0 { super::shapes::hash01(i, seed) } else { super::shapes::flow01(clock, i, seed) }
}

/// KESSA's Getsuga charge (STYLE_OIL §6.12, the user, 2026-12-22: 「卍解的月牙蓄力時，從刀噴發出的顏料片也請去除紅色，改成以黑色、深灰為基本的顏色」):
/// the blade's gush and its black flame in ink black and dark grey, no crimson; §8.1: the release's trail and the flying Getsuga too.
pub const BLACK_CHARGE: Paints = p2([0.03, 0.03, 0.045], [0.2, 0.2, 0.23], 0.0);

/// Yamamoto's Bankai blade (Zanka no Tachi, STYLE_OIL §7.1): ink black, charcoal, an ember red.
pub const EMBER_INK: Paints = p3([0.03, 0.03, 0.045], [0.15, 0.15, 0.19], [0.91, 0.188, 0.102], 0.2);

/// TOON-RIBBON, or its paint flakes when they are on: the palette and presence read back from the ribbon's base lane (TOON-A's
/// palette + presence).
pub fn flame_ribbon(c: &mut Ctx, p: [f32; 3], a: [f32; 3], w0: f32, w1: f32, t: &Toon) {
    let pal = super::shapes::ffloor(t.k0);
    let k = t.k0 - pal;
    if !paint_ribbon(c, p, a, w0, w1, t, k, &paints_of(pal)) {
        toon_ribbon(c, p, a, w0, w1, t);
    }
}

/// The ribbon (FX-RIBBON's centre line: its sway, bend and width wobble) as paint flakes of PAINTS at presence K; false when the
/// flakes are off (draw the ribbon).
#[allow(clippy::too_many_arguments)]
pub fn paint_ribbon(c: &mut Ctx, p: [f32; 3], a: [f32; 3], w0: f32, w1: f32, t: &Toon, k: f32, paints: &Paints) -> bool {
    if c.fx.paint_mesh == 0 {
        return false;
    }
    let l = f_hypot3(a[0], a[1], a[2]);
    if l <= 1e-4 {
        return true;
    }
    let b = t.bend;
    // (STYLE_OIL §6.10: no sway of the whole tongue. FX-RIBBON's sway moved every flake on it at once, released or not, and the column
    // read as one swinging tentacle (the user, 2026-12-22: 「現在的焰氣一堆看起來都像觸手一樣」); the flakes' own puffs and wobble move
    // them now (`strip`). The axis keeps its lean and its trailing bend.)
    let at = |u: f32| ([0, 1, 2].map(|i| p[i] + a[i] * u + b[i] * u * u), w0 + (w1 - w0) * u);
    strip(c, &at, l, f_max(w0, w1), t.seed, k, paints, RISE_END);
    true
}

/// A crescent (FX-CRESCENT's quadratic from P0 through the control M to P1, W at its middle) as paint flakes; false when off.
#[allow(clippy::too_many_arguments)]
pub fn paint_crescent(c: &mut Ctx, p0: [f32; 3], p1: [f32; 3], m: [f32; 3], w: f32, seed: f32, k: f32, paints: &Paints) -> bool {
    if c.fx.paint_mesh == 0 {
        return false;
    }
    let at = |u: f32| {
        let (a, b, d) = ((1.0 - u) * (1.0 - u), 2.0 * u * (1.0 - u), u * u);
        ([0, 1, 2].map(|i| a * p0[i] + b * m[i] + d * p1[i]), w * 4.0 * u * (1.0 - u))
    };
    let l = f_hypot3(p1[0] - p0[0], p1[1] - p0[1], p1[2] - p0[2]);
    strip(c, &at, f_max(l, 1e-3), w, seed, k, paints, 1.0);
    true
}

/// The blade's paint (sRGB) of a weapon's surface samples SS (`Ids::weapon_samples`: position 0..3, colour 6..9): the mean colour of
/// those in the farthest quarter from the grip (the weapon's origin); none without samples.
pub fn blade_paint(ss: &[[f32; 9]]) -> Option<[f32; 3]> {
    let d = |s: &[f32; 9]| f_hypot3(s[0], s[1], s[2]);
    let far = ss.iter().map(d).fold(0.0, f_max);
    let (mut sum, mut n) = ([0.0f32; 3], 0.0f32);
    for s in ss.iter().filter(|s| d(s) >= 0.75 * far) {
        (sum, n) = ([sum[0] + s[6], sum[1] + s[7], sum[2] + s[8]], n + 1.0);
    }
    (n > 0.0).then(|| sum.map(|v| v / n))
}

/// STYLE_OIL §7: a slash mark's paints from the blade's paint COL: a darker tail (half the value), the blade at the head; no glow.
pub fn slash_paints(col: [f32; 3]) -> Paints {
    p2(col.map(|v| 0.5 * v), col, 0.0)
}

/// An sRGB colour packed into one float exactly (8 bits a channel, + 1: at most 2^24, exact in an f32), 0 kept for none: `unpack_rgb`.
pub fn pack_rgb(c: [f32; 3]) -> f32 {
    let q = |v: f32| (f_min(1.0, f_max(0.0, v)) * 255.0 + 0.5) as u32;
    (1 + (q(c[0]) << 16 | q(c[1]) << 8 | q(c[2]))) as f32
}

/// `pack_rgb` back: none for 0.
pub fn unpack_rgb(v: f32) -> Option<[f32; 3]> {
    (v >= 1.0).then(|| {
        let u = v as u32 - 1;
        [(u >> 16) & 255, (u >> 8) & 255, u & 255].map(|c| c as f32 / 255.0)
    })
}

/// The unit across the strip, facing the eye (FX-RIBBON's side vector; the camera's right when the axis points at the eye).
fn side(n: [f32; 3], to_eye: [f32; 3], right: [f32; 3]) -> [f32; 3] {
    let s = cross(n, to_eye);
    let sl = f_hypot3(s[0], s[1], s[2]);
    if sl < 1e-5 {
        right
    } else {
        [s[0] / sl, s[1] / sl, s[2] / sl]
    }
}

fn cross(a: [f32; 3], b: [f32; 3]) -> [f32; 3] {
    [a[1] * b[2] - a[2] * b[1], a[2] * b[0] - a[0] * b[2], a[0] * b[1] - a[1] * b[0]]
}
fn unit(v: [f32; 3]) -> [f32; 3] {
    let l = f_max(1e-6, f_hypot3(v[0], v[1], v[2]));
    [v[0] / l, v[1] / l, v[2] / l]
}

/// Flakes flowing up (FLOW strip lengths a second, §6.9) a strip L long, at most W wide (AT: its centre and half-width at u):
/// as many as overlap (the area about three times over, a flake every half a flake along it; 6 .. 48), bunched toward the centre line, each leaving at the base, its size growing
/// over the first tenth and then following the strip's width (a tongue's taper, at least 0.45), its paint by where it is (the first paint at the base, the last at the tip, the borders jittered; a rising strip's flake keeps one paint
/// and dies at its paint's height, §6.8).
/// STYLE_OIL §6.5 (the user, 2026-12-21: 「現在的焰氣不過是將原本的焰氣表面改成用顏料片表示，都只是在固定位置扭動，而不是上升後消散」): a flame's
/// flakes run on past its tip to this many strip lengths, rising and drifting apart as they shrink away (1: they stop at the tip).
const RISE_END: f32 = 1.4; // 1.8 → 1.4 (the user, 2026-12-21: 「現在焰氣風格對了，但變得太高而且噴發太快」)

/// STYLE_OIL §6.6: a strip's flow x this (0.6: 「噴發太快」).
const FLOW: f32 = 0.6;

/// STYLE_OIL §6.10 (the user, 2026-12-22: 「請你去調查煙霧、火焰等等粒子/流體的上升路徑應該要怎麼做？…以效能與逼真程度作為首要考量來決定如何實作新版的焰氣」):
/// a rising flake's height follows McCaffrey's buoyant flame (NBSIR 79-1910): in the continuous flame (the strip's lowest U_C) the speed
/// grows from the base (V ∝ z^½: an even acceleration, from V0 of the full speed here), in the intermittent flame up to the tip it is
/// about constant (RISE_V x FLOW strip lengths a second), and in the plume past the tip it falls as z^(−1/3) (so u − 1 ∝ τ^¾), over
/// PLUME_T0 / speed seconds.
const U_C: f32 = 0.4;
const V0: f32 = 0.25;
const RISE_V: f32 = 1.25;
const PLUME_T0: f32 = 0.3;
/// Flames shed puffs (the intermittent flame's clumps, a toroidal vortex pinching off at f ≈ 1.5 / √D Hz): a strip's flakes are born in
/// PUFFS clumps a life of its last paint, each over PUFF_JIT of a puff's period, and each puff wanders its own way above the continuous
/// flame (PUFF_WANDER strip widths at the top of the rise), so the column breaks into tongues that rise apart.
const PUFFS: f32 = 4.0;
const PUFF_JIT: f32 = 0.6;
const PUFF_WANDER: f32 = 1.6;
/// A flake's own meander (turbulence below the puffs' scale): WOBBLE strip widths at the tip, on its own phase.
const WOBBLE: f32 = 0.35;

/// §6.10: the height (strip lengths) of a flake TAU seconds after its birth, at full speed V.
fn rise_u(tau: f32, v: f32) -> f32 {
    let v0 = V0 * v;
    let a = (v * v - v0 * v0) / (2.0 * U_C);
    let ta = (v - v0) / a;
    if tau <= ta {
        return v0 * tau + 0.5 * a * tau * tau;
    }
    let tb = ta + (1.0 - U_C) / v;
    if tau <= tb {
        return U_C + v * (tau - ta);
    }
    let t0 = PLUME_T0 / v;
    1.0 + 4.0 / 3.0 * v * t0 * (libm::powf(1.0 + (tau - tb) / t0, 0.75) - 1.0)
}

/// §6.10: when a flake reaches height U (`rise_u`'s inverse).
fn rise_tau(u: f32, v: f32) -> f32 {
    let v0 = V0 * v;
    let a = (v * v - v0 * v0) / (2.0 * U_C);
    if u <= U_C {
        return (f_sqrt(v0 * v0 + 2.0 * a * u) - v0) / a;
    }
    let ta = (v - v0) / a;
    if u <= 1.0 {
        return ta + (u - U_C) / v;
    }
    let (tb, t0) = (ta + (1.0 - U_C) / v, PLUME_T0 / v);
    tb + t0 * (libm::powf(1.0 + 3.0 * (u - 1.0) / (4.0 * v * t0), 4.0 / 3.0) - 1.0)
}

/// STYLE_OIL §6.13 (the user, 2026-12-22: 「我決定讓顏料片能改變顏色，請以此讓焰氣相關的視覺效果變得更整潔一些」; it replaces §6.8's fixed
/// paints): the paint at X (0 .. 1) of a flake's way, the same for every flake there: an even band a paint, each melting into the next
/// over its last RAMP_BLEND.
const RAMP_BLEND: f32 = 0.4;
pub fn ramp(p: &Paints, x: f32) -> [f32; 3] {
    let y = f_min(1.0, f_max(0.0, x)) * p.n as f32;
    let j = (y as usize).min(p.n - 1);
    let t = f_max(0.0, (y - j as f32 - (1.0 - RAMP_BLEND)) / RAMP_BLEND);
    let (a, b) = (p.cols[j], p.cols[(j + 1).min(p.n - 1)]);
    [0, 1, 2].map(|c| a[c] + (b[c] - a[c]) * f_min(1.0, t))
}

#[allow(clippy::too_many_arguments)]
fn strip(c: &mut Ctx, at: &dyn Fn(f32) -> ([f32; 3], f32), l: f32, w: f32, seed: f32, k: f32, paints: &Paints, u_end: f32) {
    let k = f_min(1.0, f_max(0.0, k));
    if k < 0.02 || w <= 1e-4 {
        return;
    }
    // (not one file of flakes down a thin tongue: flakes at least 5 cm, spread wider than the strip and in depth)
    // (tighter (the user, 2026-12-21: 「我希望火舌能夠凝聚的更加緊實」): flakes bunched toward the centre line and inside the strip, following its taper, aligned with it, and
    // more of them)
    let fl0 = f_min(0.2, f_max(0.05, 2.4 * w));
    let fw0 = 0.6 * fl0;
    // (enough to overlap: the area about three times over, and along the length a flake every half a flake)
    let nf = f_max(3.0 * l * w / (0.35 * fl0 * fw0), 2.0 * l / (0.5 * fl0));
    let dens = c.fx.paint_density;
    // (a rising strip's flakes spend part of their life past the tip: as many more, so the tongue keeps its density)
    // (§6.9: the last flake scaled by the count's fraction, so a count that moves with the strip's size fades a flake in or out instead of
    // popping it)
    let nr = u_end * f_min(48.0 * dens, f_max(6.0 * dens, nf * dens));
    let n = nr.ceil() as usize;
    let last = nr - (n as f32 - 1.0);
    // (0.6 x the flow (the user, 2026-12-21: 「噴發太快」))
    // (STYLE_OIL §6.9: a fixed rate in strip lengths a second. It was 1 m/s (FLOW / L), and a tongue whose length moves (a lean's noise, a
    // growing aura) then jumped every flake's phase by CLOCK x the change, more the longer the match ran (the user, 2026-12-22:
    // 「我發現還是有些焰氣會有還會抽動的情形」))
    let speed = FLOW;
    let (eye, clock, puffs) = (c.cam.eye, c.clock, c.fx.paint_puffs);
    let rising = u_end > 1.0;
    // (§6.10: a flake's life PUFFS puff periods, so the flakes are born on the puffs' beat)
    let v = RISE_V * FLOW;
    let life = rise_tau(u_end, v);
    let per = life / PUFFS;
    for i in 0..n {
        let h = |j: f32| hash01(i as f32 * 7.13 + j, seed);
        // (§6.10: a rising flake is born in one of the PUFFS, PUFF_JIT of a period wide, and climbs `rise_u`; TL its age over
        // its life)
        let (uu, tl, wander) = if rising {
            let ph = if puffs { (ffloor(h(1.0) * PUFFS) + PUFF_JIT * h(12.0)) / PUFFS } else { h(1.0) };
            let tau = life * f_mod(ph + clock / life, 1.0);
            let uu = rise_u(tau, v);
            let puff = ffloor((clock - tau) / per + 0.5);
            let (th, pa) = (6.2831855 * hash01(puff, seed + 3.1), 0.5 + 0.5 * hash01(puff, seed + 5.3));
            let pw = f_max(0.0, uu - U_C) / (u_end - U_C);
            let wa = if puffs { PUFF_WANDER * w * pa * pw * pw } else { 0.0 };
            let wb = WOBBLE * w * f_min(1.0, uu);
            let ws = wa * f_cos(th) + wb * f_sin(3.0 * tau + 6.2831855 * h(13.0));
            let wd = wa * f_sin(th) + 0.6 * wb * f_cos(2.3 * tau + 6.2831855 * h(14.0));
            (uu, tau / life, (ws, wd))
        } else {
            (u_end * f_mod(h(1.0) + clock * speed / u_end, 1.0), 0.0, (0.0, 0.0))
        };
        let u = f_min(1.0, uu);
        let (p, wu) = at(u);
        let (q, _) = at(f_min(1.0, u + 0.03));
        let (p0, _) = at(f_max(0.0, u - 0.03));
        let dir = unit([q[0] - p0[0], q[1] - p0[1], q[2] - p0[2]]);
        // (past the tip: on along the tip's direction, rising, drifting apart; T 0 at the tip .. 1 gone)
        let past = uu - u;
        // (shrinking away over the last (U_END - 1) / U_END of its own rise: for the last paint, from the tip as before)
        let t = if rising { f_min(1.0, f_max(0.0, (tl - 1.0 / u_end) / (1.0 - 1.0 / u_end))) } else { 0.0 };
        let to_eye = unit([eye[0] - p[0], eye[1] - p[1], eye[2] - p[2]]);
        let s = side(dir, to_eye, c.cam.right);
        let lat = (h(2.0) + h(8.0) - 1.0) * 0.7 * wu;
        let dp = (h(7.0) + h(9.0) - 1.0) * 0.25 * wu;
        let dv = cross(s, dir);
        let drift = 0.35 * past * l;
        let (sx, sz) = ((h(10.0) - 0.5) * 2.4 * w * past, (h(11.0) - 0.5) * 1.2 * w * past);
        let pos = [0, 1, 2].map(|j| p[j] + s[j] * (lat + sx + wander.0) + dv[j] * (dp + sz + wander.1) + dir[j] * drift + if j == 1 { 0.3 * past * l } else { 0.0 });
        // (every flake drawn, however small: a strip's count stays the same from frame to frame)
        let grow = f_max(0.05, f_min(1.0, u / 0.1)) * f_max(0.45, f_min(1.0, wu / w)) * (1.0 - t);
        let fl = fl0 * (0.8 + 0.4 * h(3.0)) * grow * (0.4 + 0.6 * k) * if i + 1 == n { last } else { 1.0 };
        let fw = fw0 / fl0 * fl;
        let col = ramp(paints, uu / u_end); // (§6.13: by its height, no jitter: clean bands)
        // the face toward the eye, turned about the long axis (±0.8 rad) so the toon light splits the flakes into two tones
        let ang = 1.6 * (h(5.0) - 0.5);
        flake(c, pos, dir, to_eye, s, [ang, 0.35 * (h(6.0) - 0.5)], [fl, fw], col, paints.glow);
    }
}

/// One paint flake at POS: SIZE long along DIR and wide across it, facing the eye (TO_EYE; S the unit across the strip) turned by
/// TURN[0] about DIR and TURN[1] in its own plane.
#[allow(clippy::too_many_arguments)]
fn flake(c: &mut Ctx, pos: [f32; 3], dir: [f32; 3], to_eye: [f32; 3], s: [f32; 3], turn: [f32; 2], size: [f32; 2], col: [f32; 3], glow: f32) {
    let ([ang, tw], [fl, fw]) = (turn, size);
    let nn = [0, 1, 2].map(|j| to_eye[j] * f_cos(ang) + s[j] * f_sin(ang));
    let d = nn[0] * dir[0] + nn[1] * dir[1] + nn[2] * dir[2];
    let nrm = unit([nn[0] - dir[0] * d, nn[1] - dir[1] * d, nn[2] - dir[2] * d]);
    let sd = cross(dir, nrm);
    let (ct, st) = (f_cos(tw), f_sin(tw));
    let (dr, sr) = ([0, 1, 2].map(|j| dir[j] * ct + sd[j] * st), [0, 1, 2].map(|j| sd[j] * ct - dir[j] * st));
    let m = [
        dr[0] * fl, dr[1] * fl, dr[2] * fl, 0.0, nrm[0], nrm[1], nrm[2], 0.0, sr[0] * fw, sr[1] * fw, sr[2] * fw, 0.0, pos[0], pos[1], pos[2], 1.0,
    ];
    let mesh = c.fx.paint_mesh;
    draw_mesh(c.out, mesh, &m, &DrawOpts { tint: Some(col), toon: Some([2.0, -10.0, 0.2, 0.0]), emissive: glow, ..DrawOpts::default() });
}

/// STYLE_OIL §8.1: a flying wave's flakes at full density, the seconds a flake lives, their size (x the wave's half-thickness; the
/// width x the length), and the part of them that make up the crescent itself (the rest its wake).
const WAVE_N: f32 = 170.0;
const WAVE_LIFE: f32 = 0.4;
const WAVE_SIZE: [f32; 2] = [0.95, 0.5];
const WAVE_BODY: f32 = 0.72;

/// STYLE_OIL §8.1: a sword wave (the crescent from P0 through the control M to P1, W its half-thickness at the middle) flying along
/// FWD as paint flakes; false when off. WAVE_BODY of the flakes are the
/// crescent: lying along it, tight on its middle line, the first paint there and the later ones toward its edges (`ramp`); the others its
/// wake: left up to TAIL metres behind as they age, turning to the flight, in the later paints, shrinking.
#[allow(clippy::too_many_arguments)]
pub fn paint_wave(c: &mut Ctx, p0: [f32; 3], p1: [f32; 3], m: [f32; 3], w: f32, fwd: [f32; 3], tail: f32, seed: f32, k: f32, paints: &Paints) -> bool {
    if c.fx.paint_mesh == 0 {
        return false;
    }
    let k = f_min(1.0, f_max(0.0, k));
    if k < 0.02 {
        return true;
    }
    let (eye, clock) = (c.cam.eye, c.clock);
    let n = f_max(1.0, WAVE_N * c.fx.paint_density) as usize;
    // (§8.2: a long thin wave's flakes by its length, or its WAVE_N read as dots)
    let ws = f_max(w, f_hypot3(p1[0] - p0[0], p1[1] - p0[1], p1[2] - p0[2]) / 9.5);
    for i in 0..n {
        let h = |j: f32| hash01(i as f32 * 7.13 + j, seed);
        let ph = h(1.0) + clock / WAVE_LIFE;
        let t = f_mod(ph, 1.0);
        // (a new place on the crescent each life, one flake a slot of it, so the arc has no holes)
        let r = hash01(i as f32 * 7.13 + 2.0, seed + 0.37 * f_mod(ffloor(ph), 64.0));
        let u = (i as f32 + r) / n as f32;
        let v = 1.0 - u;
        let p = [0, 1, 2].map(|j| v * v * p0[j] + 2.0 * u * v * m[j] + u * u * p1[j]);
        let tan = unit([0, 1, 2].map(|j| v * (m[j] - p0[j]) + u * (p1[j] - m[j])));
        let lens = f_sin(std::f32::consts::PI * u);
        let to_eye = unit([0, 1, 2].map(|j| eye[j] - p[j]));
        let s = side(tan, to_eye, c.cam.right);
        // (LT across the crescent, -1 .. 1, bunched on its middle line)
        let (body, lt) = (h(9.0) < WAVE_BODY, h(2.5) + h(8.0) - 1.0);
        let (lat, back) = (lt * w * lens, if body { 0.0 } else { tail * t * t });
        let pos = [0, 1, 2].map(|j| p[j] + s[j] * lat - fwd[j] * back);
        let (dir, x, sz) = if body {
            (tan, 0.8 * lt.abs(), f_min(1.0, 5.0 * (1.0 - t)))
        } else {
            (unit([0, 1, 2].map(|j| tan[j] * (1.0 - t) - fwd[j] * t)), 0.5 + 0.5 * t, 0.7 * f_min(1.0, 1.6 * (1.0 - t)))
        };
        let grow = f_min(1.0, t / 0.1) * sz * f_max(0.35, lens) * f_min(1.0, 4.0 * (1.6 * k - h(15.0)));
        // (§8.2: a fading wave loses its flakes one by one; all of them shrinking at once left a cloud of dots)
        if grow <= 0.0 {
            continue;
        }
        let fl = f_max(0.01, WAVE_SIZE[0] * ws * (0.85 + 0.3 * h(3.0)) * grow);
        let turn = [0.8 * (h(5.0) - 0.5), 0.2 * (h(6.0) - 0.5)];
        flake(c, pos, dir, to_eye, side(dir, to_eye, c.cam.right), turn, [fl, WAVE_SIZE[1] * fl], ramp(paints, x), paints.glow);
    }
    true
}

/// One flake lying still at POS: along DIR, its face NRM, SIZE long and wide (a plain stroke with the flakes off).
pub fn lay_flake(c: &mut Ctx, pos: [f32; 3], dir: [f32; 3], nrm: [f32; 3], size: [f32; 2], col: [f32; 3], glow: f32) {
    if size[0] <= 0.004 {
        return;
    }
    if c.fx.paint_mesh != 0 {
        return flake(c, pos, dir, nrm, unit(cross(dir, nrm)), [0.0, 0.0], size, col, glow);
    }
    let e = |k: f32| [0, 1, 2].map(|j| pos[j] + k * size[0] * dir[j]);
    super::shapes::fx_line(c, e(-0.5), e(0.5), 0.5 * size[1], col[0], col[1], col[2], 0.8, super::Mode::Alpha, 0.5 * size[1], 0.8);
}

/// A curved band of flakes: AT(u) its middle line (a point, the unit direction out across it, the half-thickness there), N flakes lying
/// along it. The paints run across it, the first on the inner edge and the last on the outer one. BURST > 0 seconds after it broke: every
/// flake flies out from where it lay, tumbles and falls. False when the flakes are off.
#[allow(clippy::too_many_arguments)]
pub fn paint_band(c: &mut Ctx, at: &dyn Fn(f32) -> ([f32; 3], [f32; 3], f32), n: usize, seed: f32, k: f32, paints: &Paints, burst: f32) -> bool {
    if c.fx.paint_mesh == 0 {
        return false;
    }
    let k = f_min(1.0, f_max(0.0, k));
    if k < 0.02 {
        return true;
    }
    let (eye, clock) = (c.cam.eye, c.clock);
    let len: f32 = (0..12).map(|i| (at(i as f32 / 12.0).0, at((i + 1) as f32 / 12.0).0)).map(|(a, b)| f_hypot3(b[0] - a[0], b[1] - a[1], b[2] - a[2])).sum();
    for i in 0..n {
        let h = |j: f32| hash01(i as f32 * 7.13 + j, seed);
        // (each flake lives a third of a second in one slot of the band, then comes back elsewhere in it: the paint works, the shape holds)
        let ph = h(1.0) + clock / 0.35;
        let t = if burst > 0.0 { 0.5 } else { f_mod(ph, 1.0) };
        let life = if burst > 0.0 { 0.0 } else { f_mod(ffloor(ph), 64.0) };
        let u = (i as f32 + hash01(i as f32 * 7.13 + 2.0, seed + 0.37 * life)) / n as f32;
        let (p, o, w) = at(u);
        let (a, b) = (at(f_max(0.0, u - 0.01)).0, at(f_min(1.0, u + 0.01)).0);
        let tan = unit([b[0] - a[0], b[1] - a[1], b[2] - a[2]]);
        let lt = 2.0 * h(2.5) - 1.0;
        let gone = 1.0 - f_min(1.0, burst / (0.5 + 0.35 * h(9.0)));
        let g = f_min(1.0, t / 0.12) * f_min(1.0, 6.0 * (1.0 - t)) * f_min(1.0, 4.0 * (1.6 * k - h(15.0))) * gone;
        if g <= 0.0 {
            continue;
        }
        let fly = (3.0 + 6.0 * h(10.0)) * burst;
        let sp = [h(11.0) - 0.5, h(12.0) - 0.3, h(13.0) - 0.5];
        let mut pos = [0, 1, 2].map(|j| p[j] + o[j] * (0.9 * w * lt + fly) + sp[j] * 0.8 * fly);
        pos[1] = f_max(0.03, pos[1] - 5.0 * burst * burst);
        let to_eye = unit([0, 1, 2].map(|j| eye[j] - pos[j]));
        let dir = if burst > 0.0 { unit([0, 1, 2].map(|j| tan[j] + 6.0 * burst * sp[j])) } else { tan };
        let sz = f_max(2.6 * len / n as f32, 0.9 * w) * (0.7 + 0.6 * h(3.0)) * g;
        let turn = [0.8 * (h(5.0) - 0.5) + 9.0 * burst, 0.3 * (h(6.0) - 0.5)];
        flake(c, pos, dir, to_eye, side(dir, to_eye, c.cam.right), turn, [sz, f_min(0.6 * sz, f_max(0.25 * sz, 0.8 * w * g))], ramp(paints, 0.5 + 0.5 * lt), paints.glow);
    }
    true
}

/// STYLE_OIL §8.2: PAL's paints when its shapes are drawn as flakes: the flakes on, and a fire or the jade lightning (ink signs, dust and
/// smoke stay as they are).
pub fn painted(c: &Ctx, pal: f32) -> Option<Paints> {
    let p = f_mod(pal, 16.0);
    (c.fx.paint_mesh != 0 && [PAL_FIRE, PAL_EMBER, PAL_FLAME, PAL_JADE].contains(&p)).then(|| paints_of(pal))
}

/// STYLE_OIL §8.2: FX-WALL on the ground polyline XS / ZS as two rows of flake tongues a scallop, overlapping, each its own height.
#[allow(clippy::too_many_arguments)]
pub fn paint_wall(c: &mut Ctx, xs: &[f32], zs: &[f32], height: f32, scallops: usize, seed: f32, k: f32, paints: &Paints) {
    let (n, m) = (xs.len(), 2 * scallops);
    let len: f32 = (1..n).map(|i| f_hypot3(xs[i] - xs[i - 1], 0.0, zs[i] - zs[i - 1])).sum();
    for j in 0..m {
        let u = (j as f32 + 0.5) / m as f32;
        let q = (n - 1) as f32 * u;
        let i = (q as usize).min(n - 2);
        let f = q - i as f32;
        let e = 2.0 * u - 1.0;
        let h = height * (1.0 - 0.4 * e * e) * (0.55 + 0.4 * hash01(j as f32, seed));
        let p = [xs[i] + f * (xs[i + 1] - xs[i]), 0.02, zs[i] + f * (zs[i + 1] - zs[i])];
        let w = 0.8 * len / m as f32;
        strip(c, &|t| ([p[0], p[1] + t * h, p[2]], w * (1.0 - 0.6 * t)), f_max(h, 0.05), w, seed + 1.7 * j as f32, k, paints, RISE_END);
    }
}

/// STYLE_OIL §8.2: a shard's flake, x its length and x its half-width: a fire's, and the lightning's (the user, 2026-12-22:
/// 「代表電擊的翡翠色顏料片請改成細長型」); a star's flakes' width / length for the two.
pub const FIRE_SHARD: [f32; 2] = [1.0, 1.7];
pub const BOLT_SHARD: [f32; 2] = [1.5, 0.7];
const STAR_WIDE: [f32; 2] = [0.5, 0.1];
fn bolt(pal: f32) -> bool {
    f_mod(pal, 16.0) == PAL_JADE
}
pub fn shard_shape(pal: f32) -> [f32; 2] {
    if bolt(pal) { BOLT_SHARD } else { FIRE_SHARD }
}

/// STYLE_OIL §8.2: a slit or stroke hanging in the air (FX-CRESCENT's quadratic, W its half-thickness) as CUT_N flakes lying along it, the
/// first paint on its middle line; false when off. K shrinks them away.
const CUT_N: usize = 22;
#[allow(clippy::too_many_arguments)]
pub fn paint_cut(c: &mut Ctx, p0: [f32; 3], p1: [f32; 3], m: [f32; 3], w: f32, seed: f32, k: f32, push: f32, paints: &Paints) -> bool {
    if c.fx.paint_mesh == 0 {
        return false;
    }
    let l = f_hypot3(p1[0] - p0[0], p1[1] - p0[1], p1[2] - p0[2]);
    for i in 0..CUT_N {
        let h = |j: f32| hash01(i as f32 * 7.13 + j, seed);
        let u = (i as f32 + h(1.0)) / CUT_N as f32;
        let v = 1.0 - u;
        let (x, y, z, sc) = toward_eye(c.cam, v * v * p0[0] + 2.0 * u * v * m[0] + u * u * p1[0], v * v * p0[1] + 2.0 * u * v * m[1] + u * u * p1[1], v * v * p0[2] + 2.0 * u * v * m[2] + u * u * p1[2], push);
        let dir = unit([0, 1, 2].map(|j| v * (m[j] - p0[j]) + u * (p1[j] - m[j])));
        let eye = c.cam.eye;
        let to_eye = unit([eye[0] - x, eye[1] - y, eye[2] - z]);
        let s = side(dir, to_eye, c.cam.right);
        let (lens, lt) = (f_sin(std::f32::consts::PI * u), h(2.0) + h(3.0) - 1.0);
        let pos = [x + s[0] * lt * w * lens, y + s[1] * lt * w * lens, z + s[2] * lt * w * lens];
        let g = sc * (0.3 + 0.7 * lens) * f_min(1.0, 1.4 * k) * (0.8 + 0.4 * h(4.0));
        let size = [g * f_max(3.2 * l / CUT_N as f32, 1.5 * w), g * 0.9 * w];
        flake(c, pos, dir, to_eye, s, [0.8 * (h(5.0) - 0.5), 0.15 * (h(6.0) - 0.5)], size, ramp(paints, lt.abs()), paints.glow);
    }
    true
}

/// STYLE_OIL §8.2: FX-STAR as N flakes thrown out from its middle to R1 (further along the screen direction (DX DY)), the first paint in the
/// middle and the last at the points.
#[allow(clippy::too_many_arguments)]
pub fn paint_star(c: &mut Ctx, p: [f32; 3], r1: f32, n: usize, dx: f32, dy: f32, seed: f32, k: f32, push: f32, pal: f32, paints: &Paints) {
    let wide = STAR_WIDE[bolt(pal) as usize];
    let (x, y, z, sc) = toward_eye(c.cam, p[0], p[1], p[2], push);
    let (rt, up, eye, dl) = (c.cam.right, c.cam.upv, c.cam.eye, f_sqrt(dx * dx + dy * dy));
    let to_eye = unit([eye[0] - x, eye[1] - y, eye[2] - z]);
    for i in 0..n {
        let h = |j: f32| hash01(i as f32 * 7.13 + j, seed);
        let a = 6.2831855 * (i as f32 + h(1.0)) / n as f32;
        let (ca, sa) = (f_cos(a), f_sin(a));
        let along = if dl > 1e-4 { f_max(0.0, (ca * dx + sa * dy) / dl) } else { 0.0 };
        let q = f_sqrt(h(2.0));
        let r = r1 * sc * q * (1.0 + 0.6 * along);
        let dir = [0, 1, 2].map(|j| ca * rt[j] + sa * up[j]);
        let pos = [x + r * dir[0], y + r * dir[1], z + r * dir[2]];
        let fl = r1 * sc * (0.62 - 0.3 * q) * (0.8 + 0.4 * h(3.0)) * (0.3 + 0.7 * k);
        flake(c, pos, dir, to_eye, side(dir, to_eye, rt), [1.2 * (h(5.0) - 0.5), 0.3 * (h(6.0) - 0.5)], [fl, wide * fl], ramp(paints, q), paints.glow);
    }
}

/// STYLE_OIL §8.2: FX-SHARD (centre P, unit direction D, LEN long, W its half-width) as one flake, its paint and its tilt (a jagged line of them) picked by SEED.
#[allow(clippy::too_many_arguments)]
pub fn paint_shard(c: &mut Ctx, p: [f32; 3], d: [f32; 3], len: f32, w: f32, shape: [f32; 2], seed: f32, k: f32, push: f32, paints: &Paints) {
    let (x, y, z, sc) = toward_eye(c.cam, p[0], p[1], p[2], push);
    let (h, g, eye) = (hash01(1.0, seed), sc * (0.3 + 0.7 * k), c.cam.eye);
    let to_eye = unit([eye[0] - x, eye[1] - y, eye[2] - z]);
    flake(c, [x, y, z], d, to_eye, side(d, to_eye, c.cam.right), [0.8 * (h - 0.5), 1.1 * (hash01(2.0, seed) - 0.5)], [g * shape[0] * len, g * shape[1] * w], ramp(paints, 0.3 + 0.7 * h), paints.glow);
}

/// STYLE_OIL §8.2: TRING (a flat ring on the ground, radius R, half-width W) as flakes lying on the ground along it: RING_N places round it, a
/// flake at each for RING_LIFE seconds and then another, the first paint on the middle line.
const RING_N: usize = 72;
const RING_LIFE: f32 = 0.7;
#[allow(clippy::too_many_arguments)]
pub fn paint_ring(c: &mut Ctx, x: f32, y: f32, z: f32, r: f32, w: f32, k: f32, seed: f32, paints: &Paints) {
    let fl = f_min(0.5, f_max(1.7 * 6.2831855 * r / RING_N as f32, 0.05));
    let up = [0.0, 1.0, 0.0];
    for i in 0..RING_N {
        let h = |j: f32| hash01(i as f32 * 7.13 + j, seed);
        let ph = h(1.0) + c.clock / RING_LIFE;
        let (t, life) = (f_mod(ph, 1.0), 0.37 * f_mod(ffloor(ph), 64.0));
        let a = 6.2831855 * (i as f32 + hash01(i as f32, seed + life)) / RING_N as f32;
        let lt = hash01(i as f32 + 0.5, seed + life) + h(3.0) - 1.0;
        let (ca, sa, rr) = (f_cos(a), f_sin(a), r + w * lt);
        let g = fl * f_min(1.0, f_min(5.0 * t, 2.5 * (1.0 - t))) * (0.3 + 0.7 * k) * (0.8 + 0.4 * h(4.0));
        // (each at its own height within 1.5 cm: the overlapping ones do not flicker)
        let pos = [x + rr * ca, y + 0.02 + 0.015 * h(5.0), z + rr * sa];
        let wide = f_max(0.35 * g, f_min(0.6 * g, 1.6 * w));
        flake(c, pos, [-sa, 0.0, ca], up, [ca, 0.0, sa], [0.15 * (h(6.0) - 0.5), 0.3 * (h(7.0) - 0.5)], [f_max(0.005, g), f_max(0.003, wide)], ramp(paints, lt.abs()), paints.glow);
    }
}

// ---------------------------------------------------------------- the three bursts (STYLE_OIL §8.3)

/// STYLE_OIL §8.3 (the user, 2026-12-22: 「我想為爆氣狀態也增加不同的效果」, 「照你提的構想開始製作爆氣特效」): each burst's paints and motion say
/// what it does: WHITE (heals) draws the flakes in, BLUE (breaks free) blows them out as far as it pushes, ORANGE (chains) sheds them from
/// every motion (`draw::flakes`). ORANGE is a gold orange, apart from Yamamoto's red fire.
pub const BURST_WHITE: Paints = p2([0.5, 0.56, 0.68], [0.95, 0.97, 1.0], 0.06);
pub const BURST_BLUE: Paints = p3([0.16, 0.5, 1.0], [0.06, 0.26, 0.86], [0.04, 0.13, 0.52], 0.08);
pub const BURST_ORANGE: Paints = p3([0.96, 0.47, 0.05], [0.86, 0.28, 0.025], [0.45, 0.1, 0.02], 0.05);
/// ORANGE's motion trail: its two bright paints only (a trail lives 0.2 s: a dark third read as rust).
pub const BURST_TRAIL: Paints = p2([1.0, 0.55, 0.08], [0.9, 0.3, 0.03], 0.0);

/// The opening's frames (60 Hz): ANTICIPATION (ST-BURST's), then OPEN_N.
const OPEN_A: f32 = 4.0;
const OPEN_N: f32 = 24.0;
/// How far BLUE's ground ring runs (m): `*BURST-PUSH*`, the way it pushes him.
const BLAST_R: f32 = 5.0;

/// A burst's opening at the feet P, AGE seconds in, MODE 0 white / 1 blue / 2 orange: a brushed ring facing the camera (one side thick,
/// the other thin, turning) with flakes flying along its radii: outward, or for WHITE inward as it closes. True when it is over.
pub fn paint_burst(c: &mut Ctx, p: [f32; 3], mode: usize, age: f32, sc: f32, seed: f32) -> bool {
    let u = (age * 60.0 - OPEN_A) / OPEN_N;
    if u >= 1.0 {
        return true;
    }
    if u < 0.0 {
        return false;
    }
    let out = 1.0 - (1.0 - u) * (1.0 - u) * (1.0 - u);
    let (paints, r, w, spin) = match mode {
        0 => (&BURST_WHITE, 2.5 - 2.0 * u * u, 0.16, 2.0 * u),
        1 => (&BURST_BLUE, 0.5 + 2.1 * out, 0.26, -2.5 * out),
        _ => (&BURST_ORANGE, 0.6 + 1.3 * out, 0.34, 7.0 * out),
    };
    // (its flakes go one by one: the closing ring lasts, the thrown ones thin out as they fly)
    let k = if mode == 0 { 1.0 - f_max(0.0, (u - 0.8) / 0.2) } else { 1.3 * (1.0 - u) };
    let ctr = [p[0], p[1] + 1.1 * sc, p[2]];
    let (rt, up, eye) = (c.cam.right, c.cam.upv, c.cam.eye);
    brush_ring(c, ctr, rt, up, sc * r, sc * w, spin, k, seed, paints);
    if mode == 1 {
        brush_ring(c, [p[0], p[1] + 0.04, p[2]], [1.0, 0.0, 0.0], [0.0, 0.0, 1.0], 0.6 + (BLAST_R - 0.6) * out, 0.3, spin, k, seed + 3.0, paints);
    }
    for i in 0..RAYS {
        let h = |j: f32| hash01(i as f32 * 7.13 + j, seed + 9.0);
        if h(1.0) > k {
            continue;
        }
        let a = 6.2831855 * (i as f32 + h(2.0)) / RAYS as f32;
        let q = if mode == 0 { 1.0 - u * u } else { out };
        let (d, far) = ([0, 1, 2].map(|j| f_cos(a) * rt[j] + f_sin(a) * up[j]), sc * (0.4 + 1.3 * r * q * (0.6 + 0.6 * h(3.0))));
        let pos = [0, 1, 2].map(|j| ctr[j] + far * d[j]);
        let to_eye = unit([0, 1, 2].map(|j| eye[j] - pos[j]));
        let l = sc * (0.3 + 0.35 * h(4.0)) * (1.0 - 0.5 * u);
        flake(c, pos, d, to_eye, side(d, to_eye, rt), [0.8 * (h(5.0) - 0.5), 0.0], [l, 0.16 * l], ramp(paints, if mode == 0 { u } else { 0.2 + 0.8 * h(6.0) }), paints.glow);
    }
    false
}
const RAYS: usize = 22;
const BRUSH_N: usize = 182;
/// The hairs of the brush: concentric files of long thin flakes, each its own way round (one row of broad ones read as tiles).
const HAIRS: usize = 7;

/// A brushed ring of radius R round O in the plane of the units E1, E2, turned by SPIN: one stroke of HAIRS, thick (half-width W) and bright
/// at its head, thinning and darkening to its tail; it dries from the tail as K falls.
#[allow(clippy::too_many_arguments)]
fn brush_ring(c: &mut Ctx, o: [f32; 3], e1: [f32; 3], e2: [f32; 3], r: f32, w: f32, spin: f32, k: f32, seed: f32, paints: &Paints) {
    let (n, eye) = (cross(e1, e2), c.cam.eye);
    // (WHITE's paints run dull to bright)
    let tone = |q: f32| if paints.n == 2 { 1.0 - 0.9 * q } else { q };
    let m = BRUSH_N / HAIRS;
    let len = f_max(0.08, 1.7 * 6.2831855 * r / m as f32);
    for i in 0..BRUSH_N {
        let h = |j: f32| hash01(i as f32 * 7.13 + j, seed);
        let j = i % HAIRS;
        let g = |s: f32| hash01(j as f32 + s, seed + 21.0);
        // (Q 0 the head .. 1 the tail; each hair runs dry at its own place)
        let q = ((i / HAIRS) as f32 + 0.6 * h(2.0) + g(1.0)) / m as f32;
        if q > f_min(1.0, 1.6 * k) * (0.7 + 0.35 * g(2.0)) {
            continue;
        }
        let (ca, sa) = (f_cos(spin - 6.2831855 * q), f_sin(spin - 6.2831855 * q));
        let thick = f_min(1.0, 12.0 * q + 0.3) * (1.0 - 0.75 * q);
        let lt = 2.0 * (j as f32 + 0.5) / HAIRS as f32 - 1.0 + 0.25 * (h(3.0) - 0.5);
        let rr = r + w * thick * lt;
        let pos = [0, 1, 2].map(|j| o[j] + rr * (ca * e1[j] + sa * e2[j]) + 0.02 * h(5.0) * n[j]);
        let dir = [0, 1, 2].map(|j| ca * e2[j] - sa * e1[j]);
        let out = [0, 1, 2].map(|j| ca * e1[j] + sa * e2[j]);
        let up = if f_max(n[1], -n[1]) > 0.9 { [0.0, 1.0, 0.0] } else { unit([0, 1, 2].map(|j| eye[j] - pos[j])) };
        let l = len * (0.8 + 0.4 * h(6.0));
        flake(c, pos, dir, up, out, [0.4 * (h(7.0) - 0.5), 0.1 * (h(8.0) - 0.5)], [l, f_min(0.3 * l, w * thick * (0.2 + 0.3 * g(3.0)))], ramp(paints, tone((q + 0.5 * (g(4.0) - 0.5) + 0.2 * (h(9.0) - 0.5)).clamp(0.0, 1.0))), paints.glow);
    }
}

/// WHITE's state (and the awakening's regen): flakes leave the ground round him, circle in and up, quicker the nearer, and go into his
/// body H tall at the feet P. GATHER_N of them at full density, each GATHER_LIFE seconds.
const GATHER_N: f32 = 96.0;
const GATHER_LIFE: f32 = 1.2;
const GATHER_R: f32 = 1.7;
pub fn paint_gather(c: &mut Ctx, p: [f32; 3], h: f32, k: f32) {
    let nf = GATHER_N * c.fx.paint_density * k;
    let (n, clock, eye, paints) = (nf.ceil() as usize, c.clock, c.cam.eye, &BURST_WHITE);
    for i in 0..n {
        let ph = hash01(i as f32, 1.7) + clock / GATHER_LIFE;
        let (t, turn) = (f_mod(ph, 1.0), f_mod(ffloor(ph), 64.0));
        let hh = |j: f32| hash01(i as f32 * 7.13 + j, 5.0 + 0.37 * turn);
        let (a0, r0, y0, y1) = (6.2831855 * hh(1.0), GATHER_R * (0.65 + 0.35 * hh(2.0)), 0.05 + 0.25 * hh(3.0), h * (0.3 + 0.6 * hh(4.0)));
        let at = |t: f32| {
            let (r, a) = (0.15 + (r0 - 0.15) * (1.0 - libm::powf(t, 1.5)), a0 + 1.8 * t * t);
            [p[0] + r * f_cos(a), p[1] + y0 + (y1 - y0) * t * f_sqrt(t), p[2] + r * f_sin(a)]
        };
        let (pos, q) = (at(t), at(f_min(1.0, t + 0.02)));
        let q0 = at(f_max(0.0, t - 0.02));
        let dir = unit([0, 1, 2].map(|j| q[j] - q0[j]));
        let to_eye = unit([0, 1, 2].map(|j| eye[j] - pos[j]));
        let fl = 0.24 * f_min(1.0, nf - i as f32) * (0.75 + 0.5 * hh(5.0)) * f_max(0.02, f_min(1.0, f_min(t / 0.2, (1.0 - t) / 0.15)));
        flake(c, pos, dir, to_eye, side(dir, to_eye, c.cam.right), [1.2 * (hh(6.0) - 0.5), 0.3 * (hh(7.0) - 0.5)], [fl, 0.24 * fl], ramp(paints, t), paints.glow);
    }
}

/// BLUE's and ORANGE's state: N low tongues H tall round the feet P, RAD out, those behind him only (as the auras').
#[allow(clippy::too_many_arguments)]
pub fn paint_low_flames(c: &mut Ctx, p: [f32; 3], h: f32, k: f32, n: usize, rad: f32, w: f32, paints: &Paints) {
    let (ex, ez) = (c.cam.eye[0] - p[0], c.cam.eye[2] - p[2]);
    let el = f_max(0.01, f_sqrt(ex * ex + ez * ez));
    for i in 0..n {
        let f = i as f32;
        let ang = 6.2831855 * (f + 0.3 * hash01(f, 1.3)) / n as f32;
        let (cs, sn) = (f_cos(ang), f_sin(ang));
        if (ex * cs + ez * sn) / el >= 0.35 {
            continue;
        }
        let hh = h * (0.75 + 0.5 * hash01(f, 3.7));
        strip(c, &|u| ([p[0] + rad * cs, p[1] + hh * u, p[2] + rad * sn], w * (1.0 - u)), hh, w, 40.0 + f, k, paints, RISE_END);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_palette_has_one_to_three_paints_and_the_flags_are_stripped() {
        for p in 0..16 {
            let a = paints_of(p as f32);
            assert!((1..=3).contains(&a.n));
            for flags in [128.0, 256.0, 256.0 + 64.0, 128.0 + 32.0] {
                let b = paints_of(p as f32 + flags);
                assert_eq!((a.n, a.cols), (b.n, b.cols), "palette {p} + {flags}");
            }
        }
        assert_eq!(paints_of(PAL_FIRE).n, 3);
        assert_eq!(paints_of(PAL_INK).n, 2);
    }

    #[test]
    fn a_ramp_runs_from_the_first_paint_to_the_last_without_a_jump() {
        for p in [paints_of(PAL_FIRE), paints_of(PAL_INK)] {
            assert_eq!((ramp(&p, 0.0), ramp(&p, 1.0)), (p.cols[0], p.cols[p.n - 1]));
            for i in 0..1000 {
                let (a, b) = (ramp(&p, i as f32 / 1000.0), ramp(&p, (i + 1) as f32 / 1000.0));
                assert!((0..3).all(|c| (a[c] - b[c]).abs() < 0.01), "a jump at {i}: {a:?} {b:?}");
            }
        }
    }

    /// STYLE_OIL §6.9: late in a match (clock 600) a tongue 0.2 % longer leaves every flake at the same fraction of it (the rate was
    /// 1 m/s, and the flakes' phases jumped by CLOCK x the change: 「還是有些焰氣會有還會抽動的情形」).
    #[test]
    fn a_tongue_that_stretches_keeps_its_flakes_in_place() {
        let d = duel_data::Data::embedded();
        let mut fx = super::super::FxState::new(&d);
        fx.paint_mesh = 1;
        let (cam, mut cos) = (crate::draw::camera::Camera::default(), crate::rng::CosRng::default());
        let mut fracs = |l: f32| {
            let mut out = crate::draw::frame::FrameOut::default();
            let mut c = Ctx { out: &mut out, cam: &cam, cos: &mut cos, fx: &mut fx, clock: 600.0 };
            let t = Toon::new(3.0, 1.0);
            assert!(paint_ribbon(&mut c, [0.0; 3], [0.0, l, 0.0], 0.1, 0.0, &t, 1.0, &paints_of(PAL_FIRE)));
            out.dq.iter().map(|q| q[13] / l).collect::<Vec<f32>>()
        };
        let (a, b) = (fracs(1.0), fracs(1.002));
        let n = a.len().min(b.len()) - 1;
        assert!(n > 10);
        for i in 0..n {
            assert!((a[i] - b[i]).abs() < 0.01, "flake {i}: {} -> {}", a[i], b[i]);
        }
    }

    /// §6.10: the rise starts slow, is fastest and even through the intermittent flame, slows past the tip; `rise_tau` inverts it.
    #[test]
    fn a_flake_accelerates_holds_then_slows_and_the_rise_inverts() {
        let v = RISE_V * FLOW;
        let sp = |t: f32| (rise_u(t + 0.01, v) - rise_u(t, v)) / 0.01;
        let (t_c, t_1) = (rise_tau(U_C, v), rise_tau(1.0, v));
        assert!(sp(0.0) < 0.5 * v && (sp(t_c + 0.05) - v).abs() < 0.01 && (sp(t_1 - 0.05) - v).abs() < 0.01);
        assert!(sp(rise_tau(1.4, v)) < 0.8 * v, "the plume slows");
        for u in [0.05, 0.3, 0.4, 0.7, 1.0, 1.2, 1.4] {
            assert!((rise_u(rise_tau(u, v), v) - u).abs() < 1e-3, "u {u}");
        }
    }

    #[test]
    fn a_packed_colour_comes_back_and_the_blade_is_the_far_quarter() {
        for c in [[0.0, 0.0, 0.0], [1.0, 1.0, 1.0], [0.2, 0.6, 0.9]] {
            let u = unpack_rgb(pack_rgb(c)).expect("packed");
            assert!((0..3).all(|i| (u[i] - c[i]).abs() < 0.003), "{c:?} -> {u:?}");
        }
        assert!(unpack_rgb(0.0).is_none());
        let s = |y: f32, g: f32| [0.0, y, 0.0, 0.0, 0.0, 1.0, g, g, g];
        let b = blade_paint(&[s(0.0, 0.1), s(0.5, 0.2), s(0.9, 0.8), s(1.0, 0.6)]).expect("samples");
        assert!((b[0] - 0.7).abs() < 1e-6, "the mean of the two past 0.75 m: {b:?}");
        assert!(blade_paint(&[]).is_none());
    }
}
