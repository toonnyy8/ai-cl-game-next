//! M5 Task 3: the masher. tests/duel-rules/masher.lisp's 19 checks, ported check for check (each names its Lisp line); then the
//! seats (MASHER-APPLY!, debug 81030-81033) on a CPU match, and the 0 B / step rule with a masher seat against a thinking CPU.
use duel_data::Data;
use duel_sim::components::{Character, Difficulty, Sym};
use duel_sim::cpu::masher::{self, Pick};
use duel_sim::cpu::Search;
use duel_sim::ecs::Entity;
use duel_sim::flow::{self, NoInput};
use duel_sim::look::{LookEvent, NoLook};
use duel_sim::state::Match;
use std::collections::HashMap;

fn data() -> &'static Data {
    static D: std::sync::OnceLock<Data> = std::sync::OnceLock::new();
    D.get_or_init(Data::embedded)
}

fn knobs() -> &'static duel_sim::knobs::Knobs {
    static K: std::sync::OnceLock<duel_sim::knobs::Knobs> = std::sync::OnceLock::new();
    K.get_or_init(|| duel_sim::knobs::Knobs::from(data()).expect("knobs"))
}

fn kw(s: &'static str) -> Sym {
    Sym(s)
}

// ---------------------------------------------------------------- tests/duel-rules/masher.lisp

/// Lines 5-14: the rates are the pre-registered ones and sum to 1; a press is the command it names; the stick is (strafe toward).
#[test]
fn masher_lisp_tables() {
    let d = knobs();
    let b: Vec<_> = masher::buttons(d).collect();
    let s: Vec<_> = masher::sticks(d).collect();
    // 5
    let names: Vec<(Option<Sym>, f32)> = b.iter().map(|r| (r.name, r.chance)).collect();
    let want = [(Some(":J"), 0.50), (Some(":SP"), 0.15), (Some(":STEP"), 0.10), (Some(":HOHO"), 0.07), (Some(":BURST"), 0.04),
        (Some(":AWAKEN"), 0.04), (None, 0.10)];
    assert_eq!(names, want.iter().map(|&(n, c)| (n.map(kw), c)).collect::<Vec<_>>());
    // 7
    let names: Vec<(Sym, f32)> = s.iter().map(|r| (r.name, r.chance)).collect();
    let want = [(":TOWARD", 0.55), (":AWAY", 0.15), (":LEFT", 0.10), (":RIGHT", 0.10), (":NEUTRAL", 0.10)];
    assert_eq!(names, want.iter().map(|&(n, c)| (kw(n), c)).collect::<Vec<_>>());
    // 9, 10 (REDUCE #'+ over single-floats)
    assert!((1.0 - b.iter().fold(0.0f32, |a, r| a + r.chance)).abs() < 1e-6);
    assert!((1.0 - s.iter().fold(0.0f32, |a, r| a + r.chance)).abs() < 1e-6);
    // 12
    let acts: Vec<(Option<Sym>, bool)> = b.iter().map(|r| (r.action, r.modded)).collect();
    let want = [(Some(":QUICK"), false), (Some(":QUICK"), true), (Some(":STEP"), false), (Some(":STEP"), true), (Some(":AWAKEN"), false),
        (Some(":AWAKEN"), true), (None, false)];
    assert_eq!(acts, want.iter().map(|&(a, m)| (a.map(kw), m)).collect::<Vec<_>>());
    // 15
    let st: Vec<(f32, f32)> = s.iter().map(|r| (r.strafe, r.toward)).collect();
    assert_eq!(st, [(0.0, 1.0), (0.0, -1.0), (-1.0, 0.0), (1.0, 0.0), (0.0, 0.0)]);
}

/// Lines 17-32: the pick's shares over an even grid match the rates (button by U1, stick by U3); every (hold, gap) pair equally often
/// over an even grid of U2 (uniform, independent), inside 2-12 / 0-10.
#[test]
fn masher_lisp_pick_distribution() {
    let d = knobs();
    let n = 10000;
    let (mut bs, mut ss): (HashMap<Option<&str>, i32>, HashMap<&str, i32>) = Default::default(); // (by name: Sym is not Hash)
    for i in 0..n {
        let u = (i as f32 + 0.5) / n as f32;
        let p = masher::pick(d, u, 0.5, u, true).unwrap();
        *bs.entry(p.button.map(|s| s.0)).or_default() += 1;
        *ss.entry(p.stick.0).or_default() += 1;
    }
    // 24, 26
    assert!(masher::buttons(d).all(|r| ((*bs.get(&r.name.map(|s| s.0)).unwrap_or(&0) as f32 / n as f32) - r.chance).abs() < 2e-3), "{bs:?}");
    assert!(masher::sticks(d).all(|r| ((*ss.get(&r.name.0).unwrap_or(&0) as f32 / n as f32) - r.chance).abs() < 2e-3), "{ss:?}");
    let (mut h, n) = (HashMap::<(i64, i64), i32>::new(), 121 * 50);
    for i in 0..n {
        let p = masher::pick(d, 0.5, (i as f32 + 0.5) / n as f32, 0.5, true).unwrap();
        *h.entry((p.frames, p.gap)).or_default() += 1;
    }
    assert_eq!(h.len(), 121); // 30
    assert!(h.values().all(|&v| v == 50), "{h:?}"); // 31
    assert!(h.keys().all(|&(f, g)| (2..=12).contains(&f) && (0..=10).contains(&g))); // 32
}

/// Lines 33-38: the ends of [0,1); 0.5 is past J's 0.50 (SP); no decision between events.
#[test]
fn masher_lisp_pick_ends() {
    let d = knobs();
    let p = |b: Option<&'static str>, f, g, s| Some(Pick { button: b.map(kw), frames: f, gap: g, stick: kw(s) });
    assert_eq!(masher::pick(d, 0.0, 0.0, 0.0, true), p(Some(":J"), 2, 0, ":TOWARD"));
    assert_eq!(masher::pick(d, 0.9999999, 0.9999999, 0.9999999, true), p(None, 12, 10, ":NEUTRAL"));
    assert_eq!(masher::pick(d, 0.5, 0.5, 0.5, true), p(Some(":SP"), 7, 5, ":TOWARD"));
    assert_eq!(masher::pick(d, 0.1, 0.1, 0.1, false), None);
}

/// Lines 40-55: over 20000 steps the clock draws exactly three uniforms per event, only on the event's first step; an event lasts
/// hold + 1 (the release) + gap steps; ~1540 events (mean 13 steps); every hold 2-12. The Lisp test's own LCG.
#[test]
fn masher_lisp_event_clock() {
    let d = knobs();
    let (mut seed, mut draws, mut events, mut left, mut ok, mut since, mut len) = (12345i64, 0, 0, 0, true, 0, 0);
    let mut holds = Vec::new();
    for _ in 0..20000 {
        let d0 = draws;
        let (p, l) = masher::next(d, left, || {
            draws += 1;
            seed = (seed * 1103515245 + 12345).rem_euclid(2147483648);
            seed as f32 / 2147483648.0
        });
        match p {
            Some(p) => {
                if !(events == 0 || since == len) {
                    ok = false; // (the last event lasted exactly its length)
                }
                events += 1;
                (since, len) = (1, p.frames + 1 + p.gap);
                holds.push(p.frames);
                ok &= draws - d0 == 3;
            }
            None => {
                since += 1;
                ok &= draws == d0;
            }
        }
        left = l;
    }
    assert!(ok); // 52
    assert_eq!(draws, 3 * events); // 53
    assert!(1000 < events && events < 3000, "{events}"); // 54
    assert!(holds.iter().all(|h| (2..=12).contains(h))); // 55
}

// ---------------------------------------------------------------- the seats

/// A KK CPU match with the seats of debug C set before it starts (START-MATCH's MASHER-APPLY!).
fn cpu_match(c: i64) -> (Match, Search) {
    cpu_match_at(c, Difficulty::Normal, Character::Kenpachi, Character::Kenpachi)
}

fn cpu_match_at(c: i64, dif: Difficulty, p1: Character, p2: Character) -> (Match, Search) {
    let (mut m, mut s) = (Match::new(data()), Search::new());
    m.difficulty = dif;
    flow::go_title(&mut m);
    duel_sim::debug::debug_command(&mut m, &mut s, c);
    duel_sim::debug::ensure_battle(&mut m, &mut s, p1, p2, true);
    (m, s)
}

/// The LOG-MSG lines the match queued (its looks' `Log`s).
fn logs(m: &Match) -> Vec<String> {
    m.looks.calls().filter_map(|e| if let LookEvent::Log(l) = e { Some(l.to_string()) } else { None }).collect()
}

fn mashers(m: &Match) -> [bool; 2] {
    [m.p1, m.p2].map(|e| m.fighter.get(e).unwrap().brain.as_ref().is_some_and(|b| b.masher))
}

/// 81030-81033: the seats (P1, P2, both, none) a START-MATCH applies; one log line per masher; the debug command mid-match applies
/// them at once (`(and *p1* *p2*)`), a seat without a brain stays human.
#[test]
fn masher_seats() {
    for (c, want) in [(81030, [true, false]), (81031, [false, true]), (81032, [true, true]), (81033, [false, false])] {
        let (m, _) = cpu_match(c);
        assert_eq!((m.masher_seats, mashers(&m)), (want, want), "{c}");
    }
    // (START-MATCH's line before its seed line, as the Lisp's)
    let (mut m, mut s) = cpu_match(81031);
    let l = logs(&m);
    assert_eq!(l.iter().filter(|l| l.starts_with("duel ma")).map(|l| &l[..14]).collect::<Vec<_>>(), ["duel masher P2", "duel match see"]);
    m.looks.clear();
    duel_sim::debug::debug_command(&mut m, &mut s, 81032);
    assert_eq!(mashers(&m), [true, true]);
    assert_eq!(logs(&m), ["debug cmd 81032", "duel masher P1", "duel masher P2"]); // (DEBUG-COMMAND logs first)
    // (no fighters yet: the seats only)
    let (mut m, mut s) = (Match::new(data()), Search::new());
    assert_eq!(m.p1, Entity::NIL);
    duel_sim::debug::debug_command(&mut m, &mut s, 81031);
    assert_eq!((m.masher_seats, logs(&m)), ([false, true], vec!["debug cmd 81031".to_string()])); // (only DEBUG-COMMAND's own line)
}

/// MASHER-STEP on a running match: P2's masher presses (a held button, `:MASH`), P1's thinking CPU plays on; a switched-off masher
/// presses nothing and centres his stick.
#[test]
fn masher_plays() {
    let (mut m, mut s) = cpu_match(81031);
    let p2 = m.p2;
    let mut mashed = 0;
    for _ in 0..1200 {
        flow::sim_step(&mut m, &mut s, &mut NoInput, &mut NoLook);
        let b = m.fighter.get(p2).unwrap().brain.as_ref().unwrap();
        mashed += (b.press_left > 0 && b.act == Some(Sym(":MASH"))) as i32;
    }
    assert_eq!(m.fatal, None);
    assert!(mashed > 100, "{mashed}");
    m.fighter.get_mut(p2).unwrap().brain.as_mut().unwrap().off = true;
    masher::step(&mut m, &mut NoInput, p2); // (MASHER-STEP itself: a sim step may skip the brains, in hitstop)
    let b = m.fighter.get(p2).unwrap().brain.as_ref().unwrap();
    assert_eq!((b.press_left, b.m_stick), (0, Sym(":NEUTRAL")));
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

/// The 0 B / step rule with a masher seat: a Kenpachi masher against an EASY and a NORMAL Ichigo (their MCTS's full-sim rollouts step
/// the masher too) and a HARD Kenpachi, both seats mashers, then an Ichigo, a Hisagi and a Yamamoto masher against a NORMAL Kenpachi
/// (their awakenings and forms): no allocation in any battle step after a 300-step warm-up, to the match's end or 20,000 steps. (It
/// found HOHO-RESUME's log name built with the log off, fighter/moves.rs.)
#[test]
fn masher_step_allocates_nothing() {
    use Character::*;
    let rows = [
        (81030, Difficulty::Easy, Kenpachi, Ichigo),
        (81030, Difficulty::Normal, Kenpachi, Ichigo),
        (81030, Difficulty::Hard, Kenpachi, Kenpachi),
        (81032, Difficulty::Normal, Kenpachi, Kenpachi),
        (81030, Difficulty::Normal, Ichigo, Kenpachi),
        (81030, Difficulty::Normal, Hisagi, Kenpachi),
        (81030, Difficulty::Normal, Yamamoto, Kenpachi),
    ];
    for (c, dif, p1, p2) in rows {
        let (mut m, mut s) = cpu_match_at(c, dif, p1, p2);
        m.log_on = false;
        for _ in 0..300 {
            flow::sim_step(&mut m, &mut s, &mut NoInput, &mut NoLook);
        }
        let a0 = alloc::count();
        let mut steps = 0;
        let mut awakened = false;
        for _ in 0..20000 {
            if !flow::battle_p(&m) {
                break;
            }
            flow::sim_step(&mut m, &mut s, &mut NoInput, &mut NoLook);
            awakened |= m.gauges.get(m.p1).is_some_and(|g| g.awakened); // (a plain read: no allocation)
            steps += 1;
        }
        let a = alloc::count() - a0;
        eprintln!("masher_step_allocates_nothing {c} {dif:?} {p1:?} vs {p2:?}: {a} allocations in {steps} steps ({} rollouts), P1 awakened {awakened}", s.mc_stats[1]);
        assert_eq!(m.fatal, None);
        assert!(steps > 1000, "{steps}");
        assert_eq!(a, 0, "{c}");
    }
}
