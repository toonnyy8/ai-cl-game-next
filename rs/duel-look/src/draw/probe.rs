//! port: duel/lisp/debug.lisp the portrait probes' drawer half (debug 2700 / 2704): `*frame-probe*` and `*frame-counts*`,
//! FIGHTER-SCREEN-BOX, FRAME-PROBE-STEP (main.lisp GAME-FRAME's last form while the probe runs), PORTRAIT-TEST 0's and 4's look work.
//! Their lines go out as `Msg`s (plain data: nothing is formatted in a frame).
use super::camera::{self, View};
use crate::scene::Scene;
use duel_sim::cl::{max_f32, min_f32};
use duel_sim::components::Flow;
use duel_sim::ecs::Entity;
use duel_sim::screens::Msg;
use duel_sim::state::Match;

/// `*frame-probe*` and `*frame-counts*` (samples, P1 in, P2 in, both in, frames seen, the frame counter: never reset in a run).
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct FrameProbe {
    pub on: bool,
    pub counts: [i64; 6],
}

fn view(sc: &Scene) -> View {
    let i = &sc.inputs;
    View { w: i.width, h: i.height, density: i.density, safe_top: i.safe_top, safe_bottom: i.safe_bottom }
}

/// port: FIGHTER-SCREEN-BOX — x0 y0 x1 y1 (window px) of E's drawn bulk standing at P (his body's hurt cylinder + 0.25 m around,
/// 0.35 m over his head) on the camera as it stands, or None when a corner is behind the camera.
fn screen_box(sc: &Scene, e: Entity, p: [f32; 3]) -> Option<[f32; 4]> {
    let b = sc.data.bodies.get(sc.model(e)?.body)?;
    let (r, top) = (0.25 + b.hurt_r, 0.35 + b.hurt_h);
    let (mut x0, mut y0, mut x1, mut y1) = (1e9f32, 1e9f32, -1e9f32, -1e9f32);
    for dx in [-r, r] {
        for dz in [-r, r] {
            for y in [0.0, top] {
                let v = sc.world_to_screen(p[0] + dx, p[1] + y, p[2] + dz)?;
                (x0, x1, y0, y1) = (min_f32(x0, v[0]), max_f32(x1, v[0]), min_f32(y0, v[1]), max_f32(y1, v[1]));
            }
        }
    }
    Some([x0, y0, x1, y1])
}

/// port: FRAME-PROBE-STEP — once a frame after the HUD while the probe runs: every 30th battle frame of a portrait window (no
/// cinematic, not paused), whether each fighter's box sits in the arena band (at least 70 % of its width on the screen, its top under
/// P2's block, its middle over P1's). (The text floor's part: `*ui-text-min*` is never lowered here, `Msg::FrameLine`.)
pub(crate) fn step(sc: &mut Scene, m: &Match) {
    let (w, h) = (sc.inputs.width, sc.inputs.height);
    if h <= w || m.flow != Flow::Battle || m.cine.is_some() || m.paused {
        return;
    }
    sc.probe.counts[5] += 1;
    if sc.probe.counts[5] % 30 != 0 {
        return;
    }
    let bd = camera::band(&sc.draw.knobs, &view(sc));
    let (wf, hf) = (w as f32, h as f32);
    let inside = |e: Entity| {
        screen_box(sc, e, sc.drawn_pos(m, e)).is_some_and(|[x0, y0, x1, y1]| {
            min_f32(x1, wf) - max_f32(x0, 0.0) >= 0.7 * (x1 - x0) && y0 >= hf * bd.hb && 0.5 * (y0 + y1) <= hf * bd.pt
        })
    };
    let (a, b) = (inside(m.p1), inside(m.p2));
    let c = &mut sc.probe.counts;
    c[0] += 1;
    c[1] += a as i64;
    c[2] += b as i64;
    c[3] += (a && b) as i64;
}

/// port: PORTRAIT-TEST 0 (debug 2700, before the frame's camera): FRAME-PROBE-LINE when the probe already runs, else the probe on; then
/// the boxes line while P1 lives (sim places: no slow-draw swap outside the draw).
pub(crate) fn portrait_probe(sc: &mut Scene, m: &Match) {
    let (d, v) = (sc.inputs.density, view(sc));
    if sc.probe.on {
        let bd = camera::band(&sc.draw.knobs, &v);
        let c = sc.probe.counts;
        let css = [duel_sim::cl::round_f32(v.w as f32 / d), duel_sim::cl::round_f32(v.h as f32 / d)]; // ((round w (pixel-density)))
        let floor = ((11.0 * d) / 7.0).ceil() as i64; // ((ceiling (* 11 (pixel-density)) 7))
        sc.push_msg(Msg::FrameLine { w: v.w, h: v.h, css, band: [bd.hb, bd.pt], counts: [c[0], c[1], c[2], c[3]], floor });
    } else {
        sc.probe.on = true;
    }
    if !m.ents.alive(m.p1) {
        return;
    }
    let b = |e: Entity| screen_box(sc, e, duel_sim::fighter::pos_of(m, e)).map_or([0.0; 4], |x| x.map(|x| x / d));
    let boxes = [b(m.p1), b(m.p2)];
    let (cam, st) = (&sc.draw.camera, &sc.draw.cam);
    let fov = cam.fov / duel_sim::math::deg(1.0);
    sc.push_msg(Msg::FrameBoxes { boxes, fov, shift: cam.shift_y, eye: st.eye, at: st.at });
}

/// port: PORTRAIT-TEST 4 (debug 2704): 100 x %PORTRAIT-CAMERA of P at Q (`*behind-yaw*` SIM, dt 0.016, no snap) and 100 x
/// %PORTRAIT-DOLLY at the window's aspect, on the live camera state (they move `*cam-eye*` / `*cam-at*`, `*pcam*`, the anchor and the
/// lens for the frames after), then the consing line.
pub(crate) fn portrait_consing(sc: &mut Scene, p: [f32; 3], q: [f32; 3], sim: f32) {
    let v = view(sc);
    let d = &mut sc.draw;
    for _ in 0..100 {
        camera::portrait_camera(&mut d.cam, &mut d.camera, &d.knobs, p, q, sim, 0.016, false, &v);
    }
    let asp = sc.aspect();
    for _ in 0..100 {
        sc.portrait_dolly(asp);
    }
    sc.push_msg(Msg::PortraitConsing);
}
