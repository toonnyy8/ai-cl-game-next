//! port: duel/lisp/gate.lisp — seeded CPU vs CPU, the pairing gate and GATE-UPDATE. The hash line is hashline.rs; the gate's
//! pacing bookkeeping (cups, pace lines) and its log rows are debug output the sim never reads (not ported).
use crate::components::Character;
use crate::cpu::Search;
use crate::flow::start_match;
use crate::state::{Match, Mode};

/// port: START-CVC: seeded CPU vs CPU; PAIR None draws both from SEED (debug 2000+s: not ported).
pub fn start_cvc(m: &mut Match, s: &mut Search, seed: i64, pair: Option<[Character; 2]>) {
    m.match_seed = seed;
    m.mode = Mode::CpuCpu;
    m.pacing_log = true; // (the pacing lines: PACE, CUP-ACC-STEP; Ichigo's ICS slots, IC-ACC-WATCH)
    m.difficulty = m.gate_difficulty;
    // cpu: *blow-aways* 0 and the pacing resets: the gate's log rows
    m.rng.seed(seed);
    m.picks = match pair {
        Some(p) => p,
        None => {
            // (nth (floor (* (length r) (sim-rnd01))) r) twice over PLAYABLE-ROSTER (*roster* without *retired*), P1 first
            let k = &m.data.kits; // (&'static data)
            let n = k.roster.iter().filter(|c| !k.retired.contains(c)).count();
            let mut pick = || {
                let i = (n as f32 * m.rng.rnd01()).floor() as usize;
                let name = k.roster.iter().filter(|c| !k.retired.contains(c)).nth(i).unwrap();
                Character::from_name(name).unwrap()
            };
            [pick(), pick()]
        }
    };
    start_match(m, s);
}

/// port: START-PAIR-GATE: seeds gate-seed0 + 1 .. + gate-seeds of roster C1 against roster C2, back to back.
pub fn start_pair_gate(m: &mut Match, s: &mut Search, c1: i64, c2: i64) {
    let roster = &m.data.kits.roster;
    let ch = |i: i64| roster.get(i as usize).and_then(|s| Character::from_name(s));
    let (Some(a), Some(b)) = (ch(c1), ch(c2)) else {
        // (`(nth c *roster*)` NIL past the roster: the first match's START-MATCH errors, if the gate has one; a retired slot halts in
        // GATE-UPDATE like any retired pairing)
        if m.gate_seeds >= 1 {
            crate::debug::scenes::halt(m, "start-pair-gate: no character in that roster slot");
        }
        return;
    };
    (m.turbo, m.skip_cines, m.log_on, m.gate_busy) = (true, false, false, false);
    m.gate_results.clear();
    m.gate = (m.gate_seed0 + 1..=m.gate_seed0 + m.gate_seeds).map(|s| (s, [a, b])).collect();
    gate_update(m, s);
}

/// port: GATE-UPDATE (per frame): record a finished gate match, start the next, end the gate.
pub fn gate_update(m: &mut Match, s: &mut Search) {
    if m.gate_busy && m.flow == crate::components::Flow::Results {
        let ko = [m.p1, m.p2].iter().any(|&e| m.gauges.get(e).is_some_and(|g| g.konpaku == 0));
        m.gate_results.push((m.picks, ko));
        // log-msg: the gate row, the evo line, the cups / Ichigo / Hisagi lines
        m.gate_busy = false;
    }
    if !m.gate_busy {
        if let Some((seed, pair)) = m.gate.pop_front() {
            // (a retired pairing (START-GATE's CHAR-PAIRS, a START-PAIR-GATE slot): START-CVC's FIND-KIT errors, the fatal overlay; this runs
            // between steps, and `flow::frame` ends the frame on it: M5-R4 a)
            if pair.iter().any(|c| m.data.kits.retired.iter().any(|r| Character::from_name(r) == Some(*c))) {
                return crate::debug::scenes::halt(m, "start-cvc: unknown kit (a retired pairing)");
            }
            start_cvc(m, s, seed, Some(pair));
            m.gate_busy = true;
        } else if !m.gate_results.is_empty() {
            // log-msg: the per-pairing summary
            m.gate_results.clear();
            m.turbo = false;
        }
    }
}
