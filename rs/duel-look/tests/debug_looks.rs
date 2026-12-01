//! M5 Task 5: the look-side debug commands (`LookEvent::DebugLook`, the kits' `KitProbe` look halves) through the frame and the draw,
//! each checked against its Lisp handler's effect: the switches and knobs they set, what the overlays add to the streams, the probes'
//! lines; no panic, nothing unported.
use duel_look::cine::Card;
use duel_look::draw::debug::Shapes;
use duel_look::{draw_frame, FrameOut, Scene, SceneInputs};
use duel_sim::cpu::Search;
use duel_sim::flow::{self, NoInput};
use duel_sim::math::deg;
use duel_sim::state::Match;

fn data() -> &'static duel_data::Data {
    static D: std::sync::OnceLock<&'static duel_data::Data> = std::sync::OnceLock::new();
    D.get_or_init(|| Box::leak(Box::new(duel_data::Data::embedded())))
}

fn inputs(w: u32, h: u32) -> SceneInputs {
    SceneInputs { width: w, height: h, density: 1.0, msaa: 1, render_scale: 1.0, pixel_lights: 8, coarse: false, scene_scale_cap: 1.0, safe_top: 0.0, safe_bottom: 0.0 }
}

/// A frame: the queued commands, the steps, the draw into OUT, the end.
fn frame(sc: &mut Scene, m: &mut Match, s: &mut Search, out: &mut FrameOut) {
    assert!(flow::frame(m, s, &mut NoInput, sc, 1.0 / 60.0), "{:?} {:?}", m.unported, m.halt);
    draw_frame(sc, m, 1.0 / 60.0, out);
    flow::frame_end(m, s);
    assert!(sc.unported.is_none(), "{:?}", sc.unported);
}

/// The commands CMDS on one frame, then one more frame; OUT holds the last.
fn send(sc: &mut Scene, m: &mut Match, s: &mut Search, out: &mut FrameOut, cmds: &[i64]) {
    m.cmds.extend(cmds.iter().copied());
    frame(sc, m, s, out);
    frame(sc, m, s, out);
}

fn battle(w: u32, h: u32) -> (Scene<'static>, Match, Search, FrameOut) {
    let (mut sc, mut m, mut s, mut out) = (Scene::new(data(), inputs(w, h)), Match::new(data()), Search::new(), FrameOut::default());
    flow::go_title(&mut m);
    send(&mut sc, &mut m, &mut s, &mut out, &[2500]); // (human Ichigo vs an idle Kenpachi)
    (sc, m, s, out)
}

/// debug.lisp 499-548: the switches and the flame knobs (88000+k `*soft-flame*` k, 88010+n `*flame-alpha*` n / 10), 2509's three-state
/// cycle, the two dead rows (2514, 2520-2599: GAME-FRAME / WEBUI-SYNC write them again before a draw), 2120+k `*no-draw*` k and 2507
/// `*hand*` (sim rows: CINE-DRAW's flag, APPLY-SETTINGS' variable), each toggled back by a second press.
#[test]
fn switches_and_knobs() {
    let (mut sc, mut m, mut s, mut out) = battle(1280, 720);
    assert_eq!((sc.draw.post.soft_flame, sc.draw.post.flame_alpha), (2, 0.8), "render.lisp's defaults");
    send(&mut sc, &mut m, &mut s, &mut out, &[2103, 2104, 2518, 88001, 88018]);
    assert!(sc.dbg.hitboxes && sc.dbg.intents && sc.dbg.still);
    assert_eq!((sc.draw.post.soft_flame, sc.draw.post.flame_alpha), (1, 0.8));
    send(&mut sc, &mut m, &mut s, &mut out, &[88000, 88010, 88020, 88003, 88014]);
    assert_eq!((sc.draw.post.soft_flame, sc.draw.post.flame_alpha), (3, 4.0 / 10.0));
    for want in [Shapes::On, Shapes::Back, Shapes::Off] {
        send(&mut sc, &mut m, &mut s, &mut out, &[2509]);
        assert_eq!(sc.dbg.shapes, want);
    }
    send(&mut sc, &mut m, &mut s, &mut out, &[2514, 2560]);
    assert_eq!(sc.draw.camera.shift_x, 0.0, "the lens shift is zeroed before the camera");
    assert!(!sc.draw.post.render_transparent);
    assert!(!m.settings.left);
    send(&mut sc, &mut m, &mut s, &mut out, &[2120, 2123, 2507]);
    assert_eq!((m.no_draw, m.settings.left), ([true, false, false, true], true));
    send(&mut sc, &mut m, &mut s, &mut out, &[2120, 2123, 2507]);
    assert_eq!((m.no_draw, m.settings.left), ([false; 4], false));
}

/// What the overlays add: 2103's rings and windows (fx-b), 2104's intents (the UI stream: P2's brain), 2509's card (the paint
/// stream; its third state the back layer and a transparent frame), 2518's card and rows; `*no-draw*` 0 drops the HUD, 1 the
/// fighters' draws (the draw queue).
#[test]
fn overlays_draw() {
    let (mut sc, mut m, mut s, mut out) = battle(1280, 720);
    let (fxb, hb, dq) = (out.fxb.len(), out.hb.len(), out.dq.len());
    send(&mut sc, &mut m, &mut s, &mut out, &[2103]);
    assert!(out.fxb.len() > fxb, "2103: the hit rings");
    send(&mut sc, &mut m, &mut s, &mut out, &[2103, 2509]);
    assert!(out.hb.len() > hb && out.hk.is_empty(), "2509: the card");
    send(&mut sc, &mut m, &mut s, &mut out, &[2509]);
    assert!(!out.hk.is_empty(), "2509 x2: the back layer");
    send(&mut sc, &mut m, &mut s, &mut out, &[2509, 2518]);
    assert!(out.hb.len() > hb && out.hk.is_empty(), "2518: the card and its rows");
    send(&mut sc, &mut m, &mut s, &mut out, &[2518, 2120]);
    assert!(out.hb.is_empty() && out.ui.is_empty(), "2120: no HUD");
    send(&mut sc, &mut m, &mut s, &mut out, &[2120, 2121]);
    assert!(out.dq.len() < dq, "2121: no fighters");
    let dq1 = out.dq.len();
    send(&mut sc, &mut m, &mut s, &mut out, &[2122]);
    assert!(out.dq.len() < dq1, "2122: no stage either");
    send(&mut sc, &mut m, &mut s, &mut out, &[2121, 2122]);
    assert_eq!(out.dq.len(), dq, "all drawn again");
    // 2104 over a CPU match: each CPU's `brain-act` in green (an idle brain's NIL prints "": nothing)
    let green = |out: &FrameOut| out.ui.chunks(8).any(|v| v[4..] == [0.5, 1.0, 0.6, 1.0]);
    let (mut sc, mut m, mut s, mut out) = (Scene::new(data(), inputs(1280, 720)), Match::new(data()), Search::new(), FrameOut::default());
    flow::go_title(&mut m);
    send(&mut sc, &mut m, &mut s, &mut out, &[2100, 2004]); // (cinematics skipped: the fight at once)
    for _ in 0..240 {
        frame(&mut sc, &mut m, &mut s, &mut out);
    }
    assert!(!green(&out));
    send(&mut sc, &mut m, &mut s, &mut out, &[2104]);
    assert!(green(&out), "2104: the intents");
    // the portrait card (3 x 4 cells) draws too
    let (mut sc, mut m, mut s, mut out) = battle(390, 844);
    send(&mut sc, &mut m, &mut s, &mut out, &[2509, 2518]);
    assert!(!out.hb.is_empty());
}

/// The kits' look halves: ken.lisp 71000 (`*reiatsu-glass*` see-through <-> opaque), FORCE-SPECIAL 65's :rung (RYOTE), ichigo.lisp
/// 74989 (`*ic-pose-ang*` + 90 mod 360), 74990+k (the pose clip at speed 0 under IC-POSE-CINE's shot), 86190+n / 86140+f (the clip
/// stills' clip and frame under IC-CLIP-CINE's white card), 86130 (the flame preview running: its DURING draws), 74906 / 74907's
/// lines, 2515's two lines.
#[test]
fn kit_probes() {
    let (mut sc, mut m, mut s, mut out) = battle(1280, 720);
    let g0 = sc.fx.knobs.glass;
    assert_eq!(g0, [3, 3, 2, 2, 3]);
    send(&mut sc, &mut m, &mut s, &mut out, &[71000]);
    assert_eq!(sc.fx.knobs.glass, [0; 5]);
    send(&mut sc, &mut m, &mut s, &mut out, &[71000, 2365]);
    assert_eq!(sc.fx.knobs.glass, g0);
    assert!(sc.words.iter().any(|w| w.text == "RYOTE"), "65's :rung in his Shikai");
    sc.lines.clear();
    m.cmds.extend([2515]);
    frame(&mut sc, &mut m, &mut s, &mut out);
    assert_eq!(sc.lines.len(), 2, "{:?}", sc.lines);
    assert!(sc.lines[0].starts_with("webhud consing (100 calls, B): sync 0,") && sc.lines[1].starts_with("webhud stake P1 "));
    send(&mut sc, &mut m, &mut s, &mut out, &[74989, 74989, 74989, 74989, 74989]);
    // ((mod (+ ang 90.0) 360.0)) five times from 30: CL MOD's 480 -> 120.000015 (ECL floor2's p*y - q*y, duel_sim::cl::mod_f32)
    let want = (0..5).fold(30.0f32, |a, _| duel_sim::cl::mod_f32(a + 90.0, 360.0));
    assert_eq!((sc.dbg.ic.pose_ang, want), (want, 120.000015));
    send(&mut sc, &mut m, &mut s, &mut out, &[74995]);
    assert_eq!(sc.cine.lens_fov, deg(42.0), "IC-POSE-CINE's lens");
    let md = sc.model(m.p1).unwrap();
    assert!(md.anim.clip.is_some_and(|c| std::ptr::eq(c, &data().clips["ic-k-cut"])) && md.anim.speed == 0.0, "74995: K-CUT, held");
    send(&mut sc, &mut m, &mut s, &mut out, &[86193, 86152]);
    assert_eq!((sc.dbg.ic.clip_test, sc.dbg.ic.clip_t), ("ic-k-cut", 12));
    assert_eq!(sc.cine.card, Some(Card::White));
    send(&mut sc, &mut m, &mut s, &mut out, &[86130]);
    let ft0 = out.ft.len(); // (the loop's frame 1: nothing gathered yet)
    for _ in 0..30 {
        frame(&mut sc, &mut m, &mut s, &mut out); // (the loop's frames 14+: the Getsuga thrown)
    }
    assert!(out.ft.len() > ft0, "the Getsuga's flame sheets (toon stream)");
    // 74906 / 74907's lines are the sim's log-msg lines (m.log), in the commands' order
    m.log.clear();
    m.cmds.extend([74000, 74906, 74907]);
    frame(&mut sc, &mut m, &mut s, &mut out);
    let l: Vec<&str> = m.log.iter().map(String::as_str).filter(|l| l.contains("consing")).collect();
    assert_eq!(
        l,
        ["duel ichigo look consing (10 calls, B): pose 0, draw 0, draw K1 hit 0, draw RANGETSU hit 0", "duel ichigo hud consing (10 calls, B): tag 0, deck 0"]
    );
}
