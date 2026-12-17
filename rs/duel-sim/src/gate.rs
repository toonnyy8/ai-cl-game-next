//! port: duel/lisp/gate.lisp — seeded CPU vs CPU, the pairing gate and GATE-UPDATE with its LOG-MSG rows (the gate row, the evo line,
//! the cups / Ichigo / Hisagi lines, the per-pairing summary), and the gate's pacing bookkeeping the rows print (components.lisp
//! `*pacing*` / PACE, gate.lisp `*cup-acc*` / CUP-ACC-STEP): debug counters the sim never reads, outside the snapshot as in the Lisp
//! (neither is a sim-state.lisp root; a rollout writes neither: WITH-ROLLOUT binds `*pacing-log*` NIL and runs no HASH-LOG). The
//! hash line is hashline.rs.
use crate::components::{Character, State};
use crate::cpu::Search;
use crate::ecs::Entity;
use crate::flow::start_match;
use crate::screens::Msg;
use crate::state::{Match, Mode, Winner};
use std::fmt::Write as _;

/// One part of a PACE key: a name (a keyword's or a string's, as `~a` prints it) or an integer.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Part {
    S(&'static str),
    I(i64),
}

/// port: a PACE key — a keyword, or ichigo.lisp IC-KEY's parts joined by `-` and interned. The rows print it `~(~a~)` (lower case).
/// ponytail: keys compare by their parts, not by the interned name; no two sites build the same name from other parts.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct PaceKey(pub [Option<Part>; 3]);

impl PaceKey {
    pub const fn kw(s: &'static str) -> PaceKey {
        PaceKey([Some(Part::S(s)), None, None])
    }
    pub const fn of(a: Part, b: Part) -> PaceKey {
        PaceKey([Some(a), Some(b), None])
    }
    pub const fn of3(a: Part, b: Part, c: Part) -> PaceKey {
        PaceKey([Some(a), Some(b), Some(c)])
    }
    /// FNV-1a over the parts: PACE tests it before the parts (an Ichigo side holds a few dozen keys, his move names among them, and
    /// his PACE runs every step: comparing every key's names was a cvc match's cost, M6_NOTES §6).
    fn fp(&self) -> u64 {
        let eat = |h: u64, b: u8| (h ^ b as u64).wrapping_mul(0x100_0000_01b3);
        self.0.iter().fold(0xcbf2_9ce4_8422_2325, |h, p| match p {
            None => eat(h, 0),
            Some(Part::S(s)) => s.bytes().fold(eat(h, 1), eat),
            Some(Part::I(n)) => n.to_le_bytes().into_iter().fold(eat(h, 2), eat),
        })
    }
}

impl std::fmt::Display for PaceKey {
    fn fmt(&self, f: &mut std::fmt::Formatter) -> std::fmt::Result {
        for (i, p) in self.0.iter().flatten().enumerate() {
            if i > 0 {
                f.write_char('-')?;
            }
            match *p {
                Part::S(s) => s.chars().try_for_each(|c| f.write_char(c.to_ascii_lowercase()))?,
                Part::I(n) => write!(f, "{n}")?,
            }
        }
        Ok(())
    }
}

/// gate.lisp CUP-ACC-RESET's counters: 0, the last form (14) -1 (none).
const CUPS_RESET: [i64; 15] = [0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, -1];

/// The distinct PACE keys a side holds in a match, reserved once (the plists' "few dozen"; a gate's step allocates nothing below it).
pub const PACE_KEYS: usize = 256;
/// `Pacing.slots`' size per side.
pub const PACE_SLOTS: usize = 64;

/// `*pacing*` (per side: key -> count, oldest first; the Lisp's plist puts a new key on its front, so the rows print it reversed),
/// `*cup-acc*` (per side: CUP-ACC-STEP's 15 counters) and the rows a GATE-UPDATE formatted this frame (`Msg::GateLine` indexes them).
#[derive(Debug)]
pub struct Pacing {
    /// (the key's `fp`, the key, its count)
    pub keys: [Vec<(u64, PaceKey, i64)>; 2],
    /// Per side, `fp % PACE_SLOTS` -> the index + 1 of the key PACE last found there (0: none): the step's own keys (Ichigo's
    /// KESSA-TICKS, Hisagi's OUT-FRAMES and band) skip the search.
    pub slots: [[u16; PACE_SLOTS]; 2],
    pub cups: [[i64; 15]; 2],
    pub lines: Vec<String>,
}

/// The gate's counters outside the snapshot (`state::Outside`: a clone, a snapshot, a restore shares them; nothing allocates after
/// `Match::new` while a side holds at most `PACE_KEYS` keys). CUP-ACC-STEP, PACE and the frame's clear write it 2-4 times a step of a
/// cvc match (M6_NOTES §6: why the cell is no lock).
pub type PacingCell = crate::state::Outside<Pacing>;

/// `Match::new`'s empty counters.
pub fn pacing_cell() -> PacingCell {
    let v = || Vec::with_capacity(PACE_KEYS);
    crate::state::Outside::new(Pacing { keys: [v(), v()], slots: [[0; PACE_SLOTS]; 2], cups: [CUPS_RESET; 2], lines: Vec::new() })
}

impl PacingCell {
    /// The text of `Msg::GateLine(i)` (the page prints it in the message's place).
    pub fn line(&self, i: u16) -> String {
        self.with(|p| p.lines.get(i as usize).cloned().unwrap_or_default())
    }
}

/// port: components.lisp PACE / PACE-ADD — add N to fighter E's count KEY while `*pacing-log*` is on (a new key the newest).
pub fn pace(m: &Match, e: Entity, key: PaceKey, n: i64) {
    if !m.pacing_log {
        return;
    }
    let side = crate::fighter::fighter(m, e).side as usize;
    let fp = key.fp();
    m.pacing.with(|p| {
        let (v, slot) = (&mut p.keys[side], &mut p.slots[side][(fp % PACE_SLOTS as u64) as usize]);
        let is = |c: &(u64, PaceKey, i64)| c.0 == fp && c.1 == key;
        // (the key's slot first, then the search: either way the same entry, so the rows never see the slots)
        let at = (*slot as usize).checked_sub(1).filter(|&i| v.get(i).is_some_and(is)).or_else(|| v.iter().position(is));
        match at {
            Some(i) => v[i].2 += n,
            None => v.push((fp, key, n)),
        }
        *slot = at.unwrap_or(v.len() - 1) as u16 + 1;
    });
}

/// port: components.lisp PACING-RESET and gate.lisp CUP-ACC-RESET (START-CVC).
fn pacing_reset(m: &Match) {
    m.pacing.with(|p| {
        p.keys.iter_mut().for_each(Vec::clear);
        p.slots = [[0; PACE_SLOTS]; 2];
        p.cups = [CUPS_RESET; 2];
    });
}

/// port: gate.lisp HASH-LOG's pace line — while `*gate-log*` (debug 2114-2117), every 60 battle ticks a LOG-MSG `pace t=N` with, per
/// side, `| FORM mM rR gG[!] kK wW` (the meter, the guard gauge and the awakening gauge rounded as CL's ROUND).
pub fn pace_line(m: &mut Match) {
    if !(m.gate_log && m.flow == crate::components::Flow::Battle && m.match_tick > 0 && m.match_tick % 60 == 0) {
        return;
    }
    use crate::cl::round_f32 as r;
    let mut l = format!("pace t={}", m.match_tick);
    for e in [m.p1, m.p2] {
        let (f, g) = (m.fighter.get(e).expect("pace: FIGHTER"), m.gauges.get(e).expect("pace: GAUGES"));
        let bang = if g.guardless { "!" } else { "" };
        write!(l, " | {} m{} r{} g{}{bang} k{} w{}", f.form, r(g.meter), g.reishi, r(g.gg), g.konpaku, r(g.awaken)).unwrap();
    }
    m.log.push(l); // log-msg
}

/// port: gate.lisp CUP-ACC-STEP — per battle step outside cinematics, every Kenpachi side's cup bookkeeping (HASH-LOG, `*pacing-log*`).
pub fn cup_acc_step(m: &Match) {
    use crate::components::Form;
    if !(m.flow == crate::components::Flow::Battle && m.cine.is_none() && m.ents.alive(m.p1) && m.ents.alive(m.p2)) {
        return;
    }
    for e in [m.p1, m.p2] {
        let f = crate::fighter::fighter(m, e);
        let c = if f.character == Some(Character::Kenpachi) {
            // ((position form '(:nozarashi :ryote :nomihose :bankai :kataude)): only the Shikai and the Bankai are forms of the data)
            match f.form {
                Form::Nozarashi => Some(0),
                Form::Bankai => Some(3),
                _ => None,
            }
        } else {
            None
        };
        m.pacing.with(|p| {
            let a = &mut p.cups[f.side as usize];
            let last = a[14];
            if let Some(c) = c {
                a[c as usize] += 1;
                let k = match (last, c) {
                    (0, 1) => Some(5),
                    (1, 2) => Some(6),
                    (2, 1) => Some(7),
                    (1, 0) => Some(8),
                    (2, 0) => Some(9),
                    _ => None,
                };
                if let Some(k) = k {
                    a[k] += 1;
                }
                if (1..=2).contains(&c) {
                    if f.dist > 4.2 {
                        a[(9 + c) as usize] += 1;
                    }
                    if matches!(f.state, State::Guard | State::GuardHit) {
                        a[(11 + c) as usize] += 1;
                    }
                }
            }
            a[14] = c.unwrap_or(-1);
        });
    }
}

/// `~,1f` / `~,0f` of a single-float (the rows' seconds).
fn ff(x: f32, d: u32) -> String {
    crate::cl::fmt_fixed_f32(x, d)
}

/// The match's length in seconds without its cinematics (flow.lisp MATCH-PLAY-TICKS / 60.0).
fn play_secs(m: &Match) -> f32 {
    crate::rules::play_ticks(m.knobs.match_seconds, m.timer) as f32 / 60.0
}

/// GATE-UPDATE's rows for a finished match: the gate row, the evo line, CUP-ACC-LINE, ICHIGO-ACC-LINE, HISAGI-ACC-LINE (formatted
/// here, once a match: debug lines between frames).
fn match_rows(m: &Match, out: &mut Vec<String>) {
    let (seed, [c1, c2]) = (m.match_seed, m.picks);
    let fi = |e| crate::fighter::fighter(m, e);
    let secs = play_secs(m);
    let w = match m.winner {
        Some(Winner::Side(0)) => "P1",
        Some(Winner::Side(_)) => "P2",
        _ => "DRAW",
    };
    // port: gate.lisp 147 (log-msg "duel gate row seed ~d ~a ~a secs ~,1f winner ~a forms ~a ~a blow ~d ko ~d" ...)
    out.push(format!("duel gate row seed {seed} {c1} {c2} secs {} winner {w} forms {} {} blow {} ko {}", ff(secs, 1), fi(m.p1).form,
        fi(m.p2).form, m.blow_aways, (m.timer > 0) as i64));
    // port: gate.lisp 151 (log-msg "duel evo seed ~d P1 ~,1f P2 ~,1f secs ~,1f" ...): the first EVOLUTION per side (-1: none)
    let evo = |e| ff(m.gauges.get(e).map_or(-1, |g| g.evo_t) as f32 / 60.0, 1);
    out.push(format!("duel evo seed {seed} P1 {} P2 {} secs {}", evo(m.p1), evo(m.p2), ff(secs, 1)));
    // port: gate.lisp CUP-ACC-LINE — a line per side that was awakened Kenpachi
    m.pacing.with(|p| {
        for i in 0..2 {
            let a = &p.cups[i];
            if a[..5].iter().sum::<i64>() > 0 {
                let opp = fi(if i == 0 { m.p2 } else { m.p1 }).character.map_or("NIL", Character::name);
                out.push(format!(
                    "duel cups seed {seed} P{} vs {opp} frames {} {} {} {} {} up12 {} up23 {} dn32 {} dn21 {} cash {} far {} {} guard {} {}",
                    i + 1, a[0], a[1], a[2], a[3], a[4], a[5], a[6], a[7], a[8], a[9], a[10], a[11], a[12], a[13]
                ));
            }
        }
    });
    // port: ichigo.lisp ICHIGO-ACC-LINE, then hisagi.lisp HISAGI-ACC-LINE: a line per side that played him, his plist newest first
    for (who, head) in [(Character::Ichigo, "ichigo"), (Character::Hisagi, "hisagi")] {
        for e in [m.p1, m.p2] {
            if !m.ents.alive(e) || fi(e).character != Some(who) {
                continue;
            }
            let f = fi(e);
            let flag = if who == Character::Ichigo {
                format!("awakened {}", if m.gauges.get(e).is_some_and(|g| g.awakened) { "T" } else { "NIL" })
            } else {
                format!("form {}", f.form)
            };
            let mut l = format!("duel {head} {} seed {seed} {flag} ", crate::fighter::side_name(m, e));
            m.pacing.with(|p| {
                for (i, (_, k, n)) in p.keys[f.side as usize].iter().rev().enumerate() {
                    let _ = write!(l, "{}{k} {n}", if i > 0 { " " } else { "" });
                }
            });
            out.push(l);
        }
    }
}

/// port: GATE-UPDATE's summary — per pairing of `*pairs*` with results: its matches, K.O.s, median, min, max and every length.
fn summary_rows(m: &Match, out: &mut Vec<String>) {
    let names = |r: &duel_data::tuning::Value| [0, 1].map(|i| Character::from_name(r[i].as_str().expect("a *pairs* name")));
    for pr in m.data.tuning["*PAIRS*"].as_array().expect("*pairs*").iter().map(names) {
        let rs: Vec<&([Character; 2], f32, bool)> = m.gate_results.iter().filter(|r| pr == [Some(r.0[0]), Some(r.0[1])]).collect();
        if rs.is_empty() {
            continue;
        }
        let mut secs: Vec<f32> = rs.iter().map(|r| r.1).collect();
        secs.sort_by(f32::total_cmp);
        let all: Vec<String> = secs.iter().map(|&x| ff(x, 0)).collect();
        out.push(format!("duel gate {} {}: {} matches, KOs {}, median {} s, min {}, max {} | {}", rs[0].0[0], rs[0].0[1], secs.len(),
            rs.iter().filter(|r| r.2).count(), ff(secs[secs.len() / 2], 1), ff(secs[0], 1), ff(secs[secs.len() - 1], 1), all.join(" ")));
    }
}

/// Log ROWS through the look queue in order (`Msg::GateLine`: the page prints `Match.pacing`'s line in the message's place).
fn log_rows(m: &mut Match, rows: Vec<String>) {
    let base = m.pacing.with(|p| {
        let b = p.lines.len();
        p.lines.extend(rows);
        b
    });
    let n = m.pacing.with(|p| p.lines.len());
    for i in base..n {
        m.look(crate::look::LookEvent::Log(Msg::GateLine(i as u16)));
    }
}

/// The kits retired when the CPU reference seeds were found (the Lisp freeze): the seeded draw keeps that four-fighter pool, so
/// un-retiring a fighter does not move every seed's pairing. A fighter retired since is still skipped (`kits.retired`).
const SEED_POOL_RETIRED: [&str; 4] = ["lille", "rukia", "senjumaru", "barro"];

/// port: START-CVC: seeded CPU vs CPU; PAIR None draws both from SEED (debug 2000+s: not ported).
pub fn start_cvc(m: &mut Match, s: &mut Search, seed: i64, pair: Option<[Character; 2]>) {
    m.match_seed = seed;
    m.mode = Mode::CpuCpu;
    m.pacing_log = true; // (the pacing lines: PACE, CUP-ACC-STEP; Ichigo's ICS slots, IC-ACC-WATCH)
    m.difficulty = m.gate_difficulty;
    m.blow_aways = 0; // *blow-aways* 0
    pacing_reset(m); // (cup-acc-reset) (pacing-reset)
    m.rng.seed(seed);
    m.picks = match pair {
        Some(p) => p,
        None => {
            // (nth (floor (* (length r) (sim-rnd01))) r) twice over PLAYABLE-ROSTER (*roster* without *retired*), P1 first
            let k = &m.data.kits; // (&'static data)
            let pool = |c: &&String| !k.retired.contains(*c) && !SEED_POOL_RETIRED.contains(&c.as_str());
            let n = k.roster.iter().filter(pool).count();
            let mut pick = || {
                let i = (n as f32 * m.rng.rnd01()).floor() as usize;
                let name = k.roster.iter().filter(pool).nth(i).unwrap();
                Character::from_name(name).unwrap()
            };
            [pick(), pick()]
        }
    };
    start_match(m, s);
}

/// port: START-PAIR-GATE: seeds gate-seed0 + 1 .. + gate-seeds of roster C1 against roster C2, back to back.
pub fn start_pair_gate(m: &mut Match, s: &mut Search, c1: i64, c2: i64) {
    m.gate_log = false; // (the Lisp's SETF runs before any slot is read)
    let roster = &m.data.kits.roster;
    let ch = |i: i64| roster.get(i as usize).and_then(|s| Character::from_name(s));
    let (Some(a), Some(b)) = (ch(c1), ch(c2)) else {
        // (`(nth c *roster*)` NIL past the roster: the first match's START-MATCH errors, if the gate has one; a retired slot halts in
        // GATE-UPDATE like any retired pairing)
        if m.gate_seeds >= 1 {
            crate::debug::scenes::fatal(m, "start-pair-gate: no character in that roster slot");
        }
        return;
    };
    (m.turbo, m.skip_cines, m.log_on, m.gate_busy) = (true, false, false, false); // (and `*gate-log*` nil: above)
    m.gate_results.clear();
    m.gate = (m.gate_seed0 + 1..=m.gate_seed0 + m.gate_seeds).map(|s| (s, [a, b])).collect();
    gate_update(m, s);
}

/// port: GATE-UPDATE (per frame): record a finished gate match, start the next, end the gate.
pub fn gate_update(m: &mut Match, s: &mut Search) {
    if m.gate_busy && m.flow == crate::components::Flow::Results {
        let ko = [m.p1, m.p2].iter().any(|&e| m.gauges.get(e).is_some_and(|g| g.konpaku == 0));
        let secs = play_secs(m);
        m.gate_results.push((m.picks, secs, ko));
        let mut rows = Vec::new();
        match_rows(m, &mut rows);
        log_rows(m, rows);
        m.gate_busy = false;
    }
    if !m.gate_busy {
        if let Some((seed, pair)) = m.gate.pop_front() {
            // (a retired pairing (START-GATE's CHAR-PAIRS, a START-PAIR-GATE slot): START-CVC's FIND-KIT errors, the fatal overlay; this runs
            // between steps, and `flow::frame` ends the frame on it: M5-R4 a)
            if pair.iter().any(|c| m.data.kits.retired.iter().any(|r| Character::from_name(r) == Some(*c))) {
                return crate::debug::scenes::fatal(m, "start-cvc: unknown kit (a retired pairing)");
            }
            start_cvc(m, s, seed, Some(pair));
            m.gate_busy = true;
        } else if !m.gate_results.is_empty() {
            let mut rows = Vec::new();
            summary_rows(m, &mut rows);
            log_rows(m, rows);
            m.gate_results.clear();
            m.turbo = false;
        }
    }
}
