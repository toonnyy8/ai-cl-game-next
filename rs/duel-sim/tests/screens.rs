//! M3b Task 5: the screens in FLOW-SCREENS' slot (Review Focus 1) and ruling M3b-R1's refusal (PRACTICE's), on the keyboard device
//! (`duel_sim::keys::Keys`) through `flow::frame`, as the page runs them.
use duel_data::Data;
use duel_sim::components::{Character, Flow};
use duel_sim::cpu::Search;
use duel_sim::flow;
use duel_sim::keys::Keys;
use duel_sim::look::{CineLook, LookEvent, LookSink};
use duel_sim::screens::{sc, Msg};
use duel_sim::state::Match;

fn data() -> &'static Data {
    static D: std::sync::OnceLock<Data> = std::sync::OnceLock::new();
    D.get_or_init(Data::embedded)
}

/// A sink that keeps the screens' sounds and log lines (the immediate calls of a frame) and drops the rest, and what each frame's
/// `frame_begin` (SCREEN-FX-UPDATE's place: the screen effects' timers run out by RDT, or by 0 while paused) saw.
#[derive(Default)]
struct Cap {
    sfx: Vec<&'static str>,
    msgs: Vec<Msg>,
    begins: Vec<(bool, f32)>,
}
impl CineLook for Cap {}
impl LookSink for Cap {
    fn frame_begin(&mut self, m: &mut Match, rdt: f32) {
        self.begins.push((m.paused, rdt));
    }
    fn step(&mut self, m: &mut Match) {
        self.frame(m);
        m.looks.clear();
    }
    fn frame(&mut self, m: &mut Match) {
        for ev in m.looks.calls() {
            match *ev {
                LookEvent::Sfx(k) => self.sfx.push(k),
                LookEvent::Log(l) => self.msgs.push(l),
                _ => {}
            }
        }
        m.looks.take_calls();
    }
}

struct Rig {
    m: Match,
    s: Search,
    k: Keys,
    look: Cap,
    f: i64,
}

impl Rig {
    fn new() -> Rig {
        let mut m = Match::new(data());
        flow::go_title(&mut m);
        Rig { m, s: Search::new(), k: Keys::default(), look: Cap::default(), f: 0 }
    }
    /// One frame (the stub's dt) with these keys pressed this frame (down and up again within it).
    fn frame(&mut self, press: &[u16]) {
        for &p in press {
            self.k.key(p, true);
            self.k.key(p, false);
        }
        self.f += 1;
        self.k.now_ms = self.f as f64 * (50.0 / 3.0);
        assert!(flow::frame(&mut self.m, &mut self.s, &mut self.k, &mut self.look, flow::raw_dt(self.f)), "{:?}", self.m.unported);
        flow::frame_end(&mut self.m, &mut self.s);
        self.k.end_frame();
    }
    fn frames(&mut self, n: usize) {
        for _ in 0..n {
            self.frame(&[]);
        }
    }
}

/// Review Focus 1: the screens run after the frame's commands and FLOW-UPDATE's `(incf *ft* rdt)`, so a press acts on the screen the
/// Lisp's acts on.
#[test]
fn screens_run_in_flow_screens_slot() {
    // a command on the press's frame acts first: 2505 (VS CPU, P2 idle, the intro skipped) with Esc in the same frame pauses its battle
    let mut r = Rig::new();
    r.frames(2);
    r.m.cmds.push_back(2505);
    r.frame(&[sc::ESCAPE]);
    assert_eq!((r.m.flow, r.m.paused), (Flow::Battle, true), "the command's battle took the press");
    // the pause's timer stops the frame after the press: the press's frame still counted its dt
    let mut r = Rig::new();
    r.m.cmds.push_back(2505);
    r.frames(30);
    let ft0 = r.m.ft;
    r.frame(&[sc::ESCAPE]);
    let ft1 = r.m.ft;
    assert!(r.m.paused && ft1 > ft0, "the press's frame ran its (incf *ft* rdt) before the pause");
    // the screen effects' timers (SCREEN-FX-UPDATE at GAME-FRAME's start, before FLOW-UPDATE): the press's frame still ran them by
    // its rdt; they stop (dt 0: paused) from the frame after
    let b = r.look.begins.len();
    assert!(!r.look.begins[b - 1].0 && r.look.begins[b - 1].1 > 0.0, "the press's frame: SCREEN-FX-UPDATE by rdt, not paused yet");
    r.frame(&[]);
    assert!(r.look.begins[b].0, "the frame after the press: SCREEN-FX-UPDATE sees the pause (its timers stop)");
    r.frames(2);
    assert_eq!(r.m.ft, ft1, "paused: *ft* stands from the frame after the press");
    r.frame(&[sc::ESCAPE]);
    let b = r.look.begins.len();
    assert!(r.look.begins[b - 1].0, "the resume's frame: SCREEN-FX-UPDATE still paused (the screens unpause after it)");
    assert!(!r.m.paused && r.m.ft == ft1, "the resume's frame: FLOW-UPDATE's increment came before the screens unpaused");
    r.frame(&[]);
    assert!(r.m.ft > ft1);
    // the K.O. (debug 2401: P1 wins), its cinematic skipped by Enter, then RESULTS: Enter held on every frame confirms on exactly the
    // first frame whose *ft* (after the increment) is past 2.5 s; REMATCH leaves *ft* 0
    let mut r = Rig::new();
    r.m.cmds.push_back(2401);
    r.frames(60);
    r.frame(&[sc::RETURN]);
    let mut guard = 0;
    while r.m.flow != Flow::Results {
        r.frame(&[]);
        guard += 1;
        assert!(guard < 600, "no RESULTS");
    }
    assert_eq!(r.m.ft, 0.0);
    loop {
        let before = r.m.ft;
        r.frame(&[sc::RETURN]);
        if r.m.flow != Flow::Results {
            assert!(before + flow::raw_dt(r.f) > 2.5 && before <= 2.5, "REMATCH on the first frame past 2.5 s (ft {before} before it)");
            break;
        }
        assert!(r.m.ft <= 2.5, "still RESULTS at ft {}", r.m.ft);
    }
    assert_eq!((r.m.flow, r.m.ft, r.m.match_seed), (Flow::Intro, 0.0, ((r.f as f64 * 50.0 / 3.0).floor() as i64) % 100000));
    // an intro skip: the press's frame ends the cinematic in its steps (BEGIN-BATTLE's SET-FLOW): *ft* 0 there
    r.frames(10);
    r.frame(&[sc::RETURN]);
    assert_eq!((r.m.flow, r.m.ft), (Flow::Battle, 0.0));
}

/// Ruling M3b-R1 (PRACTICE only since M4b Task 8): PRACTICE on MODE plays `:back`, stays, logs once; nothing stops.
#[test]
fn practice_is_refused() {
    let mut r = Rig::new();
    r.frames(30);
    r.frame(&[sc::RETURN]); // TITLE -> MODE
    assert_eq!(r.m.flow, Flow::Mode);
    r.frame(&[sc::DOWN]); // PRACTICE
    r.look = Cap::default();
    r.frame(&[sc::RETURN]);
    assert_eq!((r.m.flow, r.m.scr.menu), (Flow::Mode, 1), "PRACTICE refused: MODE stays");
    assert_eq!(r.look.msgs, [Msg::Refused { name: "PRACTICE", milestone: "M5" }]);
    assert_eq!(r.look.msgs[0].to_string(), "duel: PRACTICE is not ported yet (M5)");
    assert!(r.look.sfx.contains(&"back"));
    r.frames(5);
    assert!(r.m.unported.is_none() && r.look.msgs.len() == 1, "logged once, nothing stopped");
}

/// Review Focus 5 (M4b Task 8, M4b-R1): SELECT with nobody refused. Yamamoto's confirm is taken on every seat (`:confirm`, no log
/// line, his intro clip) and START-MATCH plays him: VS CPU as P1 and as the CPU, CPU VS CPU as both CPUs (the mirror), VS PLAYER as
/// P2; each match runs from its intro into the battle. Nothing is refused, nothing stops (each frame asserts it).
#[test]
fn yamamoto_confirms() {
    use duel_sim::screens::sc::{DOWN, LEFT, RETURN, RIGHT};
    let names = |r: &Rig| [r.m.p1, r.m.p2].map(|e| r.m.fighter.get(e).and_then(|f| f.character));
    // MODE row (VS CPU 0, VS PLAYER 2, CPU VS CPU 3), then the two picks by cycling: each confirm is one `:confirm`, no refusal
    let play = |row: usize, want: [Character; 2]| {
        let mut r = Rig::new();
        r.frames(30);
        r.frame(&[RETURN]); // TITLE -> MODE
        for _ in 0..row {
            r.frame(&[DOWN]);
        }
        r.frame(&[RETURN]);
        assert_eq!(r.m.flow, Flow::Select);
        for side in 0..2 {
            while r.m.picks[side] != want[side] {
                r.frame(&[RIGHT]);
            }
            r.look = Cap::default();
            r.frame(&[RETURN]);
            // (VS PLAYER's second confirm starts the match: its `duel -> INTRO` / `duel match seed` lines, no refusal)
            assert_eq!(r.look.sfx, ["confirm"], "{want:?}: side {side} confirmed");
            assert!(r.look.msgs.iter().all(|m| !matches!(m, Msg::Refused { .. })), "{want:?}: side {side}: {:?}", r.look.msgs);
        }
        if r.m.flow == Flow::Select {
            r.frame(&[RETURN]); // the difficulty (VS PLAYER has none)
        }
        assert_eq!((r.m.flow, names(&r)), (Flow::Intro, want.map(Some)), "{want:?}: the match starts");
        r.frames(30);
        r.frame(&[RETURN]); // the intro skipped
        r.frames(600);
        assert_eq!((r.m.flow, r.m.unported), (Flow::Battle, None), "{want:?}: the battle plays");
        assert!(r.look.msgs.iter().all(|m| !matches!(m, Msg::Refused { .. })));
    };
    use Character::{Hisagi, Ichigo, Kenpachi, Yamamoto};
    play(0, [Yamamoto, Kenpachi]);
    play(0, [Hisagi, Yamamoto]);
    play(3, [Yamamoto, Yamamoto]);
    play(2, [Ichigo, Yamamoto]);
    // the cursor's LEFT reaches him too (Ichigo -> Kenpachi -> Yamamoto: PLAYABLE-ROSTER's order)
    let mut r = Rig::new();
    r.frames(30);
    r.frame(&[RETURN]);
    r.frame(&[RETURN]);
    r.frame(&[LEFT]);
    r.frame(&[LEFT]);
    assert_eq!(r.m.picks[0], Yamamoto);
    r.frame(&[RETURN]);
    assert_eq!(r.m.scr.select_phase, 1, "Yamamoto confirmed: the CPU's pick");
}

/// Debug 2404 (LM-RESULTS-SCENE 3; the plan's "2403", one off: 2401-2403 are the three outcomes): SELECT with P1 Hisagi and P2 Ichigo.
/// Since M4a Task 10 his confirm is taken (`:confirm`, no log line): P2's pick, then the difficulty, and Hisagi vs Ichigo starts.
#[test]
fn results_scene_hisagi_starts() {
    let mut r = Rig::new();
    r.frames(2);
    r.m.cmds.push_back(2404);
    r.frame(&[]);
    assert_eq!((r.m.flow, r.m.picks), (Flow::Select, [Character::Hisagi, Character::Ichigo]));
    r.look = Cap::default();
    r.frame(&[sc::RETURN]);
    assert_eq!((r.m.flow, r.m.scr.select_phase), (Flow::Select, 1));
    assert_eq!((r.look.sfx.as_slice(), r.look.msgs.len()), (&["confirm"][..], 0));
    r.frame(&[sc::RETURN]);
    r.frame(&[sc::RETURN]);
    assert_eq!(r.m.flow, Flow::Intro);
    r.frames(120);
    assert!(r.m.unported.is_none() && r.look.msgs.iter().all(|m| !matches!(m, Msg::Refused { .. })), "nothing refused, nothing stopped");
}
