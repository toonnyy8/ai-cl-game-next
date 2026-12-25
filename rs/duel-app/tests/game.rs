//! M3a Task 10: the game loop's Review Focus 3 and 5 (docs/bevy/M3A_NOTES.md §10).
use duel_app::game::{Game, Start};
use duel_app::input::Keyboard;
use duel_data::Data;
use duel_look::{FrameOut, SceneInputs};
use duel_sim::components::Character;
use duel_sim::cpu::Search;
use duel_sim::look::NoLook;
use duel_sim::state::Match;
use duel_sim::{cine, flow};

fn data() -> &'static Data {
    static D: std::sync::OnceLock<Data> = std::sync::OnceLock::new();
    D.get_or_init(Data::embedded)
}

fn inputs() -> SceneInputs {
    SceneInputs { width: 640, height: 360, density: 1.0, msaa: 4, render_scale: 1.0, pixel_lights: 8, coarse: false, scene_scale_cap: 1.0, safe_top: 0.0, safe_bottom: 0.0 }
}

/// Both fighters' places and facings, bit for bit.
fn actors(m: &Match) -> [u32; 8] {
    let t = |e| m.transform.get(e).expect("a fighter");
    let (a, b) = (t(m.p1), t(m.p2));
    [a.pos[0], a.pos[1], a.pos[2], a.yaw, b.pos[0], b.pos[1], b.pos[2], b.yaw].map(f32::to_bits)
}

/// Review Focus 3 (DIVERGENCES §1): a played Kikon's DURING forms move the actors once per rendered frame, after the frame's steps, so
/// the game loop must run CINE-DRAW once a frame, at any rate. Kenpachi's Bankai 狂嵐 Kikon (debug 84096: the victim blown away, KE-KK-AT
/// over cine frames 108-130) at dt 1/120 (a step every other frame) and 1/30 (two steps a frame): the page's `Game::frame` (draw_frame's
/// CINE-DRAW through the Scene) moves the actors as a hand loop of flow::frame, one `cine::cine_draw` and frame_end does, on every
/// frame. The forms set places from the cinematic frame (absolute, so a second call in one frame repeats the first; what the rate
/// changes is which cinematic frames get drawn: every one at 1/120, every second at 1/30). The mutation shows the window exercises
/// them: with no CINE-DRAW the victim stays where the steps put him.
#[test]
fn cine_draw_per_rendered_frame() {
    // a hand loop: per frame flow::frame, DRAWS CINE-DRAWs (unless turbo, as DRAW-SCENE), frame_end
    struct Hand {
        m: Match,
        s: Search,
        kb: Keyboard,
        draws: usize,
    }
    impl Hand {
        fn new(draws: usize) -> Hand {
            let mut m = Match::new(data());
            flow::go_title(&mut m);
            m.cmds.push_back(84096);
            Hand { m, s: Search::new(), kb: Keyboard::new(data()), draws }
        }
        fn frame(&mut self, rdt: f32) {
            assert!(flow::frame(&mut self.m, &mut self.s, &mut self.kb, &mut NoLook, rdt));
            for _ in 0..self.draws {
                if !self.m.turbo {
                    cine::cine_draw(&mut self.m, &mut NoLook);
                }
            }
            flow::frame_end(&mut self.m, &mut self.s);
        }
    }
    for rdt in [1.0f32 / 120.0, 1.0 / 30.0] {
        let mut g = Game::new(data(), inputs());
        let mut out = FrameOut::default();
        g.queue_cmd(84096);
        let (mut one, mut none) = (Hand::new(1), Hand::new(0));
        let (mut in_cine, mut differ_none) = (0, false);
        for f in 1..=(8.0 / rdt) as i64 {
            assert!(g.frame(&mut out, rdt), "{:?}", g.stopped);
            one.frame(rdt);
            none.frame(rdt);
            assert_eq!(actors(&g.m), actors(&one.m), "dt {rdt}: frame {f}: the page's actors against one CINE-DRAW a frame");
            differ_none |= actors(&none.m) != actors(&one.m);
            in_cine += g.m.cine.is_some() as i64;
        }
        assert!(in_cine > 60, "dt {rdt}: the Kikon played ({in_cine} frames)");
        assert!(differ_none, "dt {rdt}: without CINE-DRAW the actors differ (the DURING forms ran in this window)");
    }
}

/// The user's ruling of 2026-12-02 (「照建議」, M5_NOTES §11.6 q4; `Rulings::cine_during_per_step`): at a steady frame rate (every
/// cinematic frame drawn) the ruled page draws what the key's draws, frame for frame: Kenpachi's five Kikons whose DURING forms move the
/// actors (84094 S-1, 84095 S-2, 84096 狂嵐, 84097 斬壞, 84006 鈴), a page with the rulings off and one with `Rulings::ALL`, at dt 1/60 and
/// 1/120: both fighters' places and facings and every buffer `draw_frame` fills, bit for bit, on every frame. (Where frames are dropped
/// or a frame runs two steps, the key's match follows the frames drawn and the ruled one does not: duel-sim tests/ken.rs
/// `kikon_during_per_step_when_ruled`.)
#[test]
fn ruled_kikon_draws_as_the_key_at_a_steady_rate() {
    let bits = |o: &FrameOut| {
        let mut v: Vec<u32> = Vec::new();
        for s in [&o.fu[..], &o.p[..], &o.fxa, &o.fxb, &o.ui, &o.ft, &o.hb, &o.hk] {
            v.push(s.len() as u32);
            v.extend(s.iter().map(|x| x.to_bits()));
        }
        v.push(o.dq.len() as u32);
        v.extend(o.dq.iter().flatten().map(|x| x.to_bits()));
        v
    };
    for rdt in [1.0f32 / 60.0, 1.0 / 120.0] {
        for cmd in [84094, 84095, 84096, 84097, 84006] {
            let (mut key, mut ruled) = (Game::new(data(), inputs()), Game::new(data(), inputs()));
            ruled.m.rulings = duel_sim::state::Rulings::ALL;
            let (mut ok, mut or) = (FrameOut::default(), FrameOut::default());
            let mut in_cine = 0;
            for g in [&mut key, &mut ruled] {
                g.queue_cmd(cmd);
            }
            for f in 1..=(7.0 / rdt) as i64 {
                assert!(key.frame(&mut ok, rdt) && ruled.frame(&mut or, rdt));
                assert_eq!(actors(&key.m), actors(&ruled.m), "{cmd} dt {rdt}: frame {f}: the actors");
                assert!(bits(&ok) == bits(&or), "{cmd} dt {rdt}: frame {f}: the drawn frame");
                in_cine += key.m.cine.is_some() as i64;
            }
            assert!(in_cine > 60, "{cmd} dt {rdt}: the Kikon played ({in_cine} frames)");
        }
    }
}

/// Review Focus 5 (M5-R4 a, M5 Task 9): a Lisp error stops the page as the frozen RUN-FRAME's HANDLER-CASE and SHOW-FATAL do. 2809 on the
/// title (PRACTICE-DUMMY! on the title's P2, which has no brain: `(setf (brain-off nil) …)`) halts the frame that runs it: the frame
/// returns false, draws nothing (no `draw_frame`, no `frame_end`: OUT stays as the frame before left it), its lines and sounds are the
/// handler's alone (`debug cmd 2809`, none of the frame before), `stopped` names the error,
/// and the page's fatal overlay reads SHOW-FATAL's `game-frame: <condition>`; every later frame does nothing. (Until M5 Task 9 the page
/// drew a STOPPED line for an unported path; until M5 Task 4 the probe was an unported debug int, until M4b Task 6 `?p2=yamamoto`.)
#[test]
fn halt_surfaces_on_page() {
    let mut g = Game::new(data(), inputs());
    let mut out = FrameOut::default();
    for f in 1..=30 {
        assert!(g.frame(&mut out, flow::raw_dt(f)), "{:?}", g.stopped);
    }
    assert!(!out.dq.is_empty(), "the title draws its fighters");
    let n = g.m.frame_n;
    g.queue_cmd(2809);
    out.dq.clear(); // (a frame that draws fills it again)
    assert!(!g.frame(&mut out, flow::raw_dt(31)));
    assert_eq!(g.stopped, Some(duel_sim::practice::NO_BRAIN));
    assert_eq!(
        duel_app::game::fatal_text(g.stopped.unwrap()),
        "game-frame: In function STRUCTURE-SET, the value of the first argument is  NILwhich is not of the expected type BRAIN"
    );
    assert!(out.dq.is_empty(), "the halted frame draws nothing");
    // (the page prints this frame's lines and plays its sounds after it: DEBUG-COMMAND's `debug cmd 2809`, made before the handler ran,
    // and nothing of the frame before; SCREEN-FX-UPDATE and the rest of GAME-FRAME never ran)
    let msgs: Vec<String> = g.sc.msgs.iter().map(|x| x.text(&g.m)).collect();
    assert_eq!((msgs, g.sc.sounds.len(), g.sc.lines.len()), (vec!["debug cmd 2809".to_string()], 0, 0));
    for _ in 0..10 {
        assert!(!g.frame(&mut out, 1.0 / 60.0));
    }
    assert_eq!((g.m.frame_n, out.dq.is_empty(), g.stopped), (n + 1, true, Some(duel_sim::practice::NO_BRAIN)));
}

/// The rematch on the real path: a VS CPU match on a 3 s timer runs to TIME-UP's cinematic and GO-RESULTS, an Enter before 2.5 s of
/// RESULTS does nothing (RESULTS' masher guard), one after plays the same pairing again from its intro with a new seed (REMATCH).
#[test]
fn rematch_after_the_match_ends() {
    use duel_sim::components::Flow;
    use duel_sim::screens::sc;
    let mut g = Game::new(data(), inputs());
    let mut out = FrameOut::default();
    std::sync::Arc::make_mut(&mut g.m.knobs).match_seconds = 3;
    g.start = Some(Start::default());
    g.kb.deck.keys.now_ms = 1000.0;
    let mut f = 0;
    while g.m.flow != Flow::Results {
        f += 1;
        assert!(g.frame(&mut out, flow::raw_dt(f)), "{:?}", g.stopped);
        assert!(f < 60 * 60, "never reached RESULTS");
    }
    assert_eq!(g.m.match_seed, 1000);
    let enter = |g: &mut Game, f: i64, out: &mut FrameOut| {
        g.key(sc::RETURN, true);
        let ok = g.frame(out, flow::raw_dt(f));
        g.key(sc::RETURN, false);
        ok
    };
    f += 1;
    enter(&mut g, f, &mut out);
    assert_eq!(g.m.flow, Flow::Results, "an Enter at once does nothing");
    while g.m.ft <= 2.5 {
        f += 1;
        g.frame(&mut out, flow::raw_dt(f));
    }
    (g.kb.deck.keys.now_ms, f) = (77777.0, f + 1);
    assert!(enter(&mut g, f, &mut out));
    assert_eq!((g.m.flow, g.m.match_seed, g.m.picks), (Flow::Intro, 77777, [Character::Kenpachi, Character::Ichigo]));
}

/// Ruling R31 (DIVERGENCES §1, M3A_NOTES §11): a human's held keys reach a CPU's full-sim rollouts through the keyboard. Debug 2501
/// (human Kenpachi vs an idle NORMAL Ichigo, seed 1) then 2105 (the CPU's brain on), as page-log-check row 3 sends them, with W held
/// from the start; the frames run until the CPU's jobs have rolled out (`*mc-full-stats*`' rollouts). The keyboard is the page's own
/// `Keyboard` behind a counting wrapper (`Game::frame` hands the same `&mut Keyboard` to `flow::frame`): every P1 read inside a rollout
/// goes through `Keyboard::rollout_read` and leaves W on the stand-in's vpad (the stick straight up). With `rollout_read` emptied (the
/// mutation, checked and reverted) only the first of the 54 reads still shows W (the live vpad's copy) and the test fails.
#[test]
fn rollout_reads_the_held_keys() {
    use duel_sim::flow::PilotInput;
    struct Counting {
        kb: Keyboard,
        reads: u64,
        held_seen: u64,
    }
    impl duel_sim::screens::ScreenInput for Counting {}
    impl PilotInput for Counting {
        fn read(&mut self, m: &mut Match, side: usize) {
            self.kb.read(m, side);
        }
        fn step_end(&mut self, m: &mut Match, s: &mut Search) {
            self.kb.step_end(m, s);
        }
        fn rollout_read(&mut self, m: &mut Match, side: usize) {
            self.kb.rollout_read(m, side);
            if side == 0 {
                self.reads += 1;
                let vp = &m.pilot.get(m.p1).expect("P1's pilot in the rollout").vpad;
                self.held_seen += ((vp.sx, vp.sy) == (0.0, 1.0)) as u64;
            }
        }
    }
    let mut m = Match::new(data());
    let mut s = Search::new();
    flow::go_title(&mut m);
    m.cmds.extend([2501, 2105]);
    let mut kb = Counting { kb: Keyboard::new(data()), reads: 0, held_seen: 0 };
    kb.kb.deck.keys.key(duel_sim::screens::sc::W, true);
    let mut f = 0;
    while s.mc_stats[1] == 0 && f < 8000 {
        f += 1;
        assert!(flow::frame(&mut m, &mut s, &mut kb, &mut NoLook, flow::raw_dt(f)), "stopped: {:?}", m.fatal);
        flow::frame_end(&mut m, &mut s);
    }
    println!("first rollout by frame {f} (match tick {}): {} rollouts, {} P1 reads inside them, {} with W on the vpad", m.match_tick, s.mc_stats[1], kb.reads, kb.held_seen);
    assert!(s.mc_stats[1] > 0, "a rollout ran ({f} frames)");
    assert!(m.mode == duel_sim::state::Mode::VsCpu && kb.reads > 0, "the human's device was read inside the rollouts");
    assert_eq!(kb.held_seen, kb.reads, "every P1 read inside a rollout left the held W on the vpad");
}

/// page-log-check's row 9 / row 12 script natively: CMDS at their virtual seconds, then row 9's 7 key rounds, 3600 frames as run.mjs
/// drives the page (below); the game, its log lines and the match tick of the first full-sim rollout.
fn drive_key_rounds(cmds: &[(f64, i64)]) -> (Game, Vec<String>, Option<i64>) {
    use duel_sim::screens::sc;
    const SHIFT: u16 = 225; // (SDL_SCANCODE_LSHIFT: input.rs)
    let mut ev: Vec<(f64, u16, bool)> = Vec::new(); // (virtual s, scancode, down)
    let tap = |ev: &mut Vec<(f64, u16, bool)>, t: f64, k| ev.extend([(t, k, true), (t + 0.05, k, false)]);
    for c in 0..7 {
        let b = 2.0 + 8.0 * c as f64;
        ev.push((b, sc::W, true));
        tap(&mut ev, b + 1.0, sc::J);
        tap(&mut ev, b + 1.6, sc::J);
        ev.push((b + 3.0, sc::W, false));
        ev.push((b + 3.2, SHIFT, true));
        tap(&mut ev, b + 3.3, sc::J);
        ev.push((b + 3.6, SHIFT, false));
        ev.push((b + 4.0, sc::A, true));
        ev.push((b + 6.0, sc::A, false));
        tap(&mut ev, b + 6.3, sc::SPACE);
    }
    ev.sort_by(|a, b| a.0.total_cmp(&b.0)); // (run.mjs's stable sort by time)
    let mut g = Game::new(data(), inputs());
    (g.title_catch_up, g.log, g.kb.hash_log) = (true, true, true);
    let mut out = FrameOut::default();
    let dt = 16.666667f64;
    let due = |t: f64, frame: i64| ((t * 1000.0 + 1e-6) / dt).floor() as i64 == frame - 1;
    let (mut vt, mut lines, mut first) = (0.0f64, Vec::new(), None);
    for frame in 1..=3600i64 {
        vt += dt;
        if frame < 15 {
            continue;
        }
        for &(t, c) in cmds {
            if due(t, frame) {
                g.queue_cmd(c);
            }
        }
        for &(_, k, d) in ev.iter().filter(|e| due(e.0, frame)) {
            g.key(k, d);
        }
        let n = g.refresh(frame as u64, vt);
        for i in 1..=n {
            let rdt = g.rdt_of(vt, i, n);
            assert!(g.frame(&mut out, rdt), "{:?}", g.stopped);
            lines.append(&mut g.m.log);
        }
        if first.is_none() && g.s.mc_stats[1] > 0 {
            first = Some(g.m.match_tick);
        }
    }
    (g, lines, first)
}

/// tools/port/page-log-check.sh row 9 (ruling R31's page-side check): its script (debug 2501 at virtual 1.0 s, 2105 at 1.2 s, then 7
/// rounds of W held with two J, Shift+J, A held, Space) replayed natively through `Game` as run.mjs drives the page (`--fixed-dt
/// 16.666667`: a step at virtual t applies in the frame after the last one not past t; the renderer ready at browser frame 15 under
/// `?stills`). The NORMAL Ichigo's full-sim rollouts (`Search::mc_stats[1]`) run inside the row's compared window, so the page row
/// shows the rollouts' play, the human's held keys read inside them (DIVERGENCES §1), equal on both pages. ROW9_LOG=FILE writes the
/// combat log and hash lines (the page row's `.lines`) for a comparison by hand.
#[test]
fn row_9_runs_rollouts() {
    let (g, lines, first) = drive_key_rounds(&[(1.0, 2501), (1.2, 2105)]);
    if let Ok(f) = std::env::var("ROW9_LOG") {
        std::fs::write(f, lines.iter().filter(|l| l.starts_with('[') || l.starts_with("duel hash t=")).map(|l| format!("{l}\n")).collect::<String>()).unwrap();
    }
    // the frozen page's lines of the same script (page-log-check row 9, M3B_NOTES §9b): its 390 combat and hash lines to tick 3535
    // (the replay's to tick 3541 are those, the same count) and its 5 hash lines, pinned
    let page_hashes = [
        "duel hash t=600 | -4 0 -309 178 DOWN BASE r949 k9 f260 g100 w17 m0 n2 s0 p1 | -191 0 -269 -136 MOVE BASE r1300 k9 f175 g100 w12 m0 n2 s20 p1 | cd 0.0.0.0.0.0.0 0.0.0.0.0.0.0 | haz 0",
        "duel hash t=1200 | -484 0 147 68 WAKEUP BASE r545 k9 f300 g100 w37 m0 n2 s0 p1 | -526 0 218 7 MOVE BASE r1300 k9 f96 g100 w26 m0 n2 s0 p3 | cd 0.0.0.0.0.0.0 0.0.0.0.0.0.0 | haz 0",
        "duel hash t=1800 | 216 0 337 57 IDLE BASE r1300 k8 f260 g100 w60 m0 n2 s20 p1 | -216 0 -337 -257 IDLE BASE r1274 k9 f181 g100 w36 m0 n1 s20 p1 | cd 0.0.0.0.0.0.0 0.0.0.0.0.0.0 | haz 0",
        "duel hash t=2400 | 2 0 629 -159 IDLE BASE r991 k8 f300 g100 w76 m0 n2 s20 p1 | 85 0 630 156 IDLE BASE r1274 k9 f57 g100 w47 m0 n1 s40 p3 | cd 0.0.0.0.0.0.0 0.0.0.0.0.0.0 | haz 0",
        "duel hash t=3000 | 46 0 -10 51 MOVE BASE r1300 k7 f239 g100 w92 m0 n2 s0 p1 | 6 0 -83 -257 MOVE BASE r1259 k9 f181 g100 w52 m0 n1 s25 p1 | cd 0.0.0.0.0.0.0 0.0.0.0.0.0.0 | haz 0",
    ];
    let mine: Vec<&String> = lines.iter().filter(|l| l.starts_with("duel hash t=")).collect();
    assert_eq!(mine, page_hashes, "the replay's hash lines are the frozen page's");
    assert_eq!(lines.iter().filter(|l| l.starts_with('[') || l.starts_with("duel hash t=")).count(), 390, "the frozen page's 390 lines");
    let s = &g.s;
    println!("row 9: first rollout at match tick {first:?}; by tick {}: {} jobs, {} rollouts; strategy layer {} decisions, {} rollouts", g.m.match_tick, s.mc_stats[0], s.mc_stats[1], s.strat_stats[0], s.strat_stats[1]);
    assert!(first.is_some_and(|t| t < 3000), "a rollout runs below the page row's cut (tick ~3500)");
}

/// page-log-check row 12 natively (Review Focus 4, M4a Task 10; M4A_NOTES §1.4's ruling: no trace keys the stand-in brain in a human
/// Hisagi's seat, the row is its check): debug 83048 (a human Hisagi in the ranged mode, 3.0 m from Ichigo) at 1.0 s, 2105 (the NORMAL
/// Ichigo's brain) at 1.2 s, row 9's key rounds for 60 s. Measured (M4A_NOTES §10): the NORMAL Ichigo makes no MCTS decision in these
/// 60 s (no job, no plan, no `*mc-sure*` deferral; his guard passes: idle or running, under `*mc-far*`, not awakening), as vs-hisagi's
/// (§1.4); so the row compares a human Hisagi's play on both pages but runs no rollout, and the stand-in brain in his seat stays
/// unchecked. Pinned here: if a later change makes this run rollouts, the row starts checking the brain (update §10).
#[test]
fn row_12_human_hisagi_runs_no_rollout() {
    let (g, lines, first) = drive_key_rounds(&[(1.0, 83048), (1.2, 2105)]);
    let p1 = g.m.fighter.get(g.m.p1).and_then(|f| f.character);
    let s = &g.s;
    let n = |p: &str| lines.iter().filter(|l| l.starts_with(p)).count();
    println!("row 12: P1 {p1:?}; first rollout at match tick {first:?}; by tick {}: {} jobs, {} rollouts; {} combat, {} hash, {} trace lines", g.m.match_tick, s.mc_stats[0], s.mc_stats[1], n("["), n("duel hash t="), n("duel trace t "));
    assert_eq!(p1, Some(duel_sim::components::Character::Hisagi));
    assert_eq!((n("duel hash t="), n("duel trace t ") > 2000), (5, true), "the match ran its 60 s with the per-tick trace");
    assert_eq!((s.mc_stats[0], s.mc_stats[1], g.m.mc_next[1]), (0, 0, 0), "no MCTS job, rollout or deferral (M4A_NOTES §10)");
}

/// Lille's art pack loads the frame a match with him starts, before the intro's first form reads his clips and weapons (either side).
#[test]
fn a_match_with_lille_starts_on_his_art() {
    use duel_sim::components::Character::{Barro, Kenpachi};
    for (p1, p2) in [(Barro, Kenpachi), (Kenpachi, Barro)] {
        let mut g = Game::new(data(), inputs());
        g.start = Some(duel_app::game::Start { p1, p2, ..Default::default() });
        let mut out = FrameOut::default();
        for f in 0..900 {
            assert!(g.frame(&mut out, 1.0 / 60.0), "{p1:?} vs {p2:?} stopped at frame {f}: {:?}", g.stopped);
        }
    }
}

/// Lille's awakened forms draw (debug 82040 JILLIEL, 82042 the owl, 82058 eight wings): no weapon in hand.
#[test]
fn lilles_awakened_forms_draw() {
    let mut g = Game::new(data(), inputs());
    let mut out = FrameOut::default();
    for f in 0..600 {
        if let Some(c) = [(10, 82040), (20, 82058), (300, 82042), (310, 82058)].iter().find(|c| c.0 == f) {
            g.queue_cmd(c.1);
        }
        g.key(duel_sim::screens::sc::J, f % 40 < 3);
        assert!(g.frame(&mut out, 1.0 / 60.0), "stopped at frame {f}: {:?}", g.stopped);
    }
}

/// The menus (duel-flow.json's path, Task 9b): Lille's card on SELECT (KeyD from Ichigo; the sixth card), then Hisagi's, then Yamamoto's (KeyD again), then Esc
/// back to MODE and TITLE. The plaza keeps the last cursor's fighter, Yamamoto, drawn on every menu screen since M4b Task 8 (ruling
/// M3b-R1's mask gone); the page goes on (in M3b it stopped at MODE's first frame with `a Yamamoto / Hisagi fighter's look (M4)`).
#[test]
fn yamamoto_on_the_plaza_after_select_is_not_a_stop() {
    use duel_sim::components::{Character, Flow};
    use duel_sim::screens::sc;
    let mut g = Game::new(data(), inputs());
    let mut out = FrameOut::default();
    let mut run = |g: &mut Game, n: usize| {
        for _ in 0..n {
            assert!(g.frame(&mut out, 1.0 / 60.0), "stopped: {:?} (flow {:?})", g.stopped, g.m.flow);
        }
    };
    let tap = |g: &mut Game, k: u16| {
        g.key(k, true);
        g.frame(&mut FrameOut::default(), 1.0 / 60.0);
        g.key(k, false);
    };
    run(&mut g, 60);
    for k in [sc::RETURN, sc::RETURN] {
        tap(&mut g, k); // TITLE -> MODE -> SELECT (VS CPU, row 0)
        run(&mut g, 40);
    }
    assert_eq!(g.m.flow, Flow::Select);
    tap(&mut g, sc::D);
    run(&mut g, 20);
    assert_eq!(g.m.fighter.get(g.m.p1).and_then(|f| f.character), Some(Character::Barro), "the cursor on Lille (kit barro)");
    tap(&mut g, sc::D);
    run(&mut g, 20);
    assert_eq!(g.m.fighter.get(g.m.p1).and_then(|f| f.character), Some(Character::Hisagi), "the cursor on Hisagi");
    tap(&mut g, sc::D);
    run(&mut g, 20);
    assert_eq!(g.m.fighter.get(g.m.p1).and_then(|f| f.character), Some(Character::Yamamoto), "the cursor on Yamamoto");
    for (k, want) in [(sc::ESCAPE, Flow::Mode), (sc::ESCAPE, Flow::Title)] {
        tap(&mut g, k);
        run(&mut g, 40);
        assert_eq!(g.m.flow, want);
    }
}

/// M3b Task 11 (the finger stamp carry): a finger's stamp and TOUCH-NOW share the page clock's origin, as platform.c's do (both counted
/// from `pf_t0`: the stamp `ts - pf_t0`, TOUCH-NOW `1000 * f[10]`). The default page starts its clock at its first ready frame, seconds
/// after navigation (here 3 s); a thumb held still in the flow pad (debug 2505: a one-handed fight on a phone) rests TAP-MS (120 ms)
/// after it went down, not never.
#[test]
fn touch_stamps_share_the_clocks_origin() {
    use duel_look::touch::Phase::Start;
    let inputs = SceneInputs { width: 390, height: 844, coarse: true, ..inputs() };
    let mut g = Game::new(data(), inputs);
    g.kb.deck.page.coarse = true;
    g.kb.deck.init(&mut g.m); // (ONEHAND-INIT on a phone)
    g.queue_cmd(2505);
    let mut out = FrameOut::default();
    let (t0, css) = (3000.0, (390.0, 844.0));
    let (mut down, mut rest) = (None, None);
    for f in 0..600i64 {
        let now = t0 + f as f64 * 16.666667;
        if f == 300 {
            g.touch(0, Start, 150.0, 700.0, css, now - 8.0); // (between two frames, as a live event)
            down = Some(now - 8.0);
        }
        let n = g.refresh(f as u64 + 1, now);
        for i in 1..=n {
            let rdt = g.rdt_of(now, i, n);
            assert!(g.frame(&mut out, rdt), "{:?}", g.stopped);
        }
        if down.is_some() && rest.is_none() && g.m.thumb.resting {
            rest = Some(now);
        }
    }
    let ms = rest.expect("the still thumb rested") - down.unwrap();
    assert!((120.0..=150.0).contains(&ms), "rested {ms} ms after the finger went down");
}

/// The final review's I1: a finger event keeps the time the browser dispatched it (index.html's pointer listener into
/// `bridge::touch_stamp`), not the Bevy update's. Two events in one update: a lift 130 ms after its down is no tap (TAP-MS 120), a lift
/// 60 ms after is one, its length the events' difference, as SDL's per-event stamps make it on the frozen page.
#[test]
fn touch_events_keep_their_own_stamps() {
    use duel_look::touch::Phase::{End, Start};
    let inputs = SceneInputs { width: 390, height: 844, coarse: true, ..inputs() };
    let mut g = Game::new(data(), inputs);
    g.kb.deck.page.coarse = true;
    g.kb.deck.init(&mut g.m);
    g.queue_cmd(2505);
    let mut out = FrameOut::default();
    let (t0, css) = (3000.0, (390.0, 844.0));
    let mut run = |g: &mut Game, f: i64| {
        let now = t0 + f as f64 * 16.666667;
        let n = g.refresh(f as u64 + 1, now);
        for i in 1..=n {
            let rdt = g.rdt_of(now, i, n);
            assert!(g.frame(&mut out, rdt), "{:?}", g.stopped);
        }
    };
    for f in 0..300 {
        run(&mut g, f);
    }
    let ms = |g: &Game, t: f64| (g.stamp_ns(t) as f64 * 1e-6) as f32;
    for (k, (id, len, tap)) in [(9001u64, 130.0, false), (9002, 60.0, true)].into_iter().enumerate() {
        let f = 300 + 60 * k as i64;
        let down = t0 + f as f64 * 16.666667 - 150.0; // (both events between the last update and this one)
        duel_app::bridge::touch_stamp(id as f64, 0, down);
        duel_app::bridge::touch_stamp(id as f64, 2, down + len);
        let glyph_t = g.kb.deck.tr.glyph_t;
        let now = t0 + f as f64 * 16.666667;
        g.page_touch(id, Start, 150.0, 700.0, css, now);
        g.page_touch(id, End, 150.0, 700.0, css, now);
        run(&mut g, f);
        assert_eq!(g.kb.deck.tr.t0, ms(&g, down), "the down keeps its own stamp");
        if tap {
            assert_eq!((g.kb.deck.tr.glyph, g.kb.deck.tr.glyph_t), (1, ms(&g, down + len)), "a {len} ms lift is a tap, at its own stamp");
        } else {
            assert_eq!(g.kb.deck.tr.glyph_t, glyph_t, "a {len} ms lift is no tap");
        }
        for f in f + 1..f + 60 {
            run(&mut g, f);
        }
    }
}

/// A one-handed fight (debug 2505 on a phone), a thumb held on the pad from frame 300; at frame 330 EV gets the game and the page time
/// (the window's messages of that update, through `Game::window_events` as `drive` sends them); 400 frames. The game and its match
/// tick at frame 330.
fn fight_with_window_event(ev: impl FnOnce(&mut Game, f64)) -> (Game, i64) {
    use duel_look::touch::Phase::Start;
    let inputs = SceneInputs { width: 390, height: 844, coarse: true, ..inputs() };
    let mut g = Game::new(data(), inputs);
    g.kb.deck.page.coarse = true;
    g.kb.deck.init(&mut g.m);
    g.queue_cmd(2505);
    let mut out = FrameOut::default();
    let (t0, css) = (3000.0, (390.0, 844.0));
    let (mut ev, mut tick) = (Some(ev), 0);
    for f in 0..400i64 {
        let now = t0 + f as f64 * 16.666667;
        if f == 300 {
            g.touch(0, Start, 150.0, 700.0, css, now - 8.0); // (a thumb held on the pad)
        }
        if f == 330 {
            assert!(g.kb.deck.tr.gid >= 0 && !g.m.paused, "the thumb is down, the fight runs");
            (ev.take().unwrap())(&mut g, now - 4.0);
            tick = g.m.match_tick;
        }
        let n = g.refresh(f as u64 + 1, now);
        for i in 1..=n {
            let rdt = g.rdt_of(now, i, n);
            assert!(g.frame(&mut out, rdt), "{:?}", g.stopped);
        }
    }
    (g, tick)
}

/// The final review's I2: a page hidden without a blur (winit's `Occluded` from `visibilitychange`, Bevy's `WindowOccluded`) read while
/// the page is hidden is platform.c's WINDOW_HIDDEN: the same focus loss as FOCUS_LOST. The fight pauses and the held finger leaves its
/// slot. (Natively `bridge::page_hidden` is true: a desktop window's occlusion is a real hide.)
#[test]
fn occlusion_is_a_focus_loss() {
    assert!(!duel_app::input::window_lost([], [false], false, || true), "shown again: nothing lost");
    let (g, _) = fight_with_window_event(|g, now| assert!(g.window_events([], [true], false, duel_app::bridge::page_hidden, now)));
    assert!(g.m.paused, "occluded: the pause opened");
    assert!(g.kb.deck.tr.gid < 0, "no finger held after the occlusion");
}

/// Task 10 fix round 1 (the review's I1): a hidden tab runs no update, so the hide's `Occluded(true)` (and the show's `Occluded(false)`)
/// reach the game at the first update after the page is visible again, when `page_hidden` is false. index.html's `visibilitychange`
/// listener latched the hide (`bridge::page_went_hidden`); that update reads the latch (`take_went_hidden`) and pauses, as the frozen
/// page does on return (SDL's queued WINDOW_HIDDEN, platform.c:117). Before the latch the occlusion was dropped and the fight ran on.
/// The latch alone (no message at all) is a loss too; a read clears it.
#[test]
fn hidden_then_shown_is_a_focus_loss() {
    let _ = duel_app::bridge::take_went_hidden();
    duel_app::bridge::page_went_hidden(); // (the tab hidden; then shown again before any update)
    let (g, _) = fight_with_window_event(|g, now| {
        let went = duel_app::bridge::take_went_hidden();
        assert!(went, "the hide latched");
        assert!(g.window_events([], [true, false], went, || false, now), "read after the show: still a loss");
    });
    assert!(g.m.paused, "hidden and shown: the pause opened");
    assert!(g.kb.deck.tr.gid < 0, "no finger held after the hide");
    assert!(!duel_app::bridge::take_went_hidden(), "the read cleared the latch");
    assert!(duel_app::input::window_lost([], [], true, || false), "the latch alone is a loss");
}

/// Ruling M4a-R11: winit's web `Occluded(true)` also fires when the canvas is scrolled out of view in a visible page (its
/// IntersectionObserver); that is no WINDOW_HIDDEN, and nothing was latched. The fight runs on, the thumb stays in its slot, no pause
/// (before the ruling the occlusion was a loss here and the pause opened). A blur still is one.
#[test]
fn scrolled_out_canvas_is_not_a_focus_loss() {
    assert!(duel_app::input::window_lost([false], [true], false, || false), "a blur is still a focus loss");
    let asked = std::cell::Cell::new(false);
    assert!(!duel_app::input::window_lost([true], [false], false, || { asked.set(true); true }) && !asked.get(), "visibility read only on an occlusion");
    let (g, tick) = fight_with_window_event(|g, now| assert!(!g.window_events([], [true], false, || false, now), "scrolled out, page visible: nothing lost"));
    assert!(!g.m.paused, "scrolled out: no pause");
    assert!(g.kb.deck.tr.gid >= 0, "the thumb still held");
    assert!(g.m.match_tick >= tick + 60, "the fight ran on ({} -> {})", tick, g.m.match_tick);
}
