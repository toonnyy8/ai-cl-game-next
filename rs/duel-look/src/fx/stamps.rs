//! port: duel/lisp/vfx-stamps.lisp and vfx-ember.lisp — the one-shot stamps (STAMP, STAMPS-DRAW, the %ST-* drawings through
//! FX-ENVELOPE on SAGE'd ages) and the universal looks that start them or emit toon scraps (VFX-HIT, -HOHO, -BURST, -KONPAKU-SHATTER,
//! -KIKON-RUSH, -RUSH-DASH, -SMOKE-PUFFS, -STEP-DUST, -SHOCKWAVE, -EMBER, -CHARGE). Hisagi's :tip (30) is here, and Yamamoto's stamp
//! kinds (17-22, 25-29: yama-vfx.lisp's %ST-* drawings, the wrappers that start them in draw/yama/vfx.rs); KUKAN-GIRI's VFX-RIFT is
//! not ported (no live kit starts it).
use super::shapes::*;
use super::vfx::{flash_light, n_of, t_blob};
use super::{Ctx, Em, P_T_SHARD};
use duel_sim::math::{f_abs, f_cos, f_hypot, f_max, f_min, f_mod, f_sin, f_sqrt};

const STAMP_N: usize = 48;
const STAMP_STRIDE: usize = 12;

/// `*stamps*` (kind x y z dx dy dz age scale seed n flag; kind 0 = free), `*stamp-seed*`, `*burst-flag*`.
pub struct Stamps {
    s: [f32; STAMP_N * STAMP_STRIDE],
    seed: f32,
    /// `*burst-flag*`[0]: set when a Burst stamp's ring fires (DRAW-SCENE gives it its beat and clears it).
    pub burst_flag: f32,
}

impl Default for Stamps {
    fn default() -> Self {
        Stamps { s: [0.0; STAMP_N * STAMP_STRIDE], seed: 0.0, burst_flag: 0.0 }
    }
}

/// `*stamp-kinds*`' codes (the in-scope ones).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Kind {
    Cut = 1,
    Heavy = 2,
    Fire = 3,
    Counter = 4,
    Guard = 5,
    GuardBreak = 6,
    Clash = 7,
    HohoOut = 8,
    HohoIn = 9,
    Burst = 10,
    Konpaku = 11,
    Rush = 12,
    Land = 13,
    GuardCrush = 14,
    Reiatsu = 15,
    Ember = 16,
    Slit = 17,
    Garb = 18,
    Wisps = 20,
    Cone = 21,
    Boom = 22,
    Ring = 23,
    Gash = 24,
    GarbGuard = 25,
    Scorch = 26,
    Flare = 27,
    Gutter = 28,
    Nade = 29,
    Tip = 30,
    Slash = 31,
}

impl Kind {
    /// A VFX-HIT kind's name (lower case; :breaker is :guard-break).
    pub fn of_hit(k: &str) -> Kind {
        match k {
            "cut" => Kind::Cut,
            "heavy" => Kind::Heavy,
            "fire" => Kind::Fire,
            "counter" => Kind::Counter,
            "guard" => Kind::Guard,
            "guard-break" | "breaker" => Kind::GuardBreak,
            "clash" => Kind::Clash,
            "guard-crush" => Kind::GuardCrush,
            "reiatsu" => Kind::Reiatsu,
            _ => panic!("vfx-hit kind {k}"),
        }
    }
}

/// port: vfx-stamps.lisp STAMP — the one-shot KIND at (x y z), direction D (a free slot, else the oldest; STYLE_INKWASH §7: a
/// slash stamp goes first, so the slashes never change which of the other stamps live).
#[allow(clippy::too_many_arguments)]
pub fn stamp(c: &mut Em, kind: Kind, x: f32, y: f32, z: f32, dx: f32, dy: f32, dz: f32, scale: f32, n: f32) {
    let st = &mut c.fx.stamps;
    let (mut best, mut oldest) = (0, -1.0f32);
    for i in 0..STAMP_N {
        let o = i * STAMP_STRIDE;
        if st.s[o] == 0.0 {
            best = i;
            break;
        }
        let age = st.s[o + 7] + if st.s[o] == Kind::Slash as i32 as f32 { 1e3 } else { 0.0 };
        if age > oldest {
            (oldest, best) = (age, i);
        }
    }
    st.seed = duel_sim::cl::mod_f32(st.seed + 7.31, 40.0); // (mod (+ seed 7.31) 40.0): ECL's float MOD, the key's form natively and the page's on wasm (cl::mod_f32)
    let o = best * STAMP_STRIDE;
    st.s[o..o + STAMP_STRIDE].copy_from_slice(&[kind as i32 as f32, x, y, z, dx, dy, dz, 0.0, scale, st.seed, n, 0.0]);
}

/// port: vfx-stamps.lisp STAMPS-CLEAR.
pub fn stamps_clear(c: &mut Ctx) {
    c.fx.stamps.clear();
}

impl Stamps {
    /// port: vfx-stamps.lisp STAMPS-CLEAR on the stamps themselves.
    pub fn clear(&mut self) {
        self.s = [0.0; STAMP_N * STAMP_STRIDE];
    }
}

/// A stamp's slot as WITH-STAMP names it.
#[derive(Clone, Copy)]
struct S {
    o: usize,
    kind: f32,
    x: f32,
    y: f32,
    z: f32,
    dx: f32,
    dy: f32,
    dz: f32,
    age: f32,
    sc: f32,
    seed: f32,
    n: f32,
    sdx: f32,
    sdy: f32,
    drawing: f32,
}

fn slot(c: &Ctx, o: usize) -> S {
    let v = &c.fx.stamps.s[o..o + STAMP_STRIDE];
    let (rt, up) = (c.cam.right, c.cam.upv);
    let (dx, dy, dz) = (v[4], v[5], v[6]);
    S {
        o,
        kind: v[0],
        x: v[1],
        y: v[2],
        z: v[3],
        dx,
        dy,
        dz,
        age: v[7],
        sc: v[8],
        seed: v[9],
        n: v[10],
        sdx: dx * rt[0] + dy * rt[1] + dz * rt[2],
        sdy: dx * up[0] + dy * up[1] + dz * up[2],
        drawing: drawing_no(c.clock, 12.0),
    }
}

/// port: duel/lisp/vfx-stamps.lisp HIT-AGE — on ones for the first 2 ticks, then on twos.
fn hit_age(c: &Ctx, age: f32) -> f32 {
    if age < 0.0834 { sage(c.clock, age, 1.0) } else { sage(c.clock, age, 2.0) }
}

/// port: fx-shapes.lisp FX-ENVELOPE — (scale k flash phase) for AGE seconds (60 Hz frame counts FL GR HO OU, anticipation A).
pub(crate) fn envelope(age: f32, fl: f32, gr: f32, ho: f32, ou: f32, a: f32) -> (f32, f32, f32, i32) {
    let mut f = age * 60.0;
    if f < a {
        return (1.0 - 0.2 * (f / f_max(a, 1.0)), 0.98, 0.0, 0);
    }
    f -= a;
    if f < fl {
        (0.6, 0.98, 1.0, 1)
    } else if f < fl + gr {
        let u = (f - fl) / f_max(gr, 1.0);
        (0.6 + 0.5 * (1.0 - (1.0 - u) * (1.0 - u)), 0.98, 0.0, 2)
    } else if f < fl + gr + ho {
        (1.0, 0.98, 0.0, 3)
    } else if f < fl + gr + ho + ou {
        let u = (f - fl - gr - ho) / f_max(ou, 1.0);
        (1.0 + 0.05 * u, 0.98 * (1.0 - u), 0.0, 4)
    } else {
        (1.0, 0.0, 0.0, 5)
    }
}

/// port: duel/lisp/vfx-stamps.lisp %STAR — an irregular hit star at the stamp, reshuffled every drawing.
#[allow(clippy::too_many_arguments)]
fn star(c: &mut Ctx, s: &S, r0: f32, r1: f32, n: usize, sdx: f32, sdy: f32, wob: f32, seed: f32, pal: f32, k: f32, push: f32) {
    star_at(c, [s.x, s.y, s.z], s.drawing, r0, r1, n, sdx, sdy, wob, seed, pal, k, push);
}

/// port: duel/lisp/vfx-stamps.lisp %STAR at P (DRAWING the caller's `drawing`: the fx clock's on twos).
#[allow(clippy::too_many_arguments)]
pub(crate) fn star_at(c: &mut Ctx, p: [f32; 3], drawing: f32, r0: f32, r1: f32, n: usize, sdx: f32, sdy: f32, wob: f32, seed: f32, pal: f32, k: f32, push: f32) {
    // (flakes are not reshuffled every drawing: they fly out, STYLE_OIL §8.2)
    let drawing = if super::paint::painted(c, pal).is_some() { 0.0 } else { drawing };
    let rot = 6.2831855 * hash01(1.7, seed + drawing);
    fx_star(c, p[0], p[1], p[2], r0, r1, n, rot, sdx, sdy, wob, seed + drawing, pal, k, push);
}

/// port: duel/lisp/vfx-stamps.lisp %FLASH — drawing 1 of a hit: the white flash.
fn flash(c: &mut Ctx, s: &S, r: f32) {
    flash_at(c, [s.x, s.y, s.z], r, s.seed);
}

/// port: duel/lisp/vfx-stamps.lisp %FLASH at P.
pub(crate) fn flash_at(c: &mut Ctx, p: [f32; 3], r: f32, seed: f32) {
    fx_star(c, p[0], p[1], p[2], 0.8 * r, 1.15 * r, 12, 6.2831855 * hash01(0.3, seed), 0.0, 0.0, 0.1, seed, PAL_HIT, 0.98, 0.45);
}

/// port: duel/lisp/vfx-stamps.lisp %STREAK — a straight tapered toon streak.
fn streak(c: &mut Ctx, p0: [f32; 3], p1: [f32; 3], w: f32, pal: f32, k: f32, seed: f32) {
    let m = [0.5 * (p0[0] + p1[0]), 0.5 * (p0[1] + p1[1]), 0.5 * (p0[2] + p1[2])];
    fx_crescent(c, p0, p1, m, w, true, 0.05, seed, pal, k, 0.3);
}

/// port: duel/lisp/vfx-stamps.lisp %SHARDS-OUT — N shards out of P around the screen direction (SDX SDY) (+-SPREAD), SPEED m/s at AGE.
#[allow(clippy::too_many_arguments)]
pub(crate) fn shards_out(c: &mut Ctx, n: usize, p: [f32; 3], sdx: f32, sdy: f32, age: f32, speed: f32, len: f32, w: f32, pal: f32, k: f32, seed: f32, spread: f32, push: f32) {
    let base = f_atan2(sdy, sdx);
    for i in 0..n {
        let f = i as f32;
        let a = base + spread * 2.0 * (hash01(f, seed) - 0.5);
        let (cs, sn, rt, up) = (f_cos(a), f_sin(a), c.cam.right, c.cam.upv);
        let (wx, wy, wz) = (cs * rt[0] + sn * up[0], cs * rt[1] + sn * up[1], cs * rt[2] + sn * up[2]);
        let d = 0.15 + age * speed * (0.6 + 0.8 * hash01(f + 3.1, seed));
        let l = len * (0.7 + 0.6 * hash01(f + 5.3, seed));
        fx_shard(c, p[0] + d * wx, p[1] + d * wy, p[2] + d * wz, wx, wy, wz, l, w, 0.06, seed + f, pal, k, push);
    }
}

/// F-ATAN2 (atan2f) through `yaw_to` = atan2f(-a, -b): duel-look calls no math crate.
pub fn f_atan2(y: f32, x: f32) -> f32 {
    duel_sim::math::yaw_to(-y, -x)
}

/// STYLE_INKWASH: palette P as ink (§5's common rule): fire (FIRE, EMBER, FLAME) stays fire, the white HIT becomes ink with its paper
/// core, DUST the pale SMOKE wash (a paper core in an ink rim: dust must not read as black blots), every other palette its IPAL
/// entry (the owner's spot inside ink: REIATSU yellow, BLOOD red, SOUL blue-grey).
pub(crate) fn ink_pal(p: f32) -> f32 {
    if p == PAL_FIRE || p == PAL_EMBER || p == PAL_FLAME || p >= INK {
        p
    } else if p == PAL_HIT {
        INK_CORE
    } else if p == PAL_DUST {
        INK + PAL_SMOKE
    } else {
        INK + p
    }
}

/// STYLE_INKWASH: drawing 1 of an ink stamp, in place of %FLASH's white star: a 焦 blot star of radius ~R with its paper core, spikes
/// thrown along the screen direction (SDX SDY); seed held.
fn ink_flash(c: &mut Ctx, s: &S, r: f32, sdx: f32, sdy: f32, pal: f32) {
    star_at(c, [s.x, s.y, s.z], 0.0, 0.45 * r, 1.3 * r, 7, sdx, sdy, 0.05, s.seed, pal, 0.98, 0.45);
}

/// STYLE_INKWASH: the ink-wash :cut, :heavy, :counter and :reiatsu (%ST-HIT's :fire stays fire). Flash: a 焦 star with its paper
/// core; then the star bleeds out (the envelope's scale) with a fibrous edge and a pooled rim, drying (its presence) through the out
/// phase; ink splinters fly; the heavy's slash is an ink stroke with a paper core. The counter keeps its red: a blood-red wash star
/// inside the ink one and red splinters (blood red on ink); the reiatsu star is Kenpachi's yellow inside an ink rim. The seed is
/// held (no reshuffle each drawing: a bleeding edge must not jump). No backing behind it (STYLE_INKWASH §7: no grey-white mist on a
/// hit; the victim's slash marks, `st_slash`, carry the beat).
fn st_hit_ink(c: &mut Ctx, s: &S) -> bool {
    let (heavy, counter) = (s.kind == 2.0, s.kind == 4.0);
    let a = hit_age(c, s.age);
    let (es, k, _, ph) = envelope(a, 1.0, 2.0, if heavy { 3.0 } else { 2.0 }, if heavy { 8.0 } else { 6.0 }, 0.0);
    let (rt, up) = (c.cam.right, c.cam.upv);
    let fr = if heavy { 0.9 } else if counter { 0.75 } else { 0.55 };
    let main = if s.kind == 15.0 { INK_REIATSU } else { INK_CORE };
    if ph == 1 {
        star_at(c, [s.x, s.y, s.z], 0.0, s.sc * if heavy { 0.12 } else { 0.08 }, s.sc * if heavy { 0.34 } else if counter { 0.3 } else { 0.24 }, 7, s.sdx, s.sdy, 0.05, s.seed, main, 0.98, 0.35);
    } else if ph < 5 {
        let r1 = s.sc * es * fr;
        star_at(c, [s.x, s.y, s.z], 0.0, 0.22 * r1, r1, if heavy { 8 } else { 6 }, s.sdx, s.sdy, 0.06, s.seed, main, k, 0.35);
        if counter {
            star_at(c, [s.x, s.y, s.z], 0.0, 0.16 * r1, 0.6 * r1, 6, s.sdx, s.sdy, 0.06, s.seed + 3.0, INK_BLOOD, k, 0.42);
        }
        let sp = if counter { INK_BLOOD } else { INK_WASH };
        shards_out(c, if heavy { 6 } else { 4 }, [s.x, s.y, s.z], s.sdx, s.sdy, a, 5.0, s.sc * 0.3, s.sc * 0.045, sp, k, s.seed, 0.7, 0.3);
        if heavy && a < 0.25 {
            let (l, px, py, x, y, z) = (s.sc * 0.65, -s.sdy, s.sdx, s.x, s.y, s.z);
            let pa = [x + l * (px * rt[0] + py * up[0]), y + l * (px * rt[1] + py * up[1]), z + l * (px * rt[2] + py * up[2])];
            let pb = [x - l * (px * rt[0] + py * up[0]), y - l * (px * rt[1] + py * up[1]), z - l * (px * rt[2] + py * up[2])];
            let pc = [
                x + 0.5 * l * (s.sdx * rt[0] + s.sdy * up[0]),
                y + 0.5 * l * (s.sdx * rt[1] + s.sdy * up[1]),
                z + 0.5 * l * (s.sdx * rt[2] + s.sdy * up[2]),
            ];
            fx_crescent(c, pa, pb, pc, s.sc * 0.09, false, 0.08, s.seed, INK_CORE, 0.98, 0.5);
        }
    }
    ph == 5
}

/// STYLE_INKWASH: the damp-paper backing, a near paper-white ground of radius `*INK-BACKING*`[0] x R right behind an ink shape at P
/// (presence K; R grows with the stamp's star, the user's 「改成更小更亮的紙白暈」). A soft sprite in the alpha batch (fx.frag's wash:
/// alpha 2 + a), truly blended, pushed toward the eye less than the stamp so the stamp's depth hides it where they overlap; its axes
/// turned by SEED so no two show the same grain. Since §7 only Kenpachi's ink waves draw it (draw/ken.rs, hazard.rs); no hit stamp does.
pub(crate) fn backing(c: &mut Ctx, p: [f32; 3], r: f32, k: f32, seed: f32) {
    let [rm, al, push] = c.fx.knobs.ink_backing;
    let (x, y, z, sc) = toward_eye(c.cam, p[0], p[1], p[2], push);
    let r = rm * r * sc;
    let ang = 6.2831855 * hash01(4.4, seed);
    let (ca, sa, rt, up) = (f_cos(ang), f_sin(ang), c.cam.right, c.cam.upv);
    let ax = [0, 1, 2].map(|i| r * (ca * rt[i] + sa * up[i]));
    let ay = [0, 1, 2].map(|i| r * (ca * up[i] - sa * rt[i]));
    let a = 2.0 + al * f_clamp(k / 0.98, 0.0, 1.0);
    if let Some(v) = c.verts(super::Mode::Alpha, 6) {
        super::bb_verts(v, x, y, z, ax[0], ax[1], ax[2], ay[0], ay[1], ay[2], 0.96, 0.96, 0.94, a);
    }
}

/// port: duel/lisp/vfx-stamps.lisp %ST-HIT (:cut :heavy :fire :counter :reiatsu; all but :fire in ink: `st_hit_ink`).
fn st_hit(c: &mut Ctx, s: &S) -> bool {
    if s.kind != 3.0 {
        return st_hit_ink(c, s);
    }
    let a = hit_age(c, s.age);
    let (es, k, _, ph) = envelope(a, 1.0, 2.0, 2.0, 6.0, 0.0);
    if ph == 1 {
        flash(c, s, s.sc * 0.18);
    } else if ph < 5 {
        let r1 = s.sc * es * 0.55;
        star(c, s, 0.22 * r1, r1, 6, s.sdx, s.sdy, 0.06, s.seed, PAL_FIRE, k, 0.35);
        shards_out(c, 4, [s.x, s.y, s.z], s.sdx, s.sdy, a, 5.0, s.sc * 0.3, s.sc * 0.045, PAL_FIRE, k, s.seed, 0.7, 0.3);
    }
    ph == 5
}

/// port: duel/lisp/vfx-stamps.lisp %ST-GUARD.
#[allow(clippy::approx_constant)] // the Lisp's literals as written (6.2832, 3.1416, ...), not the f32 consts: CL float rules
fn st_guard(c: &mut Ctx, s: &S) -> bool {
    let a = hit_age(c, s.age);
    let (es, k, _, ph) = envelope(a, 0.0, 1.0, 4.0, 5.0, 0.0);
    if ph < 5 {
        let rot = 0.5236 * hash01(2.1, s.seed);
        // (STYLE_INKWASH: the ward a pale wash hexagon with its paper core and ink rim, an ink hexagon inside, ink splinters back)
        fx_star(c, s.x, s.y, s.z, 1.0, s.sc * 0.5 * es, 6, rot, 0.0, 0.0, 0.03, s.seed, INK + PAL_SMOKE, k, 0.4);
        fx_star(c, s.x, s.y, s.z, 1.0, s.sc * 0.26 * es, 6, rot, 0.0, 0.0, 0.03, s.seed + 1.0, INK_CORE, k, 0.42);
        shards_out(c, 4, [s.x, s.y, s.z], -s.sdx, -s.sdy, a, 4.0, s.sc * 0.22, s.sc * 0.04, INK_WASH, k, s.seed, 1.1, 0.3);
    }
    ph == 5
}

/// port: duel/lisp/vfx-stamps.lisp %ST-GUARD-BREAK.
fn st_guard_break(c: &mut Ctx, s: &S) -> bool {
    let a = hit_age(c, s.age);
    let (es, k, _, ph) = envelope(a, 1.0, 2.0, 3.0, 10.0, 0.0);
    let p = [s.x, s.y, s.z];
    // (STYLE_INKWASH: an ink burst, blood-red and ink splinters; §7: no paper backing)
    if ph == 1 {
        ink_flash(c, s, s.sc * 0.3, s.sdx, s.sdy, INK_CORE);
    } else if ph < 5 {
        star_at(c, p, 0.0, s.sc * 0.2, s.sc * es * 0.85, 8, s.sdx, s.sdy, 0.06, s.seed, INK_CORE, k, 0.35);
        shards_out(c, 12, p, s.sdx, s.sdy, a, 4.5, s.sc * 0.42, s.sc * 0.11, INK_BLOOD, k, s.seed, 3.1, 0.3);
        shards_out(c, 12, p, s.sdx, s.sdy, a, 4.5, s.sc * 0.34, s.sc * 0.075, INK_WASH, k, s.seed, 3.1, 0.36);
    }
    ph == 5
}

/// port: duel/lisp/vfx-stamps.lisp %ST-GUARD-CRUSH.
#[allow(clippy::approx_constant)] // the Lisp's literals as written (6.2832, 3.1416, ...), not the f32 consts: CL float rules
fn st_guard_crush(c: &mut Ctx, s: &S) -> bool {
    let a = hit_age(c, s.age);
    let (es, k, _, ph) = envelope(a, 0.0, 1.0, 3.0, 10.0, 0.0);
    // (STYLE_INKWASH: the ward's pale hexagon, then an ink burst and ink splinters; §7: no paper backing)
    if ph < 5 {
        if a < 0.05 {
            fx_star(c, s.x, s.y, s.z, 1.0, s.sc * 0.5, 6, 0.5236 * hash01(2.1, s.seed), 0.0, 0.0, 0.03, s.seed, INK + PAL_SMOKE, 0.98, 0.4);
        } else {
            star_at(c, [s.x, s.y, s.z], 0.0, s.sc * 0.18, s.sc * es * 0.7, 8, s.sdx, s.sdy, 0.06, s.seed, INK_CORE, k, 0.35);
            shards_out(c, 12, [s.x, s.y, s.z], s.sdx, s.sdy, a, 4.0, s.sc * 0.3, s.sc * 0.08, INK_WASH, k, s.seed, 3.1, 0.3);
        }
    }
    ph == 5
}

/// port: duel/lisp/vfx-stamps.lisp %ST-CLASH.
fn st_clash(c: &mut Ctx, s: &S) -> bool {
    let a = hit_age(c, s.age);
    let (es, k, _, ph) = envelope(a, 1.0, 2.0, 4.0, 10.0, 0.0);
    // (STYLE_INKWASH: blade on blade stays the brightest burst: a pale wash star with its paper core and ink rim round an ink one,
    // ink splinters, a dry-brush ink ring on the floor)
    if ph == 1 {
        ink_flash(c, s, s.sc * 0.34, 0.0, 1.0, INK_CORE);
    } else if ph < 5 {
        star_at(c, [s.x, s.y, s.z], 0.0, s.sc * 0.25, s.sc * es * 1.2, 8, 0.0, 1.0, 0.06, s.seed, INK + PAL_SMOKE, k, 0.35);
        star_at(c, [s.x, s.y, s.z], 0.0, s.sc * 0.1, s.sc * es * 0.45, 7, 0.0, 1.0, 0.05, s.seed + 2.0, INK_CORE, k, 0.4);
        shards_out(c, 6, [s.x, s.y, s.z], 1.0, 0.0, a, 6.0, s.sc * 0.35, s.sc * 0.05, INK_WASH, k, s.seed, 3.1, 0.3);
    }
    if ph < 5 {
        let r = 0.4 + 6.0 * sage(c.clock, s.age, 2.0);
        tring(c, s.x, 0.0, s.z, r, 0.07, INK_WASH, 0.98 * k, s.seed, 32);
    }
    ph == 5
}

/// port: duel/lisp/vfx-stamps.lisp %ST-HOHO (:hoho-out: streaks then dust puffs; :hoho-in: converging streaks then a small star).
fn st_hoho(c: &mut Ctx, s: &S) -> bool {
    let a = sage(c.clock, s.age, 2.0);
    let (hx, hz, gy, x, y, z) = (-s.dz, s.dx, f_max(0.0, s.y - 1.0), s.x, s.y, s.z);
    if s.kind == 8.0 {
        let (_, k, _, ph) = envelope(a, 0.0, 0.0, 10.0, 14.0, 0.0);
        if a < 0.17 {
            for i in 0..6 {
                let f = i as f32;
                let (h, sd) = (gy + 0.3 + 0.26 * f, if i % 2 == 0 { 1.0 } else { -1.0 });
                let l0 = 0.2 + 0.5 * hash01(f, s.seed);
                let l1 = l0 + 1.2 + 9.0 * a;
                streak(c, [x + sd * l0 * hx, h, z + sd * l0 * hz], [x + sd * l1 * hx, h, z + sd * l1 * hz], s.sc * 0.035, INK_WASH, 0.98 - 4.0 * a, s.seed + f);
            }
        }
        if a >= 0.16 {
            for i in 0..3 {
                let f = i as f32;
                let (ang, r) = (2.1 * f + s.seed, 0.3 + 1.2 * (a - 0.16));
                fx_disc(c, x + r * f_cos(ang), gy + 0.18, z + r * f_sin(ang), s.sc * (0.2 + 0.3 * a), 0.2, s.seed + f, ink_pal(PAL_DUST), k, -1.0);
            }
        }
        ph == 5
    } else {
        let (es, k, _, ph) = envelope(a, 0.0, 0.0, 6.0, 6.0, 6.0);
        if ph == 0 {
            for i in 0..6 {
                let f = i as f32;
                let ang = s.seed + 1.047 * f;
                let (cs, sn) = (f_cos(ang), f_sin(ang));
                let r1 = 2.2 - 16.0 * a;
                let r0 = r1 - 0.9;
                if r0 > 0.05 {
                    streak(c, [x + r1 * cs * hx, y + 0.9 * r1 * sn, z + r1 * cs * hz], [x + r0 * cs * hx, y + 0.9 * r0 * sn, z + r0 * cs * hz], s.sc * 0.03, INK_WASH, 0.98, s.seed + f);
                }
            }
        } else if ph < 5 {
            star(c, s, s.sc * 0.08, s.sc * es * 0.4, 6, 0.0, 0.0, 0.05, s.seed, INK_CORE, k, 0.35);
        }
        ph == 5
    }
}

/// port: duel/lisp/vfx-stamps.lisp %ST-BURST.
fn st_burst(c: &mut Ctx, s: &S) -> bool {
    // (STYLE_OIL §8.3: the mode's own opening in flakes, N the mode; the ink frame as ever, on the stepped clock)
    if c.fx.paint_mesh != 0 {
        if sage(c.clock, s.age, 1.0) * 60.0 >= 4.0 && c.fx.stamps.s[s.o + 11] < 0.5 {
            c.fx.stamps.s[s.o + 11] = 1.0;
            c.fx.stamps.burst_flag = 1.0;
        }
        return super::paint::paint_burst(c, [s.x, s.y, s.z], s.n as usize, s.age, s.sc, s.seed);
    }
    let (a, cy) = (sage(c.clock, s.age, 1.0), s.y + 1.1);
    let (_, k, _, ph) = envelope(a, 0.0, 3.0, 3.0, 16.0, 4.0);
    if ph == 0 {
        for i in 0..8 {
            let f = i as f32;
            let ang = s.seed + 0.785 * f;
            let (cs, sn) = (f_cos(ang), f_sin(ang));
            let r1 = 2.4 - 25.0 * a;
            let r0 = r1 - 1.0;
            if r0 > 0.1 {
                streak(c, [s.x + r1 * cs, cy + r1 * sn, s.z], [s.x + r0 * cs, cy + r0 * sn, s.z], s.sc * 0.035, INK_WASH, 0.98, s.seed + f);
            }
        }
    } else if ph < 5 {
        if c.fx.stamps.s[s.o + 11] < 0.5 {
            c.fx.stamps.s[s.o + 11] = 1.0;
            c.fx.stamps.burst_flag = 1.0;
        }
        let r = s.sc * (0.5 + 7.0 * (a - 0.066));
        // (STYLE_INKWASH: an ink ring with its paper spine, a thin dry-brush ring inside, ink splinters)
        tring(c, s.x, s.y, s.z, r, 0.16, INK_CORE, k, s.seed, 32);
        tring(c, s.x, s.y, s.z, f_max(0.1, r - 0.55), 0.05, INK_WASH, k, s.seed + 1.0, 32);
        shards_out(c, 8, [s.x, cy, s.z], 0.0, 1.0, a, 7.0, s.sc * 0.3, s.sc * 0.05, INK_WASH, k, s.seed, 3.1, 0.3);
    }
    ph == 5
}

/// port: duel/lisp/vfx-stamps.lisp %ST-KONPAKU.
fn st_konpaku(c: &mut Ctx, s: &S) -> bool {
    let a = hit_age(c, s.age);
    let (es, k, _, ph) = envelope(a, 1.0, 2.0, 3.0, 10.0, 0.0);
    // (STYLE_INKWASH: the soul's own blue-grey inside ink; §7: no paper backing)
    if ph == 1 {
        ink_flash(c, s, s.sc * 0.22, 0.0, 1.0, INK + PAL_SOUL);
    } else if ph < 5 {
        star_at(c, [s.x, s.y, s.z], 0.0, s.sc * 0.15, s.sc * es * 0.7, 7, 0.0, 1.0, 0.05, s.seed, INK + PAL_SOUL, k, 0.35);
        tring(c, s.x, s.y - 1.1, s.z, 0.3 + 3.0 * a, 0.05, INK + PAL_SOUL, k, s.seed, 32);
    }
    ph == 5
}

/// port: duel/lisp/vfx-stamps.lisp %ST-RING (:rush :land :garb :ring).
fn st_ring(c: &mut Ctx, s: &S) -> bool {
    let (rush, garb, ring, a) = (s.kind == 12.0, s.kind == 18.0, s.kind == 23.0, sage(c.clock, s.age, 2.0));
    // (STYLE_INKWASH: every ring in ink but a fire one, `ink_pal`)
    let pal = ink_pal(if rush {
        PAL_BLOOD
    } else if garb {
        PAL_BLACK_SMOKE
    } else if ring {
        s.n
    } else {
        PAL_DUST
    });
    let (_, k, _, ph) = envelope(a, 0.0, 2.0, 3.0, 14.0, 0.0);
    if ph < 5 {
        let r = s.sc * (0.4 + (if ring { 7.0 } else if rush || garb { 5.0 } else { 2.5 }) * a);
        tring(c, s.x, s.y, s.z, r, s.sc * if rush || garb || ring { 0.12 } else { 0.06 }, pal, k, s.seed, 32);
        if rush || ring {
            tring(c, s.x, s.y, s.z, s.sc * (0.3 + (if ring { 4.5 } else { 2.5 }) * a), 0.04, pal, k, s.seed + 1.0, 32);
        }
        if garb {
            tring(c, s.x, s.y, s.z, s.sc * (0.3 + 3.6 * a), 0.04, INK + PAL_BLACK_SMOKE, k, s.seed + 1.0, 32);
            tring(c, s.x, s.y + 0.01, s.z, s.sc * (0.25 + 4.2 * a), 0.025, PAL_EMBER, k, s.seed + 2.0, 32);
        }
    }
    ph == 5
}

/// port: vfx-ember.lisp %ST-EMBER.
fn st_ember(c: &mut Ctx, s: &S) -> bool {
    let a = hit_age(c, s.age);
    let (es, k, _, ph) = envelope(a, 1.0, 2.0, 2.0, 8.0, 0.0);
    if ph == 1 {
        flash(c, s, s.sc * 0.2);
    } else if ph < 5 {
        star(c, s, s.sc * 0.15, s.sc * es * 0.55, 7, s.sdx, s.sdy, 0.06, s.seed, PAL_EMBER, k, 0.35);
        shards_out(c, 4, [s.x, s.y, s.z], s.sdx, s.sdy, a, 4.0, s.sc * 0.25, s.sc * 0.04, PAL_EMBER, k, s.seed, 2.0, 0.3);
    }
    ph == 5
}

/// port: vfx-stamps.lisp %ST-TIP — Hisagi's chain tip landing (:tip, over the hit's spark): the white flash, then a long 4-point STEEL
/// glint round a white 8-spike core, and 6 STEEL shards thrown along the hit. Envelope 1 2 3 9.
fn st_tip(c: &mut Ctx, s: &S) -> bool {
    let a = hit_age(c, s.age);
    let (es, k, _, ph) = envelope(a, 1.0, 2.0, 3.0, 9.0, 0.0);
    // (STYLE_INKWASH: the glint a thin ink cross, the core an ink star with its paper core, ink splinters)
    if ph == 1 {
        ink_flash(c, s, s.sc * 0.24, s.sdx, s.sdy, INK_CORE);
    } else if ph < 5 {
        fx_star(c, s.x, s.y, s.z, s.sc * 0.05, s.sc * es * 1.1, 4, 0.4 * hash01(0.9, s.seed), 0.0, 0.0, 0.02, s.seed, INK_WASH, k, 0.5);
        star(c, s, s.sc * 0.1, s.sc * es * 0.42, 8, s.sdx, s.sdy, 0.04, s.seed + 1.0, INK_CORE, k, 0.52);
        shards_out(c, 6, [s.x, s.y, s.z], s.sdx, s.sdy, a, 5.5, s.sc * 0.32, s.sc * 0.04, INK_WASH, k, s.seed, 0.8, 0.3);
    }
    ph == 5
}

/// port: duel/lisp/vfx-stamps.lisp %ST-GASH — a rift's ink gash (X Y Z its near end, D along it, SC its length; TATE-GOTO's stands it up).
fn st_gash(c: &mut Ctx, s: &S) -> bool {
    let a = sage(c.clock, s.age, 2.0);
    let p0 = [s.x, s.y, s.z];
    let p1 = [s.x + s.sc * s.dx, s.y + s.sc * s.dy, s.z + s.sc * s.dz];
    let (es, k, _, ph) = envelope(a, 0.0, 1.0, 4.0, 16.0, 0.0);
    let mid = [0.5 * (p0[0] + p1[0]), 0.5 * (p0[1] + p1[1]), 0.5 * (p0[2] + p1[2])];
    let bc = [mid[0], 0.06 + mid[1], mid[2]];
    if ph < 5 {
        // (STYLE_INKWASH: one ink stroke, its paper spine the old white inner line)
        fx_crescent(c, p0, p1, bc, 0.13 * es, false, 0.1, s.seed, INK_CORE, k, 0.2);
        shards_out(c, 4, mid, 0.0, 1.0, a, 4.0, 0.25, 0.05, INK_WASH, k, s.seed, 1.4, 0.3);
    }
    ph == 5
}

// ---------------------------------------------------------------- Yamamoto's stamps (yama-vfx.lisp, its %ST-* drawings)

/// d5 / d3 helpers: `(i->f (mod (f->i dr) N))`.
fn dmod(dr: f32, n: i32) -> f32 {
    (duel_sim::cl::floor_f32(dr) as i32).rem_euclid(n) as f32
}

/// port: yama-vfx.lisp %ST-CONE — Taimatsu (:cone): SC the reach, N the half angle. Envelope 1 3 4 30.
fn st_cone(c: &mut Ctx, s: &S) -> bool {
    let (a, yaw, dr) = (sage(c.clock, s.age, 2.0), f_atan2(-s.dx, -s.dz), s.drawing);
    let d5 = dmod(s.drawing, 5);
    let (es, k, _, ph) = envelope(a, 1.0, 3.0, 4.0, 30.0, 0.0);
    let (x, z, sc, n, seed) = (s.x, s.z, s.sc, s.n, s.seed);
    if ph == 1 {
        flash_at(c, [x + 0.45 * sc * s.dx, 0.9, z + 0.45 * sc * s.dz], 0.35, seed);
    } else if ph < 5 {
        if a < 0.2 {
            sector_verts(c, super::Mode::Toon, 12, x, 0.0, z, 0.3, sc * es, yaw, n, [1.0, seed + 7.0, 0.2, toon_a(PAL_FIRE, 0.95 * k)]);
        }
        for i in 0..9 {
            let f = i as f32;
            let u = 0.25 * f - 1.0;
            let an = yaw + u * n * 0.85 + 0.12 * (hash01(f, seed) - 0.5);
            let (fx, fz) = (-f_sin(an), -f_cos(an));
            let d = sc * (0.25 + 0.7 * hash01(f + 2.3, seed)) + 1.2 * a;
            let (bx, bz, by) = (x + d * fx, z + d * fz, 0.9 * a);
            let hh = es * (1.0 + 0.7 * hash01(f + dr, seed)) * (1.0 - 0.3 * u * u);
            tongue(c, [bx, by, bz], [0.5 * hh * fx, 1.6 * hh, 0.5 * hh * fz], 0.3 * es, PAL_FIRE, k, seed + f + 9.0 * d5, dr + f, 0.06, 6, 0.3);
            tongue(c, [bx + 0.35 * fz, by, bz - 0.35 * fx], [0.3 * hh * fx, 0.9 * hh, 0.3 * hh * fz], 0.18 * es, PAL_FIRE, k, seed + f + 20.0 + d5, dr + f + 0.5, 0.04, 4, 0.3);
        }
        if ph >= 3 {
            for j in 0..5 {
                let f = j as f32;
                let an = yaw + (0.5 * f - 1.0) * n * 0.8;
                let d = sc + 0.8 * a;
                fx_disc(c, x - d * f_sin(an), 0.5 + 1.3 * a, z - d * f_cos(an), 0.3 + 0.5 * a, 0.25, seed + f + 30.0, PAL_SMOKE, k, -1.0);
            }
        }
    }
    ph == 5
}

/// port: yama-vfx.lisp %ST-BOOM — Jokaku Enjo's detonation (:boom, SC the dome radius). Envelope 1 3 6 24.
fn st_boom(c: &mut Ctx, s: &S) -> bool {
    let a = sage(c.clock, s.age, 2.0);
    let (es, k, _, ph) = envelope(a, 1.0, 3.0, 6.0, 24.0, 0.0);
    boom(c, [s.x, s.y, s.z], s.sc, 1.0, es, k, ph, s.seed, s.drawing);
    ph == 5
}

/// %ST-BOOM's drawing at P (UP the fire star's growth: YAMA-DOME-LOOK's %YA-UP, 1 for the stamp).
#[allow(clippy::too_many_arguments)]
pub(crate) fn boom(c: &mut Ctx, p: [f32; 3], sc: f32, up: f32, es: f32, k: f32, ph: i32, seed: f32, drawing: f32) {
    if ph == 1 {
        flash_at(c, p, 0.6 * sc, seed);
    } else if ph < 5 {
        star_at(c, p, drawing, 0.5 * sc, 1.55 * sc * es, 14, 0.0, 0.0, 0.12, seed + 3.0, PAL_EMBER, k, 0.2);
        star_at(c, p, drawing, 0.45 * sc, 1.3 * sc * es * up, 14, 0.0, 0.0, 0.12, seed, PAL_FIRE, k, 0.3);
        if ph < 4 {
            star_at(c, p, drawing, 0.15 * sc, 0.4 * sc * es, 9, 0.0, 0.0, 0.08, seed + 5.0, PAL_HIT, k, 0.4);
        }
    }
}

/// port: yama-vfx.lisp %ST-GARB-GUARD — a hit the garb blocks: the fire hexagon, sparks back along D, two smoke curls. Envelope 1 2 3 10.
#[allow(clippy::approx_constant)]
fn st_garb_guard(c: &mut Ctx, s: &S) -> bool {
    let (a, dr) = (hit_age(c, s.age), s.drawing);
    let (es, k, _, ph) = envelope(a, 1.0, 2.0, 3.0, 10.0, 0.0);
    let (x, y, z, sc, seed) = (s.x, s.y, s.z, s.sc, s.seed);
    if ph == 1 {
        flash(c, s, sc * 0.2);
    } else if ph < 5 {
        let rot = 0.5236 * hash01(2.1, seed);
        fx_star(c, x, y, z, 1.0, sc * 0.46 * es, 6, rot, 0.0, 0.0, 0.05, seed, PAL_EMBER, k, 0.4);
        if ph < 4 {
            fx_star(c, x, y, z, 1.0, sc * 0.24 * es, 6, rot, 0.0, 0.0, 0.03, seed + 1.0, PAL_HIT, k, 0.44);
        }
        shards_out(c, 5, [x, y, z], s.sdx, s.sdy, a, 5.0, sc * 0.22, sc * 0.035, PAL_EMBER, k, seed, 1.2, 0.46);
        for j in 0..2 {
            let f = j as f32;
            let off = sc * (0.3 * f - 0.15);
            let sd = seed + f + 3.0 * dmod(dr, 3) + 200.0;
            tongue(c, [x + off, y + 0.1, z], [0.1 * (hash01(f + dr, seed) - 0.5), sc * es * (0.35 + 1.2 * a), 0.0], sc * 0.06, INK + PAL_BLACK_SMOKE, k, sd, dr + f, 0.08, 5, 0.35);
        }
    }
    ph == 5
}

/// port: yama-vfx.lisp %ST-SCORCH — the garb scorching an attacker's sword hand. Envelope 1 2 4 16.
fn st_scorch(c: &mut Ctx, s: &S) -> bool {
    let (a, dr) = (hit_age(c, s.age), s.drawing);
    let (es, k, _, ph) = envelope(a, 1.0, 2.0, 4.0, 16.0, 0.0);
    let (x, y, z, seed) = (s.x, s.y, s.z, s.seed);
    if ph == 1 {
        flash(c, s, 0.12);
    } else if ph < 5 {
        if ph < 4 {
            star(c, s, 0.05, 0.22 * es, 7, 0.0, 1.0, 0.06, seed, PAL_EMBER, k, 0.35);
        }
        for j in 0..2 {
            let f = j as f32;
            let sd = seed + f + 3.0 * dmod(dr, 3) + 210.0;
            tongue(c, [x + 0.12 * (f - 0.5), y, z], [0.15 * (hash01(f + dr, seed) - 0.5), 0.3 + 1.4 * a, 0.0], 0.07, INK + PAL_BLACK_SMOKE, k, sd, dr + f, 0.08, 5, 0.35);
        }
    }
    ph == 5
}

/// port: yama-vfx.lisp %ST-FLARE — the garb flaring as it absorbs a ranged hit. Envelope 1 2 3 12.
#[allow(clippy::approx_constant)]
fn st_flare(c: &mut Ctx, s: &S) -> bool {
    let (a, dr) = (hit_age(c, s.age), s.drawing);
    let d5 = dmod(s.drawing, 5);
    let (es, k, _, ph) = envelope(a, 1.0, 2.0, 3.0, 12.0, 0.0);
    let (x, y, z, seed) = (s.x, s.y, s.z, s.seed);
    if ph > 0 && ph < 5 {
        for i in 0..12 {
            let f = i as f32;
            let an = 0.5236 * f + 0.3 * hash01(f, seed);
            let (cs, sn) = (f_cos(an), f_sin(an));
            let r = 0.35 + 2.2 * a;
            let hh = es * (0.7 + 0.6 * hash01(f + dr, seed));
            tongue(c, [x + r * cs, y + 0.05, z + r * sn], [0.5 * hh * cs, hh, 0.5 * hh * sn], 0.14, PAL_FIRE, k, seed + f + 12.0 * d5, dr + f, 0.03, 4, 0.3);
        }
        tring(c, x, y, z, 0.4 + 4.5 * a, 0.06, PAL_EMBER, k, seed, 32);
    }
    ph == 5
}

/// port: yama-vfx.lisp %ST-GUTTER — a burnout (N 1: 西's garb gutters out first): smoke wisps and an ASH ring. Envelope 0 2 6 30 on threes.
#[allow(clippy::approx_constant)]
fn st_gutter(c: &mut Ctx, s: &S) -> bool {
    let a = sage(c.clock, s.age, 3.0);
    let d3 = ((duel_sim::cl::floor_f32(8.0 * c.clock) as i32) & 63) as f32;
    let (es, k, _, ph) = envelope(a, 0.0, 2.0, 6.0, 30.0, 0.0);
    let (x, y, z, seed) = (s.x, s.y, s.z, s.seed);
    if ph < 5 {
        if a < 0.2 && s.n > 0.5 {
            for i in 0..9 {
                let f = i as f32;
                let an = 0.698 * f + 0.3 * hash01(f, seed);
                let hh = (1.0 - 5.0 * s.age) * (0.7 + 0.6 * flow01(c.clock, f, seed));
                if hh > 0.05 {
                    let fp = flow_ph(c.clock);
                    tongue(c, [x + 0.4 * f_cos(an), y + 0.05, z + 0.4 * f_sin(an)], [0.0, hh, 0.0], 0.15, PAL_FIRE, 0.9, seed + f, fp + f, 0.03, 4, 0.3);
                }
            }
        }
        for j in 0..6 {
            let f = j as f32;
            let an = 1.0472 * f + 0.3 * hash01(f, seed + 1.0);
            let (cs, sn) = (f_cos(an), f_sin(an));
            let hh = es * (0.5 + 1.5 * a) * (0.8 + 0.4 * hash01(f + d3, seed));
            tongue(c, [x + 0.25 * cs, y + 1.1, z + 0.25 * sn], [0.2 * cs, hh, 0.2 * sn], 0.13, INK + PAL_BLACK_SMOKE, k, 1100.0 + seed + f + 6.0 * dmod(d3, 3), d3 + f, 0.25, 6, 0.35);
        }
        tring(c, x, y, z, 0.4 + 3.0 * a, 0.09, INK + PAL_ASH, k, seed, 32);
    }
    ph == 5
}

/// port: yama-vfx.lisp %ST-NADE — Nadegiri (:nade; SC the scorch line's length). Envelope 1 2 4 30.
fn st_nade(c: &mut Ctx, s: &S) -> bool {
    let a = hit_age(c, s.age);
    let (x, y, z, dx, dz, sc, seed) = (s.x, s.y, s.z, s.dx, s.dz, s.sc, s.seed);
    let (rx, rz) = (-dz, dx);
    let run = f_clamp(a / 0.1, 0.0, 1.0);
    let (ex, ez) = (x + sc * run * dx, z + sc * run * dz);
    let (es, k, _, ph) = envelope(a, 1.0, 2.0, 4.0, 30.0, 0.0);
    if ph == 1 {
        flash_at(c, [x + 1.3 * dx, y + 1.0, z + 1.3 * dz], 0.3, seed);
    } else if ph < 5 {
        let (ax, az) = (x + 1.2 * dx + 1.6 * rx, z + 1.2 * dz + 1.6 * rz);
        let (bx, bz) = (x + 1.2 * dx + -1.6 * rx, z + 1.2 * dz + -1.6 * rz);
        let bc = [x + 2.9 * dx, y + 0.95, z + 2.9 * dz];
        if ph < 4 {
            fx_crescent(c, [ax, y + 0.85, az], [bx, y + 1.05, bz], bc, 0.11 * es, false, 0.1, seed, PAL_HIT, k, 0.2);
        } else {
            fx_crescent(c, [ax, y + 0.85, az], [bx, y + 1.05, bz], bc, 0.03, false, 0.9, seed, PAL_EMBER, k, 0.2);
        }
        ground_seg(c, x + 0.5 * dx, z + 0.5 * dz, ex, ez, 0.03, 0.11, 1.0, 0.3, seed + 2.0, 0.25, toon_a(PAL_INK, k));
        ground_seg(c, x + 0.5 * dx, z + 0.5 * dz, ex, ez, 0.037, 0.035, 1.0, 0.3, seed + 3.0, 0.15, toon_a(PAL_EMBER, k));
    }
    ph == 5
}

/// port: yama-vfx.lisp %ST-SLIT — KYOKUJITSUJIN's white down-cut slit. Envelope 0 1 3 6.
fn st_slit(c: &mut Ctx, s: &S) -> bool {
    let a = sage(c.clock, s.age, 2.0);
    let (es, k, _, ph) = envelope(a, 0.0, 1.0, 3.0, 6.0, 0.0);
    let (x, y, z, dx, dz) = (s.x, s.y, s.z, s.dx, s.dz);
    if ph < 5 {
        fx_crescent(c, [x + 0.5 * dx, y + 2.3, z + 0.5 * dz], [x + 2.2 * dx, 0.05, z + 2.2 * dz], [x + 1.8 * dx, y + 1.6, z + 1.8 * dz], s.sc * es * 0.12, false, 0.1, s.seed, PAL_HIT, k, 0.3);
    }
    ph == 5
}

/// port: yama-vfx.lisp %ST-WISPS — GOKUI GAESHI up: 6 charcoal wisps rising round him. Envelope 0 2 8 6.
#[allow(clippy::approx_constant)]
fn st_wisps(c: &mut Ctx, s: &S) -> bool {
    let (a, dr) = (sage(c.clock, s.age, 2.0), s.drawing);
    let (es, k, _, ph) = envelope(a, 0.0, 2.0, 8.0, 6.0, 0.0);
    if ph < 5 {
        for j in 0..6 {
            let f = j as f32;
            let ang = 1.0472 * f + 0.3 * hash01(f, s.seed);
            let (cs, sn) = (f_cos(ang), f_sin(ang));
            let hh = es * (1.6 + 0.6 * hash01(f + dr, s.seed));
            let sd = -1201.0 - f - 6.0 * dmod(dr, 3);
            super::paint::flame_ribbon(c, [s.x + 0.55 * cs, s.y, s.z + 0.55 * sn], [0.1 * cs, hh, 0.1 * sn], 0.12, 0.01, &Toon { ph: f + dr, sway: 0.2, segs: 5, ..Toon::new(sd, toon_a(PAL_BLACK_SMOKE, k)) });
        }
    }
    ph == 5
}

/// STYLE_INKWASH §7: a hit's slash-mark tier by its HF1 class (LOOK as `show_hit` names it): 0 light (a cut), 2 a breaker or a
/// counter, 1 every other hit (heavy, fire).
pub fn slash_tier(look: &str) -> usize {
    match look {
        "cut" => 0,
        "counter" | "breaker" => 2,
        _ => 1,
    }
}

/// STYLE_INKWASH §7: one slash mark at AGE s: out of O (the victim's axis at the hit's height) along the hit direction (DX DZ) turned
/// by YAW and PITCH (rad), its tail starting R0 out (the body's surface) and flying at SPEED m/s easing to 0 over LIFE, its head LEN
/// ahead (unfurled over the first 3 frames). Returns (tail, head, presence) or none once its life is over; the presence falls from
/// 0.98 to 0 (as 1 - t^2: solid in flight, drying at the end) so the shader dries it (T5: the load falls, the tail erodes first).
#[allow(clippy::too_many_arguments)]
pub fn slash_mark(o: [f32; 3], dx: f32, dz: f32, yaw: f32, pitch: f32, r0: f32, len: f32, speed: f32, life: f32, age: f32) -> Option<([f32; 3], [f32; 3], f32)> {
    let t = age / life;
    if !(0.0..1.0).contains(&t) {
        return None;
    }
    let (cy, sy, cp) = (f_cos(yaw), f_sin(yaw), f_cos(pitch));
    let u = [cp * (dx * cy - dz * sy), f_sin(pitch), cp * (dx * sy + dz * cy)];
    let d = r0 + speed * age * (1.0 - 0.5 * t);
    let l = len * f_min(1.0, age / 0.05);
    Some(([0, 1, 2].map(|i| o[i] + d * u[i]), [0, 1, 2].map(|i| o[i] + (d + l) * u[i]), 0.98 * (1.0 - t * t)))
}

/// STYLE_INKWASH §7: the lowest pitch that keeps a mark's head, REACH out from height Y, 0.05 m above the ground.
fn slash_pitch_floor(y: f32, reach: f32) -> f32 {
    let lo = f_max(-1.0, f_min(1.0, -(y - 0.05) / reach));
    f_atan2(lo, f_sqrt(1.0 - lo * lo))
}

/// STYLE_INKWASH §7 (the user, 2026-12-14: 「集中對手後不要有灰白色霧氣，與之相對的請一句攻擊強度從對手背後飛散出斬痕」): the slash marks
/// a hit throws out of the victim's back. One stamp holds them all: tier `n` mod 4 (`slash_tier`), red `n` >= 4 (a counter: every
/// third mark blood red); the count, each mark's direction in the `*INK-SLASH-CONE*` round the hit direction, its length and speed
/// come from the stamp's seed (no CosRng draw). Each is an ink comet (T9 profile, a paper core in an ink rim) tail at the body, head
/// outward; faded near the eye (the behind camera, a mark flying at it).
fn st_slash(c: &mut Ctx, s: &S) -> bool {
    let a = hit_age(c, s.age);
    let tier = (s.n as usize) % 4;
    let red = s.n >= 4.0;
    let kn = &c.fx.knobs;
    let (lo, hi) = (kn.ink_slash_n[2 * tier], kn.ink_slash_n[2 * tier + 1]);
    let n = (lo + ffloor(hash01(17.0, s.seed) * (hi - lo + 1.0))).min(hi) as usize;
    let (len, wf, speed, life) = (kn.ink_slash_len[tier], kn.ink_slash_len[3], kn.ink_slash_speed[tier], kn.ink_slash_life[tier]);
    let ([cone, r0], o) = (kn.ink_slash_cone, [s.x, s.y, s.z]);
    let half = 0.5 * cone * 0.017453292;
    let col = super::paint::unpack_rgb(c.fx.stamps.s[s.o + 11]).unwrap_or([0.06, 0.06, 0.08]); // (no blade: the chains' black)
    for i in 0..n {
        let f = i as f32;
        let yaw = half * (2.0 * hash01(f, s.seed) - 1.0);
        let (l, sp) = (len * (0.75 + 0.5 * hash01(f + 5.3, s.seed)), speed * (0.7 + 0.6 * hash01(f + 7.7, s.seed)));
        let pitch = f_max(half * (2.0 * hash01(f + 3.1, s.seed) - 1.0), slash_pitch_floor(s.y, r0 + 0.5 * sp * life + l));
        let Some((p0, p1, k)) = slash_mark(o, s.dx, s.dz, yaw, pitch, r0, l, sp, life, a) else { continue };
        let k = k * near_cam(c.cam, p1[0], p1[2], 0.6, 1.6);
        if k < 0.02 {
            continue;
        }
        // a slight bow, sideways (horizontal, across the flight), by the mark
        let (bx, bz, bend) = (-(p1[2] - p0[2]), p1[0] - p0[0], 0.5 * (hash01(f + 9.9, s.seed) - 0.5));
        let bc = [0.5 * (p0[0] + p1[0]) + bend * bx, 0.5 * (p0[1] + p1[1]), 0.5 * (p0[2] + p1[2]) + bend * bz];
        let blood = red && i % 3 == 0;
        // (STYLE_OIL §7: with PAINT FLAKES on, a bundle of flakes in the blade's paints (a counter's third mark blood), its tail
        // shedding first as the mark dries: the tail end slides toward the head)
        let pp = if blood { super::paint::paints_of(PAL_BLOOD) } else { super::paint::slash_paints(col) };
        let cut = 0.6 * (1.0 - f_min(1.0, k / 0.98));
        let (q0, qm) = ([0, 1, 2].map(|j| p0[j] + cut * (p1[j] - p0[j])), [0, 1, 2].map(|j| bc[j] + 0.5 * cut * (p1[j] - bc[j])));
        if !super::paint::paint_crescent(c, q0, p1, qm, wf * l, s.seed + f, k, &pp) {
            fx_crescent(c, p0, p1, bc, wf * l, true, 0.08, s.seed + f, if blood { INK_BLOOD } else { INK_CORE }, k, 0.35);
        }
    }
    a >= life
}

/// STYLE_INKWASH §7: start a hit's slash marks out of the victim at P (its axis, at the hit's height) along the hit direction (DX DZ),
/// tier TIER (`slash_tier`), RED for a counter, COL the attacker's blade paint (`paint::blade_paint`; STYLE_OIL §7) when it has one.
/// Only into a free slot (never evicting another stamp), with its own seed (from the place and the fx clock): the other stamps' slots
/// and seeds stay as they were without it.
pub fn vfx_slash(c: &mut Em, p: [f32; 3], dx: f32, dz: f32, tier: usize, red: bool, col: Option<[f32; 3]>) {
    let st = &mut c.fx.stamps;
    let Some(i) = (0..STAMP_N).find(|&i| st.s[i * STAMP_STRIDE] == 0.0) else { return };
    let seed = f_mod(f_abs(13.7 * p[0] + 7.1 * p[2] + 3.3 * p[1] + 5.9 * c.clock), 40.0);
    let n = tier.min(2) as f32 + if red { 4.0 } else { 0.0 };
    let o = i * STAMP_STRIDE;
    st.s[o..o + STAMP_STRIDE].copy_from_slice(&[Kind::Slash as i32 as f32, p[0], p[1], p[2], dx, 0.0, dz, 0.0, 1.0, seed, n, col.map_or(0.0, super::paint::pack_rgb)]);
}

/// port: vfx-stamps.lisp STAMPS-DRAW — age every live stamp by DT and draw it; free the finished ones.
pub fn stamps_draw(c: &mut Ctx, dt: f32) {
    for i in 0..STAMP_N {
        let o = i * STAMP_STRIDE;
        let kind = duel_sim::cl::floor_f32(c.fx.stamps.s[o]) as i32;
        if kind <= 0 {
            continue;
        }
        c.fx.stamps.s[o + 7] += dt;
        let s = slot(c, o);
        let done = match kind {
            1..=4 | 15 => st_hit(c, &s),
            5 => st_guard(c, &s),
            6 => st_guard_break(c, &s),
            7 => st_clash(c, &s),
            14 => st_guard_crush(c, &s),
            8 | 9 => st_hoho(c, &s),
            10 => st_burst(c, &s),
            11 => st_konpaku(c, &s),
            12 | 13 | 18 | 23 => st_ring(c, &s),
            16 => st_ember(c, &s),
            24 => st_gash(c, &s),
            30 => st_tip(c, &s),
            31 => st_slash(c, &s),
            17 => st_slit(c, &s),
            20 => st_wisps(c, &s),
            21 => st_cone(c, &s),
            22 => st_boom(c, &s),
            25 => st_garb_guard(c, &s),
            26 => st_scorch(c, &s),
            27 => st_flare(c, &s),
            28 => st_gutter(c, &s),
            29 => st_nade(c, &s),
            _ => true,
        };
        if done {
            c.fx.stamps.s[o] = 0.0;
        }
    }
}

// ---------------------------------------------------------------- the calls the game makes

/// port: vfx-stamps.lisp VFX-HIT — the hit spark KIND at (x y z), (dx dz) the hit direction; the heavy / fire / guard-break scraps
/// and the hit light.
pub fn vfx_hit(c: &mut Em, x: f32, y: f32, z: f32, kind: &str, dx: f32, dz: f32) {
    let l = f_max(0.01, f_hypot(dx, dz));
    let (dx, dz) = (dx / l, dz / l);
    let kind = if kind == "breaker" { "guard-break" } else { kind };
    stamp(c, Kind::of_hit(kind), x, y, z, dx, 0.0, dz, 1.0, 0.0);
    match kind {
        "heavy" => {
            // (STYLE_INKWASH §7: the three DUST puffs a heavy hit kicked up are gone: no grey-white mist on a hit)
            // ponytail: their 12 cosmetic draws are still taken, so every later cosmetic roll (the draw key's rng) stays as recorded
            for _ in 0..12 {
                c.rnd();
            }
            let n = 5 + duel_sim::cl::floor_f32(3.99 * c.rnd()) as usize;
            for _ in 0..n {
                let sp = c.rr(2.5, 5.0);
                let vx = sp * (dx + c.rr(-0.4, 0.4));
                let vy = c.rr(0.5, 2.5);
                let vz = sp * (dz + c.rr(-0.4, 0.4));
                let l = c.rr(0.35, 0.6);
                let s = c.rr(0.03, 0.06);
                t_blob(c, x, y, z, vx, vy, vz, l, s, 9.0, 0.3, PAL_BLOOD);
            }
        }
        "fire" | "guard-break" => {
            let fire = kind == "fire";
            let (m, sp, vy, lf, sz) = if fire { (2.0, 0.6, [1.0, 2.5], [0.3, 0.5], [0.1, 0.16]) } else { (3.0, 0.5, [0.5, 2.5], [0.35, 0.55], [0.03, 0.05]) };
            for _ in 0..4 {
                let vx = m * (dx + c.rr(-sp, sp));
                let v = c.rr(vy[0], vy[1]);
                let vz = m * (dz + c.rr(-sp, sp));
                let l = c.rr(lf[0], lf[1]);
                let s = c.rr(sz[0], sz[1]);
                if fire {
                    t_blob(c, x, y, z, vx, v, vz, l, s, -2.0, 0.3, PAL_FIRE);
                } else {
                    t_blob(c, x, y, z, vx, v, vz, l, s, 9.0, 0.3, PAL_BLOOD);
                }
            }
        }
        _ => {}
    }
    flash_light(c, x, y, z, 1.0, 1.0, 1.0);
}

/// port: duel/lisp/vfx-stamps.lisp VFX-HOHO — vanish (APPEAR false) or appear at the body's centre; (dx dz) the facing.
pub fn vfx_hoho(c: &mut Em, x: f32, y: f32, z: f32, appear: bool, dx: f32, dz: f32) {
    stamp(c, if appear { Kind::HohoIn } else { Kind::HohoOut }, x, y, z, dx, 0.0, dz, 1.0, 0.0);
}

/// port: duel/lisp/vfx-stamps.lisp VFX-BURST.
pub fn vfx_burst(c: &mut Em, x: f32, y: f32, z: f32, mode: usize) {
    stamp(c, Kind::Burst, x, y, z, 0.0, 0.0, -1.0, 1.0, mode as f32);
    flash_light(c, x, y + 1.0, z, 0.85, 0.9, 1.0);
}

/// port: duel/lisp/vfx-stamps.lisp VFX-KONPAKU-SHATTER — N soul-glass Konpaku lost at (x y z): 3N SOUL shards, a SOUL star, a ring.
#[allow(clippy::approx_constant)] // the Lisp's literals as written (6.2832, 3.1416, ...), not the f32 consts: CL float rules
pub fn vfx_konpaku_shatter(c: &mut Em, x: f32, y: f32, z: f32, n: usize) {
    stamp(c, Kind::Konpaku, x, y, z, 0.0, 0.0, -1.0, 1.0, 0.0);
    for _ in 0..3 * n {
        let a = c.rr(0.0, 6.2832);
        let sp = c.rr(2.5, 5.5);
        let vx = sp * f_cos(a);
        let vy = c.rr(0.5, 4.0);
        let vz = sp * f_sin(a);
        let l = c.rr(0.6, 1.0);
        let s = c.rr(0.12, 0.22);
        c.fx.emit_a(P_T_SHARD, x, y, z, vx, vy, vz, l, s, 7.0, 0.05, 0.0, 0.0, INK + PAL_SOUL); // (STYLE_INKWASH: soul glass as ink)
    }
    flash_light(c, x, y, z, 0.8, 0.9, 1.0);
}

/// port: duel/lisp/vfx-stamps.lisp VFX-KIKON-RUSH — a BLOOD ground ring and 5 DUST puffs at feet (x z).
#[allow(clippy::approx_constant)] // the Lisp's literals as written (6.2832, 3.1416, ...), not the f32 consts: CL float rules
pub fn vfx_kikon_rush(c: &mut Em, x: f32, z: f32) {
    stamp(c, Kind::Rush, x, 0.0, z, 0.0, 0.0, -1.0, 1.0, 0.0);
    for _ in 0..5 {
        let a = c.rr(0.0, 6.2832);
        let (ca, sa) = (f_cos(a), f_sin(a));
        let l = c.rr(0.5, 0.8);
        let s = c.rr(0.2, 0.3);
        t_blob(c, x + 0.4 * ca, 0.15, z + 0.4 * sa, 2.5 * ca, 0.5, 2.5 * sa, l, s, -0.3, 0.25, PAL_DUST);
    }
}

/// port: duel/lisp/vfx-stamps.lisp VFX-RUSH-DASH — a rush module takes off at (x z) along (dx dz), by LOOK.
pub fn vfx_rush_dash(c: &mut Em, x: f32, z: f32, dx: f32, dz: f32, look: Option<&str>) {
    match look {
        Some("flash-step") => stamp(c, Kind::HohoOut, x, 1.0, z, dx, 0.0, dz, 1.0, 0.0),
        Some("leap") => {
            stamp(c, Kind::Land, x, 0.0, z, 0.0, 0.0, -1.0, 1.2, 0.0);
            vfx_step_dust(c, x, z, dx, dz);
        }
        _ => vfx_step_dust(c, x, z, dx, dz),
    }
}

/// port: duel/lisp/vfx-stamps.lisp VFX-SMOKE-PUFFS — N BLACK SMOKE puffs rising at (x y z).
pub fn vfx_smoke_puffs(c: &mut Em, x: f32, y: f32, z: f32, n: usize) {
    for _ in 0..n {
        let px = x + c.rr(-0.15, 0.15);
        let pz = z + c.rr(-0.15, 0.15);
        let vx = c.rr(-0.3, 0.3);
        let vy = c.rr(0.8, 1.6);
        let vz = c.rr(-0.3, 0.3);
        let l = c.rr(0.6, 1.0);
        let s = c.rr(0.12, 0.22);
        t_blob(c, px, y, pz, vx, vy, vz, l, s, -0.4, 0.3, PAL_BLACK_SMOKE);
    }
}

/// port: duel/lisp/vfx-stamps.lisp VFX-STEP-DUST — 3 DUST puffs kicked back at feet (x z) moving along (dx dz).
pub fn vfx_step_dust(c: &mut Em, x: f32, z: f32, dx: f32, dz: f32) {
    for _ in 0..3 {
        let px = x + c.rr(-0.2, 0.2);
        let pz = z + c.rr(-0.2, 0.2);
        let vx = 2.0 * dx - c.rr(-0.6, 0.6);
        let vy = c.rr(0.3, 0.8);
        let vz = 2.0 * dz - c.rr(-0.6, 0.6);
        let l = c.rr(0.4, 0.6);
        let s = c.rr(0.14, 0.22);
        t_blob(c, px, 0.12, pz, vx, vy, vz, l, s, -0.2, 0.25, PAL_DUST);
    }
}

/// port: duel/lisp/vfx-stamps.lisp VFX-SHOCKWAVE — a toon ground ring at (x z) to radius R in PAL (DUST: the :land stamp and 4 puffs).
/// PUFFS false keeps the DUST ring and drops the 4 puffs (their draws still taken: the cosmetic stream stays as recorded).
#[allow(clippy::approx_constant)] // the Lisp's literals as written (6.2832, 3.1416, ...), not the f32 consts: CL float rules
pub fn vfx_shockwave(c: &mut Em, x: f32, z: f32, r: f32, pal: f32, puffs: bool) {
    if pal == PAL_DUST {
        stamp(c, Kind::Land, x, 0.0, z, 0.0, 0.0, -1.0, r / 2.5, 0.0);
        for _ in 0..4 {
            let a = c.rr(0.0, 6.2832);
            if !puffs {
                continue;
            }
            let (ca, sa) = (f_cos(a), f_sin(a));
            t_blob(c, x + 0.3 * ca, 0.12, z + 0.3 * sa, 2.0 * ca, 0.4, 2.0 * sa, 0.6, 0.2, -0.2, 0.25, PAL_DUST);
        }
    } else {
        stamp(c, Kind::Ring, x, 0.0, z, 0.0, 0.0, -1.0, r / 2.5, pal);
    }
}

/// port: vfx-ember.lisp VFX-EMBER — an EMBER star at (x y z), hit direction (dx dz).
pub fn vfx_ember(c: &mut Em, x: f32, y: f32, z: f32, dx: f32, dz: f32, scale: f32) {
    stamp(c, Kind::Ember, x, y, z, dx, 0.0, dz, scale, 0.0);
    flash_light(c, x, y, z, 1.0, 0.5, 0.2);
}

/// port: vfx-ember.lisp VFX-CHARGE — charging at the blade (x y z), K 0..1 (DRAW-FIGHTER's hold phase calls it).
#[allow(clippy::approx_constant)] // the Lisp's literals as written (6.2832, 3.1416, ...), not the f32 consts: CL float rules
pub fn vfx_charge(c: &mut Ctx, x: f32, y: f32, z: f32, k: f32, dt: f32) {
    let dr = f_mod(12.0 * c.clock, 64.0);
    let kq = 0.16667 * ffloor(6.0 * f_clamp(k, 0.0, 1.0));
    let (rt, up) = (c.cam.right, c.cam.upv);
    for i in 0..6 {
        let f = i as f32;
        let a = 1.0472 * f + 0.4 * hash01(f, 3.3);
        let ph = 1.0 - 0.1875 * f_mod(dr + f, 4.0);
        let rr = (0.35 + 0.5 * k) * (0.4 + 0.8 * ph);
        let (cs, sn) = (f_cos(a), f_sin(a));
        let (wx, wy, wz) = (cs * rt[0] + sn * up[0], cs * rt[1] + sn * up[1], cs * rt[2] + sn * up[2]);
        let pal = if i % 2 == 0 { PAL_FIRE } else { PAL_EMBER };
        fx_shard(c, x + rr * wx, y + rr * wy, z + rr * wz, -wx, -wy, -wz, 0.22 * (0.6 + k), 0.03, 0.05, f, pal, 0.9, 0.3);
    }
    fx_disc(c, x, y, z, 0.07 + 0.26 * kq, 0.3, 50.0, PAL_FIRE, 0.95, 0.2);
    fx_disc(c, x, y, z, 0.03 + 0.08 * kq, 0.2, 55.0, PAL_HIT, 0.98, 0.25);
    let c2 = &mut c.em();
    let n = n_of(c2, 20.0 + 40.0 * k, dt);
    for _ in 0..n {
        let c = &mut *c2;
        let (dx, dy, dz) = (c.rr(-1.0, 1.0), c.rr(-1.0, 1.0), c.rr(-1.0, 1.0));
        let l = f_max(0.05, super::f_hypot3(dx, dy, dz));
        let r = 0.6 + 0.5 * k;
        let sp = r / (l * 0.3);
        t_blob(c, x + r * (dx / l), y + r * (dy / l), z + r * (dz / l), -(sp * dx), -(sp * dy), -(sp * dz), 0.3, 0.03 + 0.04 * k, 0.0, 0.2, PAL_FIRE);
    }
    c.light(x, y, z, 1.0, 0.5, 0.15, 3.0 + 3.0 * k, 0.5 + k, 5);
}

#[cfg(test)]
mod slash_tests {
    use super::*;

    #[test]
    fn marks_leave_the_victims_back_and_dry() {
        let (o, half) = ([1.0, 1.2, 0.0], 0.5 * 70.0 * 0.017453292);
        for (yaw, pitch) in [(0.0, 0.0), (half, -half), (-half, half)] {
            let (p0, p1, k) = slash_mark(o, 0.6, 0.8, yaw, pitch, 0.3, 0.5, 5.0, 0.4, 0.0).expect("born");
            assert!((f_hypot(f_hypot(p0[0] - o[0], p0[2] - o[2]), p0[1] - o[1]) - 0.3).abs() < 1e-5, "the tail starts at the body");
            assert_eq!(p0, p1, "not unfurled at 0 s");
            assert!((k - 0.98).abs() < 1e-6);
            let (q0, q1, kk) = slash_mark(o, 0.6, 0.8, yaw, pitch, 0.3, 0.5, 5.0, 0.4, 0.2).expect("flying");
            let away = |p: [f32; 3]| 0.6 * (p[0] - o[0]) + 0.8 * (p[2] - o[2]);
            assert!(away(q1) > away(q0) && away(q0) > away(p0), "the head leads, away from the attacker");
            assert!(kk < k, "dries as it flies");
        }
        assert!(slash_mark(o, 0.6, 0.8, 0.0, 0.0, 0.3, 0.5, 5.0, 0.4, 0.4).is_none(), "gone at its life");
        for (y, reach) in [(1.2, 2.0), (0.3, 3.0), (0.02, 1.0), (1.0, 0.5)] {
            let p = slash_pitch_floor(y, reach);
            assert!(y + reach * f_sin(p) >= 0.05 - 1e-4, "the head stays above the ground ({y}, {reach})");
        }
        assert_eq!((slash_tier("cut"), slash_tier("heavy"), slash_tier("fire"), slash_tier("breaker"), slash_tier("counter")), (0, 1, 1, 2, 2));
    }
}
