//! M5 Task 10 fix round 1: GATE-UPDATE's LOG-MSG rows (gate.lisp: the gate row, the evo line, CUP-ACC-LINE, ICHIGO-ACC-LINE,
//! HISAGI-ACC-LINE, the per-pairing summary) against the frozen Lisp's. The key: `tests/fixtures/gate-rows-2113.txt`, the `duel gate` /
//! `duel evo` / `duel cups` / `duel ichigo` / `duel hisagi` lines of the native frozen image (tools/simgate/run.lisp on
//! build/simgate/duel.fas, musl's libm preloaded: `ecl --norc --load tools/simgate/run.lisp -- build/simgate/duel.fas 31102 2113`,
//! 2 seeds of every pairing but the retired's, 20 matches, both CPUs thinking). The same commands through `flow::frame_headless`,
//! the page's frame (turbo: many steps a frame), each frame's rows read from `Match.pacing` in their `Msg::GateLine` order.
use duel_data::Data;
use duel_sim::components::Flow;
use duel_sim::cpu::Search;
use duel_sim::flow;
use duel_sim::look::{CineLook, LookEvent, LookSink};
use duel_sim::screens::Msg;
use duel_sim::state::Match;

fn data() -> &'static Data {
    static D: std::sync::OnceLock<Data> = std::sync::OnceLock::new();
    D.get_or_init(Data::embedded)
}

/// Keeps the gate rows of each frame (their text, as the page prints it) and drops every other look.
#[derive(Default)]
struct Rows(Vec<String>);
impl CineLook for Rows {}
impl LookSink for Rows {
    fn step(&mut self, m: &mut Match) {
        self.frame(m);
        m.looks.clear();
    }
    fn frame(&mut self, m: &mut Match) {
        for ev in m.looks.calls() {
            if let LookEvent::Log(Msg::GateLine(i)) = *ev {
                self.0.push(m.pacing.line(i));
            }
        }
        m.looks.take_calls();
    }
}

/// (Retired 2026-12-17, DEVLOG §910: Rukia on SELECT puts her into the gate's 5-fighter pairings and moves the seeded stream of every
/// later row, so the fixture is no longer the frozen Lisp's but this build's own rows, a regression pin; PARITY_RETIRED.md. Re-recorded 2026-12-25 for Lille's unretire (the 12 BARRO rows, their evo / cups lines and summaries): every line without BARRO is byte-identical to the old fixture (111 of 111), the 36 BARRO lines are new. Re-recorded again that day for the two awakening cinematics (RU-ZERO-CINE, LB-JILLIEL-CINE), with `GATE_WRITE=1`.)
#[test]
fn gate_rows_match_the_frozen_gate() {
    let want: Vec<&str> = include_str!("fixtures/gate-rows-2113.txt").lines().collect();
    let mut m = Match::new(data());
    let mut s = Search::new();
    flow::go_title(&mut m);
    for c in [31102, 2113] {
        duel_sim::debug::debug_command(&mut m, &mut s, c);
    }
    let mut rows = Rows::default();
    for _ in 0..2_000_000 {
        assert!(flow::frame_headless(&mut m, &mut s, &mut flow::NoInput, &mut rows), "a halt: {:?}", m.fatal);
        if m.gate.is_empty() && !m.gate_busy && m.gate_results.is_empty() && m.flow != Flow::Battle {
            break;
        }
    }
    let got: Vec<&str> = rows.0.iter().map(String::as_str).collect();
    if std::env::var_os("GATE_WRITE").is_some() {
        std::fs::write(concat!(env!("CARGO_MANIFEST_DIR"), "/tests/fixtures/gate-rows-2113.txt"), got.join("\n") + "\n").unwrap(); // (a requested change: re-record, then read its diff)
        return;
    }
    for (i, (g, w)) in got.iter().zip(&want).enumerate() {
        assert_eq!(g, w, "row {i}");
    }
    assert_eq!(got.len(), want.len());
}

/// M5 final review I2: debug 2114-2117 (`*gate-log*` t) — HASH-LOG's `pace t=N | FORM mM rR gG[!] kK wW | …` LOG-MSG line every 60
/// battle ticks (gate.lisp 76-81), against the frozen Lisp's. The key: `tests/fixtures/gate-pace-2116.txt`, the `pace t=` lines of the
/// native frozen image (`ecl --norc --load tools/simgate/run.lisp -- build/simgate/duel.fas 31101 2116`, musl's libm preloaded: one
/// seed of pairing 2, KENPACHI vs KENPACHI, both CPUs thinking, 294 lines).
#[test]
fn pace_lines_match_the_frozen_gate_log() {
    let want: Vec<&str> = include_str!("fixtures/gate-pace-2116.txt").lines().collect();
    let mut m = Match::new(data());
    let mut s = Search::new();
    flow::go_title(&mut m);
    for c in [31101, 2116] {
        duel_sim::debug::debug_command(&mut m, &mut s, c);
    }
    let mut rows = Rows::default();
    let mut got = Vec::new();
    for _ in 0..2_000_000 {
        assert!(flow::frame_headless(&mut m, &mut s, &mut flow::NoInput, &mut rows), "a halt: {:?}", m.fatal);
        got.extend(m.log.drain(..).filter(|l| l.starts_with("pace ")));
        if m.gate.is_empty() && !m.gate_busy && m.gate_results.is_empty() && m.flow != Flow::Battle {
            break;
        }
    }
    for (i, (g, w)) in got.iter().zip(&want).enumerate() {
        assert_eq!(g, w, "line {i}");
    }
    assert_eq!(got.len(), want.len());
}
