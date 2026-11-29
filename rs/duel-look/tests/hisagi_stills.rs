//! Hisagi's still commands the draw key does not reach (M4a Task 9): the strips' views 1 and 2 and their let-go, the 餘電 scenes, every
//! model sheet shot and match scene, 83901 on a Hisagi P1 (its ~200 measuring rows drawing for real) and the portrait weapon close-ups,
//! each run through the frame and the draw: no panic, nothing unported, no allocation surprise is checked here (the keyed scenes do).
use duel_look::cine::Card;
use duel_look::{draw_frame, FrameOut, Scene, SceneInputs};
use duel_sim::math::deg;
use duel_sim::cpu::Search;
use duel_sim::flow::{self, NoInput};
use duel_sim::state::Match;

fn data() -> &'static duel_data::Data {
    static D: std::sync::OnceLock<&'static duel_data::Data> = std::sync::OnceLock::new();
    D.get_or_init(|| Box::leak(Box::new(duel_data::Data::embedded())))
}

fn inputs(w: u32, h: u32) -> SceneInputs {
    SceneInputs {
        width: w,
        height: h,
        density: 1.0,
        msaa: 1,
        render_scale: 1.0,
        pixel_lights: 8,
        coarse: false,
        scene_scale_cap: 1.0,
        safe_top: 0.0,
        safe_bottom: 0.0,
    }
}

/// Each command of CMDS on its own frame, then FRAMES frames, through `flow::frame`, `draw_frame` and `frame_end`; CHK sees the
/// scene and the match right after the command's `flow::frame` (its looks applied, before its draw).
fn run(sc: &mut Scene, cmds: &[i64], frames: usize, chk: &mut dyn FnMut(i64, &Scene, &Match)) -> Match {
    let (mut m, mut s) = (Match::new(data()), Search::new());
    flow::go_title(&mut m);
    let mut out = FrameOut::default();
    for &c in cmds {
        m.cmds.push_back(c);
        for i in 0..frames {
            assert!(flow::frame(&mut m, &mut s, &mut NoInput, sc, 1.0 / 60.0), "{c}: {:?}", m.unported);
            if i == 0 {
                chk(c, sc, &m);
            }
            draw_frame(sc, &mut m, 1.0 / 60.0, &mut out);
            assert!(sc.pre_out.is_none(), "{c}: the draw took the command's draws");
            flow::frame_end(&mut m, &mut s);
            assert!(sc.unported.is_none(), "{c}: {:?}", sc.unported);
        }
    }
    m
}

/// A held still's look: the white card behind him alone, a shot, lens FOV degrees.
fn still(c: i64, sc: &Scene, m: &Match, fov: f32) {
    assert_eq!((sc.cine.card, sc.cine.card_only, sc.cine.cam), (Some(Card::White), Some(m.p1), true), "{c}: the card and shot");
    assert_eq!(sc.cine.lens_fov, deg(fov), "{c}: the lens");
}

#[test]
fn unkeyed_still_commands_run() {
    let mut sc = Scene::new(data(), inputs(640, 360));
    let mut seen = Vec::new();
    let m = run(
        &mut sc,
        &[
            83560, 83943, 83944, 83945, 83964, // a ranged slot, frame 1 from views 0 / 1 / 2, let go
            83931, 83940, 83941, 83942, 83964, // the intro slot (the sealed sword, views 0-2)
            83514, 83947, 83950, 83964, // a bind slot
            83525, 83948, 83951, 83964, // UNWIND's slot
            83545, 83961, 83964, // 放電 on a hit (wrapped), frame 7
            83903, 83904, // 餘電
            83980, 83981, 83982, 83983, 83984, 83985, // the Shikai's sheet
            83986, 83987, 83988, 83989, 83990, 83991, 83992, 83993, 83994, // the Bankai's
            83000, 83901, 83010, 83901, // 83901 on a Hisagi P1, in the Shikai and the Bankai
        ],
        4,
        &mut |c, sc, m| {
            seen.push(c);
            match c {
                // a strip from views 0 / 1: held at frame 0 on the card, lens 40
                83940..=83963 if (c - 83940) % 3 < 2 => {
                    still(c, sc, m, 40.0);
                    assert!(m.cine.as_ref().is_some_and(|x| x.hold == Some(0)), "{c}: held");
                }
                // view 2: the match camera, the sim frozen
                83940..=83963 => assert!(m.cine.is_none() && m.time.hitstop >= 99_999, "{c}: frozen (100000, one frame stepped)"),
                83964 => assert!(m.cine.is_none() && m.time.hitstop == 0 && !m.cine_hold, "{c}: let go"),
                83980..=83985 => still(c, sc, m, [35.0, 35.0, 35.0, 35.0, 35.0, 40.0][(c - 83980) as usize]),
                83986..=83991 => still(c, sc, m, [35.0, 35.0, 35.0, 35.0, 40.0, 50.0][(c - 83986) as usize]),
                // 83901 on a Hisagi P1: its measuring draws wait for the frame's draw; its five lines in the match log
                83901 => {
                    assert!(sc.pre_out.as_ref().is_some_and(|o| !o.dq.is_empty()), "{c}: the measuring draws");
                    let n = seen.iter().filter(|&&x| x == 83901).count(); // (the match log keeps the earlier 83901's)
                    assert_eq!(m.log.iter().filter(|l| l.starts_with("duel hisagi look consing")).count(), 5 * n, "{c}");
                }
                _ => {}
            }
        },
    );
    assert_eq!(seen.len(), 42);
    // (not vacuous: the commands ran: the last slot and shots picked, the match Hisagi's in his Bankai)
    let st = m.hs_stills;
    assert_eq!((st.tab, st.k, st.fv, st.look_k, st.bk_look_k), (duel_sim::hisagi::stills::Tab::Bk, 45, [7, 0], 5, 5));
    assert_eq!(m.fighter.get(m.p1).unwrap().form, duel_sim::components::Form::Bankai);
}

/// On a tall screen the two sheets' weapon close-ups take `*hs-look-weapon-tall*` (lens 30, not 40), and 83902's look half leaves its
/// 63 `duel hisagi tip` lines and its measuring draws for the frame.
#[test]
fn portrait_weapon_close_ups_run() {
    let mut sc = Scene::new(data(), inputs(360, 640));
    let m = run(&mut sc, &[83985, 83990, 83902], 4, &mut |c, sc, m| match c {
        83985 | 83990 => still(c, sc, m, 30.0),
        _ => {
            assert_eq!(sc.lines.len(), 63, "{c}: the tip lines");
            assert!(sc.lines.iter().all(|l| l.starts_with("duel hisagi tip ")), "{c}");
            let o = sc.pre_out.as_ref().expect("the measuring draws");
            assert!(!o.dq.is_empty() && !o.fxa.is_empty(), "{c}: the measuring draws");
        }
    });
    assert_eq!((m.hs_stills.look_k, m.hs_stills.bk_look_k), (5, 4));
}
