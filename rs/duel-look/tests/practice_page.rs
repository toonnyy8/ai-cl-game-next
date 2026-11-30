//! M5 Task 6: PRACTICE on the page, through the page's loop (`flow::frame`, `draw_frame`, `flow::frame_end`) on the keyboard device:
//! MODE's PRACTICE row confirmed (no refusal since M3b-R1 left), SELECT's "CHOOSE THE DUMMY", a PRACTICE match; the pause's rows
//! (flow.lisp PAUSE-ITEMS) in the HUD model's strings 10 + i, against the frozen labels; and the pause frames' 0 heap allocations
//! (every row moved, a waiting DRIVE level included). The counter is per thread: the other tests' threads are not counted.
use duel_data::Data;
use duel_look::hud::menu_data::sel_title;
use duel_look::{draw_frame, FrameOut, Scene, SceneInputs};
use duel_sim::components::{Character, Flow};
use duel_sim::cpu::Search;
use duel_sim::flow;
use duel_sim::keys::Keys;
use duel_sim::screens::{sc, Msg};
use duel_sim::state::{Match, Mode};
use std::alloc::{GlobalAlloc, Layout, System};
use std::cell::Cell;

thread_local! { static N: Cell<u64> = const { Cell::new(0) }; }
struct Counting;
unsafe impl GlobalAlloc for Counting {
    unsafe fn alloc(&self, l: Layout) -> *mut u8 {
        let _ = N.try_with(|n| n.set(n.get() + 1));
        unsafe { System.alloc(l) }
    }
    unsafe fn realloc(&self, p: *mut u8, l: Layout, size: usize) -> *mut u8 {
        let _ = N.try_with(|n| n.set(n.get() + 1));
        unsafe { System.realloc(p, l, size) }
    }
    unsafe fn dealloc(&self, p: *mut u8, l: Layout) {
        unsafe { System.dealloc(p, l) }
    }
}
#[global_allocator]
static A: Counting = Counting;
fn count() -> u64 {
    N.with(Cell::get)
}

fn data() -> &'static Data {
    static D: std::sync::OnceLock<&'static Data> = std::sync::OnceLock::new();
    D.get_or_init(|| Box::leak(Box::new(Data::embedded())))
}

struct Rig {
    m: Match,
    s: Search,
    k: Keys,
    sc: Scene<'static>,
    out: FrameOut,
    f: i64,
    msgs: Vec<String>,
}

impl Rig {
    fn new() -> Rig {
        let inputs = SceneInputs { width: 1280, height: 720, density: 1.0, msaa: 1, render_scale: 1.0, pixel_lights: 8, coarse: false, scene_scale_cap: 1.0, safe_top: 0.0, safe_bottom: 0.0 };
        let mut m = Match::new(data());
        flow::go_title(&mut m);
        Rig { m, s: Search::new(), k: Keys::default(), sc: Scene::new(data(), inputs), out: FrameOut::default(), f: 0, msgs: Vec::new() }
    }
    /// One page frame with these keys pressed in it; its LOG-MSG lines kept when KEEP. The allocations it made.
    fn frame_k(&mut self, press: &[u16], keep: bool) -> u64 {
        let a0 = count();
        for &p in press {
            self.k.key(p, true);
            self.k.key(p, false);
        }
        self.f += 1;
        self.k.now_ms = self.f as f64 * (50.0 / 3.0);
        let rdt = flow::raw_dt(self.f);
        assert!(flow::frame(&mut self.m, &mut self.s, &mut self.k, &mut self.sc, rdt), "stopped: {:?} {:?}", self.m.unported, self.m.halt);
        draw_frame(&mut self.sc, &mut self.m, rdt, &mut self.out);
        flow::frame_end(&mut self.m, &mut self.s);
        self.k.end_frame();
        let n = count() - a0;
        if keep {
            self.msgs.extend(self.sc.msgs.iter().map(Msg::to_string));
        }
        n
    }
    fn frame(&mut self, press: &[u16]) {
        self.frame_k(press, true);
    }
    fn frames(&mut self, n: usize) {
        for _ in 0..n {
            self.frame(&[]);
        }
    }
    /// The pause rows the HUD model holds (V18 of them from string 10).
    fn rows(&self) -> Vec<String> {
        let md = &self.sc.hud.model;
        (0..md.v[18] as usize).map(|i| md.hstr(10 + i).to_string()).collect()
    }
}

/// MODE -> PRACTICE -> SELECT ("CHOOSE THE DUMMY" for the second pick) -> a PRACTICE match with no timer.
#[test]
fn practice_confirms() {
    let mut r = Rig::new();
    r.frames(30);
    r.frame(&[sc::RETURN]); // TITLE -> MODE
    r.frame(&[sc::DOWN]); // PRACTICE
    r.frame(&[sc::RETURN]);
    assert_eq!((r.m.flow, r.m.mode), (Flow::Select, Mode::Practice), "PRACTICE taken: SELECT");
    r.frame(&[sc::RETURN]); // P1's pick
    let ui = &r.sc.hud.ui.v;
    assert_eq!(sel_title(ui[2], ui[6]), "CHOOSE THE DUMMY", "SELECT's second pick (phase {}, mode {})", ui[2], ui[6]);
    r.frame(&[sc::RETURN]); // the dummy
    r.frame(&[sc::RETURN]); // the difficulty, the camera
    assert_eq!(r.m.flow, Flow::Intro);
    let seed = r.msgs.iter().find(|l| l.starts_with("duel match seed")).expect("START-MATCH's line");
    assert!(seed.ends_with("PRACTICE ICHIGO vs KENPACHI NORMAL"), "{seed}");
    assert!(r.msgs.iter().all(|l| !l.contains("not ported")), "{:?}", r.msgs);
    r.frames(30);
    r.frame(&[sc::RETURN]); // the intro skipped
    let t0 = r.m.timer;
    r.frames(300);
    assert_eq!((r.m.flow, r.m.timer), (Flow::Battle, t0), "PRACTICE: the battle plays, no timer");
    assert_eq!([r.m.p1, r.m.p2].map(|e| r.m.fighter.get(e).and_then(|f| f.character)), [Some(Character::Ichigo), Some(Character::Kenpachi)]);
}

/// The pause's 15 rows (PRACTICE's 14, two-handed CAMERA) in the model, the frozen labels (flow.lisp PAUSE-LABEL; the frozen page's
/// `duel practice …` lines, build/oracle/pages/duel-practice.log); a row moved by left / right writes the record, logs, and the model's
/// row follows; RESET POSITION resets.
#[test]
fn practice_pause_rows() {
    let mut r = Rig::new();
    r.frames(2);
    r.m.cmds.push_back(2800); // (PRACTICE, Kenpachi vs Kenpachi, the dummy on GUARD ALL)
    r.frames(10);
    r.frame(&[sc::ESCAPE]);
    r.frame(&[]);
    assert!(r.m.paused);
    assert_eq!(
        r.rows(),
        [
            "RESUME", "RESET POSITION", "DUMMY  GUARD ALL", "COUNTER  OFF", "HP REFILL  AUTO", "GAUGES  NORMAL", "FLASH STEP  KEEP",
            "P1 AWAKEN  0", "P1 HP  100%", "P1 KONPAKU  9", "DUMMY HP  100%", "DUMMY KONPAKU  9", "CHARACTER SELECT", "TITLE",
            "CAMERA  BEHIND",
        ]
    );
    // DUMMY: right twice, left once; then down to each row and right once (COUNTER .. DUMMY KONPAKU), left on P1 HP
    r.msgs.clear();
    for _ in 0..2 {
        r.frame(&[sc::DOWN]);
    }
    r.frame(&[sc::RIGHT]);
    r.frame(&[sc::RIGHT]);
    r.frame(&[sc::LEFT]);
    for _ in 0..9 {
        r.frame(&[sc::DOWN]);
        r.frame(&[sc::RIGHT]);
    }
    r.frame(&[sc::UP]);
    r.frame(&[sc::UP]);
    r.frame(&[sc::UP]);
    r.frame(&[sc::LEFT]); // P1 HP back
    let practice: Vec<&str> = r.msgs.iter().filter(|l| l.starts_with("duel practice") && !l.contains("awaken level")).map(String::as_str).collect();
    assert_eq!(
        practice,
        [
            "duel practice DUMMY  GUARD AFTER HIT", "duel practice DUMMY  CPU", "duel practice DUMMY  GUARD AFTER HIT", "duel practice COUNTER  J1",
            "duel practice HP REFILL  OFF", "duel practice GAUGES  INFINITE", "duel practice FLASH STEP  FULL", "duel practice P1 AWAKEN  50",
            "duel practice P1 HP  75%", "duel practice P1 KONPAKU  1", "duel practice DUMMY HP  75%", "duel practice DUMMY KONPAKU  1",
            "duel practice P1 HP  100%",
        ]
    );
    assert!(r.msgs.contains(&"duel practice awaken level 50: awaken 50. sub 0. drive 0. awakened NIL".to_string()), "{:?}", r.msgs);
    r.frame(&[]);
    assert_eq!(&r.rows()[2..12], [
        "DUMMY  GUARD AFTER HIT", "COUNTER  J1", "HP REFILL  OFF", "GAUGES  INFINITE", "FLASH STEP  FULL", "P1 AWAKEN  50", "P1 HP  100%",
        "P1 KONPAKU  1", "DUMMY HP  75%", "DUMMY KONPAKU  1",
    ]);
    assert_eq!(r.sc.hud.model.v[17], r.m.scr.menu, "the cursor");
    let o = r.m.practice.get();
    assert_eq!((o.rows, o.counter, o.refill, o.inf, o.fs, o.aw), ([100, 1, 75, 1], true, false, true, 1, 1));
    // RESET POSITION: unpaused, the reset line, the battle again; the options kept
    for _ in 0..7 {
        r.frame(&[sc::UP]);
    }
    assert_eq!(r.m.scr.menu, 1);
    r.msgs.clear();
    r.frame(&[sc::RETURN]);
    assert!(!r.m.paused && r.msgs.iter().any(|l| l == "duel practice reset"), "{:?}", r.msgs);
    assert_eq!(r.m.practice.get().rows, [100, 1, 75, 1]);
    // one-handed: no CAMERA row (14)
    r.m.settings.one_hand = true;
    r.frame(&[sc::ESCAPE]);
    r.frame(&[]);
    assert_eq!(r.rows().len(), 14);
}

/// Every pause frame allocates nothing: the pause opening, the cursor over all 15 rows, each option row moved both ways (its label
/// written into the model, its `duel practice` line), P1 AWAKEN on DRIVE 50 before he has awakened (the level waits: PRACTICE-STEP applies
/// it each step once resumed, with its line), the resume and 600 steps of play with the waiting level. Counted from the pause on; the
/// RESET POSITION frame (a fresh pair) is not pressed.
#[test]
fn pause_frames_allocate_nothing() {
    let mut r = Rig::new();
    r.frames(2);
    r.m.cmds.push_back(2800);
    r.frames(60);
    r.m.log_on = false;
    let mut n = 0;
    let mut count_frame = |r: &mut Rig, press: &[u16]| n += r.frame_k(press, false);
    count_frame(&mut r, &[sc::ESCAPE]);
    assert!(r.m.paused);
    for row in 0..15 {
        for k in [sc::RIGHT, sc::LEFT, sc::RIGHT, sc::LEFT] {
            if (2..12).contains(&row) {
                count_frame(&mut r, &[k]);
            }
        }
        count_frame(&mut r, &[sc::DOWN]);
    }
    // P1 AWAKEN (row 7) to DRIVE 50: five rights from 0
    for _ in 0..7 {
        count_frame(&mut r, &[sc::DOWN]);
    }
    assert_eq!(r.m.scr.menu, 7);
    for _ in 0..5 {
        count_frame(&mut r, &[sc::RIGHT]);
    }
    let o = r.m.practice.get();
    assert_eq!((o.aw, o.aw_done), (5, false), "DRIVE 50 waits for his awakening");
    count_frame(&mut r, &[sc::ESCAPE]);
    assert!(!r.m.paused);
    let t0 = r.m.match_tick;
    for _ in 0..600 {
        count_frame(&mut r, &[]);
    }
    assert!(r.m.match_tick - t0 >= 590 && !r.m.practice.get().aw_done, "the steps ran with the level waiting");
    assert_eq!(n, 0, "pause / practice frames allocated");
}
