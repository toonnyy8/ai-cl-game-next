//! Hisagi's still commands the draw key does not reach (M4a Task 9): the strips' views 1 and 2 and their let-go, the 餘電 scenes, every
//! model sheet shot and match scene, 83901 on a Hisagi P1 (its ~200 measuring rows drawing for real) and the portrait weapon close-ups,
//! each run through the frame and the draw: no panic, nothing unported, no allocation surprise is checked here (the keyed scenes do).
use duel_look::{draw_frame, FrameOut, Scene, SceneInputs};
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

/// Each command of CMDS on its own frame, then FRAMES frames, through `flow::frame`, `draw_frame` and `frame_end`.
fn run(sc: &mut Scene, cmds: &[i64], frames: usize) -> Match {
    let (mut m, mut s) = (Match::new(data()), Search::new());
    flow::go_title(&mut m);
    let mut out = FrameOut::default();
    for &c in cmds {
        m.cmds.push_back(c);
        for _ in 0..frames {
            assert!(flow::frame(&mut m, &mut s, &mut NoInput, sc, 1.0 / 60.0), "{c}: {:?}", m.unported);
            draw_frame(sc, &mut m, 1.0 / 60.0, &mut out);
            flow::frame_end(&mut m, &mut s);
            assert!(sc.unported.is_none(), "{c}: {:?}", sc.unported);
        }
    }
    m
}

#[test]
fn unkeyed_still_commands_run() {
    let mut sc = Scene::new(data(), inputs(640, 360));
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
    );
    // (not vacuous: the commands ran: the last slot and shots picked, the match Hisagi's in his Bankai)
    let st = m.hs_stills;
    assert_eq!((st.tab, st.k, st.fv, st.look_k, st.bk_look_k), (duel_sim::hisagi::stills::Tab::Bk, 45, [7, 0], 5, 5));
    assert_eq!(m.fighter.get(m.p1).unwrap().form, duel_sim::components::Form::Bankai);
}

#[test]
fn portrait_weapon_close_ups_run() {
    let mut sc = Scene::new(data(), inputs(360, 640));
    let m = run(&mut sc, &[83985, 83990, 83902], 4);
    assert_eq!((m.hs_stills.look_k, m.hs_stills.bk_look_k), (5, 4));
}
