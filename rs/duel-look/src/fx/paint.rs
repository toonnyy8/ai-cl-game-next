//! PAINT FLAMES (docs/style/STYLE_OIL.md §6; the user, 2026-12-21: 「你能把焰氣特效也都改成用這種顏料片呈現嗎？讓每種特效由 1~3 種顏料組成」):
//! every flame and aura stroke (a toon ribbon of a flame / aura palette) drawn as PAINT FLAKES instead of its ribbon. Stateless: a
//! strip's flakes are placed from its seed and the fx clock alone, each flowing from the base to the tip and shrinking as it goes, so
//! there is no pool, no state and nothing allocated; the flakes are draw records of the flake mesh (one instanced draw a run).
//! `FxState::paint_mesh` 0 (PAINT FLAKES off in the settings, or no mesh) draws the ribbon as before.
use super::shapes::{hash01, toon_ribbon, Toon, PAL_ASH, PAL_BLACK_SMOKE, PAL_BLOOD, PAL_BLUE, PAL_DUST, PAL_EMBER, PAL_FIRE, PAL_FLAME, PAL_GOLD, PAL_HIT, PAL_INK, PAL_JADE, PAL_REIATSU, PAL_SMOKE, PAL_SOUL, PAL_STEEL};
use super::{f_hypot3, Ctx};
use crate::draw::queue::{draw_mesh, DrawOpts};
use duel_sim::math::{f_cos, f_max, f_min, f_mod, f_sin};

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
        x if x == PAL_FIRE as i32 => p3([1.0, 0.894, 0.514], [1.0, 0.353, 0.118], [0.722, 0.102, 0.047], 0.45),
        x if x == PAL_EMBER as i32 => p2([0.91, 0.188, 0.102], [0.416, 0.039, 0.024], 0.35),
        x if x == PAL_REIATSU as i32 => p3([1.0, 0.957, 0.78], [1.0, 0.847, 0.227], [0.784, 0.541, 0.039], 0.35),
        x if x == PAL_INK as i32 => p2([0.047, 0.047, 0.071], [0.149, 0.157, 0.2], 0.0),
        x if x == PAL_STEEL as i32 => p2([0.784, 0.831, 0.894], [0.478, 0.549, 0.659], 0.25),
        x if x == PAL_HIT as i32 => p2([1.0, 1.0, 1.0], [0.784, 0.8, 0.839], 0.4),
        x if x == PAL_SMOKE as i32 => p2([0.769, 0.784, 0.816], [0.478, 0.502, 0.565], 0.0),
        x if x == PAL_DUST as i32 => p2([0.651, 0.667, 0.714], [0.416, 0.431, 0.486], 0.0),
        x if x == PAL_ASH as i32 => p2([0.816, 0.824, 0.847], [0.541, 0.557, 0.604], 0.1),
        x if x == PAL_SOUL as i32 => p2([0.902, 0.925, 0.957], [0.604, 0.659, 0.745], 0.3),
        x if x == PAL_BLOOD as i32 => p3([0.816, 0.063, 0.11], [0.416, 0.0, 0.031], [0.04, 0.0, 0.008], 0.2),
        x if x == PAL_BLACK_SMOKE as i32 => p2([0.063, 0.063, 0.094], [0.228, 0.243, 0.298], 0.0),
        x if x == PAL_BLUE as i32 => p3([1.0, 1.0, 1.0], [0.38, 0.639, 1.0], [0.122, 0.314, 0.722], 0.4),
        x if x == PAL_JADE as i32 => p3([0.918, 0.957, 0.933], [0.612, 0.769, 0.675], [0.431, 0.604, 0.502], 0.3),
        x if x == PAL_GOLD as i32 => p3([1.0, 0.965, 0.863], [0.847, 0.753, 0.502], [0.722, 0.604, 0.353], 0.3),
        x if x == PAL_FLAME as i32 => p3([0.98, 0.859, 0.647], [0.945, 0.514, 0.286], [0.557, 0.278, 0.216], 0.45),
        _ => p2([1.0, 1.0, 1.0], [0.784, 0.8, 0.839], 0.3),
    }
}

/// Ichigo's black flame on the slab: ink black, charcoal, a crimson tip.
pub const BLACK_FLAME: Paints = p3([0.03, 0.03, 0.045], [0.15, 0.15, 0.19], [0.5, 0.02, 0.07], 0.0);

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
    let n = [a[0] / l, a[1] / l, a[2] / l];
    let e = c.cam.eye;
    let s = side(n, [e[0] - p[0], e[1] - p[1], e[2] - p[2]], c.cam.right);
    let (ph, sw, b) = (t.ph, t.sway, t.bend);
    let at = |u: f32| {
        let off = sw * u * (f_sin(ph + 5.0 * u) + 0.5 * f_sin(1.7 * ph + 11.0 * u));
        let w = (w0 + (w1 - w0) * u) * (1.0 + 0.14 * f_sin(2.3 * ph + 9.0 * u));
        ([0, 1, 2].map(|i| p[i] + a[i] * u + s[i] * off + b[i] * u * u), w)
    };
    strip(c, &at, l, f_max(w0, w1), t.seed, k, paints);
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
    strip(c, &at, f_max(l, 1e-3), w, seed, k, paints);
    true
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

/// Flakes flowing up (1 m/s, at most 3 strip lengths a second) a strip L long, at most W wide (AT: its centre and half-width at u):
/// as many as overlap (the area about three times over, a flake every half a flake along it; 6 .. 48), bunched toward the centre line, each leaving at the base, its size growing
/// over the first tenth and then following the strip's width (a tongue's taper, at least 0.45), its paint by where it is (the first paint at the base, the last at the tip, the borders jittered).
fn strip(c: &mut Ctx, at: &dyn Fn(f32) -> ([f32; 3], f32), l: f32, w: f32, seed: f32, k: f32, paints: &Paints) {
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
    let n = (f_min(48.0, f_max(6.0, nf)) + 0.5) as usize;
    let rate = f_min(3.0, f_max(0.4, 1.0 / l));
    let (eye, clock, mesh) = (c.cam.eye, c.clock, c.fx.paint_mesh);
    let toon = [2.0, -10.0, 0.2, 0.0];
    for i in 0..n {
        let h = |j: f32| hash01(i as f32 * 7.13 + j, seed);
        let u = f_mod(h(1.0) + clock * rate, 1.0);
        let (p, wu) = at(u);
        let (q, _) = at(f_min(1.0, u + 0.03));
        let (p0, _) = at(f_max(0.0, u - 0.03));
        let dir = unit([q[0] - p0[0], q[1] - p0[1], q[2] - p0[2]]);
        let to_eye = unit([eye[0] - p[0], eye[1] - p[1], eye[2] - p[2]]);
        let s = side(dir, to_eye, c.cam.right);
        let v = (h(2.0) + h(8.0) - 1.0) * 0.7 * wu;
        let dp = (h(7.0) + h(9.0) - 1.0) * 0.25 * wu;
        let dv = cross(s, dir);
        let pos = [0, 1, 2].map(|j| p[j] + s[j] * v + dv[j] * dp);
        // (every flake drawn, however small: a strip's count stays the same from frame to frame)
        let grow = f_max(0.05, f_min(1.0, u / 0.1)) * f_max(0.45, f_min(1.0, wu / w));
        let fl = fl0 * (0.8 + 0.4 * h(3.0)) * grow * (0.4 + 0.6 * k);
        let fw = fw0 / fl0 * fl;
        let x = u * paints.n as f32 + 0.9 * (h(4.0) - 0.5);
        let col = paints.cols[(f_max(0.0, x) as usize).min(paints.n - 1)];
        // the face toward the eye, turned about the long axis (±0.8 rad) so the toon light splits the flakes into two tones
        let ang = 1.6 * (h(5.0) - 0.5);
        let nn = [0, 1, 2].map(|j| to_eye[j] * f_cos(ang) + s[j] * f_sin(ang));
        let d = nn[0] * dir[0] + nn[1] * dir[1] + nn[2] * dir[2];
        let nrm = unit([nn[0] - dir[0] * d, nn[1] - dir[1] * d, nn[2] - dir[2] * d]);
        let sd = cross(dir, nrm);
        let tw = 0.35 * (h(6.0) - 0.5);
        let (ct, st) = (f_cos(tw), f_sin(tw));
        let (dr, sr) = ([0, 1, 2].map(|j| dir[j] * ct + sd[j] * st), [0, 1, 2].map(|j| sd[j] * ct - dir[j] * st));
        let m = [
            dr[0] * fl, dr[1] * fl, dr[2] * fl, 0.0, nrm[0], nrm[1], nrm[2], 0.0, sr[0] * fw, sr[1] * fw, sr[2] * fw, 0.0, pos[0], pos[1], pos[2], 1.0,
        ];
        draw_mesh(c.out, mesh, &m, &DrawOpts { tint: Some(col), toon: Some(toon), emissive: paints.glow, ..DrawOpts::default() });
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
}
