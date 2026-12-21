//! port: Hisagi's cinematics' looks (hisagi-cine.lisp): the AT and DURING look forms of his nine DEFCINEs (the awakening 卍解, 刈れ,
//! 降鎖 KOSA, 絞首 KOSHU, 首掛 KUBIKAKE, 綴雷電 TSUZURI RAIDEN, 刈 KARI, 鉤刈 KAGI-GARI, 鎖雨 KUSARI-AME) and the looks they call (the
//! whirlpool, the black wind, the coils, the orb gathering, the rain of chains, the neck and chest coils, the lightning, the slashes,
//! the flicked blood, the drag marks, the rope, the crack, the curtain fanned out, the split orb, the sky of chains). The forms that
//! move an actor (HS-CINE-STAGE, FACE-EACH-OTHER, HS-ROUND, the hauls, the heave) are `duel_sim::hisagi::cine`; these run after them
//! (ruling R9), so a START-GHOST the Lisp makes before HS-ROUND reads his place as it stood after the previous frame (`hs_cine`).
#![allow(clippy::approx_constant)] // the Lisp's literals as written (3.1415927, 1.0472, 0.7854, ...), not the f32 consts: CL float rules
use super::{during, Card};
use crate::draw::hisagi::bankai::{glint, rest_polar};
use crate::draw::hisagi::chain::{chain2, coil, kite, vfx_hs_chain, Pen};
use crate::draw::hisagi::shikai::place;
use crate::draw::hisagi::{jp, HsLook, Knobs as HsKnobs, Wpn};
use crate::draw::FrameOut;
use crate::fx::shapes::{drawing_no, f_clamp, fx_crescent, fx_line, fx_shard, fx_star, hash01, PAL_BLACK_SMOKE, PAL_BLOOD, PAL_DUST, PAL_HIT, PAL_INK, PAL_JADE};
use crate::fx::stamps::{stamp, vfx_hit, vfx_shockwave, Kind};
use crate::fx::{f_hypot3, Ctx, Mode};
use crate::rig::{Mat4, NJ};
use crate::scene::{Face, Model, Scene};
use duel_sim::cl::{floor_f32, max_f32, min_f32, round_f32};
use duel_sim::ecs::Entity;
use duel_sim::fighter::{pos_of, yaw_of};
use duel_sim::hisagi::cine::HsCine;
use duel_sim::math::{deg, f_abs, f_cos, f_hypot, f_max, f_min, f_mod, f_sin, f_sqrt, fwd_x, fwd_z, hypot};
use duel_sim::state::Match;

/// What his cinematics' draw-mode looks draw with: the frame's context, his look globals (`HsLook`: the chain's pen, `*hs-orb-v*`,
/// `*hs-oc*`, `*hs-car*`), his knobs, DRAW-WEAPON's inputs and the models' last drawn joints.
struct Hs<'a, 'd> {
    c: Ctx<'a, 'd>,
    s: &'a mut HsLook,
    kn: &'a HsKnobs<'d>,
    w: Wpn<'a>,
    mirror: [f32; 3],
    models: &'a [Model<'d>],
}

impl<'a> Hs<'a, '_> {
    fn pen(&self) -> Pen {
        Pen { black: self.s.chain_black, ink: self.s.chain_ink }
    }
    /// `(model-joints (model e))`.
    fn jm(&self, e: Entity) -> &'a [Mat4; NJ] {
        let models: &'a [Model] = self.models;
        &models.iter().find(|md| md.e == e).expect("an actor's model").joints
    }
    /// MODEL-TINT of E.
    fn tint(&self, e: Entity) -> Option<[f32; 3]> {
        self.models.iter().find(|md| md.e == e).and_then(|md| md.tint_rgb(self.mirror))
    }
    /// VFX-HS-CHAIN with the pen as it stands.
    fn chain(&mut self, a: [f32; 3], b: [f32; 3], sag: f32, k: f32) {
        let pen = self.pen();
        vfx_hs_chain(&mut self.c, pen, a, b, sag, k);
        self.flakes(a, b);
    }
    /// %HS-CHAIN2 with the pen as it stands.
    fn chain2(&mut self, a: [f32; 3], b: [f32; 3]) {
        let pen = self.pen();
        chain2(&mut self.c, pen, a, b);
        self.flakes(a, b);
    }
    /// PAINT FLAKES off a chain from A to B (draw::flakes): its slot this frame's call order from 16 (the same look draws the same chains
    /// in the same order every frame; the sag left out: a sagging chain hardly moves).
    fn flakes(&mut self, a: [f32; 3], b: [f32; 3]) {
        if !self.s.flakes_on {
            return;
        }
        // a point every 0.3 m of it (a helix's short pieces one or two)
        let n = (f_hypot3(b[0] - a[0], b[1] - a[1], b[2] - a[2]) / 0.3)
            .ceil()
            .clamp(1.0, crate::draw::flakes::CS as f32) as usize;
        let mut pts = [[0.0f32; 3]; crate::draw::flakes::CS];
        for (k, p) in pts[..n].iter_mut().enumerate() {
            let u = (0.5 + k as f32) / n as f32;
            *p = [0, 1, 2].map(|i| a[i] + u * (b[i] - a[i]));
        }
        self.s.chains.chain(
            16 + self.s.ccall,
            &pts[..n],
            crate::draw::flakes::CHAIN_COL,
            self.c.clock,
            crate::draw::flakes::SHED,
        );
        self.s.ccall += 1;
    }
    /// %HS-BLACK-KITE (`*hs-chain-ink*` read inside).
    #[allow(clippy::too_many_arguments)]
    fn kite(&mut self, x: f32, y: f32, z: f32, ux: f32, uy: f32, uz: f32, len: f32, w: f32, push: f32) {
        kite(&mut self.c, self.s.chain_ink, x, y, z, ux, uy, uz, len, w, push);
    }
    /// HS-CINE-INK — the chain's colour as HISAGI-DRAW's: solid black, P2's the original ink.
    fn ink(&mut self, m: &Match, a: Entity) {
        (self.s.chain_black, self.s.chain_ink) = (true, a != m.p1);
    }
    /// %HS-KA-ORB! — the orb of the Hisagi on SIDE as last drawn (`*hs-orb-v*`), [3] its underside's height.
    fn ka_orb(&self, side: usize) -> [f32; 4] {
        let (ov, o) = (&self.s.orb_v, 3 * side);
        [ov[o], ov[o + 1], ov[o + 2], ov[o + 1] - 0.75 * self.kn.orb_scale]
    }
}

/// `(%hs-ka-ease x)`: smoothstep of X clamped to 0..1.
fn ease(x: f32) -> f32 {
    let x = f_clamp(x, 0.0, 1.0);
    x * x * (3.0 - 2.0 * x)
}

/// `(%hs-ka-seg x0 y0 z0 x1 y1 z1 w [pal k])`: a segment as one camera-facing kite, half-width W at 40 % along: solid black
/// (%HS-BLACK-KITE), or with PAL an FX-SHARD of that palette at presence K.
#[allow(clippy::too_many_arguments)]
fn seg(h: &mut Hs, a: [f32; 3], b: [f32; 3], w: f32, pal: Option<(f32, f32)>) {
    let (dx, dy, dz) = (b[0] - a[0], b[1] - a[1], b[2] - a[2]);
    let l = f_max(1e-3, f_hypot3(dx, dy, dz));
    let (x, y, z) = (a[0] + 0.4 * dx, a[1] + 0.4 * dy, a[2] + 0.4 * dz);
    match pal {
        Some((p, k)) => fx_shard(&mut h.c, x, y, z, dx / l, dy / l, dz / l, l, w, 0.02, 950.0 + l, p, k, 0.1),
        None => h.kite(x, y, z, dx / l, dy / l, dz / l, l, w, 0.1),
    }
}

/// HS-CINE-SHOWN-P — actor E is drawn this frame: not left off a card that shows the other alone.
fn shown(sc: &Scene, e: Entity) -> bool {
    sc.cine.card_only.is_none_or(|o| o == e)
}

/// ACTOR-POINT — fighter E's body UP m above his feet.
fn actor_point(m: &Match, e: Entity, up: f32) -> [f32; 3] {
    let p = pos_of(m, e);
    [p[0], p[1] + up, p[2]]
}

// ---------------------------------------------------------------- the awakening's looks

/// port: %HS-AW-WHIRL — the whirlpool (f32-70): both Kazeshini flung up over him (POS his feet), tumbling round a rising rim, their
/// chain twisting down into a funnel above his head and back up.
fn aw_whirl(h: &mut Hs, pos: [f32; 3], cf: i64) {
    let u = f_clamp((cf - 32) as f32 / 14.0, 0.0, 1.0);
    let e = u * u * (3.0 - 2.0 * u);
    let (hh, r, th) = (2.2 + 1.3 * e, 0.25 + 1.0 * e, 0.26 * cf as f32);
    let (x, z) = (pos[0], pos[2]);
    let mut a = [0.0f32; 3];
    for k in 0..2 {
        let an = th + 3.1415927 * k as f32;
        a = [x + r * f_cos(an), hh + 0.25 * k as f32, z + r * f_sin(an)];
        let m = place(&h.c, a, &[-an, 0.0, 0.0, 0.0], 1);
        h.w.draw(&mut h.c, "kazeshini", &m);
    }
    for i in 0..29 {
        let s = i as f32 / 28.0;
        let d = f_abs(1.0 - 2.0 * s);
        let an = (th + 3.1415927 * s) + 7.853982 * (1.0 - d);
        let rr = 0.08 + r * d;
        let y = (2.05 + (hh - 2.05) * d) + 0.25 * s;
        let b = [x + rr * f_cos(an), y, z + rr * f_sin(an)];
        if i > 0 {
            h.chain(a, b, 0.0, 0.9);
        }
        a = b;
    }
}

/// port: %HS-AW-WIND — the black wind round him (POS his feet) from cine frame FROM: 22 dark streaks spiralling round the whirlpool
/// (K0 0) or bursting out to 8 m and fading (K0 1: 卍解).
fn aw_wind(c: &mut Ctx, pos: [f32; 3], cf: i64, from: i64, k0: i32) {
    let u = min_f32(1.0, max_f32(0.0, (cf - from) as f32 / 20.0));
    let (x, z) = (pos[0], pos[2]);
    let w = k0 == 0;
    for i in 0..22i64 {
        let a0 = (i as f32 * 0.2856 + 0.13 * ((i * 7) % 5) as f32) + if w { 0.2 * cf as f32 } else { 0.0 };
        let y = 0.25 + 0.42 * ((i * 3) % 7) as f32;
        let r0 = if w { 1.6 + 0.12 * (i % 4) as f32 } else { 0.6 + 7.0 * u };
        let r1 = if w { r0 } else { (r0 + 0.4) + 1.8 * (1.0 - u) };
        let a1 = if w { a0 + 0.7 } else { a0 };
        let al = if w { 0.55 } else { 0.9 * (1.0 - u) };
        let p0 = [x + r0 * f_cos(a0), y, z + r0 * f_sin(a0)];
        let p1 = [x + r1 * f_cos(a1), y + if w { 0.35 } else { 0.1 }, z + r1 * f_sin(a1)];
        fx_line(c, p0, p1, if w { 0.07 } else { 0.14 }, 0.03, 0.03, 0.05, al, Mode::Alpha, 0.015, 0.2 * al);
    }
}

/// port: %HS-COIL-RUN — the first UPTO of N links of a coil of chain round joint J of JM (radius R, YA to YB along its up axis, TURNS
/// turns): solid black (%HS-BLACK-KITE), each along the helix.
#[allow(clippy::too_many_arguments)]
fn coil_run(h: &mut Hs, jm: &[Mat4; NJ], j: usize, r: f32, ya: f32, yb: f32, turns: f32, n: i64, upto: i64) {
    for i in 0..n.min(upto).max(0) {
        let u0 = (0.5 + i as f32) / n as f32;
        let u1 = (1.5 + i as f32) / n as f32;
        let (a0, a1) = (6.2831855 * turns * u0, 6.2831855 * turns * u1);
        let p = jp(jm, j, r * f_sin(a0), ya + u0 * (yb - ya), r * f_cos(a0));
        let q = jp(jm, j, r * f_sin(a1), ya + u1 * (yb - ya), r * f_cos(a1));
        let (dx, dy, dz) = (q[0] - p[0], q[1] - p[1], q[2] - p[2]);
        let l = f_max(1e-4, f_hypot3(dx, dy, dz));
        h.kite(p[0], p[1], p[2], dx / l, dy / l, dz / l, 0.045, if i % 2 == 0 { 0.02 } else { 0.009 }, 0.1);
    }
}

/// port: HS-AW-COIL — the coils winding on (f74-90): up the right forearm, the upper arm, round his neck (113 links).
fn aw_coil(h: &mut Hs, a: Entity, cf: i64) {
    let jm = h.jm(a);
    let ji = h.kn.ji;
    let n = floor_f32(113.0 * min_f32(1.0, (cf - 74) as f32 / 15.0));
    coil_run(h, jm, ji.lower_arm_r, 0.064, -0.235, -0.02, 4.0, 40, n);
    coil_run(h, jm, ji.upper_arm_r, 0.073, -0.27, -0.04, 3.5, 40, n - 40);
    coil_run(h, jm, ji.neck, 0.069, 0.0, 0.125, 3.0, 33, n - 80);
}

/// port: HS-AW-GATHER — the orb forming (f100-116): six black chains spiralling in from 4.6 m to its centre (`*hs-oc*`).
fn aw_gather(h: &mut Hs, cf: i64) {
    let c = h.s.oc;
    let u = min_f32(1.0, (cf - 100) as f32 / 16.0);
    h.s.chain_black = true;
    for i in 0..6 {
        let an = i as f32 * 1.0472 + 0.12 * cf as f32;
        let rr = 0.6 + 4.0 * (1.0 - u);
        let p = [c[0] + rr * f_cos(an), (c[1] - 0.45 * rr) - -0.6, c[2] + rr * f_sin(an)];
        h.chain2(p, c);
    }
    h.s.chain_black = false;
}

/// port: HS-KOSHU-RAIN — 絞首's rain of chains (f80-150): eight black chains dropped from the sunk orb's underside (`*hs-oc*`) onto the
/// victim (V), one every 2 f; from f96 three turns of chain bind him standing (%HS-COIL).
fn koshu_rain(h: &mut Hs, q: [f32; 3], cf: i64) {
    let c = h.s.oc;
    let top = [c[0], c[1] - 0.75 * h.kn.orb_scale, c[2]];
    h.s.chain_black = true;
    for i in 0..8 {
        let k = min_f32(1.0, ((cf - 80) - 2 * i) as f32 / 7.0);
        let an = i as f32 * 0.7854;
        if k > 0.0 {
            let b = [
                top[0] + k * ((q[0] + 0.4 * f_cos(an)) - top[0]),
                top[1] + k * ((0.5 + 0.13 * i as f32) - top[1]),
                top[2] + k * ((q[2] + 0.4 * f_sin(an)) - top[2]),
            ];
            h.chain2(top, b);
        }
    }
    if cf >= 96 {
        let pen = h.pen();
        coil(&mut h.c, pen, q);
    }
    h.s.chain_black = false;
}

// ---------------------------------------------------------------- the core Kikons' chain looks

/// port: HS-CINE-FIST — his chain between the rods with the left sickle thrown: the right rod's butt to the left fist, slack; returns
/// the left fist (`*hs-k3*`).
fn cine_fist(h: &mut Hs, a: Entity) -> [f32; 3] {
    let (jm, ji) = (h.jm(a), h.kn.ji);
    let w = jp(jm, ji.weapon_r, 0.0, 0.0, 0.22);
    let q = jp(jm, ji.weapon_l, 0.0, 0.0, 0.0);
    h.chain(w, q, -0.4, 0.9);
    q
}

/// port: HS-CINE-BLADE — his left sickle drawn at P, turned to YAW, SPIN as %HS-PLACE!'s, in his tint.
fn cine_blade(h: &mut Hs, a: Entity, p: [f32; 3], yaw: f32, spin: i32) {
    let m = place(&h.c, p, &[yaw, 0.0, 0.0, 0.0], spin);
    let w = Wpn { tint: h.tint(a), ..h.w };
    w.draw(&mut h.c, "kazeshini", &m);
}

/// port: HS-CINE-BOLT — 綴雷電's lightning (jade shards, a white core) from K0 to K1 of the segment P -> Q, jagged, on the fx clock.
fn cine_bolt(c: &mut Ctx, p: [f32; 3], q: [f32; 3], k0: f32, k1: f32, seed: i64) {
    let (dx, dy, dz) = (q[0] - p[0], q[1] - p[1], q[2] - p[2]);
    let l = max_f32(0.01, f_sqrt(dx * dx + dy * dy + dz * dz));
    let (ux, uy, uz) = (dx / l, dy / l, dz / l);
    let hl = max_f32(0.01, f_sqrt(ux * ux + uz * uz));
    let (sx, sz) = (uz / hl, -ux / hl);
    let n = 1.max((((k1 - k0) * l) / 0.3).ceil() as i64);
    let dr = drawing_no(c.clock, 24.0);
    if k1 > k0 {
        for i in 0..n {
            let fi = i as f32;
            let s = l * (k0 + (k1 - k0) * ((fi + 0.5) / n as f32));
            let j = 0.09 * f_sin((dr + seed as f32) + 2.3 * fi);
            let jy = 0.07 * f_cos(1.7 * dr + 3.1 * fi);
            let (x, y, z) = ((p[0] + s * ux) + j * sx, (p[1] + s * uy) + jy, (p[2] + s * uz) + j * sz);
            let k = ((i + 800) as f32 + dr) + seed as f32;
            fx_shard(c, x, y, z, ux, uy, uz, 0.42, 0.05, 0.12, k, PAL_JADE, 0.95, 0.12);
            fx_shard(c, x, y, z, ux, uy, uz, 0.38, 0.016, 0.08, k + 40.0, PAL_HIT, 0.95, 0.16);
        }
    }
}

/// port: HS-CINE-COIL — K (0-1) of a coil of chain wound round joint J of JM from its front (radius R, YA to YB, TURNS turns, 10
/// chords a turn), BOLT (0-1) of it lit; returns its start (`*hs-k1*`) and its end so far (`*hs-k2*`).
#[allow(clippy::too_many_arguments)]
fn cine_coil(h: &mut Hs, jm: &[Mat4; NJ], j: usize, r: f32, ya: f32, yb: f32, turns: f32, k: f32, bolt: f32) -> ([f32; 3], [f32; 3]) {
    let n = 1.max(round_f32(10.0 * turns));
    let mm = k * n as f32;
    let pt = |u: f32| {
        let an = 3.1415927 + 6.2831855 * turns * u;
        jp(jm, j, r * f_sin(an), ya + u * (yb - ya), r * f_cos(an))
    };
    let k1 = pt(0.0);
    let mut q = pt(0.0);
    for i in 0..mm.ceil() as i64 {
        let p = q;
        let i1 = (i + 1) as f32;
        q = pt(if mm < i1 { mm } else { i1 } / n as f32);
        h.chain(p, q, 0.0, 0.9);
        if bolt > i as f32 / n as f32 {
            cine_bolt(&mut h.c, p, q, 0.0, 1.0, i);
        }
    }
    (k1, q)
}

/// port: HS-CINE-SPARKS — N jade sparks crackling out of P on the fx clock, presence K, and their light.
fn cine_sparks(c: &mut Ctx, p: [f32; 3], n: i64, k: f32) {
    let dr = drawing_no(c.clock, 24.0);
    for i in 0..n {
        let fi = i as f32;
        let a0 = 2.39996 * fi + 1.3 * dr;
        let e = 0.9 * f_sin(1.7 * fi + dr);
        let (ux, uy, uz) = (f_cos(e) * f_cos(a0), f_sin(e), f_cos(e) * f_sin(a0));
        let s = 0.08 + 0.05 * (i + floor_f32(dr)).rem_euclid(3) as f32;
        fx_shard(c, p[0] + s * ux, p[1] + s * uy, p[2] + s * uz, ux, uy, uz, 0.16, 0.02, 0.1, (i + 870) as f32 + dr, PAL_JADE, k, 0.16);
    }
    c.light(p[0], p[1], p[2], 0.62, 1.0, 0.86, 4.0, 2.5 * k, 8);
}

/// port: HS-KUBI-LOOK — 首掛's chain: two turns round the victim's neck (wound f20-36, drawn tight f36-46), to his left fist (slack to
/// the snap at f8, then taut), the left sickle hanging off the coil (tumbling while it winds). The pen stays black after.
fn kubi_look(h: &mut Hs, m: &Match, a: Entity, v: Entity, cf: i64, sa: bool, sv: bool) {
    h.ink(m, a);
    let k = if cf < 20 { 0.3 } else if cf < 36 { 0.3 + 0.7 * ((cf - 20) as f32 / 16.0) } else { 1.0 };
    let r = if cf < 36 { 0.17 } else if cf < 46 { 0.17 - 0.085 * ((cf - 36) as f32 / 10.0) } else { 0.085 };
    let mut k1 = [0.0f32; 3];
    if sv {
        let jm = h.jm(v);
        let k2;
        (k1, k2) = cine_coil(h, jm, h.kn.ji.neck, r, 0.0, 0.09, 2.0, k, 0.0);
        cine_blade(h, a, k2, yaw_of(m, v), if cf < 36 { 1 } else { 4 });
    }
    if sa {
        let k3 = cine_fist(h, a);
        if sv {
            if cf < 8 {
                h.chain(k3, k1, -0.5, 0.9);
            } else {
                h.chain2(k3, k1);
            }
        }
    }
}

/// port: HS-RAIDEN-LOOK — 綴雷電's chain: three turns round the victim's chest and arms (wound f2-22), up to his raised left fist,
/// taut; the lightning down the chain (f48-70) and round the coil (f70-84), crackling to f120; sparks at his fingers (f25-70); from
/// f120 slack, run down to the sickle on the ground. The pen stays black after.
fn raiden_look(h: &mut Hs, m: &Match, a: Entity, v: Entity, cf: i64, sa: bool, sv: bool) {
    h.ink(m, a);
    let k = min_f32(1.0, max_f32(0.0, (cf - 2) as f32 / 20.0));
    let run = min_f32(1.0, max_f32(0.0, (cf - 48) as f32 / 22.0));
    let lit = if cf < 70 {
        0.0
    } else if cf < 84 {
        (cf - 70) as f32 / 14.0
    } else if cf < 120 {
        1.0
    } else {
        0.0
    };
    let mut k1 = [0.0f32; 3];
    if cf < 120 {
        if sv {
            let jm = h.jm(v);
            let k2;
            (k1, k2) = cine_coil(h, jm, h.kn.ji.chest, 0.45, -0.48, 0.12, 3.0, k, lit);
            cine_blade(h, a, k2, yaw_of(m, v), if k < 1.0 { 1 } else { 4 });
            if cf >= 70 {
                let [x, y, z] = actor_point(m, v, 1.1);
                h.c.light(x, y, z, 0.62, 1.0, 0.86, 6.0, if cf < 90 { 3.0 } else { 0.5 * (cf % 3) as f32 }, 8);
            }
        }
    } else {
        let q = pos_of(m, v);
        k1 = [q[0], 0.05, q[2]];
        cine_blade(h, a, k1, yaw_of(m, v), 4);
    }
    if sa {
        let k3 = cine_fist(h, a);
        if sv {
            if cf < 120 {
                h.chain2(k3, k1);
            } else {
                h.chain(k3, k1, -1.0, 0.9);
            }
            if 48 < cf && cf < 120 {
                cine_bolt(&mut h.c, k3, k1, max_f32(0.0, run - 0.35), run, 0);
            }
        }
        if 25 < cf && cf < 70 {
            cine_sparks(&mut h.c, k3, 7, if cf < 48 { 0.8 } else { 0.95 });
        }
    }
}

// ---------------------------------------------------------------- 刈 KARI and 鉤刈 KAGI-GARI's slashes and blood

/// port: %HS-KARI-CUTS — 刈's slashes on the victim (VJM) at cine frame CF: one opening at each cut's S (f29 + 8 i) across his chest,
/// front and back, turned by the golden angle; all flared f88-92, faded f92-100.
fn kari_cuts(c: &mut Ctx, vjm: &[Mat4; NJ], j: usize, cf: i64) {
    if cf >= 100 {
        return;
    }
    let fl = if (88..92).contains(&cf) { 1.0 } else { 0.0 };
    let k = if cf < 92 { 0.95 } else { 0.95 * (1.0 - (cf - 92) as f32 / 8.0) };
    for i in 0..5 {
        let age = cf - (29 + 8 * i);
        if age < 0 {
            continue;
        }
        let (fi, fa) = (i as f32, age as f32);
        let th = 0.35 + 2.39996 * fi;
        let (ca, sa) = (0.38 * f_cos(th), 0.38 * f_sin(th));
        let cx = 0.36 * (hash01(fi, 2.7) - 0.5);
        let cy = -0.24 + 0.4 * (hash01(fi, 4.3) - 0.5);
        let g = f_min(1.0, (fa + 1.0) / 3.0);
        let w = f_min(1.0, (fa + 1.0) / 4.0);
        let cc = f_clamp((fa - 1.0) / 5.0, 0.0, 1.0);
        let sd = 600.0 + 7.0 * fi;
        let mut q = [0.0f32; 3];
        for s in 0..2 {
            let zs = if s == 0 { -1.0 } else { 1.0 };
            let p = jp(vjm, j, cx - ca, cy - sa, zs * 0.24);
            q = jp(vjm, j, (cx - ca) + 2.0 * g * ca, (cy - sa) + 2.0 * g * sa, zs * 0.24);
            let b = jp(vjm, j, cx - ca * (1.0 - g), cy - sa * (1.0 - g), zs * 0.3);
            fx_crescent(c, p, q, b, (0.09 + 0.04 * fl) * w, false, 0.03, sd, PAL_INK, k, 0.3);
            if cc > 0.0 {
                fx_crescent(c, p, q, b, 0.034 * cc + 0.06 * fl, false, 0.02, sd + 1.0, PAL_HIT, k, 0.34);
            }
        }
        if age < 3 {
            fx_star(c, q[0], q[1], q[2], 0.05, 0.22, 6, sd, 0.0, 0.0, 0.08, sd + 2.0, PAL_HIT, 0.95, 0.4);
        }
    }
}

/// port: %HS-KARI-FLICK — 刈's blood flicked off (f108-150; PA his feet, PV the point behind his back): seven drops from each sickle
/// flung forward and out, falling under gravity, each a streak on the ground where it lands.
fn kari_flick(c: &mut Ctx, pa: [f32; 3], pv: [f32; 3], cf: i64) {
    if cf < 108 {
        return;
    }
    let (dx, dz) = (pa[0] - pv[0], pa[2] - pv[2]);
    let l = f_max(0.01, f_hypot(dx, dz));
    let (fx, fz) = (dx / l, dz / l);
    let (rx, rz) = (-fz, fx);
    let tt = (cf - 108) as f32 / 60.0;
    for s in 0..2 {
        let sg = if s == 0 { 1.0 } else { -1.0 };
        for i in 0..7 {
            let fi = i as f32 + 10.0 * s as f32;
            let (h0, h1, h2) = (hash01(fi, 7.1), hash01(fi, 3.3), hash01(fi, 5.9));
            let vo = sg * (0.2 + 0.9 * h0);
            let vf = 2.0 + 1.8 * h1;
            let vu = 0.3 + 1.4 * h2;
            let ox = (pa[0] + sg * 0.8 * rx) + 0.3 * fx;
            let oz = (pa[2] + sg * 0.8 * rz) + 0.3 * fz;
            let tl = (vu + f_sqrt(vu * vu + 11.76)) / 9.8;
            let te = f_min(tt, tl);
            let x = ox + te * (vo * rx + vf * fx);
            let z = oz + te * (vo * rz + vf * fz);
            let y = (0.6 + vu * te) + -4.9 * te * te;
            let sd = 640.0 + fi;
            let (ux, uz) = (vo * rx + vf * fx, vo * rz + vf * fz);
            let hl = f_max(0.01, f_hypot(ux, uz));
            if tt < tl {
                let uy = vu - 9.8 * tt;
                let ul = f_max(0.01, f_hypot3(ux, uy, uz));
                fx_shard(c, x, y, z, ux / ul, uy / ul, uz / ul, 0.12 + 0.08 * h1, 0.03, 0.05, sd, PAL_BLOOD, 0.95, 0.15);
            } else {
                fx_shard(c, x, 0.02, z, ux / hl, 0.0, uz / hl, 0.16 + 0.14 * h0, 0.032, 0.08, sd, PAL_BLOOD, 0.9, 0.05);
            }
        }
    }
}

/// port: %HS-KG-MARKS — 鉤刈's drag marks (f32-110, fading from f100): two ink streaks from the victim's feet back to where the hook
/// caught him (4.5 m out).
fn kg_marks(c: &mut Ctx, pa: [f32; 3], pv: [f32; 3], cf: i64) {
    if !(32..110).contains(&cf) {
        return;
    }
    let (dx, dz) = (pv[0] - pa[0], pv[2] - pa[2]);
    let d = f_max(0.01, f_hypot(dx, dz));
    let (ux, uz) = (dx / d, dz / d);
    let l = 4.5 - d;
    let cc = d + 0.4 * l;
    let k = if cf < 100 { 0.85 } else { 0.085 * (110 - cf) as f32 };
    if l > 0.05 {
        for s in 0..2 {
            let o = if s == 0 { 0.15 } else { -0.15 };
            fx_shard(c, (pa[0] + cc * ux) + o * -uz, 0.02, (pa[2] + cc * uz) + o * ux, ux, 0.0, uz, l, 0.035, 0.04, 660.0 + s as f32, PAL_INK, k, 0.05);
        }
    }
}

/// port: %HS-KG-SLASHES — 鉤刈's slashes on the victim's chest (VJM): the two cuts (f56, f64) and the X torn by the ripped chains
/// (f96), each drawn over 3 f with its rim, core and spark; the X flared f96-104; all faded f112-126.
fn kg_slashes(c: &mut Ctx, vjm: &[Mat4; NJ], j: usize, cf: i64) {
    if cf >= 126 {
        return;
    }
    let fl = if (96..104).contains(&cf) { 1.0 } else { 0.0 };
    let k = if cf < 112 { 0.95 } else { 0.95 * (1.0 - (cf - 112) as f32 / 14.0) };
    for i in 0..4 {
        let age = cf - match i {
            0 => 56,
            1 => 64,
            _ => 96,
        };
        if age < 0 {
            continue;
        }
        let x = i >= 2;
        let th: f32 = match i {
            0 => -0.6,
            1 => 0.5,
            2 => 0.85,
            _ => -0.85,
        };
        let hl = if x { 0.5 } else { 0.26 };
        let (ca, sa) = (hl * f_cos(th), hl * f_sin(th));
        let cy: f32 = match i {
            0 => -0.1,
            1 => -0.32,
            _ => -0.22,
        };
        let fa = age as f32;
        let g = f_min(1.0, (fa + 1.0) / 3.0);
        let w = f_min(1.0, (fa + 1.0) / 4.0);
        let cc = f_clamp((fa - 1.0) / 5.0, 0.0, 1.0);
        let sd = 680.0 + 7.0 * i as f32;
        let wd = if x { 0.13 + 0.06 * fl } else { 0.08 };
        let p = jp(vjm, j, -ca, cy - sa, -0.26);
        let q = jp(vjm, j, -ca + 2.0 * g * ca, (cy - sa) + 2.0 * g * sa, -0.26);
        let b = jp(vjm, j, -(ca * (1.0 - g)), cy - sa * (1.0 - g), -0.32);
        fx_crescent(c, p, q, b, wd * w, false, 0.03, sd, PAL_INK, k, 0.3);
        if cc > 0.0 {
            fx_crescent(c, p, q, b, wd * 0.4 * cc, false, 0.02, sd + 1.0, PAL_HIT, k, 0.34);
        }
        if age < 3 {
            fx_star(c, q[0], q[1], q[2], 0.05, if x { 0.34 } else { 0.22 }, 6, sd, 0.0, 0.0, 0.08, sd + 2.0, PAL_HIT, 0.95, 0.4);
        }
    }
}

/// port: %HS-KG-FLICK — 鉤刈's blood flicked off both crescents (from f134): %HS-KARI-FLICK's drops, toward the victim (PV mirrored
/// through PA).
fn kg_flick(c: &mut Ctx, pa: [f32; 3], pv: [f32; 3], cf: i64) {
    if cf >= 134 {
        let p = [2.0 * pa[0] - pv[0], 2.0 * pa[1] - pv[1], 2.0 * pa[2] - pv[2]];
        kari_flick(c, pa, p, cf - 26);
    }
}

// ---------------------------------------------------------------- 鎖雨 KUSARI-AME

/// port: %HS-KA-CURTAIN — 鎖雨's curtain (f0-136): the eight hanging chains from under the orb, their free ends lifted and flung out
/// from their rest over f0-18, fluttering, lowered back f120-136. POS his feet, YAW his facing.
fn ka_curtain(h: &mut Hs, pos: [f32; 3], yaw: f32, side: usize, cf: i64) {
    if cf >= 136 {
        return;
    }
    let c = h.ka_orb(side);
    let f = cf as f32;
    let u = if cf < 120 { ease(f / 18.0) } else { 1.0 - ease((f - 120.0) / 16.0) };
    let cv = &mut h.s.car;
    cv[6] = cv[side] + cv[2 + side];
    for j in 0..8 {
        let rp = rest_polar(&h.c, h.s, h.kn, j);
        let fj = j as f32;
        let a0 = yaw + 0.017453292 * rp[2];
        let a = a0 + 0.017453292 * u * 9.0 * f_sin(0.21 * f + fj);
        let (r0, r) = (rp[0], rp[0] + 1.3 * u);
        let gx = pos[0] + r0 * -f_sin(a0);
        let gz = pos[2] + r0 * -f_cos(a0);
        let tp = [c[0] + 0.6 * (gx - c[0]), c[3], c[2] + 0.6 * (gz - c[2])];
        let e = [(pos[0] + r * -f_sin(a)) + rp[3], rp[1] + u * (1.7 + 0.3 * f_sin(0.33 * f + 1.3 * fj)), pos[2] + r * -f_cos(a)];
        h.chain2(tp, e);
    }
}

/// port: %HS-KA-WIND — 鎖雨's wind round him (POS his feet, f0-30): 18 dark streaks blown out and up in a spiral.
fn ka_wind(h: &mut Hs, pos: [f32; 3], cf: i64) {
    let f = cf as f32;
    for i in 0..18 {
        let fi = i as f32;
        let ph = f_mod(0.045 * f + hash01(fi, 6.1), 1.0);
        let an = 2.39996 * fi + 1.6 * ph;
        let r = 0.9 + 2.2 * ph;
        let y = (0.2 + 2.2 * hash01(fi, 2.9)) + 0.6 * ph;
        let al = 0.55 * f_sin(3.1415927 * ph) * f_clamp((30.0 - f) / 8.0, 0.0, 1.0);
        if al > 0.05 {
            let a = [pos[0] + r * f_cos(an), y, pos[2] + r * f_sin(an)];
            let b = [pos[0] + (r + 0.7) * f_cos(an + 0.35), y + 0.12, pos[2] + (r + 0.7) * f_sin(an + 0.35)];
            seg(h, a, b, 0.03, Some((PAL_INK, al)));
        }
    }
}

/// port: %HS-KA-SPLIT — the orb split open (f30-134): a white crack zigzagged across its face toward the eye, widened into an
/// ink-rimmed split of light, dimming to 55 %; closed again f120-134. YAW his facing.
fn ka_split(h: &mut Hs, yaw: f32, side: usize, cf: i64) {
    if !(30..134).contains(&cf) {
        return;
    }
    let c = h.ka_orb(side);
    let eye = h.c.cam.eye;
    let f = cf as f32;
    let (nx, ny, nz) = (eye[0] - c[0], eye[1] - c[1], eye[2] - c[2]);
    let nl = f_max(0.01, f_hypot3(nx, ny, nz));
    let rr = 0.9 * h.kn.orb_scale;
    let (ox, oy, oz) = (c[0] + rr * (nx / nl), c[1] + rr * (ny / nl), c[2] + rr * (nz / nl));
    let (rx, rz) = (f_cos(yaw), -f_sin(yaw));
    let l = 1.25 * ease((f - 30.0) / 5.0) * (1.0 - ease((f - 120.0) / 14.0));
    let wb = 0.03 + 0.12 * ease((f - 33.0) / 6.0);
    let aw = 0.95 * f_max(0.55, f_clamp(1.0 - (f - 36.0) / 24.0, 0.0, 1.0));
    let mut pp = [0.0f32; 3];
    for k in 0..7 {
        let s = k as f32 / 3.0 - 1.0;
        let dy = if k % 2 == 0 { -0.08 } else { 0.12 };
        let p = [ox + s * l * rx, (oy + dy) + -0.1 * s, oz + s * l * rz];
        if k > 0 {
            seg(h, pp, p, 1.5 * wb, None);
            seg(h, pp, p, wb, Some((PAL_HIT, aw)));
        }
        pp = p;
    }
}

/// port: %HS-KA-STRAND! — thin chain I of 鎖雨's sky at cine frame CF: its top under the orb C, its knee round the victim (VP his
/// feet), its free end hanging below the knee, swaying: (p q e).
fn ka_strand(i: i64, vp: [f32; 3], c: &[f32; 4], cf: i64) -> ([f32; 3], [f32; 3], [f32; 3]) {
    let (fi, f) = (i as f32, cf as f32);
    let th = 2.39996 * fi;
    let be = th + 0.5;
    let rr = 1.6 + 4.2 * hash01(fi, 1.3);
    let hh = 5.6 + 2.8 * hash01(fi, 2.1);
    let dd = 2.4 + 3.4 * hash01(fi, 3.7);
    let p = [c[0] + 0.55 * f_cos(th), c[3] + 0.15, c[2] + 0.55 * f_sin(th)];
    let q = [vp[0] + rr * f_cos(be), hh, vp[2] + rr * f_sin(be)];
    let e = [q[0] + 0.18 * f_sin(0.09 * f + fi), f_max(0.5, hh - dd), q[2] + 0.18 * f_cos(0.07 * f + 1.3 * fi)];
    (p, q, e)
}

/// port: %HS-KA-ON! — where lash K lands on the victim (VP his feet): 0.22 m out toward its knee Q, 0.45-1.55 m up.
fn ka_on(k: i64, vp: [f32; 3], q: [f32; 3]) -> [f32; 3] {
    let (dx, dz) = (q[0] - vp[0], q[2] - vp[2]);
    let l = f_max(0.01, f_hypot(dx, dz));
    [vp[0] + 0.22 * (dx / l), (vp[1] + 0.45) + 1.1 * hash01(k as f32, 5.3), vp[2] + 0.22 * (dz / l)]
}

/// port: %HS-KA-SKY — 鎖雨's sky (f34-136): 144 thin chains unrolled out of the split orb to their knees round the victim and hanging
/// there; 30 of them lash him one by one (HITS), drawn as the black chain while they lash; all pulled back up f120-134.
fn ka_sky(h: &mut Hs, vp: [f32; 3], side: usize, cf: i64, hits: &[i64; 30]) {
    if !(34..136).contains(&cf) {
        return;
    }
    let c = h.ka_orb(side);
    let back = ease((cf - 120) as f32 / 14.0);
    for i in 0..144 {
        let pr = f_clamp((cf as f32 - (34.0 + 14.0 * hash01(i as f32, 4.9))) / 7.0, 0.0, 1.0);
        let k = (i * 103) % 144;
        let age = if k < 30 { cf - hits[k as usize] } else { -100 };
        if pr <= 0.0 {
            continue;
        }
        let (p, mut q, mut e) = ka_strand(i, vp, &c, cf);
        let mut live = false;
        if age > -5 && age < 13 {
            let t = ka_on(k, vp, q);
            live = true;
            let u = if age <= 0 {
                let x = (age + 4) as f32 / 4.0;
                x * x
            } else if age <= 2 {
                1.0
            } else {
                1.0 - ease((age - 2) as f32 / 10.0)
            };
            for j in 0..3 {
                e[j] += u * (t[j] - e[j]);
            }
        }
        if back > 0.0 {
            for j in 0..3 {
                e[j] += back * (p[j] - e[j]);
                q[j] += back * (p[j] - q[j]);
            }
        }
        if pr < 0.5 {
            let s = 2.0 * pr;
            seg(h, p, [p[0] + s * (q[0] - p[0]), p[1] + s * (q[1] - p[1]), p[2] + s * (q[2] - p[2])], 0.016, None);
        } else {
            let s = 2.0 * pr - 1.0;
            seg(h, p, q, 0.016, None);
            for j in 0..3 {
                e[j] = q[j] + s * (e[j] - q[j]);
            }
            if live {
                h.chain2(q, e);
            } else {
                seg(h, q, e, 0.014, None);
            }
        }
    }
}

/// port: %HS-KA-MARKS — 鎖雨's lashes on the victim (VP his feet): at each hit an ink line across where it landed, tilted by turns,
/// fading over 16 f, with a white spark for 3 f.
fn ka_marks(h: &mut Hs, vp: [f32; 3], cf: i64, hits: &[i64; 30], c: &[f32; 4]) {
    for k in 0..30i64 {
        let age = cf - hits[k as usize];
        if !(0..16).contains(&age) {
            continue;
        }
        let (_, q, _) = ka_strand((7 * k) % 144, vp, c, cf);
        let t = ka_on(k, vp, q);
        let (dx, dz) = (q[0] - vp[0], q[2] - vp[2]);
        let l = f_max(0.01, f_hypot(dx, dz));
        let (px, pz) = (0.4 * (-dz / l), 0.4 * (dx / l));
        let sy = if k % 2 == 0 { 0.2 } else { -0.2 };
        let al = 0.95 * (1.0 - age as f32 / 16.0);
        let fk = k as f32;
        seg(h, [t[0] - px, t[1] - sy, t[2] - pz], [t[0] + px, t[1] + sy, t[2] + pz], 0.05, Some((PAL_INK, al)));
        if age < 3 {
            fx_star(&mut h.c, t[0], t[1], t[2], 0.04, 0.28, 6, 0.7 * fk, 0.0, 0.0, 0.08, 900.0 + fk, PAL_HIT, 0.95, 0.4);
        }
    }
}

/// port: %HS-KA-LAST — 鎖雨's last chain (f100-134; AP his feet, VP the victim's): from 8 m over the victim its tip falls onto his
/// chest (f110), held, then pulled back up (f120-134).
fn ka_last(h: &mut Hs, ap: [f32; 3], vp: [f32; 3], cf: i64) {
    if !(100..134).contains(&cf) {
        return;
    }
    let f = cf as f32;
    let (dx, dz) = (ap[0] - vp[0], ap[2] - vp[2]);
    let l = f_max(0.01, f_hypot(dx, dz));
    let (ux, uz) = (dx / l, dz / l);
    let (hx, hz) = (vp[0] + 0.2 * ux, vp[2] + 0.2 * uz);
    let tp = [vp[0] + ux, 8.0, vp[2] + uz];
    let e = if cf < 110 {
        let x = (f - 100.0) / 10.0;
        let k = x * x;
        [tp[0] + k * (hx - tp[0]), 4.6 - k * 3.35, tp[2] + k * (hz - tp[2])]
    } else if cf < 120 {
        [hx, 1.25, hz]
    } else {
        let k = ease((f - 120.0) / 14.0);
        [hx + k * (tp[0] - hx), 1.25 + k * 6.5, hz + k * (tp[2] - hz)]
    };
    h.chain2(tp, e);
    if cf < 111 {
        glint(&mut h.c, &e, 3);
        seg(h, e, [e[0], e[1] + 1.4, e[2]], 0.05, Some((PAL_HIT, 0.5)));
    }
}

/// `*hs-ka-hits*` (tuning.json): 鎖雨's 30 lashes' hit frames.
fn ka_hits(d: &duel_data::Data) -> [i64; 30] {
    let v = d.tuning["*HS-KA-HITS*"].as_array().expect("tuning *HS-KA-HITS*");
    std::array::from_fn(|k| v[k].as_i64().expect("an integer"))
}

// ---------------------------------------------------------------- 降鎖 KOSA

/// port: %HS-KS-HELIX — N chains twisted round each other from TOP down to BOT, its twist and radii RV ([0] turns, [1] the radius at
/// BOT, [2] at TOP, growing as u^3).
fn ks_helix(h: &mut Hs, top: [f32; 3], bot: [f32; 3], n: i64, rv: [f32; 3]) {
    let (tw, r0, r1) = (rv[0], rv[1], rv[2]);
    let (dx, dy, dz) = (top[0] - bot[0], top[1] - bot[1], top[2] - bot[2]);
    let l = f_max(0.1, f_hypot3(dx, dy, dz));
    let (ux, uy, uz) = (dx / l, dy / l, dz / l);
    let hl = f_hypot(ux, uz);
    let (ax, az) = if hl > 0.01 { (uz / hl, -ux / hl) } else { (1.0, 0.0) };
    let (bx, by, bz) = (uy * az, uz * ax - ux * az, -(uy * ax));
    let mut p = [0.0f32; 3];
    for c in 0..n {
        for i in 0..15 {
            let u = i as f32 / 14.0;
            let ph = 6.2831855 * tw * u + (6.2831855 * c as f32) / n as f32;
            let r = r0 + (r1 - r0) * u * u * u;
            let (cp, sp) = (r * f_cos(ph), r * f_sin(ph));
            let q = [((bot[0] + u * dx) + cp * ax) + sp * bx, (bot[1] + u * dy) + sp * by, ((bot[2] + u * dz) + cp * az) + sp * bz];
            if i > 0 {
                h.chain(p, q, 0.0, 0.9);
            }
            p = q;
        }
    }
}

/// port: %HS-KS-END! — 降鎖's rope end at cine frame CF (AP his feet, VP the victim's): swung in the lane's vertical plane round a
/// point 1.6 m over his feet, slammed down ahead, raised again and brought down on him.
fn ks_end(ap: [f32; 3], vp: [f32; 3], cf: i64) -> [f32; 3] {
    let (dx, dz) = (vp[0] - ap[0], vp[2] - ap[2]);
    let d = f_max(0.5, f_hypot(dx, dz));
    let (ux, uz) = (dx / d, dz / d);
    let f = cf as f32;
    let r2 = f_hypot(d - 0.25, 0.7);
    let ph: f32;
    let (mut r, mut tg) = (3.4f32, 0.0f32);
    if cf < 60 {
        (ph, r) = (-40.0, 1.4);
    } else if cf < 68 {
        let k = ease((f - 60.0) / 8.0);
        (ph, r) = (-40.0 + 200.0 * k, 1.4 + 2.0 * k);
    } else if cf < 72 {
        let x = (f - 68.0) / 4.0;
        ph = 160.0 - 187.0 * x * x;
    } else if cf < 92 {
        ph = -27.0;
    } else if cf < 102 {
        let k = ease((f - 92.0) / 10.0);
        (ph, r) = (-27.0 + 142.0 * k, 3.4 + (r2 - 3.4) * k);
    } else {
        (ph, r, tg) = (115.0, r2, f_min(1.0, (f - 101.0) / 3.0));
    }
    let a = 0.017453292 * ph;
    let hh = r * f_cos(a);
    let mut e = [ap[0] + hh * ux, f_max(0.05, 1.6 + r * f_sin(a)), ap[2] + hh * uz];
    if tg > 0.0 {
        let k = tg * tg;
        let (tx, tz) = (vp[0] - 0.25 * ux, vp[2] - 0.25 * uz);
        e = [e[0] + k * (tx - e[0]), e[1] + k * (0.9 - e[1]), e[2] + k * (tz - e[2])];
    }
    e
}

/// port: %HS-KS-COIL — 降鎖's chain wound up his right arm (JM): 80 links on over f2-22, off again f120-133.
fn ks_coil(h: &mut Hs, jm: &[Mat4; NJ], cf: i64) {
    let n = if cf < 120 { 80.min(0.max(4 * (cf - 2))) } else { 0.max(80 - 6 * (cf - 120)) };
    if n > 0 {
        let ji = h.kn.ji;
        coil_run(h, jm, ji.lower_arm_r, 0.07, -0.235, -0.02, 4.0, 40, n);
        coil_run(h, jm, ji.upper_arm_r, 0.08, -0.27, -0.04, 3.5, 40, n - 40);
    }
}

/// port: %HS-KS-ROPE — 降鎖's giant rope (f30-136): eight chains twisted from the orb's underside down to his right fist (JM), swelling
/// f30-54 (the orb pouring six chains into it), and from the fist out to its end through a knee lagging 2 f; hauled up into the orb
/// f120-134 and unwound.
fn ks_rope(h: &mut Hs, jm: &[Mat4; NJ], ap: [f32; 3], vp: [f32; 3], side: usize, cf: i64) {
    if !(30..136).contains(&cf) {
        return;
    }
    let c = h.ka_orb(side);
    let f = cf as f32;
    let g = ease((f - 30.0) / 24.0);
    let up = ease((f - 120.0) / 14.0);
    let top = [c[0], c[3], c[2]];
    let mut fs = jp(jm, h.kn.ji.weapon_r, 0.0, 0.0, 0.0);
    let mut kn = ks_end(ap, vp, cf - 2);
    let mut e = ks_end(ap, vp, cf);
    for j in 0..3 {
        kn[j] = fs[j] + 0.5 * (kn[j] - fs[j]);
    }
    if up > 0.0 {
        for j in 0..3 {
            fs[j] += up * (top[j] - fs[j]);
            kn[j] += up * (top[j] - kn[j]);
            e[j] += up * (top[j] - e[j]);
        }
    }
    let mut rv = [2.5 * (1.0 - up), (0.05 + 0.21 * g) + 0.3 * up, (0.45 + 0.55 * g) + 0.6 * up];
    ks_helix(h, top, fs, 8, rv);
    rv = [1.0 * (1.0 - up), (0.05 + 0.15 * g) + 0.3 * up, (0.05 + 0.21 * g) + 0.3 * up];
    ks_helix(h, fs, kn, 8, rv);
    (rv[1], rv[2]) = ((0.04 + 0.13 * g) + 0.3 * up, (0.05 + 0.15 * g) + 0.3 * up);
    ks_helix(h, kn, e, 8, rv);
    if cf < 56 {
        for i in 0..6 {
            let age = cf - (30 + 3 * i);
            if (0..14).contains(&age) {
                let an = 1.0471976 * i as f32 + 0.12 * f;
                let s = 0.2 + 0.5 * (age as f32 / 14.0);
                let w = [c[0] + 1.3 * f_cos(an), c[3] - 0.1, c[2] + 1.3 * f_sin(an)];
                let t = [top[0] + s * (fs[0] - top[0]), top[1] + s * (fs[1] - top[1]), top[2] + s * (fs[2] - top[2])];
                h.chain2(w, t);
            }
        }
    }
}

/// port: %HS-KS-CRACK — 降鎖's crack (f72-150): a wide black zigzag split along the floor from where the rope struck 3 m ahead, back to
/// 1.6 m and on to the victim, a branch at every third kink; from f104 a star of eight cracks round his feet; thinning out f130-150.
fn ks_crack(h: &mut Hs, ap: [f32; 3], vp: [f32; 3], cf: i64) {
    if cf < 72 {
        return;
    }
    let (dx, dz) = (vp[0] - ap[0], vp[2] - ap[2]);
    let d = f_max(3.5, f_hypot(dx, dz));
    let (ux, uz) = (dx / d, dz / d);
    let f = cf as f32;
    let front = 3.0 + (d - 3.0) * ease((f - 72.0) / 14.0);
    let back = 3.0 - 1.4 * ease((f - 72.0) / 4.0);
    let w = 0.12 * f_clamp((150.0 - f) / 20.0, 0.0, 1.0);
    let (mut px, mut pz) = (0.0f32, 0.0f32);
    for i in 0..17 {
        let s = 1.6 + (d - 1.4) * (i as f32 / 16.0);
        let off = (if i % 2 == 0 { 0.2 } else { -0.2 }) * (0.5 + 0.5 * hash01(i as f32, 3.1));
        let x = (ap[0] + s * ux) + off * -uz;
        let z = (ap[2] + s * uz) + off * ux;
        if i > 0 && s <= front + 0.2 && s >= back - 0.2 {
            let (ex, ez) = (x - px, z - pz);
            let l = f_max(1e-3, f_hypot(ex, ez));
            h.kite(0.5 * (x + px), 0.02, 0.5 * (z + pz), ex / l, 0.0, ez / l, 1.1 * l, w, 0.02);
            if i % 3 == 0 {
                let sg = if i % 2 == 0 { 1.0 } else { -1.0 };
                h.kite((x + sg * 0.3 * -uz) + 0.15 * ux, 0.02, (z + sg * 0.3 * ux) + 0.15 * uz, sg * -uz, 0.0, sg * ux, 0.6, 0.5 * w, 0.02);
            }
        }
        (px, pz) = (x, z);
    }
    if cf >= 104 {
        for i in 0..8 {
            let an = 0.7853982 * i as f32 + 0.3 * hash01(i as f32, 8.3);
            let (cx, cz) = (f_cos(an), f_sin(an));
            let rr = 0.75 + 0.35 * hash01(i as f32, 9.1);
            h.kite(vp[0] + rr * cx, 0.02, vp[2] + rr * cz, cx, 0.0, cz, 0.9, 0.6 * w, 0.02);
        }
    }
}

// ---------------------------------------------------------------- the scripts

/// HS-LANE-AT — the point S m from A along the A -> V lane (x z).
fn lane_at(m: &Match, a: Entity, v: Entity, s: f32) -> (f32, f32) {
    let (p, q) = (pos_of(m, a), pos_of(m, v));
    let (dx, dz) = (q[0] - p[0], q[2] - p[2]);
    let d = max_f32(0.5, hypot(dx, dz));
    (p[0] + s * (dx / d), p[2] + s * (dz / d))
}

/// HS-KG-GAP — the distance from A to V (level).
fn kg_gap(m: &Match, a: Entity, v: Entity) -> f32 {
    let (p, q) = (pos_of(m, a), pos_of(m, v));
    hypot(q[0] - p[0], q[2] - p[2])
}

/// HS-KARI-BEARING — 刈's orbit bearing at cine frame CF, degrees.
fn kari_bearing(cf: i64) -> f32 {
    70.0 - 3.5 * (cf - 25) as f32
}

impl<'d> Scene<'d> {
    /// His draw-mode looks' context on OUT.
    fn hs<'a>(&'a mut self, out: &'a mut FrameOut) -> Hs<'a, 'd> {
        let clock = self.draw.post.fx_clock;
        let fl = &mut self.fl;
        Hs {
            c: Ctx { out, cam: &self.draw.camera, cos: &mut self.cos, fx: &mut self.fx, clock },
            s: &mut fl.kits.hs,
            kn: &fl.kn.kits.hs,
            w: Wpn { ids: &fl.ids, tint: None, toon_y: fl.toon_y, weapon_m: &fl.kn.weapon_m },
            mirror: fl.kn.mirror_tint,
            models: &self.models,
        }
    }

    /// HS-SHOT — SHOT-ON's camera (ANG degrees round E's facing, DIST out, H high, aimed LOOK up, AHEAD in front of him and RIGHT to his
    /// right) with no subject kept in frame.
    #[allow(clippy::too_many_arguments)]
    fn hs_shot(&mut self, m: &Match, e: Entity, ang: f32, dist: f32, h: f32, look: f32, ahead: f32, right: f32) {
        (self.cine.close, self.cine.subject) = (false, None);
        let (p, y0) = (pos_of(m, e), yaw_of(m, e));
        let yaw = y0 + deg(ang);
        let tx = (p[0] + ahead * fwd_x(y0)) + right * f_cos(y0);
        let tz = (p[2] + ahead * fwd_z(y0)) + right * -f_sin(y0);
        self.cine_cam(tx + dist * fwd_x(yaw), h, tz + dist * fwd_z(yaw), tx, look, tz);
    }

    /// HS-TOP-SHOT — steep, nearly top-down on V: 6.4 m up, 2.0 m off to the side.
    fn hs_top_shot(&mut self, m: &Match, v: Entity) {
        (self.cine.close, self.cine.subject) = (false, None);
        let (q, yaw) = (pos_of(m, v), yaw_of(m, v));
        self.cine_cam(q[0] + 2.0 * f_cos(yaw), 6.4, q[2] + 2.0 * -f_sin(yaw), q[0], 0.6, q[2]);
    }

    /// HS-LANE-SHOT — side-on to the A -> V lane (on A's right), DIST from its middle, H high, aimed LOOK up.
    fn hs_lane_shot(&mut self, m: &Match, a: Entity, v: Entity, dist: f32, h: f32, look: f32) {
        (self.cine.close, self.cine.subject) = (false, None);
        let (p, q) = (pos_of(m, a), pos_of(m, v));
        let (mx, mz) = (0.5 * (p[0] + q[0]), 0.5 * (p[2] + q[2]));
        let yaw = yaw_of(m, a);
        self.cine_cam(mx + dist * f_cos(yaw), h, mz + dist * -f_sin(yaw), mx, look, mz);
    }

    /// HS-KARI-ORBIT — 刈's orbiting shot (f25-70) round the victim at HS-KARI-BEARING, 1.6 m high (5.8 m; a phone 8.4).
    fn hs_kari_orbit(&mut self, m: &Match, v: Entity, cf: i64) {
        (self.cine.close, self.cine.subject) = (false, None);
        let q = pos_of(m, v);
        let yaw = yaw_of(m, v) + deg(kari_bearing(cf));
        let d = if self.portrait_p() { 8.4 } else { 5.8 };
        self.cine_cam(q[0] + d * fwd_x(yaw), 1.6, q[2] + d * fwd_z(yaw), q[0], 1.1, q[2]);
    }

    /// HS-KG-ORBIT — 鉤刈's orbit (f50-85) round the pair's midpoint from 115 to 65 degrees off his facing, 1.5 m up (4.6 m; a phone
    /// 6.8).
    fn hs_kg_orbit(&mut self, m: &Match, a: Entity, v: Entity, cf: i64) {
        (self.cine.close, self.cine.subject) = (false, None);
        let (p, q) = (pos_of(m, a), pos_of(m, v));
        let (mx, mz) = (0.5 * (p[0] + q[0]), 0.5 * (p[2] + q[2]));
        let yaw = yaw_of(m, a) + deg(115.0 - 50.0 * ((cf - 50) as f32 / 35.0));
        let d = if self.portrait_p() { 6.8 } else { 4.6 };
        self.cine_cam(mx + d * fwd_x(yaw), 1.5, mz + d * fwd_z(yaw), mx, 1.15, mz);
    }

    /// HS-KA-ORBIT — 鎖雨's circling shot (f55-100) round the victim from 20 to 200 degrees, 6 m out (a phone 8.4), rising 1.3 to 2.7 m.
    fn hs_ka_orbit(&mut self, m: &Match, v: Entity, cf: i64) {
        (self.cine.close, self.cine.subject) = (false, None);
        let u = (cf - 55) as f32 / 45.0;
        let q = pos_of(m, v);
        let yaw = yaw_of(m, v) + deg(20.0 + 180.0 * u);
        let d = if self.portrait_p() { 8.4 } else { 6.0 };
        self.cine_cam(q[0] + d * fwd_x(yaw), 1.3 + 1.4 * u, q[2] + d * fwd_z(yaw), q[0], 1.5, q[2]);
    }

    /// HS-RAIDEN-TRACK — 綴雷電's tracking shot (f45-90) beside the chain, following the lightning's front down to the victim.
    fn hs_raiden_track(&mut self, m: &Match, a: Entity, v: Entity, cf: i64) {
        let (p, q) = (pos_of(m, a), pos_of(m, v));
        let u = min_f32(1.0, (cf - 45) as f32 / 25.0);
        let e = u * u * (3.0 - 2.0 * u);
        let (dx, dz) = (q[0] - p[0], q[2] - p[2]);
        let d = max_f32(0.5, f_sqrt(dx * dx + dz * dz));
        let (ux, uz) = (dx / d, dz / d);
        let s = d * (0.1 + 0.9 * e);
        let (tx, tz, ty) = (p[0] + s * ux, p[2] + s * uz, 2.0 + -0.9 * e);
        self.cine_cam((tx + 3.4 * -uz) + -1.2 * ux, ty + 0.4, (tz + 3.4 * ux) + -1.2 * uz, tx, ty, tz);
    }

    /// HS-AW-TILT — the awakening's tilt (f100-135): from low behind his left shoulder up to the orb forming, held, down to him.
    fn hs_aw_tilt(&mut self, m: &Match, a: Entity, cf: i64) {
        let k = if cf < 112 {
            let x = (cf - 100) as f32 / 12.0;
            x * x * (3.0 - 2.0 * x)
        } else if cf < 118 {
            1.0
        } else {
            let x = min_f32(1.0, (cf - 118) as f32 / 14.0);
            1.0 - x * x * (3.0 - 2.0 * x)
        };
        self.hs_shot(m, a, 150.0, 6.2, 0.8, 1.3 + 6.9 * k, 0.0, 1.5 * k);
    }

    /// HS-KOSA-TILT — KOSA's (and 鎖雨's) tilt: low behind him, up to the orb (to f42), held.
    fn hs_kosa_tilt(&mut self, m: &Match, a: Entity, cf: i64) {
        let x = min_f32(1.0, (cf - 25) as f32 / 17.0);
        let k = x * x * (3.0 - 2.0 * x);
        self.hs_shot(m, a, 160.0, 3.2, 0.5, 2.0 + 5.6 * k, -0.5 * k, 1.4 * k);
    }

    /// HS-CINE-HIT — a hit spark on V, UP m over his feet.
    fn hs_hit(&mut self, m: &Match, v: Entity, up: f32, kind: &str) {
        let [x, y, z] = actor_point(m, v, up);
        vfx_hit(&mut self.em(), x, y, z, kind, 0.0, -1.0);
    }

    /// FACE-BEAT of E.
    fn face(&mut self, e: Entity, f: Face, secs: f32) {
        if let Some(md) = self.model_mut(e) {
            crate::draw::fighter::face_beat(md, f, secs, false);
        }
    }

    /// `(setf (model-body (model e)) (find-body NAME))`.
    pub(crate) fn set_body(&mut self, e: Entity, name: &str) {
        let data: &'d duel_data::Data = self.data;
        let b = data.bodies.get_key_value(name).map(|(k, _)| k.as_str()).unwrap_or_else(|| panic!("no body {name}"));
        if let Some(md) = self.model_mut(e) {
            md.body = b;
        }
    }

    /// START-GHOST of E from his place and facing AT (the ones before the step's HS-ROUND moved him: `hs_cine`).
    fn ghost_at(&mut self, e: Entity, at: [f32; 4]) {
        if let Some(md) = self.model_mut(e) {
            crate::draw::fighter::start_ghost(md, [at[0], at[1], at[2]], at[3]);
        }
    }

    /// A caption with its keys (CAPTION :kanji2 :reading :sub :side 1 :ink :hanko).
    fn hs_caption(&mut self, kanji: &'d str, kanji2: Option<&'d str>, reading: &'d str, sub: Option<&'d str>, ink: bool, hanko: bool) {
        let mut b = self.bcap(kanji);
        (b.kanji2, b.reading, b.sub, b.side, b.ink, b.hanko) = (kanji2, Some(reading), sub, 1, ink, hanko);
        self.caption(b);
    }

    /// A Kikon's frame 0 after the staging: the strike's clip, the victim's held in the Kikon pose, the negative.
    fn hs_open(&mut self, m: &Match, a: Entity, v: Entity, clip: &'d str, hold: f32, freeze: bool) {
        self.clip(m, a, clip, 2.0, 1.0, 0.0);
        self.clip(m, v, "sh-kikon-victim", 4.0, 1.0, 0.0);
        self.hold(v, hold);
        if freeze {
            self.freeze(hold);
        }
        self.impact("ink", 2.0);
    }

    /// Hisagi's scripts' step-mode look forms at frame CF (his place and facing kept after them for the next frame's ghosts).
    pub(crate) fn hisagi_at(&mut self, m: &Match, k: HsCine, cf: i64, a: Entity, v: Entity) {
        let prev = self.fl.kits.hs_cine;
        match k {
            HsCine::Awaken => self.hs_awaken_at(m, cf, a, v),
            HsCine::Kare => self.hs_kare_at(m, cf, a, v, prev),
            HsCine::Kosa => self.hs_kosa_at(m, cf, a, v),
            HsCine::Koshu => self.hs_koshu_at(m, cf, a, v),
            HsCine::Kubikake => self.hs_kubikake_at(m, cf, a, v),
            HsCine::Raiden => self.hs_raiden_at(m, cf, a, v),
            HsCine::Kari => self.hs_kari_at(m, cf, a, v, prev),
            HsCine::KagiGari => self.hs_kagi_gari_at(m, cf, a, v),
            HsCine::KusariAme => self.hs_kusari_ame_at(m, cf, a, v),
            // hisagi-stills.lisp's held stills (cine/hisagi_stills.rs): no ghosts follow them
            HsCine::StripStill | HsCine::LookStill | HsCine::BkLookStill => return self.hisagi_still_at(m, k, cf, a),
        }
        let p = pos_of(m, a);
        self.fl.kits.hs_cine = [p[0], p[1], p[2], yaw_of(m, a)];
    }

    /// port: HS-AWAKEN-CINE's AT forms.
    fn hs_awaken_at(&mut self, m: &Match, cf: i64, a: Entity, v: Entity) {
        match cf {
            0 => {
                self.set_body(a, "hisagi");
                self.set_weapon(a, "kazeshini");
                self.clip(m, a, "hs-aw-still", 0.0, 1.0, 0.0);
                self.clip(m, v, Self::stance(m, v), 6.0, 1.0, 0.0);
                self.face(a, Face::Neutral, 0.55);
                self.hold(v, 12.0);
                self.freeze(12.0);
                self.impact("ink", 2.0);
                self.silence(20.0);
                self.shot_on(m, a, 16.0, 1.25, 1.62, 1.6, 0.0, 0.0);
                self.lens(36.0, 0.0);
            }
            20 => {
                self.clip(m, a, "hs-aw-throw", 2.0, 1.0, 0.0);
                self.shot_on(m, a, 34.0, 3.1, 0.3, 2.1, 0.0, 0.0);
                self.lens(74.0, 0.0);
                self.sfx("whoosh-heavy", 0.8, 1.0);
            }
            32 => {
                if let Some(md) = self.model_mut(a) {
                    md.weapon = "";
                }
                self.sfx("chain-rattle", 1.0, 1.0);
                self.sfx("whoosh-heavy", 1.1, 1.0);
            }
            42 => self.sfx("chain-rattle", 0.8, 1.0),
            50 => {
                self.impact("ink", 2.0);
                self.shot_on(m, a, 62.0, 9.5, 1.3, 2.2, 0.0, -1.4);
                self.lens(50.0, 0.0);
                self.shake(0.35, 0.5);
                self.sfx("awaken-boom", 1.0, 1.0);
                self.sfx("explode", 0.6, 0.6);
                let p = pos_of(m, a);
                vfx_shockwave(&mut self.em(), p[0], p[2], 6.0, PAL_DUST, true);
                self.hs_caption("卍解", None, "BANKAI", None, false, false);
            }
            52 => self.impact("manga", 6.0),
            70 => {
                self.set_weapon(a, "kazeshini");
                self.clip(m, a, "hs-aw-catch", 1.0, 1.0, 0.0);
                self.caption_exit();
                self.silence(30.0);
                self.shot_on(m, a, 38.0, 3.3, 1.35, 1.3, 0.0, 0.0);
                self.lens(42.0, 0.0);
                self.sfx("clang", 0.7, 1.0);
            }
            74 => self.sfx("chain-rattle", 0.6, 1.0),
            90 => {
                self.set_body(a, "hisagi-bankai");
                self.sfx("chain-snap", 0.8, 1.0);
            }
            100 => {
                self.clip(m, a, "hs-aw-rise", 6.0, 1.0, 0.0);
                self.lens(54.0, 0.0);
                self.sfx("awaken-rise", 0.6, 1.0);
            }
            114 => self.sfx("chain-rattle", 0.5, 1.0),
            130 => {
                self.sfx("chain-snap", 1.0, 1.0);
                self.shake(0.15, 0.25);
            }
            135 => {
                self.clip(m, a, "hs-k-stance", 10.0, 1.0, 0.0);
                self.impact("ink", 1.0);
                let (p, q) = (pos_of(m, a), pos_of(m, v));
                let d = hypot(q[0] - p[0], q[2] - p[2]);
                self.shot_on(m, a, 30.0, 7.0 + 0.6 * d, 1.4, 2.0, 0.5 * d, -(1.0 + 0.3 * d));
                self.lens(44.0, 0.0);
                self.hs_caption("風死絞縄", Some("ふしのこうじょう"), "FUSHI NO KOJO", Some("BANKAI"), false, false);
            }
            _ => {}
        }
    }

    /// port: HS-KARE-CINE's AT forms (PREV: his place and facing before this step's HS-ROUND).
    fn hs_kare_at(&mut self, m: &Match, cf: i64, a: Entity, v: Entity, prev: [f32; 4]) {
        match cf {
            0 => {
                self.hs_open(m, a, v, "hs-s-kari-aim", 8.0, true);
                self.sfx("chain-rattle", 1.0, 1.0);
                self.silence(24.0);
                self.shot_on(m, a, 90.0, 5.2, 1.0, 1.3, 1.5, 0.0);
                self.lens(38.0, 0.0);
            }
            24 => {
                self.clip(m, a, "hs-s-kari-o", 1.0, 1.0, 14.0 / 60.0);
                self.shot_on(m, a, 160.0, 5.3, 1.75, 1.35, 3.0, 0.0);
                self.lens(38.0, 0.0);
            }
            30 => self.sfx("whoosh-heavy", 1.0, 1.0),
            34 => {
                self.clip(m, v, "sh-flinch", 1.0, 1.0, 0.0);
                self.sfx("cut", 1.0, 1.0);
                self.hs_hit(m, v, 1.25, "cut");
            }
            41 => self.sfx("chain-snap", 1.2, 1.0),
            54 => {
                self.clip(m, a, "hs-s-hiki", 2.0, 1.0, 14.0 / 60.0);
                self.hs_shot(m, a, 62.0, 4.2, 0.4, 1.0, 1.5, 0.0);
                self.lens(60.0, 0.0);
            }
            58 => self.sfx("chain-snap", 1.0, 1.0),
            63 => {
                self.card(Some(Card::White), Some(v));
                self.silhouette_black(v);
                self.clip(m, v, "sh-stagger", 0.0, 1.0, 0.0);
                self.hold(v, 4.0);
                self.sfx("cut-heavy", 1.0, 1.0);
                self.shake(0.2, 0.25);
            }
            67 => {
                self.unsilhouette();
                self.card(None, None);
                self.hs_hit(m, v, 1.2, "heavy");
            }
            84 => {
                self.clip(m, a, "hs-s-kubikake", 1.0, 1.0, 2.0 / 60.0);
                self.clip(m, v, "sh-kikon-victim", 3.0, 1.0, 0.0);
                self.shot_pair(m, a, v, 1.0, 4.4, 1.3);
                self.lens(46.0, 0.0);
                self.sfx("hoho-out", 1.0, 1.0);
            }
            90 => {
                self.sfx("chain-snap", 1.0, 1.0);
                self.clip(m, v, "sh-crumple", 1.0, 1.0, 0.0);
                self.focus(8.0, Some(actor_point(m, v, 1.45)));
            }
            98 => {
                self.clip(m, v, "sh-down", 3.0, 1.0, 0.0);
                self.impact("ink", 2.0);
                self.shake(0.35, 0.4);
                self.sfx("ground-crack", 1.0, 1.0);
                self.sfx("land", 1.0, 1.0);
                let q = pos_of(m, v);
                vfx_shockwave(&mut self.em(), q[0], q[2], 2.5, PAL_DUST, true);
                self.impact_splash(q[0], 0.0, q[2], 10.0, 0.07);
            }
            100 => self.impact("manga", 6.0),
            120 => {
                self.clip(m, v, "sh-crumple", 6.0, 1.0, 0.3);
                self.clip(m, a, "hs-s-stance", 0.0, 1.0, 0.0);
                self.ghost_at(a, prev);
                self.hs_top_shot(m, v);
                self.lens(50.0, 0.0);
                self.sfx("hoho-out", 1.0, 1.0);
            }
            124 => {
                self.ghost_at(a, prev);
                self.sfx("hoho-out", 1.1, 1.0);
            }
            128 => {
                self.ghost_at(a, prev);
                self.clip(m, a, "hs-s-kari", 0.0, 1.0, 8.0 / 60.0);
                self.sfx("hoho-in", 1.0, 1.0);
            }
            136 => self.silence(6.0),
            142 => {
                self.impact("negative", 2.0);
                self.shatter(m, v, Self::kikon_n(m, a), 1.1, 0.0);
                self.sfx("konpaku-shatter", 1.0, 1.0);
                self.sfx("cut-heavy", 1.0, 1.0);
                self.shake(0.3, 0.4);
            }
            144 => self.impact("manga", 12.0),
            156 => {
                self.card(Some(Card::White), Some(a));
                self.clip(m, a, "hs-s-win", 6.0, 1.0, 0.0);
                self.shot_on(m, a, 30.0, 5.2, 1.1, 1.15, 0.0, -1.1);
                self.lens(36.0, 0.0);
                self.hs_caption("刈れ", Some("風死"), "KARE, KAZESHINI", Some("KIKON"), true, true);
            }
            _ => {}
        }
    }

    /// port: HS-KOSA-CINE's AT forms.
    fn hs_kosa_at(&mut self, m: &Match, cf: i64, a: Entity, v: Entity) {
        match cf {
            0 => {
                self.hs_open(m, a, v, "hs-k-st-shu", 10.0, true);
                self.silence(25.0);
                self.sfx("chain-rattle", 0.7, 1.0);
                self.shot_on(m, a, 165.0, 3.0, 0.5, 2.0, 0.0, 0.0);
                self.lens(50.0, 0.0);
            }
            8 => self.sfx("chain-rattle", 0.9, 1.0),
            22 => {
                self.sfx("chain-snap", 0.8, 1.0);
                self.shake(0.1, 0.15);
            }
            25 => {
                self.sfx("chain-rattle", 0.5, 1.0);
                self.lens(54.0, 0.0);
            }
            34 => self.sfx("chain-rattle", 0.4, 1.0),
            46 => {
                self.sfx("chain-rattle", 0.35, 1.0);
                self.shake(0.12, 0.4);
            }
            60 => {
                self.clip(m, a, "hs-cine-ks-blow", 2.0, 1.0, 0.0);
                self.hs_lane_shot(m, a, v, 15.5, 2.6, 3.4);
                self.lens(32.0, 0.0);
                self.sfx("whoosh-heavy", 0.6, 1.0);
            }
            72 => {
                self.sfx("ground-crack", 1.0, 1.0);
                self.sfx("explode", 0.6, 0.5);
                self.shake(0.35, 0.4);
                self.impact("ink", 1.0);
                let (x, z) = lane_at(m, a, v, 3.0);
                vfx_shockwave(&mut self.em(), x, z, 2.2, PAL_DUST, true);
                self.impact_splash(x, 0.0, z, 8.0, 0.07);
            }
            80 => self.sfx("ground-crack", 0.8, 1.0),
            86 => {
                self.clip(m, v, "sh-stagger", 1.0, 1.0, 0.0);
                self.shake(0.2, 0.25);
            }
            90 => {
                if self.portrait_p() {
                    self.shot_on(m, v, 130.0, 8.0, 1.0, 2.6, 0.0, 0.0);
                } else {
                    self.shot_on(m, v, 130.0, 6.0, 1.0, 2.4, 0.0, 0.0);
                }
                self.lens(48.0, 0.0);
            }
            92 => {
                self.clip(m, a, "hs-cine-ks-blow", 2.0, 1.0, 0.0);
                self.sfx("whoosh-heavy", 0.5, 1.0);
            }
            104 => {
                self.impact("negative", 2.0);
                self.clip(m, v, "sh-crumple", 1.0, 1.0, 0.0);
                self.sfx("explode", 0.7, 1.0);
                self.sfx("ground-crack", 1.0, 1.0);
                self.shake(0.45, 0.5);
                self.hs_hit(m, v, 1.0, "heavy");
                let q = pos_of(m, v);
                vfx_shockwave(&mut self.em(), q[0], q[2], 3.2, PAL_DUST, true);
                crate::fx::crack::crack_add(&mut self.em(), q[0], q[2], 2.0);
            }
            106 => {
                self.shatter(m, v, Self::kikon_n(m, a), 1.1, 0.0);
                self.sfx("konpaku-shatter", 1.0, 1.0);
            }
            108 => self.impact("manga", 10.0),
            120 => {
                self.clip(m, a, "hs-k-stance", 14.0, 1.0, 0.0);
                self.shot_on(m, a, 125.0, 8.0, 1.5, 2.4, 0.0, -1.3);
                self.lens(46.0, 0.0);
                self.sfx("chain-rattle", 0.5, 1.0);
                self.hs_caption("降鎖", None, "KOSA", Some("FUSHI NO KOJO  KIKON"), false, true);
            }
            _ => {}
        }
    }

    /// port: HS-KOSHU-CINE's AT forms.
    fn hs_koshu_at(&mut self, m: &Match, cf: i64, a: Entity, v: Entity) {
        match cf {
            0 => {
                self.hs_open(m, a, v, "hs-kb-st-shibori", 6.0, false);
                self.sfx("chain-snap", 1.0, 1.0);
                self.lens(44.0, 0.0);
            }
            8 => {
                self.clip(m, a, "hs-cine-ks-haul", 3.0, 1.0, 0.0);
                self.clip(m, v, "sh-stagger", 2.0, 1.0, 0.0);
                self.sfx("chain-rattle", 0.7, 1.0);
            }
            15 => {
                self.sfx("chain-rattle", 0.8, 1.0);
                self.shake(0.06, 0.1);
            }
            22 => {
                self.sfx("chain-rattle", 0.9, 1.0);
                self.shake(0.06, 0.1);
            }
            30 => {
                self.clip(m, a, "hs-kb-koshu", 0.0, 1.0, 0.0);
                self.clip(m, v, "hs-cine-choke-v", 4.0, 1.0, 0.0);
                self.shot_on(m, v, 32.0, 3.7, 1.45, 1.4, 0.0, 0.0);
                self.lens(46.0, 0.0);
                self.sfx("hoho-in", 1.0, 1.0);
                self.silence(40.0);
            }
            38 => {
                self.sfx("chain-snap", 1.0, 1.0);
                self.shake(0.15, 0.2);
                self.face(v, Face::Hurt, 3.0);
            }
            70 => {
                self.shot_on(m, v, 35.0, 5.8, 0.45, 2.6, 0.0, 0.0);
                self.lens(62.0, 0.0);
                self.clip(m, v, "sh-bound", 6.0, 1.0, 0.0);
                self.sfx("chain-rattle", 0.5, 1.0);
            }
            82 => self.sfx("chain-rattle", 1.0, 1.0),
            96 => {
                self.sfx("chain-snap", 1.0, 1.0);
                self.shake(0.2, 0.3);
            }
            110 => {
                self.clip(m, a, "hs-cine-raise", 6.0, 1.0, 0.0);
                self.clip(m, v, "hs-cine-choke-v", 4.0, 1.0, 0.0);
                self.face(a, Face::Hurt, 4.0);
                self.shot_on(m, v, 68.0, 3.8, 1.5, 1.6, 0.0, 0.0);
                self.lens(46.0, 0.0);
            }
            128 => {
                self.impact("ink", 1.0);
                self.sfx("chain-snap", 0.7, 1.0);
                self.shake(0.25, 0.6);
                self.focus(20.0, Some(actor_point(m, v, 1.45)));
            }
            132 => {
                self.shot_on(m, a, 80.0, 1.9, 1.6, 1.55, 0.0, 0.0);
                self.lens(44.0, 0.0);
            }
            150 => {
                self.clip(m, v, "sh-crumple", 1.0, 1.0, 0.0);
                self.impact("negative", 2.0);
                self.shatter(m, v, Self::kikon_n(m, a), 1.1, 0.0);
                self.sfx("konpaku-shatter", 1.0, 1.0);
                self.shake(0.3, 0.4);
                self.clip(m, a, "hs-cine-shake", 6.0, 1.0, 0.0);
                self.shot_on(m, a, 95.0, 5.6, 1.3, 1.4, 0.0, -0.9);
                self.lens(46.0, 0.0);
            }
            152 => self.impact("manga", 12.0),
            156 => self.hs_caption("絞首", None, "KOSHU", Some("FUSHI NO KOJO  KIKON"), false, true),
            _ => {}
        }
    }

    /// port: HS-KUBIKAKE-CINE's AT forms.
    fn hs_kubikake_at(&mut self, m: &Match, cf: i64, a: Entity, v: Entity) {
        match cf {
            0 => {
                self.hs_open(m, a, v, "hs-cine-kb-haul", 8.0, true);
                self.sfx("chain-rattle", 1.0, 1.0);
                self.silence(20.0);
                self.hs_shot(m, a, 160.0, 2.6, 0.45, 1.6, 1.2, 0.0);
                self.lens(54.0, 0.0);
            }
            8 => {
                self.sfx("chain-snap", 1.0, 1.0);
                self.shake(0.12, 0.2);
                self.clip(m, v, "sh-flinch", 1.0, 1.0, 0.0);
                self.face(v, Face::Hurt, 2.5);
                self.focus(8.0, Some(actor_point(m, v, 1.45)));
            }
            20 => {
                let d = if self.portrait_p() { 7.5 } else { 5.4 };
                self.shot_pair(m, a, v, 1.0, d, 1.5);
                self.lens(40.0, 0.0);
                self.sfx("chain-rattle", 1.2, 1.0);
            }
            28 => self.sfx("chain-rattle", 1.1, 1.0),
            36 => {
                self.clip(m, a, "hs-cine-kb-haul", 1.0, 1.0, 0.04);
                self.sfx("chain-snap", 0.8, 1.0);
                self.shake(0.15, 0.25);
                self.focus(10.0, Some(actor_point(m, v, 1.5)));
            }
            46 => self.clip(m, v, "hs-cine-choke-v", 2.0, 1.0, 0.0),
            50 => {
                self.clip(m, a, "hs-s-shibari", 4.0, 0.64, 26.0 / 60.0);
                self.hs_shot(m, a, 90.0, 6.8, 0.25, 2.4, 0.6, 0.0);
                self.lens(50.0, 0.0);
                self.sfx("whoosh-heavy", 0.6, 1.0);
            }
            58 => {
                self.clip(m, v, "sh-launch", 3.0, 1.0, 0.0);
                self.sfx("chain-snap", 0.7, 1.0);
                self.sfx("whoosh-heavy", 0.8, 1.0);
            }
            70 => self.sfx("whoosh-heavy", 1.0, 1.0),
            80 => {
                self.clip(m, a, "hs-s-shibari", 0.0, 1.0, 45.0 / 60.0);
                self.shot_on(m, a, 225.0, 5.6, 1.5, 0.7, -1.0, 0.0);
                self.lens(46.0, 0.0);
            }
            81 => {
                self.clip(m, v, "sh-down", 1.0, 1.0, 0.0);
                self.impact("negative", 2.0);
                self.shake(0.45, 0.5);
                self.sfx("ground-crack", 1.0, 1.0);
                self.sfx("land", 1.0, 1.0);
                self.sfx("explode", 0.6, 0.6);
                let q = pos_of(m, v);
                vfx_shockwave(&mut self.em(), q[0], q[2], 3.0, PAL_DUST, true);
                crate::fx::crack::crack_add(&mut self.em(), q[0], q[2], 2.2);
                self.impact_splash(q[0], 0.0, q[2], 12.0, 0.09);
                self.shatter(m, v, Self::kikon_n(m, a), 0.5, 0.0);
                self.sfx("konpaku-shatter", 1.0, 1.0);
            }
            83 => self.impact("manga", 8.0),
            100 => {
                self.clip(m, a, "hs-s-kubikake", 0.0, 0.0, 18.0 / 60.0);
                self.clip(m, v, "sh-down", 0.0, 1.0, 0.0);
                self.impact("ink", 1.0);
                self.sfx("chain-snap", 0.6, 1.0);
                if self.portrait_p() {
                    self.shot_on(m, a, 75.0, 6.8, 1.8, 0.6, 0.9, 0.0);
                } else {
                    self.shot_on(m, a, 75.0, 4.6, 1.3, 0.6, 0.9, -0.5);
                }
                self.lens(42.0, 0.0);
            }
            104 => self.hs_caption("首掛", None, "KUBIKAKE", Some("KAZESHINI  KIKON"), false, true),
            _ => {}
        }
    }

    /// port: HS-RAIDEN-CINE's AT forms.
    fn hs_raiden_at(&mut self, m: &Match, cf: i64, a: Entity, v: Entity) {
        match cf {
            0 => {
                self.clip(m, a, "hs-s-raiden", 2.0, 0.0, 23.0 / 60.0);
                self.clip(m, v, "sh-kikon-victim", 4.0, 1.0, 0.0);
                self.hold(v, 6.0);
                self.impact("ink", 2.0);
                self.sfx("chain-rattle", 1.0, 1.0);
                self.lens(46.0, 0.0);
            }
            6 => {
                self.clip(m, v, "hs-cine-wound-v", 3.0, 1.0, 0.0);
                self.sfx("chain-snap", 1.2, 1.0);
            }
            13 => self.sfx("chain-snap", 1.0, 1.0),
            20 => {
                self.sfx("chain-snap", 0.85, 1.0);
                self.shake(0.1, 0.2);
            }
            25 => {
                self.clip(m, a, "hs-cine-rd-hold", 4.0, 1.0, 0.0);
                self.hs_shot(m, a, 35.0, 2.0, 2.0, 1.85, 0.35, 0.0);
                self.lens(44.0, 0.0);
                self.silence(20.0);
                self.sfx("sizzle", 1.8, 0.6);
            }
            38 => self.sfx("breaker-hum", 1.6, 0.7),
            45 => {
                self.lens(50.0, 0.0);
                self.sfx("sizzle", 1.3, 1.0);
                self.sfx("breaker-hum", 1.2, 1.0);
            }
            70 => {
                self.clip(m, v, "hs-cine-shock-v", 1.0, 1.0, 0.0);
                self.sfx("explode", 1.5, 0.5);
                self.sfx("sizzle", 0.9, 1.0);
                self.shake(0.2, 0.5);
                self.face(v, Face::Hurt, 3.0);
                self.impact("ink", 1.0);
            }
            80 => self.sfx("sizzle", 1.1, 1.0),
            90 => {
                self.shot_on(m, v, 30.0, 3.8, 1.2, 1.2, 0.0, 0.0);
                self.lens(46.0, 0.0);
                self.card(Some(Card::White), Some(v));
                self.silhouette_black(v);
                self.impact("ink", 2.0);
                self.sfx("sizzle", 1.6, 1.0);
            }
            93 | 114 => {
                self.unsilhouette();
                self.card(None, None);
            }
            97 => {
                self.card(Some(Card::White), Some(v));
                self.silhouette_black(v);
                self.sfx("sizzle", 1.4, 1.0);
            }
            100 => {
                self.unsilhouette();
                self.card(None, None);
                self.impact("negative", 2.0);
                self.shatter(m, v, Self::kikon_n(m, a), 1.1, 0.0);
                self.sfx("konpaku-shatter", 1.0, 1.0);
                self.sfx("explode", 0.8, 0.6);
                self.shake(0.3, 0.4);
            }
            102 => self.impact("manga", 10.0),
            112 => {
                self.card(Some(Card::White), Some(v));
                self.silhouette_black(v);
            }
            120 => {
                self.clip(m, v, "sh-crumple", 2.0, 1.0, 0.0);
                self.clip(m, a, "hs-s-stance", 12.0, 1.0, 0.0);
                self.sfx("chain-rattle", 0.6, 1.0);
                if self.portrait_p() {
                    self.shot_on(m, a, 150.0, 6.8, 2.0, 0.9, 2.0, -1.4);
                } else {
                    self.shot_on(m, a, 80.0, 6.0, 1.3, 1.0, 2.0, -1.2);
                }
                self.lens(44.0, 0.0);
            }
            124 => self.hs_caption("綴雷電", Some("破道の十一"), "TSUZURI RAIDEN", Some("KAZESHINI  KIKON"), false, true),
            _ => {}
        }
    }

    /// port: HS-KARI-CINE's AT forms and its `(when step-p …)` cuts (PREV: his place and facing before this step's HS-ROUND).
    fn hs_kari_at(&mut self, m: &Match, cf: i64, a: Entity, v: Entity, prev: [f32; 4]) {
        match cf {
            0 => {
                self.hs_open(m, a, v, "hs-cine-kr-spin", 8.0, true);
                self.sfx("chain-rattle", 1.0, 1.0);
                self.lens(54.0, 0.0);
            }
            6 => {
                self.sfx("chain-snap", 1.0, 1.0);
                self.shake(0.1, 0.15);
            }
            12 => self.sfx("whoosh-heavy", 1.3, 1.0),
            17 => self.sfx("whoosh-heavy", 1.5, 1.0),
            21 => self.sfx("whoosh-heavy", 1.7, 1.0),
            25 => self.lens(46.0, 0.0),
            _ => {}
        }
        // (when step-p (loop for c in *hs-kari-cuts* …)): the cut at its step (HS-KARI-CUT), the victim's flinch at its S
        let data: &'d duel_data::Data = self.data;
        for (i, c) in data.tuning["*HS-KARI-CUTS*"].as_array().expect("tuning *HS-KARI-CUTS*").iter().enumerate() {
            let f = c[0].as_i64().expect("a frame");
            let fi = i as f32;
            if cf == f {
                self.ghost_at(a, prev);
                let (clip, t0) = (c[3].as_str().expect("a clip"), c[4].as_i64().expect("a frame"));
                self.clip(m, a, clip, 0.0, 1.0, t0 as f32 / 60.0);
                self.sfx("hoho-out", 0.9 + 0.06 * fi, 1.0);
            } else if cf == 3 + f {
                self.clip(m, v, if i % 2 == 0 { "sh-flinch" } else { "sh-stagger" }, 1.0, 1.0, 0.0);
                self.sfx("cut", 0.9 + 0.05 * fi, 1.0);
                self.hs_hit(m, v, 1.2, "cut");
                self.shake(0.12, 0.15);
            }
        }
        match cf {
            70 => {
                self.clip(m, a, "hs-cine-kr-pass", 0.0, 1.0, 0.0);
                self.clip(m, v, "sh-stagger", 2.0, 1.0, 0.0);
                self.hold(v, 16.0);
                self.sfx("hoho-in", 1.0, 1.0);
                self.silence(18.0);
                if self.portrait_p() {
                    self.shot_on(m, a, 28.0, 6.6, 0.8, 1.0, -0.6, 0.0);
                } else {
                    self.shot_on(m, a, 28.0, 5.2, 0.7, 1.0, -0.6, -0.5);
                }
                self.lens(44.0, 0.0);
            }
            88 => {
                self.impact("negative", 2.0);
                self.sfx("cut-heavy", 1.0, 1.0);
                self.shake(0.3, 0.4);
                self.clip(m, v, "sh-stagger", 0.0, 1.0, 0.0);
            }
            90 => {
                self.shatter(m, v, Self::kikon_n(m, a), 1.1, 0.0);
                self.sfx("konpaku-shatter", 1.0, 1.0);
                self.impact("manga", 10.0);
                self.focus(10.0, Some(actor_point(m, v, 1.2)));
            }
            94 => self.clip(m, v, "sh-lose", 10.0, 1.0, 0.0),
            100 => {
                self.clip(m, a, "hs-cine-kr-chiburi", 2.0, 1.0, 0.0);
                if self.portrait_p() {
                    self.shot_on(m, a, 70.0, 7.0, 1.4, 0.9, -0.8, 0.0);
                } else {
                    self.shot_on(m, a, 70.0, 5.4, 1.1, 0.9, -0.8, -0.9);
                }
                self.lens(42.0, 0.0);
            }
            108 => {
                self.sfx("whoosh-heavy", 1.4, 1.0);
                self.sfx("chain-snap", 1.3, 1.0);
            }
            112 => self.hs_caption("刈", None, "KARI", Some("KAZESHINI  KIKON"), false, true),
            _ => {}
        }
    }

    /// port: HS-KAGI-GARI-CINE's AT forms and its `(when step-p …)` hauls.
    fn hs_kagi_gari_at(&mut self, m: &Match, cf: i64, a: Entity, v: Entity) {
        match cf {
            0 => {
                self.hs_open(m, a, v, "hs-kb-stance", 8.0, true);
                self.sfx("chain-rattle", 0.8, 1.0);
                self.silence(20.0);
                self.lens(40.0, 0.0);
            }
            20 => {
                self.clip(m, a, "hs-kb-kagiyose", 2.0, 1.0, 10.0 / 60.0);
                self.lens(46.0, 0.0);
                self.sfx("chain-rattle", 1.0, 1.0);
            }
            26 => self.sfx("whoosh-heavy", 1.0, 1.0),
            28 => {
                self.clip(m, v, "sh-flinch", 1.0, 1.0, 0.0);
                self.sfx("cut", 1.0, 1.0);
                self.sfx("chain-snap", 1.0, 1.0);
                self.hs_hit(m, v, 1.2, "cut");
                self.face(v, Face::Hurt, 2.0);
            }
            32 => {
                self.clip(m, a, "hs-cine-kg-haul", 3.0, 1.0, 0.0);
                self.clip(m, v, "sh-stagger", 2.0, 1.0, 0.0);
            }
            33 | 39 | 45 => {
                self.sfx("chain-rattle", 0.8 + 0.01 * (cf - 33) as f32, 1.0);
                self.shake(0.08, 0.1);
                let q = pos_of(m, v);
                vfx_shockwave(&mut self.em(), q[0], q[2], 0.9, PAL_DUST, true);
            }
            50 => {
                self.clip(m, a, "hs-cine-kg-cuts", 2.0, 1.0, 0.0);
                self.lens(44.0, 0.0);
                self.sfx("whoosh-heavy", 1.2, 1.0);
            }
            56 => {
                self.clip(m, v, "sh-flinch", 1.0, 1.0, 0.0);
                self.sfx("cut", 1.0, 1.0);
                self.hs_hit(m, v, 1.25, "cut");
                self.shake(0.1, 0.15);
            }
            64 => {
                self.clip(m, v, "sh-stagger", 1.0, 1.0, 0.0);
                self.sfx("cut", 1.1, 1.0);
                self.hs_hit(m, v, 1.1, "cut");
                self.shake(0.1, 0.15);
            }
            72 => self.sfx("whoosh-heavy", 1.4, 1.0),
            75 => {
                self.clip(m, v, "sh-flinch", 1.0, 1.0, 0.0);
                self.sfx("chain-snap", 1.0, 1.0);
                self.hs_hit(m, v, 1.3, "cut");
                self.face(v, Face::Hurt, 3.0);
            }
            85 => {
                self.clip(m, a, "hs-cine-kg-strain", 4.0, 1.0, 0.0);
                self.clip(m, v, "sh-stagger", 2.0, 1.0, 0.1);
                self.hold(v, 10.0);
                let d = if self.portrait_p() { 5.0 } else { 3.4 };
                self.hs_shot(m, v, 50.0, d, 0.45, 1.25, 0.0, 0.0);
                self.lens(56.0, 0.0);
                self.silence(11.0);
                self.sfx("chain-rattle", 0.6, 1.0);
            }
            96 => {
                self.clip(m, a, "hs-cine-kg-rip", 0.0, 1.0, 0.0);
                self.clip(m, v, "sh-stagger", 0.0, 1.0, 0.0);
                self.impact("negative", 2.0);
                self.sfx("cut-heavy", 1.0, 1.0);
                self.sfx("chain-snap", 0.7, 1.0);
                self.shake(0.35, 0.45);
                let [x, y, z] = actor_point(m, v, 1.2);
                self.impact_splash(x, y, z, 8.0, 0.08);
            }
            104 => {
                self.shatter(m, v, Self::kikon_n(m, a), 1.1, 0.0);
                self.sfx("konpaku-shatter", 1.0, 1.0);
                self.impact("manga", 8.0);
                self.focus(10.0, Some(actor_point(m, v, 1.2)));
            }
            106 => self.clip(m, v, "sh-lose", 10.0, 1.0, 0.0),
            110 => {
                if self.portrait_p() {
                    self.shot_on(m, a, 75.0, 7.4, 1.6, 1.0, 0.7, -1.2);
                } else {
                    self.shot_on(m, a, 75.0, 5.6, 1.3, 1.0, 0.7, -0.9);
                }
                self.lens(42.0, 0.0);
            }
            116 => {
                self.clip(m, a, "hs-cine-shake", 3.0, 1.0, 0.0);
                self.face(a, Face::Hurt, 1.2);
                self.face(v, Face::Hurt, 1.2);
                self.impact("ink", 1.0);
                self.sfx("chain-snap", 0.6, 1.0);
                self.shake(0.2, 0.4);
                self.focus(10.0, Some(actor_point(m, a, 1.5)));
            }
            126 => self.clip(m, a, "hs-cine-kg-flick", 3.0, 1.0, 0.0),
            132 => self.hs_caption("鉤刈", None, "KAGI-GARI", Some("FUSHI NO KOJO  KIKON"), false, true),
            134 => {
                self.sfx("whoosh-heavy", 1.4, 1.0);
                self.sfx("chain-snap", 1.3, 1.0);
            }
            _ => {}
        }
    }

    /// port: HS-KUSARI-AME-CINE's AT forms and its `(when step-p (hs-ka-lashes …))`.
    fn hs_kusari_ame_at(&mut self, m: &Match, cf: i64, a: Entity, v: Entity) {
        match cf {
            0 => {
                self.hs_open(m, a, v, "hs-cine-ka-spread", 10.0, true);
                self.silence(25.0);
                self.sfx("chain-rattle", 0.8, 1.0);
                self.shot_on(m, a, 170.0, 3.4, 0.45, 1.8, 0.0, 0.0);
                self.lens(50.0, 0.0);
            }
            12 => {
                self.sfx("whoosh-heavy", 0.7, 1.0);
                self.sfx("chain-rattle", 1.1, 1.0);
            }
            25 => self.lens(54.0, 0.0),
            30 => self.sfx("chain-snap", 0.5, 1.0),
            34 => {
                self.impact("ink", 1.0);
                self.shake(0.2, 0.4);
                self.sfx("explode", 0.5, 0.5);
                self.sfx("chain-rattle", 0.6, 1.0);
            }
            44 => self.sfx("chain-rattle", 0.8, 1.0),
            55 => self.lens(46.0, 0.0),
            _ => {}
        }
        // port: HS-KA-LASHES — on each new hit frame the victim flinches (by turns a stagger), a chain's snap rising in pitch, a cut
        // every third, a small shake
        let h = ka_hits(self.data);
        for k in 0..30 {
            if cf == h[k] && (k == 0 || cf != h[k - 1]) {
                self.clip(m, v, if k % 2 == 0 { "sh-flinch" } else { "sh-stagger" }, 1.0, 1.0, 0.0);
                self.sfx("chain-snap", 0.8 + 0.025 * k as f32, 1.0);
                if k % 3 == 0 {
                    self.sfx("cut", 0.9 + 0.02 * k as f32, 1.0);
                }
                self.shake(0.1, 0.12);
            }
        }
        match cf {
            100 => {
                self.clip(m, v, "sh-stagger", 4.0, 1.0, 0.0);
                let d = if self.portrait_p() { 4.4 } else { 2.6 };
                self.shot_on(m, v, 50.0, d, 1.0, 2.0, 0.0, 0.0);
                self.lens(40.0, 0.0);
                self.silence(10.0);
                self.sfx("whoosh-heavy", 1.4, 1.0);
            }
            110 => {
                self.impact("negative", 2.0);
                self.clip(m, v, "sh-crumple", 1.0, 1.0, 0.0);
                self.shake(0.4, 0.45);
                self.sfx("hs-tip", 1.0, 1.0);
                self.sfx("cut-heavy", 1.0, 1.0);
                self.sfx("konpaku-shatter", 1.0, 1.0);
                let [x, y, z] = actor_point(m, v, 1.25);
                stamp(&mut self.em(), Kind::Tip, x, y, z, 0.0, 0.0, -1.0, 1.0, 0.0);
                self.focus(10.0, Some([x, y, z]));
                self.shatter(m, v, Self::kikon_n(m, a), 1.1, 0.0);
            }
            112 => self.impact("manga", 10.0),
            120 => {
                self.clip(m, a, "hs-k-stance", 14.0, 1.0, 0.0);
                self.shot_on(m, a, 125.0, 8.0, 1.5, 2.4, 0.0, -1.3);
                self.lens(46.0, 0.0);
                self.sfx("chain-rattle", 0.5, 1.0);
            }
            124 => self.hs_caption("鎖雨", None, "KUSARI-AME", Some("FUSHI NO KOJO  KIKON"), false, true),
            _ => {}
        }
    }

    /// port: HS-KS-LOOK — 降鎖's looks: the chain wound up his arm, the giant rope, the crack.
    fn hs_ks_look(&mut self, m: &Match, a: Entity, v: Entity, cf: i64, out: &mut FrameOut) {
        let sa = shown(self, a);
        let side = if a == m.p1 { 0 } else { 1 };
        let mut h = self.hs(out);
        h.ink(m, a);
        if sa {
            let jm = h.jm(a);
            ks_coil(&mut h, jm, cf);
            ks_rope(&mut h, jm, pos_of(m, a), pos_of(m, v), side, cf);
        }
        ks_crack(&mut h, pos_of(m, a), pos_of(m, v), cf);
        h.s.chain_black = false;
    }

    /// port: HS-KA-LOOK — 鎖雨's looks: the curtain fanned out and the wind round him, the orb split, the sky of chains and their
    /// lashes, the ink lines on him, the last chain.
    fn hs_ka_look(&mut self, m: &Match, a: Entity, v: Entity, cf: i64, out: &mut FrameOut) {
        let (sa, sv) = (shown(self, a), shown(self, v));
        let side = if a == m.p1 { 0 } else { 1 };
        let hits = ka_hits(self.data);
        let mut h = self.hs(out);
        h.ink(m, a);
        let (pa, pv, ya) = (pos_of(m, a), pos_of(m, v), yaw_of(m, a));
        if sa {
            ka_curtain(&mut h, pa, ya, side, cf);
            if cf < 30 {
                ka_wind(&mut h, pa, cf);
            }
        }
        ka_split(&mut h, ya, side, cf);
        ka_sky(&mut h, pv, side, cf, &hits);
        if sv {
            let c = h.ka_orb(side);
            ka_marks(&mut h, pv, cf, &hits, &c);
        }
        ka_last(&mut h, pa, pv, cf);
        h.s.chain_black = false;
    }

    /// port: HS-RANGED-CINE-CONS's calls (debug 83995 / 83996): 10 calls of 鎖雨's (KusariAme) or 降鎖's (Kosa) looks at each cine
    /// frame of FRAMES, twice (the Lisp measures the second pass), A the actor, V the victim. They run inside the command's frame,
    /// after BEGIN-FRAME reset its streams: drawn into OUT before the frame's own draw (on the camera and fx clock as they stood).
    pub(crate) fn hisagi_cons(&mut self, m: &Match, k: HsCine, a: Entity, v: Entity, frames: &[i64; 6], out: &mut FrameOut) {
        for &f in frames {
            for _ in 0..20 {
                match k {
                    HsCine::KusariAme => self.hs_ka_look(m, a, v, f, out),
                    _ => self.hs_ks_look(m, a, v, f, out),
                }
            }
        }
    }

    /// Hisagi's scripts' draw-mode look forms (their DURINGs, in script order) at frame CF, into OUT.
    pub(crate) fn hisagi_during(&mut self, m: &Match, k: HsCine, cf: i64, a: Entity, v: Entity, out: &mut FrameOut) {
        let (sa, sv) = (shown(self, a), shown(self, v));
        match k {
            HsCine::Awaken => {
                if let Some(u) = during(cf, 0, 20) {
                    self.shot_on(m, a, 16.0, 1.25 - 0.18 * u, 1.62, 1.6, 0.0, 0.0);
                }
                if during(cf, 32, 70).is_some() {
                    aw_whirl(&mut self.hs(out), pos_of(m, a), cf);
                }
                if during(cf, 36, 50).is_some() {
                    aw_wind(&mut self.ctx(out), pos_of(m, a), cf, 36, 0);
                }
                if during(cf, 50, 70).is_some() {
                    aw_wind(&mut self.ctx(out), pos_of(m, a), cf, 50, 1);
                }
                if during(cf, 70, 168).is_some() {
                    self.draw.post.grade_desat = min_f32(0.7, 0.05 * (cf - 70) as f32);
                }
                if during(cf, 74, 90).is_some() {
                    aw_coil(&mut self.hs(out), a, cf);
                }
                if during(cf, 100, 135).is_some() {
                    self.hs_aw_tilt(m, a, cf);
                }
                if during(cf, 100, 116).is_some() {
                    self.fl.kits.hs.chain_ink = a != m.p1;
                    aw_gather(&mut self.hs(out), cf);
                }
            }
            HsCine::Kare => {}
            HsCine::Kosa => {
                if during(cf, 0, 150).is_some() {
                    self.hs_ks_look(m, a, v, cf, out);
                }
                if during(cf, 25, 60).is_some() {
                    self.hs_kosa_tilt(m, a, cf);
                }
            }
            HsCine::Koshu => {
                if during(cf, 0, 30).is_some() {
                    let d = if self.portrait_p() { 9.5 } else { 7.0 };
                    self.shot_pair(m, a, v, -1.0, d, 1.4);
                }
                if during(cf, 80, 150).is_some() {
                    self.fl.kits.hs.chain_ink = a != m.p1;
                    koshu_rain(&mut self.hs(out), pos_of(m, v), cf);
                }
            }
            HsCine::Kubikake => {
                if during(cf, 0, 150).is_some() {
                    kubi_look(&mut self.hs(out), m, a, v, cf, sa, sv);
                }
            }
            HsCine::Raiden => {
                if during(cf, 0, 150).is_some() {
                    raiden_look(&mut self.hs(out), m, a, v, cf, sa, sv);
                }
                if let Some(u) = during(cf, 0, 25) {
                    let (p, q) = (pos_of(m, a), pos_of(m, v));
                    let ang = (libm::atan2((p[2] - q[2]) as f64, (p[0] - q[0]) as f64) as f32 + 0.9) + 1.9 * u;
                    self.cine_cam(q[0] + 4.4 * f_cos(ang), 1.7, q[2] + 4.4 * f_sin(ang), q[0], 1.1, q[2]);
                }
                if during(cf, 45, 90).is_some() {
                    self.hs_raiden_track(m, a, v, cf);
                }
                if during(cf, 110, 150).is_some() {
                    let q = pos_of(m, v);
                    let mut em = self.em();
                    for _ in 0..2 {
                        if em.rnd() < 0.5 {
                            let x = q[0] + em.rr(-0.4, 0.4);
                            let y = em.rr(0.3, 1.3);
                            let z = q[2] + em.rr(-0.4, 0.4);
                            crate::fx::vfx::t_blob(&mut em, x, y, z, 0.0, 0.7, 0.0, 1.1, 0.06, -0.06, 0.1, PAL_BLACK_SMOKE);
                        }
                    }
                }
            }
            HsCine::Kari => {
                if during(cf, 0, 150).is_some() {
                    let mut h = self.hs(out);
                    if sv {
                        let (jm, j) = (h.jm(v), h.kn.ji.chest);
                        kari_cuts(&mut h.c, jm, j, cf);
                    }
                    if sa {
                        kari_flick(&mut h.c, pos_of(m, a), pos_of(m, v), cf);
                    }
                }
                if let Some(u) = during(cf, 0, 25) {
                    let d = if self.portrait_p() { 5.4 } else { 3.8 };
                    self.hs_shot(m, a, 80.0, d - 0.4 * u, 0.3, 1.0, 0.7, 0.0);
                }
                if during(cf, 25, 70).is_some() {
                    self.hs_kari_orbit(m, v, cf);
                }
            }
            HsCine::KagiGari => {
                if during(cf, 0, 150).is_some() {
                    let mut h = self.hs(out);
                    let (pa, pv) = (pos_of(m, a), pos_of(m, v));
                    kg_marks(&mut h.c, pa, pv, cf);
                    let (jm, j) = (h.jm(v), h.kn.ji.chest);
                    kg_slashes(&mut h.c, jm, j, cf);
                    kg_flick(&mut h.c, pa, pv, cf);
                }
                if let Some(u) = during(cf, 0, 20) {
                    let d = if self.portrait_p() { 10.5 } else { 7.4 };
                    self.hs_lane_shot(m, a, v, d - 0.5 * u, 1.3, 1.5);
                }
                if during(cf, 20, 50).is_some() {
                    let d = if self.portrait_p() { 6.4 } else { 4.6 };
                    let g = kg_gap(m, a, v);
                    self.hs_shot(m, a, -158.0, d, 1.7, 1.2, 0.5 * g, 0.0);
                }
                if during(cf, 50, 85).is_some() {
                    self.hs_kg_orbit(m, a, v, cf);
                }
            }
            HsCine::KusariAme => {
                if during(cf, 0, 150).is_some() {
                    self.hs_ka_look(m, a, v, cf, out);
                }
                if during(cf, 25, 55).is_some() {
                    self.hs_kosa_tilt(m, a, cf);
                }
                if during(cf, 55, 100).is_some() {
                    self.hs_ka_orbit(m, v, cf);
                }
            }
            HsCine::StripStill | HsCine::LookStill | HsCine::BkLookStill => {} // (the stills have no DURING)
        }
    }
}
