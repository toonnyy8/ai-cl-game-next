//! port: duel/lisp/debug.lisp's scenario and knob handlers (the registry's rows in `ranges`), gate.lisp START-GATE, and the per-step
//! debug systems GOD-UPDATE / PROBE-UPDATE (main.lisp SIM-STEP, sim-state.lisp SIM-STEP-LEAN) with DEBUG-KNOBS-LINE (START-MATCH).
use super::{ensure_battle, force_cmd, force_form, place};
use crate::cl::Num;
use crate::components::Character::{self, Ichigo, Kenpachi};
use crate::components::{Burst, Form, Phase, State, Sym};
use crate::cpu::Search;
use crate::ecs::Entity;
use crate::state::Match;

/// debug.lisp `*probe*`: the running mash probe's start tick (debug 2320), a global outside the snapshot (sim-state.lisp's roots do not
/// list it). One cell shared by every clone of the match (`state::Outside`, as `practice::Shared`: ruling M5-R3): a CPU rollout's PROBE-UPDATE that runs
/// past the probe's 60 steps ends the live probe, as in the Lisp (reachable: 2320, then 2105 turns P2's brain on). A clone is the same
/// run; a second, independent run starts from `Match::new`.
pub type Probe = crate::state::Outside<Option<i64>>;

/// ECL's text, as SHOW-FATAL prints it, for a fighter slot read on the NIL of a missing fighter (`(fighter-form (fighter nil))`:
/// LHUD-P2-FORM without fighters). Probed on the host ECL against the frozen native image (M6_NOTES §7).
pub const NO_FIGHTER: &str = "In function STRUCTURE-REF, the value of the first argument is  NILwhich is not of the expected type FIGHTER";
/// ECL's text for PLACE without fighters (`(setf (model-flash (model nil)) 0f0)`, after CLEAR-HAZARDS, FX-CLEAR and TIME-RESET). Probed
/// as `NO_FIGHTER`.
pub const NO_MODEL: &str = "In function STRUCTURE-SET, the value of the first argument is  NILwhich is not of the expected type MODEL";

/// A Lisp error in a debug handler (M5-R4 a): the page's fatal overlay names it and the game stops (`Match.fatal`).
pub(crate) fn fatal(m: &mut Match, why: &'static str) {
    m.fatal.get_or_insert(why);
}

/// P2's brain for a debug handler's write, or None after `practice::brainless` when he has none (VS PLAYER's human P2: the Lisp's
/// `(setf (brain-… nil) …)` error, `practice::NO_BRAIN`; a brainless replay's detached seat: nothing written).
pub(crate) fn p2_brain(m: &mut Match) -> Option<&mut crate::cpu::Brain> {
    let p2 = m.p2;
    if m.fighter.get(p2).is_none_or(|f| f.brain.is_none()) {
        crate::practice::brainless(m);
        return None;
    }
    m.fighter.get_mut(p2).and_then(|f| f.brain.as_deref_mut())
}

/// `*p1*` / `*p2*` with a fighter each, or the halt the Lisp's `(fighter nil)` is (no fighters spawned yet).
pub(crate) fn sides(m: &mut Match, why: &'static str) -> Option<(Entity, Entity)> {
    if m.fighter.get(m.p1).is_some() && m.fighter.get(m.p2).is_some() {
        Some((m.p1, m.p2))
    } else {
        fatal(m, why);
        None
    }
}

/// port: gate.lisp START-GATE — the seed gate of P: 0-2 pairing p, 3 every pairing (the retired's out), 10+k pairing k alone, 100+i
/// roster character i's pairings (CHAR-PAIRS); seeds `*gate-seed0*` + 1 .. + `*gate-seeds*` each, back to back. A pairing that does not
/// exist: its log line, no gate. `*pairs*` is ROSTER-PAIRS (tuning.json `*PAIRS*`, the same list at load).
/// A retired pairing is queued as the Lisp queues it: GATE-UPDATE halts when it comes up (START-CVC's FIND-KIT error), here for the
/// gate's first match, in a later frame for one further down the list (CHAR-PAIRS of a playing character with a retired earlier one).
pub fn start_gate(m: &mut Match, s: &mut Search, p: i64) {
    let names = |r: &duel_data::tuning::Value| [0, 1].map(|i| r[i].as_str().expect("a *pairs* name").to_string());
    let all: Vec<[String; 2]> = m.data.tuning["*PAIRS*"].as_array().expect("*pairs*").iter().map(names).collect();
    let roster = &m.data.kits.roster;
    let retired = |c: &String| m.data.kits.retired.contains(c);
    let pairs: Vec<[String; 2]> = if p == 3 {
        all.iter().filter(|pr| !retired(&pr[0]) && !retired(&pr[1])).cloned().collect()
    } else if p >= 100 {
        let i = (p - 100) as usize;
        let pos = |c: &String| roster.iter().position(|r| r == c).expect("a roster name");
        if i < roster.len() { all.iter().filter(|pr| pos(&pr[0]).max(pos(&pr[1])) == i).cloned().collect() } else { vec![] }
    } else {
        let k = if p < 10 { p } else { p - 10 } as usize;
        all.get(k).cloned().into_iter().collect()
    };
    if pairs.is_empty() {
        m.log.push(format!("duel gate: no pairing for {p} ({} pairings)", all.len())); // log-msg
        return;
    }
    let ch = |c: &String| Character::from_name(c).expect("a roster character");
    let ok: Vec<[Character; 2]> = pairs.iter().map(|pr| [ch(&pr[0]), ch(&pr[1])]).collect();
    (m.turbo, m.skip_cines, m.log_on, m.gate_log) = (true, false, false, false);
    m.gate_results.clear();
    m.gate = ok.iter().flat_map(|&pr| (m.gate_seed0 + 1..=m.gate_seed0 + m.gate_seeds).map(move |sd| (sd, pr))).collect();
    crate::gate::gate_update(m, s);
}

/// port: FORCE-SPECIAL (2300+k): Kenpachi's scenes (P1 Kenpachi vs an idle Ichigo, CPUs off): 5 his Shikai 7 m out told SP1 (NIL in the
/// Shikai: nothing starts), 6 his Breaker 3.5 m into P2's held guard, 8 the stance 4 m out, 9 BUTTAGIRU and 10 the SP2 charge 5 m out,
/// 13 the Shikai, 65 the Shikai 4 m out with a cup up the old NOME ladder (its look: the `:rung` event's, `KitProbe`); 7 a Hoho out of
/// Kenpachi's K (Ichigo 2.4 m from him); 11 both awakening gauges full (Hisagi's scripts); 14 P2 at 200 Reishi. Any other k: nothing
/// (CASE without a clause: the retired kits' scenes).
pub fn force_special(m: &mut Match, s: &mut Search, k: i64) {
    m.cine_hold = false;
    let ken = |m: &mut Match, s: &mut Search, d: Option<f32>| {
        ensure_battle(m, s, Kenpachi, Ichigo, false);
        if let Some(d) = d {
            place(m, d);
        }
    };
    match k {
        5 => {
            ken(m, s, Some(7.0));
            let p1 = m.p1;
            force_form(m, p1, Form::Nozarashi);
            force_cmd(m, p1, "sp1");
        }
        6 => {
            ken(m, s, Some(3.5));
            let (p1, p2, tick) = (m.p1, m.p2, m.match_tick);
            let f = m.fighter.get_mut(p2).expect("P2");
            (f.state, f.guard_t, f.state_t) = (State::Guard, 30, tick);
            if let Some(b) = p2_brain(m) {
                (b.press, b.press_left) = (Some(Sym(":GUARD")), 120); // (off: held)
            } else if m.fatal.is_some() {
                return; // (VS PLAYER: the Lisp's error before FORCE-CMD)
            }
            force_cmd(m, p1, "breaker");
        }
        7 => {
            ensure_battle(m, s, Ichigo, Kenpachi, false);
            place(m, 2.4);
            let (p1, p2) = (m.p1, m.p2);
            force_cmd(m, p2, "f");
            m.fighter.get_mut(p2).expect("P2").sf = 9;
            crate::fighter::start_hoho(m, p1);
        }
        8..=10 => {
            ken(m, s, Some([4.0, 5.0, 5.0][(k - 8) as usize]));
            let p1 = m.p1;
            force_cmd(m, p1, ["sig", "sp1", "sp2"][(k - 8) as usize]);
        }
        11 => {
            // ((dolist (e (list *p1* *p2*)) (setf (gauges-awaken (gauges e)) …)): (fighter nil)'s error without P1)
            if m.fighter.get(m.p1).is_none() {
                return fatal(m, "debug 2311 without P1");
            }
            let max = m.knobs.awaken_max;
            for e in [m.p1, m.p2] {
                if let Some(g) = m.gauges.get_mut(e) {
                    g.awaken = max;
                }
            }
        }
        13 => {
            ken(m, s, None);
            let p1 = m.p1;
            force_form(m, p1, Form::Nozarashi);
        }
        14 => {
            if let Some((_, p2)) = sides(m, "debug 2314 without P2") {
                m.gauges.get_mut(p2).expect("P2's gauges").reishi = Num::I(200);
            }
        }
        65 => {
            ken(m, s, Some(4.0));
            let p1 = m.p1;
            force_form(m, p1, Form::Nozarashi);
            m.emit(crate::look::Event::Rung { e: p1, up: true }); // look: (emit :rung *p1* t)
        }
        _ => {}
    }
}

/// port: debug.lisp PROBE-MASH (2320): human P1 Ichigo 2 m from Kenpachi, whose switched-off CPU mashes Quick (PROBE-UPDATE).
pub fn probe_mash(m: &mut Match, s: &mut Search) {
    ensure_battle(m, s, Ichigo, Kenpachi, false);
    place(m, 2.0);
    m.probe.set(Some(m.match_tick)); // (set-probe :mash :quick): (KIND NAME t0)
}

/// port: debug.lisp PROBE-UPDATE (every step, after the systems): the mash probe's presses, J down every other step through P2's
/// switched-off brain's held button; ended after 60 steps. A P2 without a brain (2320 sent in a VS PLAYER battle, which ENSURE-BATTLE
/// keeps) is the Lisp's error inside the step (`p2_brain`: NO_BRAIN; PROBE-UPDATE is the step core's last call, and `flow::sim_step`
/// unwinds on it).
pub fn probe_update(m: &mut Match) {
    let Some(t0) = m.probe.get() else { return };
    let dt = m.match_tick - t0;
    let Some(b) = p2_brain(m) else { return };
    (b.press, b.press_mod, b.press_left) = (Some(Sym(":QUICK")), false, if dt % 2 == 0 { 1 } else { 0 });
    if dt > 60 {
        b.press_left = 0;
        m.probe.set(None);
    }
}

/// port: debug.lisp GOD-UPDATE (every step): while `*god*` (debug 2400), each live fighter's Reishi at least 400.
pub fn god_update(m: &mut Match) {
    if m.god {
        for e in [m.p1, m.p2] {
            if m.ents.alive(e)
                && let Some(g) = m.gauges.get_mut(e)
            {
                g.reishi = g.reishi.max(Num::I(400));
            }
        }
    }
}

/// port: debug.lisp FORCE-BURST (2321): P1 Ichigo 2 m from Kenpachi, two hits into Kenpachi's string (his J2 at frame 9, P1 flinching,
/// combo 2), bursts BLUE now.
pub fn force_burst(m: &mut Match, s: &mut Search) {
    ensure_battle(m, s, Ichigo, Kenpachi, false);
    place(m, 2.0);
    let (p1, p2) = (m.p1, m.p2);
    let j2 = crate::kit::kit_move(m.data, crate::fighter::kit_of(m, p2), "ke-j2").expect("Kenpachi's KE-J2");
    let id = crate::fighter::id_of(m, j2);
    crate::fighter::start_move(m, p2, id, None);
    m.fighter.get_mut(p2).expect("P2").sf = 9;
    let q = crate::fighter::pos_of(m, p2);
    crate::fighter::set_reaction(m, p1, Some(Phase::Flinch), 18, q[0], q[2], 0.0);
    m.fighter.get_mut(p1).expect("P1").combo_hits = 2;
    crate::gauges::burst(m, p1, Burst::Blue);
}

/// port: debug.lisp 2322-2325: Ichigo vs Kenpachi 3.5 m apart, P1's flash step full and no burst, `*one-hand*` ONE-HAND-EFFECTIVE-P (the
/// one-hand deck's scenes, deck-83000 / deck-83010); 2322-2324 P1 then bursts WHITE / BLUE / ORANGE.
pub fn deck_scene(m: &mut Match, s: &mut Search, c: i64) {
    ensure_battle(m, s, Ichigo, Kenpachi, false);
    place(m, 3.5);
    let (fs, p1) = (m.knobs.fs_max, m.p1);
    let g = m.gauges.get_mut(p1).expect("P1's gauges");
    (g.fs, g.burst) = (fs, None);
    m.settings.one_hand = m.settings.one_hand_effective_p();
    if c < 2325 {
        crate::gauges::burst(m, p1, [Burst::White, Burst::Blue, Burst::Orange][(c - 2322) as usize]);
    }
}

/// port: debug.lisp 2326: Ichigo vs Kenpachi 3 m apart, a clash now (CLASH!).
pub fn clash_scene(m: &mut Match, s: &mut Search, _c: i64) {
    ensure_battle(m, s, Ichigo, Kenpachi, false);
    place(m, 3.0);
    let (p1, p2) = (m.p1, m.p2);
    crate::combat::clash(m, p1, p2);
}

/// port: debug.lisp 2393 — P1 and P2 2.2 m apart, each vpad cleared and a switched-off CPU's held press let go (a guard). Without
/// fighters the Lisp's PLACE errors: the halt.
pub fn place_2393(m: &mut Match, _s: &mut Search, _c: i64) {
    if sides(m, "debug 2393 without fighters").is_none() {
        return;
    }
    place(m, 2.2);
    for e in [m.p1, m.p2] {
        m.pilot.get_mut(e).expect("a pilot").vpad.clear();
        if let Some(b) = m.fighter.get_mut(e).and_then(|f| f.brain.as_mut()) {
            b.press_left = 0;
        }
    }
}

/// port: debug.lisp 2496 — LHUD-SCENE with human Kenpachi vs Ichigo, then P1 in his Shikai at KAIHO L2 (the strip on the left plate).
pub fn lhud_scene_kenpachi(m: &mut Match, s: &mut Search, _c: i64) {
    super::lhud_scene(m, s, false, [Kenpachi, Ichigo]);
    let p1 = m.p1;
    force_form(m, p1, Form::Nozarashi);
    let g = m.gauges.get_mut(p1).expect("P1's gauges");
    (g.meter, g.meter_idle) = (2.0, 0);
}

/// port: debug.lisp 2505-2506 — `(lhud-scene (= c 2506))`: the phone scene in VS CPU (2505) or PRACTICE (2506).
pub fn lhud_phone_scene(m: &mut Match, s: &mut Search, c: i64) {
    let practice = c == 2506;
    super::lhud_scene_mode(m, s, practice, false, [Ichigo, Kenpachi]);
}

/// port: debug.lisp 2510-2512 — P1's SP pointer 1 / 2 / 3 (the stance shots); `(fighter *p1*)` on NIL errors: the halt.
pub fn p1_pointer(m: &mut Match, _s: &mut Search, c: i64) {
    let p1 = m.p1;
    match m.fighter.get_mut(p1) {
        Some(f) => f.ptr = c - 2509,
        None => fatal(m, "debug 2510-2512 without P1"),
    }
}

/// port: debug.lisp 2516 — P1 knocked down from where P2 stands (the wake-up roll).
pub fn knockdown_p1(m: &mut Match, _s: &mut Search, _c: i64) {
    if let Some((p1, p2)) = sides(m, "debug 2516 without fighters") {
        let q = crate::fighter::pos_of(m, p2);
        crate::fighter::set_reaction(m, p1, Some(Phase::Knockdown), 0, q[0], q[2], 0.0);
    }
}

/// port: debug.lisp BURST-BURN-TEST (2610+k): human P1 Ichigo 3.5 m from an idle Kenpachi bursts at once: k 0 BLUE with the flash step
/// full, 1 BLUE from 230, 2 WHITE from full.
pub fn burst_burn_test(m: &mut Match, s: &mut Search, k: i64) {
    ensure_battle(m, s, Ichigo, Kenpachi, false);
    place(m, 3.5);
    let (fs, p1) = (if k == 1 { 230.0 } else { m.knobs.fs_max }, m.p1);
    let g = m.gauges.get_mut(p1).expect("P1's gauges");
    (g.fs, g.burst) = (fs, None);
    crate::gauges::burst(m, p1, if k == 2 { Burst::White } else { Burst::Blue });
}

/// port: debug.lisp 2820-2822 (the SP scenes' S1): P2's flash step 100 / 130 / 300, then the `duel steal victim` line.
pub fn sp_victim_fs(m: &mut Match, _s: &mut Search, c: i64) {
    if let Some((_, p2)) = sides(m, "debug 2820-2822 without fighters") {
        m.gauges.get_mut(p2).expect("P2's gauges").fs = [100.0, 130.0, 300.0][(c - 2820) as usize];
        crate::hisagi::debug::steal_fs_line(m, "victim");
    }
}

/// port: debug.lisp 2827-2828 (S4): a breakthrough on P2 / P1 at a full flash step, through the real writers (CORE-XCH-OPEN!, then
/// CORE-BREAK! by the other side).
pub fn sp_breakthrough(m: &mut Match, _s: &mut Search, c: i64) {
    let Some((p1, p2)) = sides(m, "debug 2827-2828 without fighters") else { return };
    let v = if c == 2827 { p2 } else { p1 };
    m.gauges.get_mut(v).expect("gauges").fs = m.knobs.fs_max;
    crate::core_sim::core_xch_open(m, p1, p2);
    let o = crate::fighter::opp_of(m, v);
    crate::core_sim::core_break(m, o, v);
}

/// port: debug.lisp 2829-2833 (the CPU's control scenes, DUEL_AI_STRATEGY §11.20): 2829 the clash and the exchange SA chances at 1 for
/// every difficulty, 2830 P2's awakening gauge full, 2831 the awakening's break and Kikon chances at 1, 2833 P2 at HARD with an 8-frame
/// reaction ((brain *p2*) NIL, a human P2, errors: the halt); 2832 PRACTICE's DUMMY CPU from now (practice.rs).
pub fn cpu_control_scene(m: &mut Match, _s: &mut Search, c: i64) {
    let ones = || crate::knobs::KwFloats(["easy", "normal", "hard"].iter().map(|k| (k.to_string(), 1.0)).collect());
    match c {
        2829 => {
            let k = std::sync::Arc::make_mut(&mut m.knobs);
            (k.cai_clash_p, k.cai_xch_sa_p) = (ones(), ones());
        }
        2830 => {
            if let Some((_, p2)) = sides(m, "debug 2830 without fighters") {
                m.gauges.get_mut(p2).expect("P2's gauges").awaken = m.knobs.awaken_max;
            }
        }
        2831 => {
            let k = std::sync::Arc::make_mut(&mut m.knobs);
            (k.cai_awaken_break_p, k.cai_awaken_kikon_p) = (ones(), ones());
        }
        2832 => crate::practice::debug_dummy_cpu(m), // (setf (po-dummy *practice*) :cpu) (practice-dummy!)
        _ => {
            let p2 = m.p2;
            match m.fighter.get_mut(p2).and_then(|f| f.brain.as_mut()) {
                Some(b) => (b.difficulty, b.delay) = (crate::components::Difficulty::Hard, 8),
                None => fatal(m, "debug 2833: P2 has no brain"),
            }
        }
    }
}

/// port: debug.lisp DEBUG-KNOBS-LINE (START-MATCH, after its seed line): the `duel match knobs:` line of the `*debug-knobs*` (2600+k,
/// 22000+k, 23000+k) that differ from their load-time values; nothing when none does (every match of a run that never wrote one).
pub fn debug_knobs_line(m: &mut Match) {
    let (k, d) = (&m.knobs, &m.data);
    let changed = [("*RED-THRESHOLD*", k.red_threshold), ("*GG-REGEN*", k.gg_regen), ("*GG-REGEN-GUARDLESS*", k.gg_regen_guardless)];
    let loaded = |name: &str| duel_data::tuning::knob::<f32>(&d.tuning, name).expect("a debug knob");
    let mut line = String::new();
    for (name, v) in changed {
        let v0 = loaded(name);
        if v.to_bits() != v0.to_bits() {
            // ((eql (symbol-value s) v)); ~:{ ~a ~a (written ~a)~}
            line += &format!(" {name} {} (written {})", crate::cl::fmt_f32(v), crate::cl::fmt_f32(v0));
        }
    }
    if !line.is_empty() {
        m.log.push(format!("duel match knobs:{line}")); // log-msg
    }
}

#[cfg(test)]
mod tests {
    use crate::components::Character::{Hisagi, Ichigo, Kenpachi};
    use crate::components::{Burst, Flow, Form, Phase, State, Sym};
    use crate::cpu::Search;
    use crate::debug::debug_command;
    use crate::state::Match;

    fn title() -> (Match, Search) {
        let mut m = crate::hashline::tests::new_match();
        crate::flow::go_title(&mut m);
        (m, Search::new())
    }

    /// A VS PLAYER battle C1 against C2, entered as the select screen does with the cinematics skipped: P2 is human (no brain).
    fn vs_player(c1: crate::components::Character, c2: crate::components::Character) -> (Match, Search) {
        let (mut m, mut s) = title();
        (m.picks, m.mode, m.skip_cines) = ([c1, c2], crate::state::Mode::VsPlayer, true);
        crate::flow::start_match(&mut m, &mut s);
        m.skip_cines = false;
        assert!(m.flow == Flow::Battle && m.fighter.get(m.p2).unwrap().brain.is_none());
        (m, s)
    }

    /// Counts the step ends (PilotInput) and FEEDBACK-SYSTEM's calls (LookSink).
    struct Count(u32, u32);
    impl crate::screens::ScreenInput for Count {}
    impl crate::flow::PilotInput for Count {
        fn read(&mut self, _m: &mut Match, _side: usize) {}
        fn step_end(&mut self, _m: &mut Match, _s: &mut Search) {
            self.0 += 1;
        }
        fn rollout_read(&mut self, _m: &mut Match, _side: usize) {}
    }
    impl crate::look::CineLook for Count {}
    impl crate::look::LookSink for Count {
        fn step(&mut self, m: &mut Match) {
            self.1 += 1;
            m.looks.clear();
        }
    }

    /// M5 final review M1: PROBE-UPDATE with P2 brainless (2320 in VS PLAYER: ENSURE-BATTLE keeps the battle, so the probe starts on a
    /// human P2) is the Lisp's error inside the step, `(setf (brain-press nil) …)`: ECL's NO_BRAIN, and the step unwinds there (no step
    /// end, no FEEDBACK-SYSTEM), as `nil_start_halts_the_step`. A brainless replay's detached seat writes nothing and plays on.
    #[test]
    fn probe_update_without_brain_halts() {
        let (mut m, mut s) = vs_player(Ichigo, Kenpachi);
        debug_command(&mut m, &mut s, 2320);
        assert_eq!((m.fatal, m.probe.get()), (None, Some(m.match_tick)), "2320 itself: no error");
        let mut d = m.clone();
        d.probe = crate::state::Outside::new(m.probe.get());
        d.brains_detached = true;
        let (mut c, mut look, tick) = (Count(0, 0), Count(0, 0), m.match_tick);
        crate::flow::sim_step(&mut m, &mut s, &mut c, &mut look);
        assert_eq!((m.fatal, m.match_tick), (Some(crate::practice::NO_BRAIN), tick + 1));
        assert_eq!((c.0, look.1), (0, 0), "no step end, no FEEDBACK-SYSTEM");
        let (mut c, mut look) = (Count(0, 0), Count(0, 0));
        crate::flow::sim_step(&mut d, &mut s, &mut c, &mut look);
        assert_eq!((d.fatal, c.0, look.1), (None, 1, 1), "detached: nothing written, the step ends");
    }

    /// M5 final review M2: the debug handlers that panicked halt with ECL's text at the Lisp's point (probed on the host image, M6_NOTES
    /// §7): 2306 in VS PLAYER after P2's guard writes, before FORCE-CMD; ICHIGO-TEST's Breaker row (74004) in VS PLAYER after FORCE-CMD
    /// (both NO_BRAIN); LHUD-P2-FORM (2508) without fighters (NO_FIGHTER); PLACE without fighters (2440-2449, 2701, 2703: NO_MODEL).
    #[test]
    fn debug_handlers_halt_with_ecl_texts() {
        let (mut m, mut s) = vs_player(Kenpachi, Ichigo);
        debug_command(&mut m, &mut s, 2306);
        let (f1, f2) = (m.fighter.get(m.p1).unwrap(), m.fighter.get(m.p2).unwrap());
        assert_eq!((m.fatal, f2.state, f1.mv), (Some(crate::practice::NO_BRAIN), State::Guard, None), "2306");
        let (mut m, mut s) = vs_player(Ichigo, Kenpachi);
        debug_command(&mut m, &mut s, 74004);
        assert_eq!(m.fatal, Some(crate::practice::NO_BRAIN), "74004");
        assert!(m.fighter.get(m.p2).unwrap().mv.is_some(), "74004: FORCE-CMD ran before the error");
        for (c, want) in [(2508, super::NO_FIGHTER), (2440, super::NO_MODEL), (2445, super::NO_MODEL), (2701, super::NO_MODEL), (2703, super::NO_MODEL)] {
            let mut m = crate::hashline::tests::new_match();
            let mut s = Search::new();
            debug_command(&mut m, &mut s, c);
            assert_eq!(m.fatal, Some(want), "{c}");
        }
    }
    fn hash(m: &Match) -> String {
        crate::hashline::state_hash_line(m)
    }
    fn dist(m: &Match) -> f32 {
        crate::fighter::pos_of(m, m.p2)[0] - crate::fighter::pos_of(m, m.p1)[0]
    }
    fn chars(m: &Match) -> [Option<crate::components::Character>; 2] {
        [m.p1, m.p2].map(|e| m.fighter.get(e).unwrap().character)
    }

    /// M5-R1 (d): an int no range claims (36008, 2517, 2118, 2124: none in the registry) and the claimed no-op 2108 change nothing the
    /// sim holds (the state hash line, the log, no halt), on the title and in a fight; DEBUG-COMMAND's prologue still runs: the combat
    /// log on, and a held cinematic let go (none of them is a still command).
    #[test]
    fn unclaimed_is_silent() {
        let data = duel_data::Data::embedded();
        let claimed = |c: i64| data.debug_ranges.iter().any(|r| r.0 <= c && c <= r.1);
        let unclaimed = [36008, 2517, 2118, 2124, 1, 999_999];
        assert!(unclaimed.iter().all(|&c| !claimed(c)) && claimed(2108));
        for fight in [false, true] {
            let (mut m, mut s) = title();
            if fight {
                debug_command(&mut m, &mut s, 2501);
            }
            m.log.clear();
            let h0 = hash(&m);
            for c in unclaimed.into_iter().chain([2108]) {
                m.log_on = false;
                debug_command(&mut m, &mut s, c);
                assert_eq!((hash(&m), m.log.len(), m.fatal, m.log_on), (h0.clone(), 0, None, true), "{c}");
            }
        }
        let (mut m, mut s) = title();
        debug_command(&mut m, &mut s, 11060); // (ken-nozarashi held at 60)
        assert!(m.cine_hold);
        debug_command(&mut m, &mut s, 36008);
        assert!(!m.cine_hold && m.cine.is_some(), "36008 lets the held cinematic go");
    }

    /// FORCE-SPECIAL's other k: 7 Ichigo's Hoho out of Kenpachi's K (2.4 m, P2's move at frame 9), 13 Kenpachi's Shikai, 14 P2 at 200
    /// Reishi, 65 the Shikai 4 m out (its look queued), 2300-2304 / 2312 / 2399 nothing (the hash unchanged).
    #[test]
    fn force_special_other_k() {
        let (mut m, mut s) = title();
        debug_command(&mut m, &mut s, 2307);
        assert_eq!((chars(&m), dist(&m)), ([Some(Ichigo), Some(Kenpachi)], 2.4));
        assert_eq!((m.fighter.get(m.p1).unwrap().state, m.fighter.get(m.p2).unwrap().sf), (State::Hoho, 9));
        debug_command(&mut m, &mut s, 2313);
        assert_eq!((chars(&m), m.fighter.get(m.p1).unwrap().form), ([Some(Kenpachi), Some(Ichigo)], Form::Nozarashi));
        debug_command(&mut m, &mut s, 2314);
        assert_eq!(m.gauges.get(m.p2).unwrap().reishi, crate::cl::Num::I(200));
        m.looks.clear();
        debug_command(&mut m, &mut s, 2365);
        assert_eq!((dist(&m), m.fighter.get(m.p1).unwrap().form), (4.0, Form::Nozarashi));
        assert!(m.looks.events().any(|e| *e == crate::look::Event::Rung { e: m.p1, up: true }), "65: (emit :rung *p1* t), for the next step");
        let h0 = hash(&m);
        for c in [2300, 2301, 2302, 2303, 2304, 2312, 2399] {
            debug_command(&mut m, &mut s, c);
        }
        assert_eq!((hash(&m), m.fatal), (h0, None));
    }

    /// PROBE-MASH (2320) and PROBE-UPDATE: P2's switched-off brain holds Quick down on even steps after the start, up on odd ones; past
    /// 60 steps the probe ends (press left 0). A later 2500-2503 clears it; a rollout's copy ending it ends the live one.
    #[test]
    fn mash_probe() {
        let (mut m, mut s) = title();
        debug_command(&mut m, &mut s, 2320);
        assert_eq!((chars(&m), dist(&m), m.probe.get()), ([Some(Ichigo), Some(Kenpachi)], 2.0, Some(m.match_tick)));
        let t0 = m.match_tick;
        for dt in 1..=62 {
            m.match_tick = t0 + dt;
            super::probe_update(&mut m);
            let b = m.fighter.get(m.p2).unwrap().brain.as_ref().unwrap();
            assert_eq!(b.press, Some(Sym(":QUICK")));
            let want = if dt > 60 { 0 } else if dt % 2 == 0 { 1 } else { 0 };
            assert_eq!(b.press_left, want, "{dt}");
            assert_eq!(m.probe.get().is_some(), dt <= 60);
        }
        debug_command(&mut m, &mut s, 2320);
        debug_command(&mut m, &mut s, 2502);
        assert_eq!(m.probe.get(), None);
        // (`*probe*` is no snapshot root: a rollout's copy of the match that steps past the probe's 60 steps ends the live one)
        debug_command(&mut m, &mut s, 2320);
        let mut r = m.clone();
        r.match_tick += 61;
        super::probe_update(&mut r);
        assert_eq!(m.probe.get(), None);
    }

    /// 2400 `*god*` toggles; GOD-UPDATE lifts each live Reishi to 400 (a higher one kept).
    #[test]
    fn god_mode() {
        let (mut m, mut s) = title();
        debug_command(&mut m, &mut s, 2501);
        debug_command(&mut m, &mut s, 2400);
        assert!(m.god);
        m.gauges.get_mut(m.p1).unwrap().reishi = crate::cl::Num::I(10);
        m.gauges.get_mut(m.p2).unwrap().reishi = crate::cl::Num::I(900);
        super::god_update(&mut m);
        assert_eq!([m.p1, m.p2].map(|e| m.gauges.get(e).unwrap().reishi), [crate::cl::Num::I(400), crate::cl::Num::I(900)]);
        debug_command(&mut m, &mut s, 2400);
        assert!(!m.god);
    }

    /// The bursts: 2321 BLUE out of Kenpachi's J2 (P1 flinching), 2322-2324 WHITE / BLUE / ORANGE on the deck scene, 2610-2612
    /// BURST-BURN-TEST (BLUE from full / from 230 / WHITE): P1's burst set, its budget burning.
    #[test]
    fn burst_scenes() {
        let (mut m, mut s) = title();
        debug_command(&mut m, &mut s, 2321);
        assert_eq!((chars(&m), m.gauges.get(m.p1).unwrap().burst), ([Some(Ichigo), Some(Kenpachi)], Some(Burst::Blue)));
        for (c, b) in [(2322, Burst::White), (2323, Burst::Blue), (2324, Burst::Orange), (2610, Burst::Blue), (2611, Burst::Blue), (2612, Burst::White)] {
            let (mut m, mut s) = title();
            debug_command(&mut m, &mut s, c);
            assert_eq!((chars(&m), m.gauges.get(m.p1).unwrap().burst), ([Some(Ichigo), Some(Kenpachi)], Some(b)), "{c}");
        }
        let (mut m, mut s) = title();
        debug_command(&mut m, &mut s, 2325);
        assert_eq!(m.gauges.get(m.p1).unwrap().burst, None);
    }

    /// 2326 a clash 3 m apart (both in the clash reaction); 2516 P1 knocked down; 2496 human Kenpachi in his Shikai at L2; 2497 P2
    /// K.O.'d now in a battle (the finish), nothing on the title.
    #[test]
    fn clash_knockdown_and_hud_scenes() {
        let (mut m, mut s) = title();
        debug_command(&mut m, &mut s, 2326);
        assert!([m.p1, m.p2].iter().all(|&e| m.fighter.get(e).unwrap().phase == Some(Phase::Clash)));
        debug_command(&mut m, &mut s, 2516);
        assert_eq!(m.fighter.get(m.p1).unwrap().phase, Some(Phase::Knockdown));
        debug_command(&mut m, &mut s, 2496);
        let g = m.gauges.get(m.p1).unwrap();
        assert_eq!((chars(&m), m.fighter.get(m.p1).unwrap().form, g.meter), ([Some(Kenpachi), Some(Ichigo)], Form::Nozarashi, 2.0));
        let (mut m, mut s) = title();
        let h0 = hash(&m);
        debug_command(&mut m, &mut s, 2497);
        assert_eq!(hash(&m), h0, "not in a battle: nothing");
        debug_command(&mut m, &mut s, 2501);
        m.flow = Flow::Battle;
        debug_command(&mut m, &mut s, 2497);
        assert_eq!(m.winner, Some(crate::state::Winner::Side(0)));
    }

    /// The SP scenes: 2820-2822 P2's flash step 100 / 130 / 300 and the `duel steal victim` line; 2823-2826 P1's 300 / 100 / 10 / 0; 2827
    /// a breakthrough on P2 (his gauge taken); 2829 / 2831 the CPU's chances at 1; 2830 P2's awakening full; 2833 P2 at HARD, delay 8.
    #[test]
    fn sp_and_cpu_scenes() {
        let (mut m, mut s) = title();
        debug_command(&mut m, &mut s, 2501);
        for (c, v) in [(2820, 100.0), (2821, 130.0), (2822, 300.0)] {
            m.log.clear();
            debug_command(&mut m, &mut s, c);
            assert_eq!(m.gauges.get(m.p2).unwrap().fs, v);
            assert!(m.log[0].starts_with("duel steal victim t "), "{:?}", m.log);
        }
        for (c, v) in [(2823, 300.0), (2824, 100.0), (2825, 10.0), (2826, 0.0)] {
            debug_command(&mut m, &mut s, c);
            assert_eq!(m.gauges.get(m.p1).unwrap().fs, v);
        }
        debug_command(&mut m, &mut s, 2827);
        assert!(m.gauges.get(m.p2).unwrap().fs < m.knobs.fs_max && m.fighter.get(m.p2).unwrap().xch_done);
        for c in [2829, 2830, 2831, 2833] {
            debug_command(&mut m, &mut s, c);
        }
        let k = &m.knobs;
        for d in [crate::components::Difficulty::Easy, crate::components::Difficulty::Hard] {
            assert_eq!([k.cai_clash_p.chance(d), k.cai_xch_sa_p.chance(d), k.cai_awaken_break_p.chance(d), k.cai_awaken_kikon_p.chance(d)], [1.0; 4]);
        }
        let b = m.fighter.get(m.p2).unwrap().brain.as_ref().unwrap();
        assert_eq!((m.gauges.get(m.p2).unwrap().awaken, b.difficulty, b.delay), (m.knobs.awaken_max, crate::components::Difficulty::Hard, 8));
        assert_eq!(m.fatal, None);
    }

    /// The knob commands (2600+k `*red-threshold*`, 22000+k / 23000+k the guard gauge's regen) hold for the run, and START-MATCH names each
    /// one that differs from its load value (DEBUG-KNOBS-LINE); a run that never wrote one gets no line.
    #[test]
    fn knob_commands_and_their_line() {
        let (mut m, mut s) = title();
        debug_command(&mut m, &mut s, 2501);
        assert!(!m.log.iter().any(|l| l.starts_with("duel match knobs")));
        debug_command(&mut m, &mut s, 2625);
        debug_command(&mut m, &mut s, 22125);
        assert_eq!((m.knobs.red_threshold, m.knobs.gg_regen), (0.25, 12.5));
        m.log.clear();
        debug_command(&mut m, &mut s, 2501);
        // (tuning.lisp: *red-threshold* 0.30, *gg-regen* 5.5, as ECL prints them)
        let want = "duel match knobs: *RED-THRESHOLD* 0.25 (written 0.3) *GG-REGEN* 12.5 (written 5.5)".to_string();
        assert!(m.log.contains(&want), "{:?}", m.log);
        debug_command(&mut m, &mut s, 23015);
        assert_eq!(m.knobs.gg_regen_guardless, 1.5);
    }

    /// START-GATE: 2112 pairing 2 (KK) over the seeds; 2135 pairing 10 (SY: Senjumaru retired, no kit) halts as its first match starts
    /// (2129, RK, did until Rukia's card, DEVLOG §910); 2140 + i queues character i's pairings whole (Hisagi, 2143: HY HK HR HI HS …): the
    /// gate plays HY, HK, HR and HI, then the frame whose GATE-UPDATE comes to HS halts before any step (the Lisp's FIND-KIT error in GATE-UPDATE, before ADVANCE-SIM); a pairing past the list logs its line.
    #[test]
    fn start_gate_pairings() {
        let (mut m, mut s) = title();
        debug_command(&mut m, &mut s, 31103); // (3 seeds)
        debug_command(&mut m, &mut s, 2112);
        assert_eq!((chars(&m), m.match_seed, m.gate.len(), m.turbo), ([Some(Kenpachi), Some(Kenpachi)], 1, 2, true));
        let (mut m, mut s) = title();
        debug_command(&mut m, &mut s, 2135);
        assert_eq!(m.fatal, Some("start-cvc: unknown kit (a retired pairing)"));
        let (mut m, mut s) = title();
        debug_command(&mut m, &mut s, 31102);
        debug_command(&mut m, &mut s, 2143); // (100 + 7: Hisagi's HY HK HR HI HS HL HB HH)
        let y = crate::components::Character::Yamamoto;
        assert_eq!((chars(&m), m.gate.len()), ([Some(Hisagi), Some(y)], 15));
        // (the frame's applied immediate calls: the halting frame still prints the finished HK match's gate rows, as LOG-MSG printed them
        // before START-CVC's error)
        struct Rows(usize);
        impl crate::look::CineLook for Rows {}
        impl crate::look::LookSink for Rows {
            fn step(&mut self, m: &mut Match) {
                m.looks.clear();
            }
            fn frame(&mut self, m: &mut Match) {
                self.0 += m.looks.calls().filter(|e| matches!(e, crate::look::LookEvent::Log(crate::screens::Msg::GateLine(_)))).count();
                m.looks.take_calls();
            }
        }
        let mut started = vec![[Hisagi, y]];
        while m.fatal.is_none() {
            m.flow = Flow::Results; // (the match ended)
            let tick = m.match_tick;
            let mut rows = Rows(0);
            let ran = crate::flow::frame_headless(&mut m, &mut s, &mut crate::flow::NoInput, &mut rows);
            if m.fatal.is_some() {
                assert!(!ran && m.match_tick == tick, "no step after the halt");
                assert_eq!((rows.0, m.looks.calls().count()), (4, 0), "the halting frame's gate rows applied (4: Rukia is on SELECT, so HR's match plays too, DEVLOG §910)");
            } else {
                started.push(m.picks);
            }
        }
        let r = crate::components::Character::Rukia;
        assert_eq!(started, vec![[Hisagi, y], [Hisagi, y], [Hisagi, Kenpachi], [Hisagi, Kenpachi], [Hisagi, r], [Hisagi, r], [Hisagi, Ichigo], [Hisagi, Ichigo]]);
        assert_eq!((m.gate.len(), m.gate[0].1), (7, [Hisagi, crate::components::Character::Senjumaru]), "HS's second seed next");
        assert!(!crate::flow::frame_headless(&mut m, &mut s, &mut crate::flow::NoInput, &mut crate::look::NoLook), "a halted game runs no frame");
        let (mut m, mut s) = title();
        debug_command(&mut m, &mut s, 2199); // (pairing 64 of 36)
        assert_eq!((m.log.last().map(String::as_str), m.gate.len(), m.fatal), (Some("duel gate: no pairing for 74 (36 pairings)"), 0, None));
    }

    /// START-GATE 2113 (M5 Task 10: the §1b int only the unstable duel-gate script sends): P 3, every pairing but the retired's (the six that play since DUEL_LILLE_CORE batch 1: 21 pairings x 2 seeds, YY's seed 1 first, 41 left), from the title; its START-MATCH line is the frozen page's (`pages/unstable/duel-gate.run*.log`: `duel match seed 1 CPU-CPU YAMAMOTO vs YAMAMOTO NORMAL`).
    #[test]
    fn start_gate_2113() {
        let (mut m, mut s) = title();
        debug_command(&mut m, &mut s, 31102); // (2 seeds)
        debug_command(&mut m, &mut s, 2113);
        let y = crate::components::Character::Yamamoto;
        assert_eq!((chars(&m), m.match_seed, m.gate.len(), m.turbo, m.fatal), ([Some(y), Some(y)], 1, 41, true, None));
        let lines: Vec<String> =
            m.looks.calls().filter_map(|e| if let crate::look::LookEvent::Log(l) = e { Some(l.to_string()) } else { None }).collect();
        assert!(lines.iter().any(|l| l == "duel match seed 1 CPU-CPU YAMAMOTO vs YAMAMOTO NORMAL"), "{lines:?}");
    }
}
