//! port: duel/lisp/debug.lisp's look-only commands (`LookEvent::DebugLook`, duel-sim `debug::ranges::LOOK_RANGES`) and the overlays
//! they switch: DRAW-HITBOXES (2103), DEBUG-HUD's intents (2104), lhud-shapes.lisp's card (2509), lhud-battle.lisp's legibility card
//! and its demo rows (2518), render.lisp's `*soft-flame*` / `*flame-alpha*` (88000-88003, 88010-88020), and the consing probes (2328,
//! 2329, 2390, 2391, 2515, 2519; ken.lisp GRIP-DRIFT-CHECK 2392): `consing`.
//!
//! Two rows are dead in the frozen game and stay so: 2514 `*scene-transparent*` (WEBUI-SYNC sets it again in FLOW-UPDATE before any
//! draw reads it) and 2520-2599 `(camera-shift-x *camera*)` (GAME-FRAME zeroes it before the camera; only MENU-CAMERA's SELECT framing
//! shifts it). A debug command runs before GAME-FRAME (RUN-FRAME), so neither write is ever drawn: their arms do nothing.
use super::FrameOut;
use crate::fx::shapes::fx_line;
use crate::fx::{Ctx, Mode};
use crate::scene::Scene;
use duel_sim::components::{Flow, Phase, State};
use duel_sim::math::{fwd_x, fwd_z};
use duel_sim::state::Match;

/// debug.lisp's look switches: `*hitboxes*`, `*intents*`, lhud-shapes.lisp `*lhud-shapes*`, lhud-battle.lisp `*lhud-still*`.
#[derive(Clone, Copy, Debug, Default)]
pub struct Dbg {
    pub hitboxes: bool,
    pub intents: bool,
    pub shapes: Shapes,
    pub still: bool,
    /// Ichigo's debug look globals (`ichigo_probe`).
    pub ic: IcDbg,
}

/// `*lhud-shapes*`: NIL, T the shapes card, :BACK the card on a transparent frame.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Shapes {
    #[default]
    Off,
    On,
    Back,
}

/// The look half of debug command CODE (a `LOOK_RANGES` row's whole handler), applied where the frame's other immediate looks are.
pub(crate) fn apply(sc: &mut Scene, m: &Match, code: i64) {
    match code {
        2103 => sc.dbg.hitboxes = !sc.dbg.hitboxes,
        2104 => sc.dbg.intents = !sc.dbg.intents,
        // (case *lhud-shapes* ((nil) t) ((t) :back) (t nil))
        2509 => sc.dbg.shapes = match sc.dbg.shapes {
            Shapes::Off => Shapes::On,
            Shapes::On => Shapes::Back,
            Shapes::Back => Shapes::Off,
        },
        2518 => sc.dbg.still = !sc.dbg.still,
        88000..=88003 => sc.draw.post.soft_flame = (code - 88000) as usize, // (setf *soft-flame* (- c 88000))
        88010..=88020 => sc.draw.post.flame_alpha = (code - 88010) as f32 / 10.0, // ((/ (i->f (- c 88010)) 10f0))
        2514 | 2520..=2599 => {} // ponytail: dead in the frozen game (the module's header)
        _ => crate::draw::consing::probe(sc, m, code),
    }
}

/// port: engine/lisp/fx.lisp DRAW-CIRCLE — a horizontal circle of radius R at (X Y Z) in (R G B) as SEGMENTS FX-LINEs (its angles and
/// points doubles, `pi` being one).
#[allow(clippy::too_many_arguments)]
pub(crate) fn draw_circle(c: &mut Ctx, x: f32, y: f32, z: f32, r: f32, rgb: [f32; 3], segments: usize, width: f32, alpha: f32) {
    let step = (2.0 * std::f64::consts::PI) / segments as f64;
    for i in 0..segments {
        let (a0, a1) = (i as f64 * step, (i + 1) as f64 * step);
        let p = |a: f64| [(x as f64 + r as f64 * libm::sin(a)) as f32, y, (z as f64 + r as f64 * libm::cos(a)) as f32];
        fx_line(c, p(a0), p(a1), width, rgb[0], rgb[1], rgb[2], alpha, Mode::Add, width, alpha);
    }
}

/// port: engine/lisp/fx.lisp DRAW-VOL (no target point: DRAW-HITBOXES gives none) — attack volume V of an attacker whose feet are at
/// (AX AY AZ) facing YAW, outlined in red: an ARC's two rims and edges, a CAP's thick line, an SPH's circle (a TSPH needs the target).
fn draw_vol(c: &mut Ctx, v: &[f32; 6], ax: f32, ay: f32, az: f32, yaw: f32) {
    let (fx, fz) = (fwd_x(yaw), fwd_z(yaw));
    let line = |c: &mut Ctx, p0: [f32; 3], p1: [f32; 3]| fx_line(c, p0, p1, 0.015, 1.0, 0.2, 0.2, 0.9, Mode::Add, 0.015, 0.9);
    match duel_sim::cl::round_f32(v[0]) {
        0 => {
            let (r, half) = (v[1], v[2]);
            for hy in [v[3], v[4]] {
                let y = ay + hy;
                let n = 12;
                for i in 0..n {
                    let t0 = yaw + -half + ((2.0 * half) / n as f32) * i as f32;
                    let t1 = t0 + (2.0 * half) / n as f32;
                    use duel_sim::math::{f_cos, f_sin};
                    line(c, [ax - r * f_sin(t0), y, az - r * f_cos(t0)], [ax - r * f_sin(t1), y, az - r * f_cos(t1)]);
                }
                if half < 3.1 {
                    use duel_sim::math::{f_cos, f_sin};
                    line(c, [ax, y, az], [ax - r * f_sin(yaw + half), y, az - r * f_cos(yaw + half)]);
                    line(c, [ax, y, az], [ax - r * f_sin(yaw - half), y, az - r * f_cos(yaw - half)]);
                }
            }
        }
        1 => {
            let y = ay + v[3];
            fx_line(c, [ax + fx * v[1], y, az + fz * v[1]], [ax + fx * v[2], y, az + fz * v[2]], v[4], 1.0, 0.2, 0.2, 0.25, Mode::Add, v[4], 0.25);
        }
        2 => draw_circle(c, ax + fx * v[1], ay + v[2], az + fz * v[1], v[3], [1.0, 0.2, 0.2], 16, 0.012, 0.8),
        _ => {} // (3, a TSPH: only around a target point)
    }
}

/// port: debug.lisp DRAW-HITBOXES (debug 2103, DRAW-SCENE after CINE-DRAW) — each fighter's hurt cylinder as two green rings, an open
/// melee window's volumes in red with a reach line, a live hazard's hit ring in orange; at the places this frame draws (SLOW-DRAW's).
pub(crate) fn draw_hitboxes(sc: &mut Scene, m: &Match, out: &mut FrameOut) {
    let d = &sc.draw;
    let mut c = Ctx { out, cam: &d.camera, cos: &mut sc.cos, fx: &mut sc.fx, clock: d.post.fx_clock };
    let ring = |c: &mut Ctx, x: f32, y: f32, z: f32, r: f32, rgb: [f32; 3]| draw_circle(c, x, y, z, r, rgb, 12, 0.015, 0.9);
    for e in [m.p1, m.p2] {
        let p = sc.slow.at.iter().find(|a| a.0 == e).map_or_else(|| duel_sim::fighter::pos_of(m, e), |a| [a.1[0], a.1[1], a.1[2]]);
        let yaw = sc.slow.at.iter().find(|a| a.0 == e).map_or_else(|| duel_sim::fighter::yaw_of(m, e), |a| a.1[3]);
        let body = &sc.data.bodies[sc.models.iter().find(|x| x.e == e).expect("a fighter's model").body];
        ring(&mut c, p[0], 0.05 + p[1], p[2], body.hurt_r, [0.2, 1.0, 0.3]);
        ring(&mut c, p[0], p[1] + body.hurt_h, p[2], body.hurt_r, [0.2, 1.0, 0.3]);
        let f = m.fighter.get(e).expect("a fighter");
        let Some(id) = f.mv.filter(|_| f.state == State::Move && f.phase == Some(Phase::Main)) else { continue };
        let mv = duel_sim::fighter::mv(m, id);
        for w in mv.hits.iter().filter(|w| w.from as i64 <= f.sf && f.sf < w.to as i64) {
            let r = mv.reach;
            fx_line(&mut c, [p[0], 1.0, p[2]], [p[0] + r * fwd_x(yaw), 1.0, p[2] + r * fwd_z(yaw)], 0.04, 1.0, 0.1, 0.1, 1.0, Mode::Add, 0.04, 1.0);
            for v in &w.vols {
                draw_vol(&mut c, v, p[0], p[1], p[2], yaw);
            }
        }
    }
    for s in 0..m.ents.top {
        let Some(h) = m.ents.at(s) else { continue };
        let Some(hz) = m.hazard.get(h) else { continue };
        if hz.hw.is_some() {
            let (x, z) = sc.slow.at.iter().find(|a| a.0 == h).map_or((hz.x, hz.z), |a| (a.1[0], a.1[2]));
            ring(&mut c, x, 1.0, z, f32::max(0.3, hz.size), [1.0, 0.6, 0.1]);
        }
    }
}

/// port: debug.lisp DEBUG-HUD (HUD-DRAW's last form; its TURBO line never draws: turbo skips HUD-DRAW) — debug 2104's intents: in a
/// battle, each CPU's current action (`brain-act`, printed as `~a`: a keyword without its colon) centred over his head (2.7 m), at the
/// UI scale, in green with a shadow.
pub(crate) fn debug_hud(sc: &Scene, m: &Match, out: &mut FrameOut) {
    if !(sc.dbg.intents && m.flow == Flow::Battle) {
        return;
    }
    let i = sc.inputs;
    let s = crate::canvas::ui_scale(i.width, i.height, i.density) as u32;
    for e in [m.p1, m.p2] {
        let Some(b) = m.fighter.get(e).and_then(|f| f.brain.as_ref()) else { continue };
        let p = sc.drawn_pos(m, e);
        let Some(v) = sc.world_to_screen(p[0], 2.7, p[2]) else { continue };
        let txt = b.act.map_or("", |a| a.0.trim_start_matches(':'));
        let lw = (txt.len() as u32 * 6 * s).saturating_sub(s); // ((max 0 (- (* n +glyph-w+ s) s)))
        let cx = duel_sim::cl::round_f32(v[0] - lw as f32 / 2.0) as f32; // ((round (- x (/ lw 2))))
        crate::canvas::ui_text(&mut out.ui, txt, cx, v[1], s, [0.5, 1.0, 0.6, 1.0], true);
    }
}

// ---------------------------------------------------------------- the kits' debug commands' look halves (`LookEvent::KitProbe`)

/// The look half of Kenpachi's debug command CODE: ken.lisp KEN-DEBUG 71000 (`*reiatsu-glass*`: his reiatsu opaque <-> see-through)
/// and debug.lisp FORCE-SPECIAL 65's `(emit :rung *p1* t)` (feedback.lisp :rung, a cup up the old NOME ladder: in his Shikai the
/// TIER-UP sound and RYOTE; the :nomihose branch needs a form no kit has since the cups left).
pub(crate) fn ken_probe(sc: &mut Scene, m: &Match, code: i64) {
    match code {
        71000 => {
            let g = &mut sc.fx.knobs.glass; // (:reiatsu :nozarashi :nomihose :oni :oni-ink)
            *g = if g[2] == 0 { [3, 3, 2, 2, 3] } else { [0; 5] };
        }
        _ => {
            let e = m.p1;
            sc.sfx_on(m, "tier-up", e, 1.0, 1.0);
            let side = m.fighter.get(e).map_or(0, |f| f.side as i32);
            sc.announce("RYOTE", None, [1.0, 0.85, 0.25, 1.0], 0.8, true, Some(side));
        }
    }
}

/// ichigo.lisp / ichigo-look.lisp's debug look globals: `*ic-pose-ang*` (the pose and clip stills' camera angle round P1), `*ic-clip-test*`
/// (NIL: the stance) and `*ic-clip-t*` (the clip stills' clip and held frame).
#[derive(Clone, Copy, Debug)]
pub struct IcDbg {
    pub pose_ang: f32,
    pub clip_test: &'static str,
    pub clip_t: i64,
}

impl Default for IcDbg {
    fn default() -> Self {
        IcDbg { pose_ang: 30.0, clip_test: "ic-k-jab", clip_t: 0 }
    }
}

/// The look half of Ichigo's debug command CODE (ichigo.lisp ICHIGO-DEBUG / ICHIGO-SUB-DEBUG): 74906 ICHIGO-LOOK-CONS-CHECK, 74907
/// ICHIGO-HUD-CONS-CHECK's line (after the sim's ICHIGO-TEST 7), 74989 the pose camera turned 90 deg, 74990+k ICHIGO-POSE's clip,
/// 86140+f the clip stills' frame, 86190+n their clip.
pub(crate) fn ichigo_probe(sc: &mut Scene, m: &Match, code: i64) {
    match code {
        74906 | 74907 => {
            let mut pre = sc.pre_out.take().unwrap_or_default();
            if code == 74906 {
                ichigo_look_cons(sc, m, &mut pre);
            } else {
                // ((ichigo-hud-tag e) and (ichigo-deck e 200f0 200f0 1f0), 10 calls each: the tag is a read)
                for _ in 0..10 {
                    crate::draw::ichigo::deck(&mut pre.ui, m, m.p1, 200.0, 200.0, 1.0);
                }
                sc.lines.push("duel ichigo hud consing (10 calls, B): tag 0, deck 0".into());
            }
            pre.dq.reserve(crate::draw::frame::DQ_RESERVE); // (the frame's own draws follow in this queue)
            sc.pre_out = Some(pre);
        }
        74989 => sc.dbg.ic.pose_ang = duel_sim::cl::mod_f32(sc.dbg.ic.pose_ang + 90.0, 360.0),
        74990..=74999 => {
            // (play-clip *p1* clip :blend 0 :time tm :speed 0.0), after IC-POSE-CINE started
            let row = &sc.data.tuning["*ICHIGO-POSES*"][(code - 74990) as usize];
            let (clip, tm) = (row[1].as_str().expect("a clip"), row[2].as_f64().expect("a time") as f32);
            sc.clip(m, m.p1, clip, 0.0, 0.0, tm);
        }
        86140..=86189 => sc.dbg.ic.clip_t = code - 86140,
        _ => {
            const CLIPS: [&str; 8] = ["ic-k-jab", "ic-k-back", "ic-k-wrap-j", "ic-k-cut", "ic-k-uchi", "ic-k-f1", "ic-k-f2", "ic-k-f3"];
            sc.dbg.ic.clip_test = CLIPS.get((code - 86190) as usize).copied().unwrap_or(""); // (NTH past the list: NIL, the stance)
        }
    }
}

/// port: ichigo-look.lisp ICHIGO-LOOK-CONS-CHECK (debug 74906) — 10 calls each of ICHIGO-CLOAK-POSE and ICHIGO-DRAW (dt 0.016) on P1
/// standing, then ICHIGO-DRAW with him frozen in K1's and RANGETSU's first hit frame (his fighter put back after: here a copy of the
/// match), into OUT; its line (every count 0).
fn ichigo_look_cons(sc: &mut Scene, m: &Match, out: &mut FrameOut) {
    let e = m.p1;
    let side = m.fighter.get(e).map_or(0, |f| f.side as usize);
    let sides = crate::draw::fighter::Sides::of(sc, m);
    let at = |name: &str| {
        let mut mc = m.clone();
        let x = duel_sim::kit::find_move(m.data, name).expect("an Ichigo move");
        let id = duel_sim::fighter::id_of(m, x);
        let f = mc.fighter.get_mut(e).expect("P1");
        (f.state, f.mv, f.phase, f.sf) = (State::Move, Some(id), Some(Phase::Main), x.hits[0].from as i64);
        mc
    };
    let (k1, rg) = (at("ic-k1"), at("ic-tsuki-j"));
    let Scene { draw, cos, fx, fl, models, data, .. } = sc;
    let mi = models.iter().position(|x| x.e == e).expect("P1's model");
    for _ in 0..10 {
        crate::draw::ichigo::cloak_pose(&mut models[mi].joints, &mut fl.kits.ic, side, draw.post.fx_clock);
    }
    for mc in [m, &k1, &rg] {
        for _ in 0..10 {
            let mut c = Ctx { out: &mut *out, cam: &draw.camera, cos: &mut *cos, fx: &mut *fx, clock: draw.post.fx_clock };
            let shake = (&mut draw.cam.shake, draw.knobs.shake_mult);
            crate::draw::ichigo::ichigo_draw(&mut c, shake, mc, e, &sides, &models[mi], &mut fl.kits.ic, &fl.kn, data, 0.016);
        }
    }
    sc.lines.push("duel ichigo look consing (10 calls, B): pose 0, draw 0, draw K1 hit 0, draw RANGETSU hit 0".into());
}
