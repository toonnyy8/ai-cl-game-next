//! M5 Task 2: PRACTICE's sim. tests/duel-rules/practice.lisp (18 checks) and tests/duel-control-test.lisp 267-343 (41: the dummy's
//! guard, COUNTER, GUARD ALL's cancel, WAVE-ARRIVAL, the HP / KONPAKU rows), ported check for check (each names its Lisp line); then
//! the options under a rollout (ruling M5-R3), a K.O. and RESET POSITION, and the 0 B / step rule with the dummy on.
use duel_data::Data;
use duel_sim::cl::Num;
use duel_sim::components::{Burst, Character, Cls, Difficulty, Flow, Form, Gauges, State};
use duel_sim::control::{dummy_cancel_press, dummy_counter_now_p, dummy_guard_left, konpaku_step, practice_reishi, wave_arrival, Press, Start};
use duel_sim::cpu::{Brain, Search};
use duel_sim::flow::{self, NoInput};
use duel_sim::knobs::Knobs;
use duel_sim::look::{LookEvent, NoLook};
use duel_sim::math::{fwd_x, fwd_z};
use duel_sim::practice::{self, practice_fs_value, practice_refill, Dummy, PMsg, PracticeOpts, Refill};
use duel_sim::screens::Msg;
use duel_sim::state::Match;

fn data() -> &'static Data {
    static D: std::sync::OnceLock<Data> = std::sync::OnceLock::new();
    D.get_or_init(Data::embedded)
}
fn knobs() -> Knobs {
    Knobs::from(data()).expect("knobs")
}

// ---------------------------------------------------------------- tests/duel-rules/practice.lisp

/// PR-G: Reishi 500 of 1300, Konpaku 3, flash-step 40, guard 20 (guardless), awakening 10, SUBLIMATION 5, DRIVE 7.
fn pr_g(k: &Knobs, burst: Option<Burst>, awakened: bool) -> Gauges {
    let mut g = Gauges::new(k);
    (g.reishi, g.reishi_max, g.konpaku, g.fs, g.gg, g.guardless) = (Num::I(500), 1300, 3, 40.0, 20.0, true);
    (g.awaken, g.sub, g.drive, g.burst, g.awakened) = (10.0, 5.0, 7.0, burst, awakened);
    g
}
fn refill(k: &Knobs, o: &PracticeOpts, side: usize, g: &Gauges, st: State) -> Refill {
    practice_refill(k, o, side, g, st)
}
fn r2(reishi: Option<i64>, konpaku: Option<i64>) -> Refill {
    Refill { reishi, konpaku, ..Refill::default() }
}

#[test]
fn practice_lisp_refill() {
    let k = &knobs();
    let g = pr_g(k, None, false);
    let kn = k.konpaku_max;
    // 14-16: the defaults
    let o = PracticeOpts::new(k);
    assert_eq!(refill(k, &o, 1, &g, State::Idle), r2(Some(1300), Some(kn)));
    assert_eq!(kn, 9);
    assert_eq!(refill(k, &o, 0, &g, State::Idle), Refill::default());
    assert_eq!(practice_fs_value(k, &o), None);
    // 20: HP REFILL waits out every hit / block reaction; 21: a move refills; 23: OFF never refills
    for st in [State::Stun, State::Air, State::Down, State::Wakeup, State::GuardHit] {
        assert_eq!(refill(k, &o, 1, &g, st), r2(None, Some(9)), "{st}");
    }
    assert_eq!(refill(k, &o, 1, &g, State::Move).reishi, Some(1300));
    let mut off = o;
    off.refill = false;
    assert_eq!(refill(k, &off, 1, &g, State::Idle), r2(None, Some(9)));
    // 27-28: the rows (DUMMY HP 50 % of 1300, DUMMY KONPAKU 4, P1 HP 25 % with INFINITE)
    let mut o2 = o;
    (o2.rows[2], o2.rows[3], o2.rows[0], o2.inf) = (50, 4, 25, true);
    let r = refill(k, &o2, 1, &g, State::Idle);
    assert_eq!((r.reishi, r.konpaku), (Some(650), Some(4)));
    let r = refill(k, &o2, 0, &g, State::Idle);
    assert_eq!((r.reishi, r.konpaku), (Some(325), None));
    // 33, 35, 36: GAUGES INFINITE on P1 (the knobs themselves come back), never on the dummy
    let mut inf = o;
    inf.inf = true;
    let r = refill(k, &inf, 0, &g, State::Idle);
    assert_eq!(r, Refill { reishi: Some(1300), konpaku: None, gg: Some(k.gg_max), fs: Some(k.fs_max), awaken: Some(k.awaken_max), sub: Some(k.sub_max), drive: None });
    let r = refill(k, &inf, 0, &pr_g(k, None, true), State::Idle);
    assert_eq!(r, Refill { reishi: Some(1300), konpaku: None, gg: Some(k.gg_max), fs: Some(k.fs_max), awaken: None, sub: None, drive: Some(k.drive_max) });
    assert_eq!(refill(k, &inf, 1, &g, State::Idle), r2(Some(1300), Some(9)));
    // 39-40: a running burst keeps its flash-step
    let mut ob = inf;
    ob.fs = 1;
    assert_eq!(refill(k, &ob, 0, &pr_g(k, Some(Burst::Blue), false), State::Idle).fs, None);
    assert_eq!(refill(k, &ob, 1, &pr_g(k, Some(Burst::White), false), State::Idle).fs, None);
    // 44-48: FLASH STEP not KEEP, both sides, over INFINITE
    for (i, v) in [(1u8, k.fs_max), (2, k.fs_cell), (3, 0.0)] {
        let mut of = o;
        of.fs = i;
        assert_eq!(practice_fs_value(k, &of), Some(v)); // 44
        assert_eq!(refill(k, &of, 0, &g, State::Idle).fs, Some(v)); // 45
        assert_eq!(refill(k, &of, 1, &g, State::Idle).fs, Some(v)); // 46
        of.inf = true;
        assert_eq!(refill(k, &of, 0, &g, State::Idle).fs, Some(v)); // 48
    }
}

/// practice.lisp 50: the labels as the menu shows them and the rows' defaults; with the record's other defaults (the struct's
/// initforms) and the tables' order against the data (the enums index them).
#[test]
fn practice_lisp_labels_and_defaults() {
    let (d, k) = (data(), &knobs());
    let labels: Vec<_> = Dummy::ALL.iter().map(|&x| practice::dummy_label(d, x)).collect();
    assert_eq!(labels, ["STAND", "GUARD ALL", "GUARD AFTER HIT", "CPU"]);
    let fs: Vec<_> = (0..practice::fs_levels(d) as u8).map(|i| practice::fs_label(d, i)).collect();
    assert_eq!(fs, ["KEEP", "FULL", "ONE CELL", "EMPTY"]);
    let o = PracticeOpts::new(k);
    assert_eq!(o.rows, [100, 9, 100, 9]);
    assert_eq!((o.dummy, o.counter, o.refill, o.inf, o.fs, o.aw, o.aw_done), (Dummy::Stand, false, true, false, 0, 0, true));
    // (the enums' order is the data's)
    let keys: Vec<_> = d.tuning["*DUMMIES*"].as_array().unwrap().iter().map(|r| r[0].as_str().unwrap()).collect();
    assert_eq!(keys, Dummy::ALL.map(Dummy::key));
    let opts: Vec<_> = d.tuning["*PRACTICE-OPTION-KEYS*"].as_array().unwrap().iter().map(|r| r.as_str().unwrap()).collect();
    assert_eq!(opts, practice::Opt::ALL.map(practice::Opt::key));
    assert_eq!(practice::aw_levels(d), 7);
    assert_eq!(practice::aw_level(d, 5), ("DRIVE 50", practice::AwKind::Drive, 50));
}

// ---------------------------------------------------------------- tests/duel-control-test.lisp 267-343

#[test]
fn control_lisp_dummy_guard_and_counter() {
    let k = &knobs();
    use State::*;
    // 267-268
    assert!([Idle, Stun, GuardHit].iter().all(|&st| dummy_guard_left(k, Dummy::GuardAll, st, 0) == 999));
    assert!([Dummy::Stand, Dummy::Cpu].iter().all(|&d| [Idle, Stun, GuardHit].iter().all(|&st| dummy_guard_left(k, d, st, 50) == 0)));
    // 270
    assert_eq!(dummy_guard_left(k, Dummy::GuardHit, Idle, 0), 0);
    // 272-279: COUNTER
    assert!(dummy_counter_now_p(k, Stun, 19, 20, false));
    assert!(!dummy_counter_now_p(k, Stun, 10, 20, false));
    assert!(dummy_counter_now_p(k, GuardHit, 19, 20, false));
    assert!(!dummy_counter_now_p(k, GuardHit, 25, 20, true));
    assert!(dummy_counter_now_p(k, Stun, 19, 20, true));
    let wk = k.reaction_frames.get("wakeup", 0);
    assert!(dummy_counter_now_p(k, Wakeup, wk - 1, 0, false));
    assert!(!dummy_counter_now_p(k, Wakeup, 0, 0, false));
    assert!([Idle, Guard, Run, Move, Air, Down].iter().all(|&st| !dummy_counter_now_p(k, st, 99, 1, false)));
    // 280-281: GUARD AFTER HIT holds *dummy-guard-hold* frames, then counts down
    assert!([Stun, Air, Down, Wakeup, GuardHit].iter().all(|&st| dummy_guard_left(k, Dummy::GuardHit, st, 3) == k.dummy_guard_hold));
    let (mut left, mut n) = (k.dummy_guard_hold, 0);
    while left > 0 {
        left = dummy_guard_left(k, Dummy::GuardHit, Guard, left);
        n += 1;
    }
    assert_eq!(n, k.dummy_guard_hold);
    // 336: a retired kit's dummy keeps the guard
    assert_eq!(dummy_guard_left(k, Dummy::GuardAll, Idle, 0), 999);
}

fn st(press: Press, cls: Cls, dmin: i64, dmax: i64, len: i64, hf: i64) -> Start {
    Start { press, cls: Some(cls), dmin, dmax, len, hf }
}
/// `*free*`: J (NA1 S6 A3) and SP (NS S14 A4), each on the next step.
fn free() -> [Start; 2] {
    [st(Press::J, Cls::Na, 1, 999999, 9, 6), st(Press::Sp, Cls::Ns, 1, 999999, 18, 14)]
}
/// DC.
fn dc(k: &Knobs, hit_in: Option<i64>, gap: i64, p: Option<Cls>, own: Option<Cls>, own_left: i64, starts: &[Start]) -> Option<Press> {
    dummy_cancel_press(k, hit_in, gap, p, own, own_left, starts)
}

#[test]
fn control_lisp_dummy_cancel_press() {
    let k = &knobs();
    let f = free();
    let d = |h: i64, gap: i64, p: Cls| dc(k, Some(h), gap, Some(p), None, 0, &f);
    use Cls::*;
    use Press::{J as PJ, Sp as PS};
    // 290: the answer table
    assert_eq!([Na, Sa, Ns, As].map(|c| d(1, 3, c)), [Some(PS), Some(PS), Some(PJ), Some(PJ)]);
    // 292: a wave
    assert!(d(4, 0, Ns).is_none() && d(3, 0, Ns) == Some(PJ) && d(1, 0, Ns) == Some(PJ) && d(2, 0, As) == Some(PJ));
    // 310-311: nothing coming, no class
    assert_eq!(dc(k, None, 3, Some(Na), None, 0, &f), None);
    assert_eq!(dc(k, Some(5), 3, None, None, 0, &f), None);
    // 314: the lead against his NA
    assert!(d(4, 3, Na).is_none() && d(3, 3, Na) == Some(PS) && d(2, 3, Na) == Some(PS) && d(1, 3, Na) == Some(PS));
    // 317: J1's own hit fits inside his NS window
    assert!(d(5, 4, Ns).is_none() && d(4, 4, Ns) == Some(PJ));
    // 319: a press that can't start in time
    assert_eq!(dc(k, Some(1), 3, Some(Na), None, 0, &[st(PS, Ns, 2, 999999, 18, 14)]), None);
    // 321: too early for a latched segment
    assert_eq!(dc(k, Some(30), 3, Some(Na), Some(Ns), 5, &[st(PS, Ns, 5, 20, 18, 14)]), None);
    // 323: its latch's last frame
    assert_eq!(dc(k, Some(10), 3, Some(Na), Some(Ns), 1, &[st(PS, Ns, 1, 1, 18, 14)]), Some(PS));
    // 325-326: its own window already covers the hit
    assert_eq!(dc(k, Some(5), 3, Some(Na), Some(Ns), 6, &f), None);
    assert_eq!(dc(k, Some(6), 3, Some(Na), Some(Ns), 6, &[st(PS, Ns, 6, 20, 18, 14)]), Some(PS));
    // 328-329: never his own class
    assert_eq!(dc(k, Some(1), 3, Some(Na), None, 0, &[st(PJ, Na, 1, 999999, 9, 6)]), None);
    assert_eq!(dc(k, Some(1), 3, Some(Ns), None, 0, &[st(PS, Ns, 1, 999999, 18, 14)]), None);
    // 331-332: inside its NS
    let ns = [st(PS, Ns, 1, 10, 14, 10), st(PJ, Sa, 1, 10, 11, 8)];
    assert_eq!(dc(k, Some(1), 3, Some(Ns), Some(Ns), 1, &ns), Some(PJ));
    assert_eq!(dc(k, Some(1), 3, Some(Na), Some(Ns), 1, &ns), Some(PS));
    // 334: a non-turn move over a turn move
    assert_eq!(dc(k, Some(1), 3, Some(Ns), None, 0, &[st(PJ, Sa, 1, 10, 11, 8), st(PS, Na, 1, 10, 9, 6)]), Some(PS));
}

#[test]
#[allow(clippy::approx_constant)] // the Lisp's literals as written (-0.785398f0, 1.5708f0)
fn control_lisp_wave_arrival() {
    let s = 14f32 / 60f32;
    // the first frame k >= 1 whose box touches, stepping the box (None: none in 120)
    let brute = |dx: f32, dz: f32, yaw: f32, hw: f32| {
        (1..=120).find(|&k| {
            let (cx, cz) = (k as f32 * s * fwd_x(yaw), k as f32 * s * fwd_z(yaw));
            duel_sim::hitvol::obox_cyl_hit_p(cx, 1.0, cz, yaw, hw, 1.2, 0.5, dx, 0.0, dz, 0.4, 1.8)
        })
    };
    let wa = |dx, dz, yaw, hw, left| wave_arrival(dx, dz, yaw, s, hw, 0.5, 0.4, left);
    let m = i64::MAX;
    assert_eq!(wa(0.0, -6.0, 0.0, 1.8, m), Some(22)); // 300
    for (dx, dz, yaw, hw) in [(0.0, -6.0, 0.0, 1.8), (1.9, -8.0, 0.0, 1.8), (-2.1, -5.0, 0.0, 1.8), (3.0, -3.0, -0.785398, 1.5), (5.0, 1.0, 1.5708, 1.2), (0.3, -1.2, 0.0, 1.8)] {
        assert_eq!(wa(dx, dz, yaw, hw, m), brute(dx, dz, yaw, hw), "{dx} {dz} {yaw} {hw}"); // 301
    }
    assert_eq!(wa(2.3, -6.0, 0.0, 1.8, m), None); // 304 beside it
    assert_eq!(wa(0.0, 2.0, 0.0, 1.8, m), None); // 305 behind it
    assert_eq!(wa(0.0, -0.8, 0.0, 1.8, m), None); // 306 touching already
    assert_eq!(wa(0.0, -6.0, 0.0, 1.8, 21), None); // 307 its life ends first
    assert_eq!(wa(0.0, -6.0, 0.0, 1.8, 22), Some(22)); // 308
}

#[test]
fn control_lisp_hp_konpaku_rows() {
    let k = &knobs();
    // 339
    assert!(practice_reishi(1300, 100) == 1300 && practice_reishi(1300, 50) == 650 && practice_reishi(1300, 10) == 130 && practice_reishi(1, 10) > 0);
    // 341: 25 % is red
    assert!((practice_reishi(1300, 25) as f32) < 1300.0 * k.red_threshold && 1300.0 * k.red_threshold < practice_reishi(1300, 50) as f32);
    // 342: the default row is full
    assert_eq!(data().tuning["*PRACTICE-HP*"][0].as_i64(), Some(100));
    // 343
    assert!(konpaku_step(9, 1, 9) == 1 && konpaku_step(1, -1, 9) == 9 && konpaku_step(4, 1, 9) == 5 && konpaku_step(5, -1, 9) == 4);
}

// ---------------------------------------------------------------- the sim

/// A PRACTICE scene (debug C, 2800 + 3a + b), stepped into the battle; the combat log off (its lines allocate).
fn scene(c: i64) -> (Match, Search) {
    let mut m = Match::new(data());
    flow::go_title(&mut m);
    let mut s = Search::new();
    duel_sim::debug::debug_command(&mut m, &mut s, c);
    m.log_on = false;
    m.log.clear();
    for _ in 0..3 {
        flow::sim_step(&mut m, &mut s, &mut NoInput, &mut NoLook);
    }
    assert_eq!((m.flow, m.fatal), (Flow::Battle, None));
    (m, s)
}

fn msgs(m: &Match) -> Vec<String> {
    m.looks.calls().filter_map(|e| if let LookEvent::Log(l) = e { Some(l.to_string()) } else { None }).collect()
}

/// The scene's start as PRACTICE-CANCEL-SCENE leaves it: GUARD ALL, P2's brain off, P1's none, 2.2 m apart; its log line.
#[test]
fn debug_scene_2803() {
    let mut m = Match::new(data());
    flow::go_title(&mut m);
    let mut s = Search::new();
    duel_sim::debug::debug_command(&mut m, &mut s, 2803);
    assert_eq!(m.fatal, None);
    assert!(msgs(&m).contains(&"duel practice scene ICHIGO vs KENPACHI DUMMY GUARD ALL COUNTER OFF".to_string()), "{:?}", msgs(&m));
    let (f1, f2) = (m.fighter.get(m.p1).unwrap(), m.fighter.get(m.p2).unwrap());
    assert!(f1.brain.is_none() && f2.brain.as_ref().unwrap().off);
    assert_eq!(m.practice.get().dummy, Dummy::GuardAll);
    duel_sim::debug::debug_command(&mut m, &mut s, 2815);
    assert!(m.practice.get().counter);
    duel_sim::debug::debug_command(&mut m, &mut s, 2813);
    assert!(!m.fighter.get(m.p2).unwrap().brain.as_ref().unwrap().off); // (DUMMY CPU: the brain plays)
    // the options outlive the match (a new scene keeps COUNTER, sets GUARD ALL)
    duel_sim::debug::debug_command(&mut m, &mut s, 2800);
    assert_eq!((m.practice.get().dummy, m.practice.get().counter), (Dummy::GuardAll, true));
}

/// On the title (no brains) PRACTICE-DUMMY! is the Lisp's error (M5 Task 9's decision 2): live, the page's case, 2812 writes the option,
/// then halts the game with ECL's text before its scene line; with the brains detached (the replay tool's brainless mode, RP-DETACH) P2
/// writes nothing and the handler goes on to its line.
#[test]
fn debug_scene_on_the_title() {
    let scene_line = |m: &Match| msgs(m).iter().any(|l| l.starts_with("duel practice scene"));
    let mut m = Match::new(data());
    flow::go_title(&mut m);
    let mut s = Search::new();
    duel_sim::debug::debug_command(&mut m, &mut s, 2812);
    assert_eq!((m.practice.get().dummy, m.fatal, scene_line(&m)), (Dummy::GuardHit, Some(practice::NO_BRAIN), false));
    assert!(!flow::frame_headless(&mut m, &mut s, &mut NoInput, &mut NoLook), "no frame runs after it");
    let mut m = Match::new(data());
    flow::go_title(&mut m);
    m.brains_detached = true;
    duel_sim::debug::debug_command(&mut m, &mut s, 2812);
    assert_eq!((m.practice.get().dummy, m.fatal, scene_line(&m)), (Dummy::GuardHit, None, true));
    // DUMMY-PRESS! in a PRACTICE step with P2's brain gone: the same split (only a brainless replay's seat has none there)
    for detached in [false, true] {
        let (mut m, mut s) = scene(2803);
        (m.brains_detached, m.fighter.get_mut(m.p2).unwrap().brain) = (detached, None);
        flow::sim_step(&mut m, &mut s, &mut NoInput, &mut NoLook);
        assert_eq!(m.fatal, (!detached).then_some(practice::NO_BRAIN), "detached {detached}");
    }
}

/// DUMMY-CANCEL-PRESS on DUMMY-STARTS' NIL entry (M5 Task 9's decision 1; DIVERGENCES §1's old row): GUARD ALL's dummy (Kenpachi) in
/// the recovery of KE-Z-J5, the string's last link, which touched P1 (`:hit`: DUMMY-STARTS' `(list (opt :j (kit-next …)))` with no next
/// link is `(NIL)`), P1's IC-N1A hit a few frames off and the dummy's own window spent: the Lisp's DESTRUCTURING-BIND errors inside PRACTICE-STEP ("Too few
/// arguments supplied to a inlined lambda form.", ECL's text on the host image). The step unwinds at that point: no FEEDBACK-SYSTEM, no
/// HASH-LOG step end, no MC-FULL-STEP, and the frame runs no later step and returns false.
#[test]
fn nil_start_halts_the_step() {
    struct Count(u32, u32);
    impl duel_sim::screens::ScreenInput for Count {}
    impl duel_sim::flow::PilotInput for Count {
        fn read(&mut self, _m: &mut Match, _side: usize) {}
        fn step_end(&mut self, _m: &mut Match, _s: &mut Search) {
            self.0 += 1;
        }
        fn rollout_read(&mut self, _m: &mut Match, _side: usize) {}
    }
    impl duel_sim::look::CineLook for Count {}
    impl duel_sim::look::LookSink for Count {
        fn step(&mut self, m: &mut Match) {
            self.1 += 1;
            m.looks.clear();
        }
    }
    let (mut m, mut s) = scene(2803);
    let (p1, p2) = (m.p1, m.p2);
    let id = |m: &Match, e, name: &str| {
        let mv = duel_sim::kit::kit_move(m.data, duel_sim::fighter::kit_of(m, e), name).expect(name);
        duel_sim::fighter::id_of(m, mv)
    };
    let (j5, n1a) = (id(&m, p2, "ke-z-j5"), id(&m, p1, "ic-n1a"));
    let put = |m: &mut Match| {
        let (p1, p2) = (m.p1, m.p2);
        for (e, mv, sf, cls) in [(p2, j5, 15, Cls::Na), (p1, n1a, 15, Cls::Ns)] {
            let f = m.fighter.get_mut(e).unwrap();
            (f.state, f.phase, f.mv, f.sf, f.cls, f.queued, f.hits, f.lock) = (State::Move, Some(duel_sim::components::Phase::Main), Some(mv), sf, Some(cls), None, 0, 0);
        }
        m.fighter.get_mut(p2).unwrap().contact = Some(duel_sim::components::Contact::Hit);
    };
    put(&mut m);
    let (mut c, mut look, tick) = (Count(0, 0), Count(0, 0), m.match_tick);
    flow::sim_step(&mut m, &mut s, &mut c, &mut look);
    assert_eq!((m.fatal, m.match_tick), (Some(practice::NIL_START), tick + 1));
    assert_eq!((c.0, look.1), (0, 0), "no step end, no FEEDBACK-SYSTEM");
    assert!(!flow::frame_headless(&mut m, &mut s, &mut c, &mut look));
    assert_eq!((m.match_tick, c.0, look.1), (tick + 1, 0, 0), "no frame runs a step after the halt");
    // (the frame that halts: its other steps never run; RUN-FRAME's HANDLER-CASE)
    let (mut m, mut s) = scene(2803);
    put(&mut m);
    let tick = m.match_tick;
    m.time.step_acc = 5.0 * duel_sim::time::STEP; // (a slow frame's backlog: several steps due)
    assert!(!flow::frame(&mut m, &mut s, &mut c, &mut look, 0.0));
    assert_eq!((m.match_tick, m.fatal), (tick + 1, Some(practice::NIL_START)));
}

#[test]
fn practice_opts_outlive_a_rollout() {
    let (mut m, mut s) = scene(2800);
    let p1 = m.p1;
    // P1's AWAKEN row at DRIVE 50 before he has awakened: the latch waits
    m.practice.with(|o| o.aw = 5);
    practice::aw_apply(&mut m);
    assert!(!m.practice.get().aw_done);
    // (1) the scratch
    let slot = s.snapshot(&m);
    m.practice.with(|o| o.counter = true); // (after the snapshot)
    let (g0, b0) = (m.gauges.get(p1).unwrap().clone(), duel_sim::hashline::bits_line(&m));
    let (mut sc, _) = duel_sim::cpu::mcts::rollout_start(&mut s, &slot.0, 1, m.p2, Difficulty::Normal);
    let r = &mut *sc.0;
    duel_sim::cpu::mcts::with_rollout(r, false);
    assert!(r.practice.get().counter, "the rollout reads the live options");
    r.gauges.get_mut(p1).unwrap().awakened = true;
    for _ in 0..40 {
        flow::sim_step_lean(r, &mut s, &mut NoInput);
    }
    assert_eq!(r.gauges.get(p1).unwrap().drive, 0.5 * m.knobs.drive_max, "the rollout applied DRIVE 50 to its P1");
    s.scratch = Some(sc);
    assert!(m.practice.get().aw_done, "the rollout's latch leaks into the live match (the Lisp's)");
    assert_eq!(m.gauges.get(p1).unwrap(), &g0, "the live gauges are untouched");
    assert_eq!(duel_sim::hashline::bits_line(&m), b0);
    // (2) the restore path
    m.practice.with(|o| o.aw_done = false);
    let snap = m.clone();
    let b0 = duel_sim::hashline::bits_line(&m);
    m.gauges.get_mut(p1).unwrap().awakened = true;
    for _ in 0..40 {
        flow::sim_step_lean(&mut m, &mut s, &mut NoInput);
    }
    m.clone_from(&snap);
    assert_eq!(duel_sim::hashline::bits_line(&m), b0, "the restore puts back every snapshotted field");
    assert!(m.practice.get().aw_done && !m.gauges.get(p1).unwrap().awakened, "the latch stays set, P1 never got his DRIVE");
}

/// The user's ruling of 2026-12-02 (「照建議」, M5_NOTES §11.6 q1; `Rulings::practice_aw_live`, the page's): a CPU rollout in which P1
/// awakens no longer sets the P1 AWAKEN row's DRIVE latch, so the live P1 gets his DRIVE level on the step he awakens. Off (the key's,
/// `practice_opts_outlive_a_rollout`): the rollout applies the row and its latch leaks into the live match.
#[test]
fn aw_latch_follows_the_live_p1_when_ruled() {
    for ruled in [false, true] {
        let (mut m, mut s) = scene(2800);
        if ruled {
            m.rulings = duel_sim::state::Rulings::ALL;
        }
        let p1 = m.p1;
        m.practice.with(|o| o.aw = 5); // (DRIVE 50 before he has awakened: the latch waits)
        practice::aw_apply(&mut m);
        assert!(!m.practice.get().aw_done);
        let slot = s.snapshot(&m);
        let (mut sc, _) = duel_sim::cpu::mcts::rollout_start(&mut s, &slot.0, 1, m.p2, Difficulty::Normal);
        let r = &mut *sc.0;
        duel_sim::cpu::mcts::with_rollout(r, false);
        r.gauges.get_mut(p1).unwrap().awakened = true;
        let d0 = r.gauges.get(p1).unwrap().drive;
        for _ in 0..40 {
            flow::sim_step_lean(r, &mut s, &mut NoInput);
        }
        let rolled = r.gauges.get(p1).unwrap().drive;
        s.scratch = Some(sc);
        assert_eq!(m.practice.get().aw_done, !ruled, "ruled {ruled}: the rollout's latch");
        if !ruled {
            assert_eq!(rolled, 0.5 * m.knobs.drive_max, "the rollout applied DRIVE 50 to its P1");
            continue;
        }
        assert_ne!(rolled, 0.5 * m.knobs.drive_max, "ruled: a rollout does not apply the row ({d0} -> {rolled})");
        // the live P1 awakens: the next step gives him DRIVE 50 and sets the latch
        m.gauges.get_mut(p1).unwrap().awakened = true;
        flow::sim_step(&mut m, &mut s, &mut NoInput, &mut NoLook);
        assert!(m.practice.get().aw_done);
        assert_eq!(m.gauges.get(p1).unwrap().drive, 0.5 * m.knobs.drive_max, "the live P1 got his DRIVE level");
    }
}

/// The user's ruling of 2026-12-02 (「照建議」, M5_NOTES §11.6 q2; `Rulings::dummy_nil_no_cancel`, the page's): `nil_start_halts_the_step`'s
/// scene (DUMMY-STARTS' NIL entry with P1's hit coming) no longer stops the game: the GUARD ALL dummy does not cancel (no press) and
/// play goes on. Off (the key's): the Lisp's error halts the step.
#[test]
fn nil_start_plays_on_when_ruled() {
    for ruled in [false, true] {
        let (mut m, mut s) = scene(2803);
        if ruled {
            m.rulings = duel_sim::state::Rulings::ALL;
        }
        let (p1, p2) = (m.p1, m.p2);
        let id = |m: &Match, e, name: &str| {
            let mv = duel_sim::kit::kit_move(m.data, duel_sim::fighter::kit_of(m, e), name).expect(name);
            duel_sim::fighter::id_of(m, mv)
        };
        let (j5, n1a) = (id(&m, p2, "ke-z-j5"), id(&m, p1, "ic-n1a"));
        for (e, mv, sf, cls) in [(p2, j5, 15, Cls::Na), (p1, n1a, 15, Cls::Ns)] {
            let f = m.fighter.get_mut(e).unwrap();
            (f.state, f.phase, f.mv, f.sf, f.cls, f.queued, f.hits, f.lock) = (State::Move, Some(duel_sim::components::Phase::Main), Some(mv), sf, Some(cls), None, 0, 0);
        }
        m.fighter.get_mut(p2).unwrap().contact = Some(duel_sim::components::Contact::Hit);
        let tick = m.match_tick;
        flow::sim_step(&mut m, &mut s, &mut NoInput, &mut NoLook);
        if !ruled {
            assert_eq!(m.fatal, Some(practice::NIL_START));
            continue;
        }
        assert_eq!(m.fatal, None, "ruled: no halt");
        assert_eq!(m.fighter.get(p2).unwrap().brain.as_ref().unwrap().press_left, 0, "ruled: the dummy does not cancel");
        for _ in 0..120 {
            assert!(flow::frame_headless(&mut m, &mut s, &mut NoInput, &mut NoLook), "ruled: play goes on");
        }
        assert!(m.match_tick >= tick + 120);
    }
}

/// Review Focus 3 from the Lisp (MATCH-OVER, PRACTICE-RESET; practice-ko's trace is Task 1's, compared later): a K.O. restores both
/// rows and resets the round with no FINISH / RESULTS, its log line queued; RESET POSITION during a cinematic aborts it, a fresh
/// pair at the start, hazards gone, its log line.
#[test]
fn practice_ko_resets() {
    let (mut m, mut s) = scene(2803);
    let (p1, p2) = (m.p1, m.p2);
    m.practice.with(|o| (o.rows[2], o.rows[3], o.rows[1]) = (50, 4, 7));
    for (e, k) in [(p1, 1), (p2, 1)] {
        let g = m.gauges.get_mut(e).unwrap();
        (g.reishi, g.konpaku) = (Num::I(3), k);
    }
    duel_sim::debug::place(&mut m, 0.5);
    m.looks.clear();
    flow::match_over(&mut m, Some(p1));
    assert_eq!((m.flow, m.winner, m.cine.is_none(), m.fatal), (Flow::Battle, None, true, None));
    let (g1, g2) = (m.gauges.get(p1).unwrap(), m.gauges.get(p2).unwrap());
    assert_eq!((g1.reishi, g1.konpaku), (Num::I(g1.reishi_max), 7));
    assert_eq!((g2.reishi, g2.konpaku), (Num::I(practice_reishi(g2.reishi_max, 50)), 4));
    let (a, b) = (m.transform.get(p1).unwrap().pos, m.transform.get(p2).unwrap().pos);
    assert!((b[0] - a[0]).abs() > 1.0, "RESET-ROUND placed them apart: {a:?} {b:?}");
    assert_eq!(m.fighter.get(p1).unwrap().lock, m.knobs.reset_neutral);
    assert!(msgs(&m).contains(&"duel practice K.O. -> reset".to_string()));
    // RESET POSITION mid-cinematic
    let _ = &mut s;
    duel_sim::cine::start_cine(&mut m, duel_sim::cine::CineName::Intro, p1, p2, None);
    assert!(m.cine.is_some());
    m.looks.clear();
    practice::reset(&mut m);
    assert_eq!((m.flow, m.cine.is_none(), m.paused, m.fatal), (Flow::Battle, true, false, None));
    assert_eq!(m.hazard.iter().count(), 0);
    assert_ne!(m.p1, p1, "a fresh pair");
    let g2 = m.gauges.get(m.p2).unwrap();
    assert_eq!((g2.reishi, g2.konpaku), (Num::I(practice_reishi(g2.reishi_max, 50)), 4));
    let l = msgs(&m);
    assert!(l.contains(&"duel practice reset".to_string()), "{l:?}");
    assert!(l.iter().any(|x| x.starts_with("duel practice awaken level 0: awaken 0. sub 0. drive 0. awakened NIL")), "{l:?}");
    assert!(matches!(PMsg::Reset, PMsg::Reset) && matches!(Msg::Practice(PMsg::Reset), Msg::Practice(_)));
}

/// The pause rows' option labels (PAUSE-LABEL) as the menu shows them, written without allocating.
#[test]
fn option_labels() {
    let (m, _) = scene(2800);
    let mut b = practice::LabelBuf::default();
    let got: Vec<String> = practice::Opt::ALL
        .iter()
        .map(|&k| {
            practice::option_label(&m, k, &mut b);
            b.as_str().to_string()
        })
        .collect();
    assert_eq!(
        got,
        ["DUMMY  GUARD ALL", "COUNTER  OFF", "HP REFILL  AUTO", "GAUGES  NORMAL", "FLASH STEP  KEEP", "P1 AWAKEN  0", "P1 HP  100%", "P1 KONPAKU  9", "DUMMY HP  100%", "DUMMY KONPAKU  9"]
    );
    m.practice.with(|o| o.aw = 4);
    practice::option_label(&m, practice::Opt::P1Aw, &mut b);
    assert_eq!(b.as_str(), "P1 AWAKEN  SUBLIMATION FULL");
}

// ---------------------------------------------------------------- 0 B / step

mod alloc {
    use std::alloc::{GlobalAlloc, Layout, System};
    use std::cell::Cell;
    thread_local! { pub static N: Cell<u64> = const { Cell::new(0) }; }
    pub struct Counting;
    unsafe impl GlobalAlloc for Counting {
        unsafe fn alloc(&self, l: Layout) -> *mut u8 {
            N.with(|n| n.set(n.get() + 1));
            unsafe { System.alloc(l) }
        }
        unsafe fn realloc(&self, p: *mut u8, l: Layout, size: usize) -> *mut u8 {
            N.with(|n| n.set(n.get() + 1));
            unsafe { System.realloc(p, l, size) }
        }
        unsafe fn dealloc(&self, p: *mut u8, l: Layout) {
            unsafe { System.dealloc(p, l) }
        }
    }
    #[global_allocator]
    static A: Counting = Counting;
    /// This thread's allocations so far (the other tests run on their own threads).
    pub fn count() -> u64 {
        N.with(Cell::get)
    }
}

/// The 0 B / step rule with PRACTICE's step: Ichigo in KESSA (a HARD CPU attached to him) against the GUARD ALL dummy (its cancel
/// presses, the :threat hook over his clones, the refills), then the dummy as the CPU (both brains thinking, the MCTS's rollouts
/// with the shared options): no allocation in any battle step after a warm-up.
#[test]
fn practice_step_allocates_nothing() {
    let (mut m, mut s) = scene(2803);
    let (p1, k) = (m.p1, m.knobs.clone());
    duel_sim::debug::force_form(&mut m, p1, Form::Kessa);
    let mut b = Brain::new(Difficulty::Hard, k.ai_delay.get("hard", 14));
    b.off = false;
    m.fighter.get_mut(p1).unwrap().brain = Some(Box::new(b));
    m.pilot.get_mut(p1).unwrap().cam_relative = false;
    m.practice.with(|o| (o.counter, o.inf) = (true, true));
    assert_eq!(m.fighter.get(p1).unwrap().character, Some(Character::Ichigo));
    let run = |m: &mut Match, s: &mut Search, warm: usize, n: usize| {
        for _ in 0..warm {
            flow::sim_step(m, s, &mut NoInput, &mut NoLook);
        }
        let (a0, mut moves) = (alloc::count(), 0);
        for _ in 0..n {
            flow::sim_step(m, s, &mut NoInput, &mut NoLook);
            moves += (m.fighter.get(m.p2).unwrap().state == State::Move) as u64; // (a plain count: no allocation)
        }
        assert_eq!((m.fatal, m.flow), (None, Flow::Battle));
        (alloc::count() - a0, moves)
    };
    let (a, moves) = run(&mut m, &mut s, 600, 3000);
    assert!(moves > 0, "the GUARD ALL dummy answered with a move");
    duel_sim::debug::debug_command(&mut m, &mut s, 2832);
    m.log_on = false;
    m.log.clear();
    let (b, _) = run(&mut m, &mut s, 600, 3000);
    eprintln!("practice_step_allocates_nothing: {a} allocations vs GUARD ALL ({moves} dummy move steps), {b} vs DUMMY CPU ({} rollouts)", s.mc_stats[1]);
    assert_eq!((a, b), (0, 0));
    // (M5 Task 6, Task 2's carry) a waiting DRIVE level with both CPUs searching: RESET POSITION with P1 AWAKEN on DRIVE 50 and GAUGES
    // INFINITE off (PRACTICE-AW-APPLY! leaves the latch NIL: he has not awakened), 3000 steps, in which every step runs the AWAKEN row,
    // live and in the DUMMY CPU's rollouts, until a rollout in which he awakens sets the latch (M5-R3's leak). That pass is the warm-up: the
    // fresh pair's rollouts make P1's stand-in brain (human after the reset) and grow its CPU slots once (`rollout_start`,
    // `core_brain_step`'s `Vec<Slot>`, as after any new pair: duel-app tests/alloc.rs). Then the row chosen again (PAUSE-DO's
    // PRACTICE-AW-APPLY!: still not awakened, so it waits again) and 3000 steps counted.
    m.practice.with(|o| (o.inf, o.aw) = (false, 5));
    duel_sim::practice::reset(&mut m);
    let pass = |m: &mut Match, s: &mut Search| {
        assert!(!m.practice.get().aw_done && !m.gauges.get(m.p1).unwrap().awakened, "DRIVE 50 waits");
        let (r0, a0, mut waiting, mut wr) = (s.mc_stats[1], alloc::count(), 0u64, 0i64);
        for _ in 0..3000 {
            let (w0, r) = (!m.practice.get().aw_done, s.mc_stats[1]);
            flow::sim_step(m, s, &mut NoInput, &mut NoLook);
            waiting += !m.practice.get().aw_done as u64;
            wr += if w0 { s.mc_stats[1] - r } else { 0 }; // (rollouts in a step that began with the level waiting)
        }
        assert_eq!(m.fatal, None);
        (alloc::count() - a0, waiting, s.mc_stats[1] - r0, wr)
    };
    let w = pass(&mut m, &mut s);
    duel_sim::practice::aw_apply(&mut m);
    let c = pass(&mut m, &mut s);
    eprintln!("  waiting DRIVE level (allocations, steps waiting, rollouts, rollouts while waiting): warm-up {w:?}, counted {c:?}");
    // (c.3 is 1 on the frozen rules: the one rollout that sets the latch ends the wait, M5-R3's leak, so this bar has no margin: a
    // change that ends the wait a rollout earlier fails it without a 0 B regression; lengthen the pass then)
    assert!(c.1 > 0 && c.3 > 0, "the level waited while the CPUs searched (rollouts while waiting: {}, the bar 1, no margin)", c.3);
    assert_eq!(c.0, 0);
}

/// M5 Task 8 (the lead's carry from Task 6's note): a new pair keeps the rollouts at 0 B. The DUMMY CPU searching against P1 (human:
/// every rollout puts a stand-in brain in his seat), then RESET POSITION (PRACTICE-RESET) and RESTART (PAUSE-DO's START-MATCH), each a
/// respawn: new handles in the same slots. `mcts::rollout_start` keeps the last stand-in by the slot pairing `Store::clone_from` uses,
/// so the rollouts after a respawn reuse it; before the fix they boxed a new `Brain` and grew its reserves (3 allocations). The respawn
/// call itself (outside every battle step: a pause row) is counted apart and printed.
#[test]
fn respawn_rollouts_allocate_nothing() {
    let (mut m, mut s) = scene(2803);
    duel_sim::debug::debug_command(&mut m, &mut s, 2832);
    m.log_on = false;
    m.log.clear();
    let run = |m: &mut Match, s: &mut Search| {
        let (r0, a0) = (s.mc_stats[1], alloc::count());
        for _ in 0..3000 {
            flow::sim_step(m, s, &mut NoInput, &mut NoLook);
        }
        assert_eq!(m.fatal, None);
        (alloc::count() - a0, s.mc_stats[1] - r0)
    };
    let warm = run(&mut m, &mut s);
    assert!(warm.1 > 0, "the DUMMY CPU searched");
    type Respawn = fn(&mut Match, &mut Search);
    let respawns: [(&str, Respawn); 2] =
        [("RESET POSITION", |m, _| practice::reset(m)), ("RESTART", |m, s| flow::start_match(m, s))];
    for (name, respawn) in respawns {
        let (p1, a0) = (m.p1, alloc::count());
        respawn(&mut m, &mut s);
        let at = alloc::count() - a0;
        assert!(m.p1 != p1 && m.p1.slot() == p1.slot(), "{name}: a new handle in the same slot");
        let (a, rollouts) = run(&mut m, &mut s);
        eprintln!("respawn_rollouts_allocate_nothing: {name}: {at} allocations in the respawn call, then {a} in 3000 steps ({rollouts} rollouts)");
        assert_eq!(m.flow, Flow::Battle, "{name}");
        assert!(rollouts > 0, "{name}: the DUMMY CPU searched after the respawn");
        assert_eq!(a, 0, "{name}");
    }
}
