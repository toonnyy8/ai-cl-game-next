//! port: duel/lisp/vfx.lisp's lights and auras (LIGHTS-FLUSH, FLASH-LIGHT, N-OF, %BRUSH-AURA, %KIKON-AURA, %REIATSU-AURA, VFX-AURA,
//! VFX-BREAKER-RING), draw.lisp's aura tail of DRAW-FIGHTER (DRAW-AURA, ONI-AURA-K, RUSH-LIFT, BODY-LIFT) and hud-screens.lisp
//! AURA-CAP-UPDATE.
use super::shapes::*;
use super::paint::flame_ribbon;
use super::{f_hypot3, Ctx, Em, P_T_BLOB};
use duel_sim::math::{f_cos, f_hypot, f_max, f_min, f_mod, f_sin, f_sqrt};

/// vfx.lisp +LIVE-CAP+: no new VFX particles while the pool holds this many.
const LIVE_CAP: usize = 1150;

/// port: vfx.lisp LIGHTS-FLUSH — the 0.15 s hit flash while it lasts.
pub fn lights_flush(c: &mut Ctx) {
    let fl = c.fx.flash;
    let age = c.clock - fl[6];
    if -0.001 < age && age < 0.15 {
        c.light(fl[0], fl[1], fl[2], fl[3], fl[4], fl[5], 6.0, 2.0 * (1.0 - age / 0.15), 6);
    }
}

/// port: vfx.lisp FLASH-LIGHT — start the 0.15 s hit-flash light at (x y z).
pub fn flash_light(c: &mut Em, x: f32, y: f32, z: f32, r: f32, g: f32, b: f32) {
    c.fx.flash = [x, y, z, r, g, b, c.clock, 0.0];
}

/// port: vfx.lisp N-OF — particles to emit this frame for RATE a second (0 near the budget; one draw otherwise).
pub fn n_of(c: &mut Em, rate: f32, dt: f32) -> usize {
    if c.fx.live < LIVE_CAP {
        let fd = c.fx.knobs.fire_density;
        duel_sim::cl::floor_f32(rate * dt * fd + c.rnd()) as usize
    } else {
        0
    }
}

/// port: fx-shapes.lisp %T-BLOB (the arguments already evaluated, left to right).
#[allow(clippy::too_many_arguments)]
pub fn t_blob(c: &mut Em, x: f32, y: f32, z: f32, vx: f32, vy: f32, vz: f32, life: f32, size: f32, grav: f32, wob: f32, pal: f32) {
    c.fx.emit_a(P_T_BLOB, x, y, z, vx, vy, vz, life, size, grav, wob, 0.0, 0.0, pal);
}

/// port: vfx.lisp %BRUSH-AURA without ALL / SHEAR: N tongues of PAL round the body at RAD, behind and at the sides only, white core
/// lines in the back ones when WHITE.
#[allow(clippy::too_many_arguments)]
fn brush_aura(c: &mut Ctx, x: f32, y: f32, z: f32, h: f32, k: f32, pal: f32, n: usize, rad: f32, w: f32, white: bool) {
    brush_aura_x(c, x, y, z, h, k, pal, n, rad, w, white, false, None);
}

/// STYLE_INKWASH (notes §6 "Auras"): the ink-wash palette of an aura's PAL (its flame flag stripped: an ink shape is never flame
/// class; its glass level kept: an ink shape at a glass level draws through RP_FXT_G, blended at g / 4, so *REIATSU-GLASS* still
/// makes the auras see-through), or None for fire (FIRE, EMBER, FLAME stay fire: STYLE_STORM §15). White energy (HIT: the WHITE
/// burst, the Nozarashi's inner tongues, the flecks) becomes paper inside an ink rim (the ASH wash), so a WHITE burst still reads white.
pub fn ink_of(pal: f32) -> Option<f32> {
    let q = if pal >= TOON_FLAME { pal - TOON_FLAME } else { pal };
    let p = f_mod(q, 32.0);
    let g = q - p; // 32 x the glass level
    let p = if p == PAL_HIT { PAL_ASH } else { p };
    (p != PAL_FIRE && p != PAL_EMBER && p != PAL_FLAME).then_some(INK + p + g)
}

/// port: vfx.lisp %BRUSH-AURA — ALL draws the camera-side tongues too (殘日獄衣); SHEAR (sx sz) bends each tongue back by them x its
/// height at the tip, x u^2 along it (FX-RIBBON :BEND).
#[allow(clippy::too_many_arguments)]
fn brush_aura_x(c: &mut Ctx, x: f32, y: f32, z: f32, h: f32, k: f32, pal: f32, n: usize, rad: f32, w: f32, white: bool, all: bool, shear: Option<[f32; 2]>) {
    // (ink: every tongue is a wet stroke drying toward its tip (the heat lane: T5 opens its bristles, the T1 rim widens), the
    // owner's colour inside an ink rim; the shader's paper core takes the white core lines' place)
    let ink = ink_of(pal);
    let (fp, pk, step) = (flow_ph(c.clock), toon_a(ink.unwrap_or(pal), 0.95 * k), 6.2831855 / n as f32);
    let e = c.cam.eye;
    let (ex, ez) = (e[0] - x, e[2] - z);
    let el = f_max(0.01, f_hypot(ex, ez));
    let wpal = PAL_HIT + 32.0 * ffloor(pal / 32.0);
    for i in 0..n {
        let f = i as f32;
        let ang = step * f + 0.3 * hash01(f, 1.3);
        let (cs, sn) = (f_cos(ang), f_sin(ang));
        let front = (ex * cs + ez * sn) / el;
        if all || front < 0.35 {
            // (STYLE_OIL §6.7: as flakes each tongue keeps its height: its pumping carried every flake on it up and back down)
            let hh = h * (0.8 + 0.45 * super::paint::tongue01(c, c.clock, f, 3.7));
            let lean = 0.25 * (flow01(c.clock, f, 5.9) - 0.5);
            let (bx, bz, sd) = (x + rad * cs, z + rad * sn, -1.0 - f);
            let bend = shear.map_or([0.0; 3], |[sx, sz]| [sx * hh, 0.0, sz * hh]);
            flame_ribbon(c, [bx, y, bz], [lean * cs, hh, lean * sn], w, 0.0, &Toon { ph: f + fp, sway: 0.12, bend, ..Toon::new(sd, pk) });
            if white && ink.is_none() && front < -0.4 && c.fx.paint_mesh == 0 {
                let wk = toon_a(wpal, 0.95 * k);
                toon_ribbon(c, [bx, y + 0.1, bz], [0.7 * lean * cs, 0.6 * hh, 0.7 * lean * sn], 0.035, 0.0, &Toon { wob: 0.1, segs: 3, ..Toon::new(sd, wk) });
            }
        }
    }
}

/// port: vfx.lisp GARB-TILT-ANGLE — the wings' tilt off upright for a flatness M (70 deg x M, M cut at 1.1).
pub fn garb_tilt_angle(m: f32) -> f32 {
    1.2217305 * f_min(m, 1.1)
}

/// port: vfx.lisp %GARB-AURA — Yamamoto's 殘日獄衣 at the feet (x y z), H tall, K its presence (< 1) or flare (> 1), DT the scraps'
/// seconds; SH (sx sz) the trailing lean (every tongue and wing bent back from its root), WF (with SH) how flat the wings lie (0 .. 1,
/// WITH-GARB-TILT: the 西 Kikon's walk); ROBE (how far, 0 .. 1; the unit behind him) the robe in place of the tongues (STYLE_OIL §6.4).
#[allow(clippy::too_many_arguments)]
pub fn garb_aura(c: &mut Ctx, x: f32, y: f32, z: f32, h: f32, k: f32, dt: f32, sh: Option<[f32; 2]>, wf: Option<f32>, robe: Option<(f32, [f32; 2])>) {
    // (STYLE_OIL §6.3: fewer flakes in 殘日獄衣, the user, 2026-12-21: 「殘日獄衣的顏料片可以用少一點」)
    c.fx.paint_density = GARB_PAINT_DENSITY;
    // (WITH-GARB-TILT's frame: the downwind unit, the tilt's cos / sin, the curl)
    let tilt = match (sh, wf) {
        (Some([shx, shz]), Some(gwf)) => {
            let gsl = f_hypot(shx, shz);
            let (gdx, gdz) = if gsl > 1e-3 { (shx / gsl, shz / gsl) } else { (1.0, 0.0) };
            let gth = garb_tilt_angle(gwf);
            Some((gwf, gdx, gdz, f_cos(gth), f_sin(gth), 0.18 * f_min(1.0, gwf)))
        }
        _ => None,
    };
    // (STYLE_OIL §6.5: under 1 K was only the garb's presence, so levels 0 and 1 (0.42, 0.7) looked alike (the user, 2026-12-21:
    // 「我感覺不出正常的獄衣跟 NS2a 一段強化後有什麼差異」); 西's garb as flakes takes K as its size all the way: as tall and as wide, at full
    // presence (from 0.3 up)
    let sized = robe.is_some() && c.fx.paint_mesh != 0;
    let (kc, fl) = if sized { (f_clamp(k / 0.3, 0.0, 1.0), f_max(0.0, k)) } else { (f_clamp(k, 0.0, 1.0), f_max(1.0, k)) };
    let fr = 1.0 + 0.3 * (fl - 1.0);
    // (STYLE_OIL §6.4: the tongues fade as the robe comes)
    let (rb, back) = robe.map_or((0.0, [0.0; 2]), |(r, b)| (f_clamp(r, 0.0, 1.0), b));
    if rb > 0.0 {
        garb_robe(c, x, y, z, h, rb * kc, fr, back);
    }
    let kt = kc * (1.0 - rb);
    let (fp, pk) = (flow_ph(c.clock), toon_a(PAL_FLAME, 0.95 * kt));
    if kt > 0.02 {
        brush_aura_x(c, x, y, z, 0.8 * h * fl, kt, PAL_FLAME, 9, 0.34 * fr, 0.16 * fr, false, true, sh);
        brush_aura_x(c, x, y, z, 0.62 * h * fl, kt, PAL_FLAME, 6, 0.25 * fr, 0.12 * fr, false, true, sh);
    }
    let rt = c.cam.right;
    let rl = f_max(1e-3, f_hypot(rt[0], rt[2]));
    let (hx, hz) = (rt[0] / rl, rt[2] / rl);
    for sg in 0..2 {
        for j in 0..3 {
            if kt <= 0.02 {
                break;
            }
            let (sgn, jf) = (if sg == 0 { 1.0 } else { -1.0 }, j as f32);
            let (b_out, b_up, t_out, t_up, w0) = match j {
                0 => (0.12, 0.7, 0.55, 1.2, 0.17),
                1 => (0.1, 0.62, 0.36, 1.27, 0.12),
                _ => (0.16, 0.66, 0.66, 1.0, 0.13),
            };
            let w = fr * w0;
            let vary = 0.92 + 0.16 * super::paint::tongue01(c, c.clock, jf + 3.0 * sg as f32, 4.7);
            let (bx, by, bz) = (x + sgn * b_out * fr * hx, y + b_up * h, z + sgn * b_out * fr * hz);
            let (ax, ay, az) = (sgn * (t_out - b_out) * fr * fl * hx, (t_up - b_up) * h * fl * vary, sgn * (t_out - b_out) * fr * fl * hz);
            let wsd = -40.0 - jf - 3.0 * sg as f32;
            let t = |bend: [f32; 3]| Toon { ph: fp + jf, sway: 0.07, bend, ..Toon::new(wsd, pk) };
            match (sh, tilt) {
                (Some(_), Some((gwf, dx, dz, tc, ts, kb))) if gwf > 0.0 => {
                    // port: vfx.lisp WITH-GARB-TILT (Rodrigues about (dz 0 -dx), less the curl)
                    let kv = dz * ax - dx * az;
                    let l = f_hypot3(ax, ay, az);
                    let u = 1.0 - tc;
                    let cx = ax * tc + dx * ay * ts + dz * kv * u;
                    let cy = ay * tc - (dx * ax + dz * az) * ts;
                    let cz = (az * tc + dz * ay * ts) - dx * kv * u;
                    let (gbx, gby, gbz) = (-(kb * l * tc * dx), kb * l * ts, -(kb * l * tc * dz));
                    flame_ribbon(c, [bx, by, bz], [cx - gbx, cy - gby, cz - gbz], w, 0.0, &t([gbx, gby, gbz]));
                }
                (Some([shx, shz]), _) => {
                    let sl = f_max(1e-3, f_hypot(shx, shz));
                    let wl = f_min(2.4, 0.9 / sl) * f_hypot3(ax, ay, az);
                    flame_ribbon(c, [bx, by, bz], [ax, ay, az], w, 0.0, &t([shx * wl, 0.0, shz * wl]));
                }
                (None, _) => flame_ribbon(c, [bx, by, bz], [ax, ay, az], w, 0.0, &t([0.0; 3])),
            }
        }
    }
    tring(c, x, y, z, 0.48 * fr, 0.07, PAL_FLAME, 0.95 * kc, 0.0, 24);
    tring(c, x, y, z, 0.34 * fr, 0.03, PAL_FLAME, 0.8 * kc, 2.0, 24);
    let c2 = &mut c.em();
    let n = if c2.fx.paint_mesh != 0 { 0 } else { n_of(c2, 14.0 * kc, dt) }; // (§6.13: no round scraps among the flakes)
    for _ in 0..n {
        let px = x + c2.rr(-0.4, 0.4);
        let py = y + h * c2.rr(0.2, 0.9);
        let pz = z + c2.rr(-0.4, 0.4);
        let vx = c2.rr(-0.2, 0.2);
        let vy = c2.rr(1.2, 2.2);
        let vz = c2.rr(-0.2, 0.2);
        let l = c2.rr(0.3, 0.5);
        let s = c2.rr(0.06, 0.11);
        t_blob(c2, px, py, pz, vx, vy, vz, l, s, -1.0, 0.3, PAL_FLAME);
    }
    c.light(x, y + 1.0, z, 1.0, 0.58, 0.28, 5.0, 1.2 * kc * fl, 8);
    c.fx.paint_density = 1.0;
}

/// 殘日獄衣's flake count x (STYLE_OIL §6.3).
pub const GARB_PAINT_DENSITY: f32 = 0.5;

/// STYLE_OIL §6.4 (the user, 2026-12-21: 「NS2b 跟毀魂技不再以束狀，而是增大面積並向後飛散變成類似袍子的造型」): 殘日獄衣 as a robe of
/// flame round him at (x y z), H tall, presence K, FR its flare: panels from a wide hem trailing behind him (BACK, the unit) up to his
/// shoulders, the paint rising up them, and the hem's scraps blown back and up. Open at the front (the panels there shorter and thin).
#[allow(clippy::too_many_arguments)]
fn garb_robe(c: &mut Ctx, x: f32, y: f32, z: f32, h: f32, k: f32, fr: f32, back: [f32; 2]) {
    if k <= 0.02 {
        return;
    }
    // (STYLE_OIL §6.11: the robe stays one piece, no puffs (the user, 2026-12-22: 「我希望讓孢子團連續」, the robe's))
    c.fx.paint_puffs = false;
    garb_robe_panels(c, x, y, z, h, k, fr, back);
    c.fx.paint_puffs = true;
}

#[allow(clippy::too_many_arguments)]
fn garb_robe_panels(c: &mut Ctx, x: f32, y: f32, z: f32, h: f32, k: f32, fr: f32, back: [f32; 2]) {
    let bl = f_max(1e-3, f_hypot(back[0], back[1]));
    let (bx, bz) = (back[0] / bl, back[1] / bl);
    let (fp, pk) = (flow_ph(c.clock), toon_a(PAL_FLAME, 0.95 * k));
    const N: usize = 14;
    for j in 0..N {
        let a = std::f32::consts::TAU * (j as f32 + 0.5) / N as f32;
        let (dx, dz) = (f_cos(a), f_sin(a));
        let behind = 0.5 * (1.0 + dx * bx + dz * bz); // (1 straight behind him, 0 in front)
        let open = f_min(1.0, behind / 0.2); // (the front panels thin: the robe open at the front)
        let (r0, r1) = (0.22 * fr, (0.45 + 0.35 * behind) * fr);
        let trail = 0.5 * behind * k * fr;
        let hem = [x + r1 * dx + trail * bx, y + 0.04, z + r1 * dz + trail * bz];
        let top = [x + r0 * dx, y + (0.62 + 0.18 * behind) * h, z + r0 * dz];
        let jf = j as f32;
        let t = Toon { ph: fp + jf, sway: 0.05, ..Toon::new(-700.0 - jf, pk) };
        flame_ribbon(c, hem, [top[0] - hem[0], top[1] - hem[1], top[2] - hem[2]], 0.17 * fr * open, 0.05 * fr * open, &t);
        // the hem's scraps blown back (and the back's off its shoulders), rising as they go
        let fly = (0.3 + 0.6 * behind) * k * fr;
        let t2 = Toon { ph: 1.3 * fp + jf, sway: 0.12, ..Toon::new(-740.0 - jf, pk) };
        flame_ribbon(c, hem, [bx * fly + 0.15 * dx, 0.25 + 0.3 * behind, bz * fly + 0.15 * dz], 0.13 * fr * open, 0.0, &t2);
        if behind > 0.6 {
            let t3 = Toon { ph: 1.1 * fp + jf, sway: 0.1, ..Toon::new(-780.0 - jf, pk) };
            flame_ribbon(c, top, [bx * 0.6 * fly, 0.2, bz * 0.6 * fly], 0.08 * fr, 0.0, &t3);
        }
    }
}

/// White flecks rising (the reiatsu / burst / evolution / Kikon kinds' N-OF loops): `n` blobs of RAD spread, rising VY0..VY1.
#[allow(clippy::too_many_arguments)]
fn flecks(c: &mut Em, n: usize, x: f32, y: f32, z: f32, h: f32, rad: f32, hy: [f32; 2], vy: [f32; 2], life: [f32; 2], size: [f32; 2], wob: f32, pal: f32) {
    if c.fx.paint_mesh != 0 {
        return; // (STYLE_OIL §6.13: the aura's own flakes rise; no round drops among them)
    }
    let pal = ink_of(pal).unwrap_or(pal); // (ink drops, drying as they rise; fire flecks stay fire)
    for _ in 0..n {
        let px = x + c.rr(-rad, rad);
        let py = y + h * c.rr(hy[0], hy[1]);
        let pz = z + c.rr(-rad, rad);
        let v = c.rr(vy[0], vy[1]);
        let l = c.rr(life[0], life[1]);
        let s = c.rr(size[0], size[1]);
        t_blob(c, px, py, pz, 0.0, v, 0.0, l, s, 0.0, wob, pal);
    }
}

/// port: vfx.lisp VFX-AURA — the body aura KIND at the feet (x y z) of a fighter HEIGHT tall, presence K; DT the frame's effect
/// seconds. KIND is a VFX-AURA keyword's name (lower case): draw/fighter.rs calls a kit's :aura function itself (`aura`).
#[allow(clippy::too_many_arguments, clippy::approx_constant)]
pub fn vfx_aura(c: &mut Ctx, x: f32, y: f32, z: f32, height: f32, kind: &str, dt: f32, k: f32) {
    let h = height;
    let ka = aura_ka(c, x, y, z, h, k);
    let glass = c.fx.knobs.glass;
    match kind {
        "burst-white" | "burst-blue" | "burst-orange" => {
            let kc = f_clamp(k, 0.0, 1.0);
            if c.fx.paint_mesh != 0 {
                // (STYLE_OIL §8.3: gathered in, a thin layer close to him, a low blaze his motion sheds from)
                use super::paint::{paint_gather, paint_low_flames, BURST_BLUE, BURST_ORANGE};
                return match kind {
                    "burst-white" => paint_gather(c, [x, y, z], h, kc),
                    "burst-blue" => paint_low_flames(c, [x, y, z], 0.42 * h, kc, 8, 0.36, 0.1, &BURST_BLUE),
                    _ => paint_low_flames(c, [x, y, z], 0.5 * h, kc, 8, 0.46, 0.15, &BURST_ORANGE),
                };
            }
            let pal = match kind {
                "burst-white" => PAL_HIT,
                "burst-blue" => PAL_BLUE,
                _ => PAL_FIRE,
            };
            brush_aura(c, x, y, z, 0.95 * h, kc, pal + TOON_FLAME, 8, 0.46, 0.15, true);
            let r = 0.7 + 0.05 * flow01(c.clock, 0.0, 4.1);
            tring(c, x, y, z, r, 0.05, ink_of(pal).unwrap_or(pal + TOON_FLAME), 0.9 * kc, 0.0, 32);
            let n = n_of(&mut c.em(), 8.0, dt);
            flecks(&mut c.em(), n, x, y, z, h, 0.4, [0.1, 0.8], [1.2, 2.2], [0.3, 0.5], [0.02, 0.035], 0.1, pal);
        }
        "evolution" => {
            brush_aura(c, x, y, z, 0.85 * h, 0.8 * f_clamp(k, 0.0, 1.0), PAL_STEEL + TOON_FLAME, 5, 0.33, 0.09, false);
            let n = n_of(&mut c.em(), 8.0, dt);
            flecks(&mut c.em(), n, x, y, z, h, 0.35, [0.1, 0.8], [0.8, 1.6], [0.4, 0.7], [0.015, 0.03], 0.1, PAL_HIT);
        }
        "reiatsu" | "nozarashi" | "nomihose" => {
            let (gi, awake) = match kind {
                "reiatsu" => (0, false),
                "nozarashi" => (1, true),
                _ => (2, true),
            };
            reiatsu_aura(c, x, y, z, if kind == "nomihose" { 1.6 * h } else { h }, ka, awake, glass[gi]);
            let rate = match kind {
                "nomihose" => 22.0,
                "nozarashi" => 12.0,
                _ => 5.0,
            };
            let n = n_of(&mut c.em(), rate, dt);
            flecks(&mut c.em(), n, x, y, z, h, 0.45, [0.1, 0.8], [1.2, 2.4], [0.3, 0.6], [0.015, 0.03], 0.1, PAL_HIT);
        }
        "bound" => {
            let c = &mut c.em();
            let n = n_of(c, 10.0, dt);
            for _ in 0..n {
                let px = x + c.rr(-0.35, 0.35);
                let pz = z + c.rr(-0.35, 0.35);
                let vx = c.rr(-0.2, 0.2);
                let vy = c.rr(0.4, 0.9);
                let vz = c.rr(-0.2, 0.2);
                let l = c.rr(0.8, 1.2);
                let s = c.rr(0.04, 0.07);
                t_blob(c, px, 0.1, pz, vx, vy, vz, l, s, -0.1, 0.2, PAL_ASH);
            }
        }
        "oni" => {
            let kc = f_clamp(k, 0.0, 1.0);
            let (gb, gi) = (32.0 * glass[3] as f32, 32.0 * glass[4] as f32);
            brush_aura(c, x, y, z, 1.35 * h, kc, PAL_INK + gi + TOON_FLAME, 9, 0.5, 0.2, false);
            brush_aura(c, x, y, z, 1.05 * h, kc, PAL_BLOOD + gb + TOON_FLAME, 9, 0.4, 0.16, true);
            let n = n_of(&mut c.em(), 18.0 * kc, dt);
            flecks(&mut c.em(), n, x, y, z, h, 0.4, [0.1, 1.2], [1.5, 3.0], [0.4, 0.7], [0.02, 0.04], 0.15, PAL_BLOOD);
            c.light(x, y + 1.2, z, 1.0, 0.15, 0.12, 5.0, 0.9 * kc, 8);
        }
        "kikon" => {
            let (h2, k2) = (0.95 * h, f_clamp(k, 0.3, 1.0));
            brush_aura(c, x, y, z, h2, k2, PAL_BLOOD + TOON_FLAME, 7, 0.5, 0.2, true);
            let r = 0.72 + 0.06 * flow01(c.clock, 0.0, 8.3);
            tring(c, x, y, z, r, 0.07, INK_BLOOD, 0.95 * k2, 0.0, 32);
            let n = n_of(&mut c.em(), 10.0, dt);
            flecks(&mut c.em(), n, x, y, z, h, 0.4, [0.2, 0.9], [1.0, 2.0], [0.4, 0.7], [0.025, 0.045], 0.2, PAL_BLOOD);
            c.light(x, y + 1.0, z, 1.0, 0.15, 0.2, 4.5, 1.0, 6);
        }
        "breaker" => {
            let pk = f_clamp(0.55 + 0.45 * k, 0.0, 1.0);
            let gr = 1.0 + 0.25 * f_clamp(k - 1.0, 0.0, 1.0);
            brush_aura(c, x, y, z, 1.1 * h * gr, pk, PAL_INK, 7, 0.5, 0.2, false);
            brush_aura(c, x, y, z, 0.9 * h * gr, pk, PAL_REIATSU, 7, 0.4, 0.16, true);
            let n = n_of(&mut c.em(), 14.0 * pk, dt);
            flecks(&mut c.em(), n, x, y, z, h, 0.4, [0.2, 0.9], [1.0, 2.0], [0.3, 0.6], [0.03, 0.05], 0.2, PAL_BLOOD);
            c.light(x, y + 1.0, z, 1.0, 0.3, 0.2, 5.0, 1.2 * pk, 5);
        }
        "hellfire" => {
            let (kc, fp) = (f_clamp(k, 0.0, 1.0), flow_ph(c.clock));
            brush_aura(c, x, y, z, 0.8 * h, kc, PAL_FIRE, 7, 0.38, 0.17, false);
            for j in 0..8 {
                let f = j as f32;
                let an = 0.7854 * f + 0.3 * hash01(f, 7.1);
                let hh = 0.3 * (0.7 + 0.7 * super::paint::tongue01(c, c.clock, f, 2.9));
                tongue(c, [x + 0.55 * f_cos(an), y + 0.02, z + 0.55 * f_sin(an)], [0.0, hh, 0.0], 0.09, PAL_FIRE, 0.95 * kc, 70.0 + f, fp + f, 0.02, 3, 0.3);
            }
            tring(c, x, y, z, 0.55, 0.07, PAL_EMBER, 0.9 * kc, 0.0, 24);
            let c2 = &mut c.em();
            let n = n_of(c2, 16.0 * kc, dt);
            for _ in 0..n {
                let px = x + c2.rr(-0.35, 0.35);
                let py = y + h * c2.rr(0.1, 0.8);
                let pz = z + c2.rr(-0.35, 0.35);
                let vx = c2.rr(-0.2, 0.2);
                let vy = c2.rr(1.2, 2.2);
                let vz = c2.rr(-0.2, 0.2);
                let l = c2.rr(0.3, 0.5);
                let s = c2.rr(0.05, 0.1);
                t_blob(c2, px, py, pz, vx, vy, vz, l, s, -1.0, 0.3, PAL_FIRE);
            }
            c.light(x, y + 0.6, z, 1.0, 0.4, 0.1, 4.5, 0.8 * kc, 8);
        }
        "garb" => garb_aura(c, x, y, z, h, k, dt, None, None, None),
        // (a kit's aura function: draw/fighter.rs's `aura` calls it with the fighters it reads; LookTable::new binds every upper-case
        // :aura, so none reaches this match)
        "ICHIGO-AURA-BASE" | "ICHIGO-AURA-KESSA" => unreachable!("kit aura {kind}: draw/fighter.rs calls it (bound at LookTable::new)"),
        // (VFX-AURA's catch-all funcalls a kind only when it is fbound, and no keyword is: :heat (the Bankai's) or any other unknown
        // keyword draws nothing)
        _ => {}
    }
}

/// VFX-AURA's presence KA: K clamped, faded within ~4 m of the eye and by `*aura-cap*` (what it passes a kit's aura function).
pub fn aura_ka(c: &Ctx, x: f32, y: f32, z: f32, h: f32, k: f32) -> f32 {
    let e = c.cam.eye;
    let (ex, ey, ez) = (e[0] - x, e[1] - (y + 0.6 * h), e[2] - z);
    let near = f_clamp((super::f_hypot3(ex, ey, ez) - 1.5) / 2.5, 0.35, 1.0);
    near * c.fx.aura_cap * f_clamp(k, 0.0, 1.0)
}

/// port: vfx.lisp %REIATSU-AURA — Kenpachi's yellow brush flame (AWAKE: the Nozarashi's 9 wider tongues, the inner white ones, the
/// ring and the light); GLASS the see-through level.
#[allow(clippy::too_many_arguments)]
fn reiatsu_aura(c: &mut Ctx, x: f32, y: f32, z: f32, h: f32, k: f32, awake: bool, glass: i64) {
    let g = 32.0 * glass as f32 + TOON_FLAME;
    if awake {
        brush_aura(c, x, y, z, 1.05 * h, k, PAL_REIATSU + g, 9, 0.5, 0.19, true);
        brush_aura(c, x, y, z, 0.7 * h, k, PAL_HIT + g, 3, 0.3, 0.06, false);
        let r = 0.8 + 0.06 * flow01(c.clock, 0.0, 8.3);
        tring(c, x, y, z, r, 0.06, INK_REIATSU, 0.95 * k, 0.0, 32);
        c.light(x, y + 1.2, z, 1.0, 0.8, 0.25, 5.0, 0.7, 8);
    } else {
        brush_aura(c, x, y, z, 0.8 * h, k, PAL_REIATSU + g, 7, 0.45, 0.16, true);
    }
}

/// port: vfx.lisp VFX-BREAKER-RING — a steady BLOOD ring and an INK ripple every 0.4 s under a Breaker.
pub fn vfx_breaker_ring(c: &mut Ctx, x: f32, z: f32, age: f32) {
    let sa = sage(c.clock, age, 2.0);
    let f = f_mod(sa, 0.4) / 0.4;
    let dr = drawing_no(c.clock, 12.0);
    tring(c, x, 0.0, z, 0.8, 0.08, INK_BLOOD, 0.95, ((duel_sim::cl::floor_f32(dr) as i32) % 5) as f32, 24);
    tring(c, x, 0.0, z, 0.95 + 1.4 * f, 0.05, INK_WASH, 0.95 * (1.0 - f), 3.0, 24);
}

/// port: hud-screens.lisp AURA-CAP-UPDATE — `*aura-cap*` for the next frame: 0.5 within 2.5 m, 1 from 3.5 m (P / Q the drawn places
/// when both fighters are alive).
pub fn aura_cap_update(cap: &mut f32, pq: Option<([f32; 3], [f32; 3])>) {
    *cap = match pq {
        Some((p, q)) => {
            let d = f_sqrt(crate::draw::camera::pow2(p[0] - q[0]) + crate::draw::camera::pow2(p[2] - q[2]));
            f_max(0.5, f_min(1.0, 0.5 + 0.5 * (d - 2.5)))
        }
        None => 1.0,
    };
}

// ---------------------------------------------------------------- sword trails and the smear (DRAW-FIGHTER's, the charged blades')

/// fx.lisp +TRAIL-N+: a trail holds this many base / tip samples, oldest first; [60] the count.
pub const TRAIL_N: usize = 10;
pub type Trail = [f32; 6 * TRAIL_N + 1];

/// port: fx.lisp %TRAIL-DROP — drop the oldest of N samples.
fn trail_drop(tr: &mut Trail, n: usize) {
    tr.copy_within(6..6 * n, 0);
    tr[6 * TRAIL_N] = (n - 1) as f32;
}

/// port: fx.lisp TRAIL-PUSH — one base / tip sample, the oldest dropped when full.
pub fn trail_push(tr: &mut Trail, b: [f32; 3], t: [f32; 3]) {
    let mut n = duel_sim::cl::floor_f32(tr[6 * TRAIL_N]) as usize;
    if n >= TRAIL_N {
        trail_drop(tr, n);
        n = TRAIL_N - 1;
    }
    tr[6 * n..6 * n + 6].copy_from_slice(&[b[0], b[1], b[2], t[0], t[1], t[2]]);
    tr[6 * TRAIL_N] = (n + 1) as f32;
}

/// port: fx.lisp TRAIL-DECAY — drop the oldest sample.
pub fn trail_decay(tr: &mut Trail) {
    let n = duel_sim::cl::floor_f32(tr[6 * TRAIL_N]) as usize;
    if n > 0 {
        trail_drop(tr, n);
    }
}

/// The smear look of Kenpachi's REIATSU stroke (STYLE_INKWASH §4: only he keeps a spot colour; look 1 is the ink stroke with a
/// paper core of every kit without a colour of its own).
pub const SMEAR_KEN: i32 = 6;

/// port: vfx.lisp VFX-SMEAR — the comet crescent through the blade's 0.7 points of the last drawing's samples (FX-SMEAR-CAPTURE! into
/// SM: x0 y0 z0 x1 y1 z1 bx by bz, half-width, drawing, presence). LOOK 0 FIRE, 1 the ink stroke with a paper core, 2 the charcoal
/// wash, 3 the wash with an EMBER hairline (Yamamoto's Bankai), 4 a thin FIRE wash with an orange hairline (his Shikai), 5 that wash
/// full width with tongues (爆炎), `SMEAR_KEN` Kenpachi's REIATSU stroke.
pub fn vfx_smear(c: &mut Ctx, tr: &Trail, sm: &mut [f32; 12], look: i32) {
    vfx_smear_tier(c, tr, sm, look, false);
}

/// STYLE_INKWASH §8: is the swing of MV (KIT's, from DATA) LIGHT rather than HEAVY (pure)? HEAVY keeps the full stroke: the SA, an
/// AS, an NS route's last segment (no `ns-next`), an SP special, a Breaker or Kikon, and anything in a cinematic (IN_CINE). LIGHT:
/// the NA, an NS link and any other swing. The class is the kit's, by the move's name when the played object is the registry's
/// copy of it (`kit::find_move`).
pub fn swing_light(data: &duel_data::Data, kit: &duel_data::Kit, mv: &duel_data::Move, in_cine: bool) -> bool {
    use duel_data::MoveClass::{As, Ns, Sa};
    use duel_sim::kit::{kit_class, kit_move};
    if in_cine || matches!(mv.kind.as_str(), "breaker" | "kikon" | "sp") {
        return false;
    }
    match kit_class(kit, Some(mv)).or_else(|| kit_class(kit, kit_move(data, kit, &mv.name))) {
        Some(Sa | As) => false,
        Some(Ns) => mv.params.ns_next.is_some(),
        _ => true,
    }
}

/// `swing_light` of fighter E's move now (none: HEAVY, today's look).
pub fn swing_light_of(m: &duel_sim::state::Match, data: &duel_data::Data, e: duel_sim::ecs::Entity) -> bool {
    use duel_sim::fighter::{current_move, kit_of, mv};
    m.fighter.get(e).and_then(current_move).is_some_and(|id| swing_light(data, kit_of(m, e), mv(m, id), m.cine.is_some()))
}

/// `vfx_smear`, LIGHT (STYLE_INKWASH §8, `*INK-SWING-LIGHT*`): thinner, paler, shorter, drying faster, no wash band.
pub fn vfx_smear_tier(c: &mut Ctx, tr: &Trail, sm: &mut [f32; 12], look: i32, light: bool) {
    let n = duel_sim::cl::floor_f32(tr[6 * TRAIL_N]) as usize;
    let dr = drawing_no(c.clock, 12.0);
    let [lw, llife, lk, lspan] = if light { c.fx.knobs.ink_swing_light } else { [1.0, 1.0, 1.0, 5.0] };
    // (STYLE_INKWASH: the ink looks are strokes, the T9 profile with dry brush toward the tail; the fire looks 0, 3, 4, 5 stay fire)
    let ink = matches!(look, 1 | 2 | SMEAR_KEN);
    if sm[10] != dr {
        // (an ink stroke whose trail ran out dries on where it was: its presence, and so its load, falls each drawing, so the dry
        // brush opens and the tail erodes back toward the head; the fire looks vanish as before)
        let dry = if ink && n < 3 { f_max(0.0, sm[11] - c.fx.knobs.ink_trail[0] / llife) } else { 0.0 };
        (sm[10], sm[11]) = (dr, dry);
        if n >= 3 {
            let i0 = n.saturating_sub((lspan as usize).clamp(3, 5));
            let (im, i1) = ((i0 + n - 1) / 2, n - 1);
            let (o0, om, o1) = (6 * i0, 6 * im, 6 * i1);
            for k in 0..3 {
                let u = 0.7f32;
                let p0 = tr[o0 + k] + u * (tr[o0 + k + 3] - tr[o0 + k]);
                let pm = tr[om + k] + u * (tr[om + k + 3] - tr[om + k]);
                let p1 = tr[o1 + k] + u * (tr[o1 + k + 3] - tr[o1 + k]);
                (sm[k], sm[k + 3], sm[k + 6]) = (p0, p1, 2.0 * pm - 0.5 * (p0 + p1));
            }
            let len = super::f_hypot3(tr[o1 + 3] - tr[o1], tr[o1 + 4] - tr[o1 + 1], tr[o1 + 5] - tr[o1 + 2]);
            (sm[9], sm[11]) = (0.33 * len, if n >= 5 { 0.98 } else { 0.6 });
        }
    }
    // (STYLE_OIL §7 / §7.1: with PAINT FLAKES on, no smear at all, ink or fire: the weapon's own trail of flakes is the swing)
    if sm[11] > 0.0 && c.fx.paint_mesh == 0 {
        let seed = if look == 2 || look == 3 { 1000.0 + dr } else { 5.0 + dr };
        let pal = match look {
            0 | 4 | 5 => PAL_FIRE,
            SMEAR_KEN => INK_REIATSU,
            1 | 2 => INK_CORE,
            _ => PAL_BLACK_SMOKE,
        };
        let w = lw * if look == 4 { 0.5 * sm[9] } else { sm[9] };
        let (p0, p1, bc) = ([sm[0], sm[1], sm[2]], [sm[3], sm[4], sm[5]], [sm[6], sm[7], sm[8]]);
        if ink && !light {
            trail_wash(c, p0, p1, bc, w, WASH_INK, sm[11]);
        }
        fx_crescent(c, p0, p1, bc, w, true, 0.06, seed, pal, lk * sm[11], 0.15);
        if matches!(look, 3..=5) {
            // (the hairline over the wash: ember on the Bankai's ink, orange on the fire)
            fx_crescent(c, p0, p1, bc, 0.018, true, 0.02, 1100.0 + dr, if look == 3 { PAL_EMBER } else { PAL_FLAME }, sm[11], 0.18);
        }
        if look == 5 {
            // (爆炎: tongues off the wash, on the Bezier toward the blade end, rising)
            for i in 0..3 {
                let u = 0.45 + 0.2 * i as f32;
                let (a, b, cc) = ((1.0 - u) * (1.0 - u), 2.0 * u * (1.0 - u), u * u);
                let h = (0.14 + 0.1 * u) * (0.7 + 0.3 * flow01(c.clock, i as f32, 6.1));
                let p = [a * sm[0] + b * sm[6] + cc * sm[3], a * sm[1] + b * sm[7] + cc * sm[4] + 0.5 * sm[9], a * sm[2] + b * sm[8] + cc * sm[5]];
                let fp = flow_ph(c.clock);
                tongue(c, p, [0.0, h, 0.0], 0.5 * sm[9], PAL_FIRE, sm[11], 1200.0 + i as f32, fp + i as f32, 0.03, 4, 0.3);
            }
        }
    }
}

/// The wash band's colour (sRGB): a pale ink wash, behind every ink stroke (his yellow read as a glow, not a wash).
const WASH_INK: [f32; 3] = [0.24, 0.25, 0.29];

/// STYLE_INKWASH (notes §6, the musou smear): the translucent wash band behind an ink stroke (the crescent P0 P1 BC, half-width W,
/// presence K): fx.frag's damp-paper wash in the alpha batch (truly blended, no screen door), `*INK-TRAIL-SMEAR*`[1] x W wide, set `[3]` x W in from
/// the stroke toward the swing's inside (away from the bulge BC), alpha `[2]` x K^2 so it fades faster than the stroke, rising
/// from the tail to the head; pushed toward the eye less than the stroke, whose depth hides it where they overlap.
fn trail_wash(c: &mut Ctx, p0: [f32; 3], p1: [f32; 3], bc: [f32; 3], w: f32, rgb: [f32; 3], k: f32) {
    let [_, wm, al, off, push] = c.fx.knobs.ink_trail;
    let a = al * k * k;
    if a <= 0.0 {
        return;
    }
    // (inward: from the bulge toward the chord's middle; a straight swing has none and the band sits on the stroke)
    let iw = [0, 1, 2].map(|j| 0.5 * (p0[j] + p1[j]) - bc[j]);
    let il = f_max(1e-4, f_hypot3(iw[0], iw[1], iw[2]));
    let o = [0, 1, 2].map(|j| off * w * iw[j] / il * f_min(1.0, il / f_max(w, 1e-3)));
    fx_crescent_wash(c, [0, 1, 2].map(|j| p0[j] + o[j]), [0, 1, 2].map(|j| p1[j] + o[j]), [0, 1, 2].map(|j| bc[j] + o[j]), wm * w, rgb, a, push);
}

// ---------------------------------------------------------------- HF9: the solid brush on a heavy swing (DUEL_HITFEEL)

/// HF9's brush, held on the attacker's model: the crescent's ends P0 P1 and control BC, its half-width, the charcoal seed, the
/// seconds left ([11]: 0 none; it waits at the full value while the hitstop runs). [11] < 0: a hit is pending, at [0..3], until the
/// draw captures the trail with the blade's pose at the hit. [12] 1: a LIGHT swing's (STYLE_INKWASH §8, `*INK-SWING-LIGHT*`).
pub type Brush = [f32; 13];

/// HF9: a kept blade sample farther than this (m) from the hit point did not make the hit (a wave, a projectile, a lash).
const BRUSH_NEAR: f32 = 1.2;

/// The distance from P to the segment A B.
fn seg_dist(p: [f32; 3], a: [f32; 3], b: [f32; 3]) -> f32 {
    let (ab, ap) = ([b[0] - a[0], b[1] - a[1], b[2] - a[2]], [p[0] - a[0], p[1] - a[1], p[2] - a[2]]);
    let l2 = ab[0] * ab[0] + ab[1] * ab[1] + ab[2] * ab[2];
    let u = if l2 > 1e-8 { f_max(0.0, f_min(1.0, (ap[0] * ab[0] + ap[1] * ab[1] + ap[2] * ab[2]) / l2)) } else { 0.0 };
    f_hypot3(ap[0] - u * ab[0], ap[1] - u * ab[1], ap[2] - u * ab[2])
}

/// HF9: the brush through the 0.7 points of TR's last N samples (pure), like `vfx_smear`'s crescent at WMUL x its half-width; none
/// with fewer than 3 samples or with every kept blade (base to tip) more than `BRUSH_NEAR` from the hit at HIT (no held swing made
/// it). [10] the seed, [11] the seconds: set by the caller.
pub fn brush_capture(tr: &Trail, n: usize, wmul: f32, hit: [f32; 3]) -> Option<Brush> {
    let have = duel_sim::cl::floor_f32(tr[6 * TRAIL_N]) as usize;
    if have < 3 {
        return None;
    }
    let (i0, i1) = (have - n.clamp(3, TRAIL_N).min(have), have - 1);
    let blade = |i: usize| ([tr[6 * i], tr[6 * i + 1], tr[6 * i + 2]], [tr[6 * i + 3], tr[6 * i + 4], tr[6 * i + 5]]);
    if (i0..=i1).all(|i| {
        let (a, b) = blade(i);
        seg_dist(hit, a, b) > BRUSH_NEAR
    }) {
        return None;
    }
    let im = (i0 + i1) / 2;
    let (o0, om, o1) = (6 * i0, 6 * im, 6 * i1);
    let len = f_hypot3(tr[o1 + 3] - tr[o1], tr[o1 + 4] - tr[o1 + 1], tr[o1 + 5] - tr[o1 + 2]);
    let mut b = [0.0; 13];
    for k in 0..3 {
        let at = |o: usize| tr[o + k] + 0.7 * (tr[o + k + 3] - tr[o + k]);
        let (p0, pm, p1) = (at(o0), at(om), at(o1));
        (b[k], b[k + 3], b[k + 6]) = (p0, p1, 2.0 * pm - 0.5 * (p0 + p1));
    }
    b[9] = wmul * 0.33 * len;
    Some(b)
}

/// HF9: the brush's seconds left after a frame of RDT and its presence (pure): held at full while the hitstop runs (HELD), then
/// falling to 0 over FADE.
pub fn brush_step(t: f32, fade: f32, held: bool, rdt: f32) -> (f32, f32) {
    let t = if held { t } else { f_max(0.0, t - rdt) };
    (t, 0.98 * f_min(1.0, t / f_max(fade, 1e-3)))
}

/// HF9: settle a pending brush B from TR, the trail with this drawing's sample (the contact pose) pushed: captured, or none. The draw
/// calls it only on a drawing that pushes a sample (a stale trail never settles it); the newest sample carries the attacker's HF1
/// offset (at most `*HF-VIB-ATT*` x the amplitude, about 2 cm), the lead's ruling: a brush that shows over a 2 cm exactness.
pub fn brush_settle(c: &Ctx, b: &mut Brush, tr: &Trail) {
    if b[11] < 0.0 {
        let kn = &c.fx.knobs;
        // (a LIGHT swing's brush is its light smear held through the hitstop: lw x the smear's width, not `*HF-BRUSH-WIDTH*` x it)
        let (wmul, llife) = if b[12] > 0.0 { (kn.ink_swing_light[0], kn.ink_swing_light[1]) } else { (kn.brush_width, 1.0) };
        *b = match brush_capture(tr, kn.brush_samples, wmul, [b[0], b[1], b[2]]) {
            Some(mut nb) => {
                (nb[10], nb[11], nb[12]) = (1300.0 + drawing_no(c.clock, 12.0), llife * kn.brush_fade, b[12]);
                nb
            }
            None => [0.0; 13],
        };
    }
}

/// HF9: B still pending after its drawing (the trail took no sample: the weapon hidden, the swing's window passed) is dropped, never
/// captured from a stale trail later (pure).
pub fn brush_unpend(b: &mut Brush) {
    if b[11] < 0.0 {
        *b = [0.0; 13];
    }
}

/// HF9: draw and age the brush: an opaque charcoal-ink crescent (the charcoal style's grain and broken edge, perforating as it fades;
/// the old end erodes first) and a white line inside it; toon shapes, not additive glow (sakurai effects 016, 177). A brush still
/// pending (`brush_settle` did not run this drawing) is dropped. No CosRng: the seed is the fx clock's drawing.
pub fn vfx_brush(c: &mut Ctx, b: &mut Brush, held: bool, rdt: f32) {
    brush_unpend(b);
    if b[11] <= 0.0 {
        return;
    }
    let light = b[12] > 0.0;
    let [_, llife, lk, _] = if light { c.fx.knobs.ink_swing_light } else { [1.0; 4] };
    let fade = llife * c.fx.knobs.brush_fade;
    let k;
    (b[11], k) = brush_step(b[11], fade, held, rdt);
    // (STYLE_OIL §7: with PAINT FLAKES on, no brush: the weapon's trail of flakes is the swing)
    if k <= 0.0 || c.fx.paint_mesh != 0 {
        return;
    }
    let (p0, p1, bc) = ([b[0], b[1], b[2]], [b[3], b[4], b[5]], [b[6], b[7], b[8]]);
    // (STYLE_INKWASH: one ink stroke, T9 profile, its paper core and dry brush from the shader: the white line it drew is the core;
    // its wash band behind it, a heavy swing's only: §8)
    if !light {
        trail_wash(c, p0, p1, bc, b[9], WASH_INK, k);
    }
    fx_crescent(c, p0, p1, bc, b[9], true, 0.14, b[10], INK_CORE, lk * k, 0.2);
}

impl crate::scene::Scene<'_> {
    /// HF9: on a heavy, counter or Breaker hit (LOOK), the attacker's brush pends at the hit (x y z) for its next draw; LIGHT: a
    /// heavy-look hit of a light swing (STYLE_INKWASH §8).
    pub(crate) fn hf_brush(&mut self, att: duel_sim::ecs::Entity, look: &str, light: bool, x: f32, y: f32, z: f32) {
        if matches!(look, "heavy" | "counter" | "breaker")
            && let Some(md) = self.md(att)
        {
            md.brush = [x, y, z, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, -1.0, if light { 1.0 } else { 0.0 }];
        }
    }
}

#[cfg(test)]
mod brush_tests {
    use super::*;

    fn trail(n: usize) -> Trail {
        let mut tr = [0.0; 6 * TRAIL_N + 1];
        for i in 0..n {
            let a = 0.3 * i as f32;
            trail_push(&mut tr, [0.0, 1.0, 0.0], [f_cos(a), 1.0, f_sin(a)]);
        }
        tr
    }

    #[test]
    fn capture_keeps_the_last_samples_and_scales_the_width() {
        let tr = trail(9);
        let b = brush_capture(&tr, 6, 1.6, [f_cos(2.4), 1.0, f_sin(2.4)]).expect("a held swing");
        // p0 = the 0.7 point of sample 3 (the 6th from the newest), p1 = sample 8's
        assert!((b[0] - 0.7 * f_cos(0.9)).abs() < 1e-5 && (b[3] - 0.7 * f_cos(2.4)).abs() < 1e-5);
        assert!((b[9] - 1.6 * 0.33).abs() < 1e-5, "1.6 x the smear's half-width (0.33 x the 1 m blade)");
        assert_eq!((b[10], b[11]), (0.0, 0.0));
    }

    #[test]
    fn capture_needs_a_swing_near_the_hit() {
        assert!(brush_capture(&trail(2), 6, 1.6, [1.0, 1.0, 0.0]).is_none(), "fewer than 3 samples");
        assert!(brush_capture(&trail(9), 6, 1.6, [3.0, 1.0, 0.0]).is_none(), "every kept blade 2 m off the hit");
        assert!(brush_capture(&trail(9), 6, 1.6, [1.4, 1.0, 0.0]).is_some(), "1.1 m off the oldest kept blade");
        assert!((seg_dist([0.0, 2.0, 0.0], [-1.0, 0.0, 0.0], [1.0, 0.0, 0.0]) - 2.0).abs() < 1e-6);
        assert!((seg_dist([3.0, 0.0, 0.0], [-1.0, 0.0, 0.0], [1.0, 0.0, 0.0]) - 2.0).abs() < 1e-6);
        assert!(brush_capture(&trail(4), 6, 1.6, [f_cos(0.9), 1.0, f_sin(0.9)]).is_some(), "4 samples: all of them");
    }

    #[test]
    fn an_unsettled_pending_brush_is_dropped() {
        let mut b = [1.0, 1.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, -1.0, 1.0];
        brush_unpend(&mut b);
        assert_eq!(b, [0.0; 13], "pending, the trail took no sample this drawing");
        let mut live = [0.0, 1.0, 0.0, 1.0, 1.0, 0.0, 0.5, 1.2, 0.0, 0.3, 1300.0, 0.12, 0.0];
        brush_unpend(&mut live);
        assert_eq!(live[11], 0.12, "a captured brush lives on");
    }

    #[test]
    fn step_holds_through_the_hitstop_then_fades() {
        assert_eq!(brush_step(0.12, 0.12, true, 0.016), (0.12, 0.98));
        let (t, k) = brush_step(0.12, 0.12, false, 0.06);
        assert!((t - 0.06).abs() < 1e-6 && (k - 0.49).abs() < 1e-5);
        assert_eq!(brush_step(0.01, 0.12, false, 0.05), (0.0, 0.0));
    }
}

#[cfg(test)]
mod swing_tier_tests {
    use super::*;
    use duel_data::{Data, MoveClass};
    use duel_sim::kit::{find_kit, kit_move};

    /// STYLE_INKWASH §8 over every playable kit's data: the SA, each AS, each NS route followed to its end and each Breaker / Kikon
    /// are HEAVY; each NS route's first segment and the NA moves are LIGHT; a cinematic makes any swing HEAVY.
    #[test]
    fn heavy_strong_attacks_light_the_rest() {
        let d = Data::embedded();
        let (mut heavy, mut light) = (0, 0);
        for (ch, forms) in &d.kits.kits {
            if d.kits.retired.iter().any(|r| r == ch) {
                continue;
            }
            for form in forms.keys() {
                let kit = find_kit(&d, ch, form);
                let get = |n: &str| kit_move(&d, kit, n).unwrap_or_else(|| panic!("{ch}/{form}: no {n}"));
                let mut strong: Vec<&duel_data::Move> = kit.core.as_segs.iter().map(|n| get(n)).collect();
                strong.push(get(&kit.core.sa));
                strong.extend(kit.moves.iter().map(|id| d.moves.iter().find(|m| &m.id == id).unwrap()).filter(|m| matches!(m.kind.as_str(), "breaker" | "kikon")));
                for first in &kit.core.ns {
                    let mut mv = get(first);
                    assert!(swing_light(&d, kit, mv, false), "{ch}/{form} {first}: an NS link (its route goes on)");
                    assert!(!swing_light(&d, kit, mv, true), "{ch}/{form} {first}: in a cinematic");
                    while let Some(nx) = mv.params.ns_next.as_deref() {
                        mv = get(nx);
                    }
                    strong.push(mv);
                }
                for mv in strong {
                    assert!(!swing_light(&d, kit, mv, false), "{ch}/{form} {}: heavy", mv.name);
                    heavy += 1;
                }
                for (id, c) in &kit.cls {
                    if *c == MoveClass::Na {
                        let mv = d.moves.iter().find(|m| &m.id == id).unwrap();
                        assert!(swing_light(&d, kit, mv, false), "{ch}/{form} {id}: NA");
                        light += 1;
                    }
                }
            }
        }
        assert!(heavy > 40 && light > 40, "heavy {heavy}, light {light}");
    }
}

#[cfg(test)]
mod ink_aura_tests {
    use super::*;

    /// Fire stays fire whatever its flags; every other aura palette turns into its ink version, the flame flag gone and the glass level kept (RP_FXT_G).
    #[test]
    fn ink_of_keeps_fire_and_strips_flags() {
        for p in [PAL_FIRE, PAL_EMBER, PAL_FLAME] {
            assert_eq!(ink_of(p), None);
            assert_eq!(ink_of(p + TOON_FLAME + 64.0), None);
        }
        assert_eq!(ink_of(PAL_REIATSU + 96.0 + TOON_FLAME), Some(INK_REIATSU + 96.0));
        assert_eq!(ink_of(PAL_INK + 64.0 + TOON_FLAME), Some(INK_WASH + 64.0));
        assert_eq!(ink_of(PAL_BLOOD), Some(INK_BLOOD));
        assert_eq!(ink_of(PAL_HIT + TOON_FLAME), Some(INK + PAL_ASH));
    }
}
