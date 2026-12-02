//! port: duel/lisp/debug.lisp DEBUG-COMMAND (the prologue here, the registry's dispatch in `ranges`: engine/lisp/debug-ranges.lisp),
//! debug.lisp's handlers, and the
//! scenario helpers a trial trace's E lines apply (tools/port/oracle/trace.lisp TR-APPLY-EVENT): ENSURE-BATTLE, PLACE, FORCE-FORM,
//! FULL-GAUGES!, and the fields an `E set` line names.
use crate::cl::Num;
use crate::components::Character::{Hisagi, Ichigo, Kenpachi};
use crate::components::{Burst, Character, Flow, Form, State};
use crate::ecs::Entity;
use crate::cpu::Search;
use crate::state::{Match, Mode};

pub mod ranges;
pub mod scenes;

/// port: DEBUG-COMMAND (`*stats-log*` is the logs'). Every command sets `*learn-debug-off*`: no CPU learns in a debug run (debug 2504
/// clears it again); any but a cinematic still's (CINE-STILL-COMMAND-P) clears `*cine-hold*`.
pub fn debug_command(m: &mut Match, s: &mut Search, c: i64) {
    m.log_on = true;
    s.learn_debug_off = true;
    m.look(crate::look::LookEvent::Log(crate::screens::Msg::DebugCmd(c))); // log-msg "debug cmd ~d"
    if !matches!(c, 2200..=2299 | 10000..=19999 | 35000..=35999) {
        m.cine_hold = false;
    }
    ranges::dispatch(m, s, c);
    sync_jobs(m, s);
}

/// The Lisp's globals a debug command writes are no snapshot roots (sim-state.lisp): the knobs (2600+, 22000+, 23000+, 2829 / 2831, the
/// 74600-74999 knobs), the kits' factors (KIT-MULT / KIT-TAKEN: kits are SNAPSHOT-SHARED), `*god*` and a move's `:window` (74500+). A
/// CPU job's rollout still to come reads them live there. The port's pending jobs hold copies of the match (their slots), so each gets
/// the live values after every command (`*probe*`, which a step writes, is a shared cell instead: `scenes::Probe`).
fn sync_jobs(m: &Match, s: &mut Search) {
    let slots = s.mc_jobs.iter_mut().filter_map(|j| j.snap.as_mut()).chain(s.strat_jobs.iter_mut().filter_map(|j| j.snap.as_mut()));
    for slot in slots {
        let r = &mut *slot.0;
        (r.knobs, r.kits, r.god, r.window_override) = (m.knobs.clone(), m.kits.clone(), m.god, m.window_override);
    }
}

/// port: debug 2504 — human Kenpachi vs a HARD Ichigo CPU that learns (DUEL_AI_STRATEGY §8.14): VS CPU, the learner on as in play,
/// `*fq-tables*` forgotten (the attach reads the page), the match started with its cinematics skipped, the mash probe off.
/// (`*one-hand*` is ONE-HAND-EFFECTIVE-P, NIL headless: the touch deck's branches are M3's.)
fn debug_vs_learner(m: &mut Match, s: &mut Search) {
    (m.picks, m.mode, m.difficulty) = ([Kenpachi, Ichigo], Mode::VsCpu, crate::components::Difficulty::Hard);
    m.probe.set(None);
    m.settings.one_hand = m.settings.one_hand_effective_p();
    s.learn_debug_off = false;
    s.fq_tables.clear();
    let skip = std::mem::replace(&mut m.skip_cines, true); // (let ((*skip-cines* t)) …)
    crate::flow::start_match(m, s);
    m.skip_cines = skip;
}

/// port: debug 2500+k — human P1 vs an idle CPU P2 (its brain off), VS CPU, `*match-seed*` 1, the match started with its cinematics
/// skipped: K 0 Ichigo vs Kenpachi, 1 Kenpachi vs Ichigo, 2 Ichigo vs Ichigo, 3 Kenpachi vs Kenpachi; the mash probe off. (`*one-hand*`
/// is ONE-HAND-EFFECTIVE-P.)
fn debug_vs_idle(m: &mut Match, s: &mut Search, k: usize) {
    m.picks = [[Ichigo, Kenpachi], [Kenpachi, Ichigo], [Ichigo, Ichigo], [Kenpachi, Kenpachi]][k];
    (m.mode, m.match_seed) = (Mode::VsCpu, 1);
    m.probe.set(None);
    m.settings.one_hand = m.settings.one_hand_effective_p();
    let skip = std::mem::replace(&mut m.skip_cines, true); // (let ((*skip-cines* t)) …)
    crate::flow::start_match(m, s);
    m.skip_cines = skip;
    brain_off(m, m.p2, true);
}

/// port: debug.lisp LHUD-SCENE in VS CPU (2495 / 2496; 2505's is `scenes::lhud_phone_scene`).
fn lhud_scene(m: &mut Match, s: &mut Search, intro: bool, picks: [Character; 2]) {
    lhud_scene_mode(m, s, false, intro, picks);
}

/// port: debug.lisp LHUD-SCENE (2505 / 2506 the phone scene, VS CPU / PRACTICE; 2495 the intro played; 2496 other PICKS) — human P1 vs
/// P2 with his CPU off, `*match-seed*` 1, the mash probe off, one-handed where it is in effect (ONE-HAND-EFFECTIVE-P), cinematics skipped
/// unless INTRO.
fn lhud_scene_mode(m: &mut Match, s: &mut Search, practice: bool, intro: bool, picks: [Character; 2]) {
    (m.picks, m.match_seed) = (picks, 1);
    m.probe.set(None);
    m.mode = if practice { Mode::Practice } else { Mode::VsCpu };
    m.settings.one_hand = m.settings.one_hand_effective_p();
    let skip = std::mem::replace(&mut m.skip_cines, !intro); // (let ((*skip-cines* (not intro))) …)
    crate::flow::start_match(m, s);
    m.skip_cines = skip;
    brain_off(m, m.p2, true);
    brain_off(m, m.p1, true); // ((when (brain *p1*) …): a human P1 has none)
}

/// port: debug.lisp LHUD-P2-FORM (2508) — P2 to his next form: sealed -> the Shikai (meter 2, its idle timer cleared) -> the Bankai
/// KYORAN -> ZANKAI -> sealed.
fn lhud_p2_form(m: &mut Match) {
    let p2 = m.p2;
    let Some(f) = m.fighter.get(p2) else { return scenes::fatal(m, scenes::NO_FIGHTER) }; // ((fighter-form (fighter nil)))
    let next = match f.form {
        Form::Base => Form::Nozarashi,
        Form::Nozarashi => Form::Bankai,
        Form::Bankai => Form::Bankai2,
        _ => Form::Base,
    };
    force_form(m, p2, next);
    if next == Form::Nozarashi {
        let g = m.gauges.get_mut(p2).expect("gauges");
        (g.meter, g.meter_idle) = (2.0, 0);
    }
}

/// port: debug.lisp STRING-TEST (2394+k): human P1 in form K (Ichigo's Shikai, KESSA, Kenpachi's base, his Shikai) 2.2 m from an idle
/// Kenpachi.
fn string_test(m: &mut Match, s: &mut Search, k: usize) {
    let (c, form) = [(Ichigo, Form::Base), (Ichigo, Form::Kessa), (Kenpachi, Form::Base), (Kenpachi, Form::Nozarashi)][k];
    ensure_battle(m, s, c, Kenpachi, false);
    let p1 = m.p1;
    if m.fighter.get(p1).expect("P1").form != form {
        force_form(m, p1, form);
    }
    place(m, 2.2);
}

/// port: debug.lisp FORCE-CMD — kit command CMD (`q`, `f`, `sp1`, `sp2`, `sig`, `breaker`) on E now, whatever the gauges say: E idle,
/// then TRY-COMMAND with the button of `'(:sp1 :flash :sp2 :sig :sig :sig :breaker :breaker)` (GETF: none for `q` / `f`). (A form whose
/// command maps to no move starts nothing: the Shikai's `sp1`, NIL in its :commands.)
pub(crate) fn force_cmd(m: &mut Match, e: Entity, cmd: &'static str) {
    use crate::components::Button;
    let button = match cmd {
        "sp1" => Some(Button::Flash),
        "sp2" | "sig" => Some(Button::Sig),
        "breaker" => Some(Button::Breaker),
        _ => None,
    };
    crate::fighter::to_idle(m, e, 0.0);
    crate::fighter::try_kit_command(m, e, cmd, button);
}

/// port: debug.lisp LHUD-REVIEW (2440+k) — the handheld screen's review states on the running battle: both 2.2 m apart, idle, full
/// gauges, pointer 1, no awakening / SUBLIMATION / DRIVE, then by K: 1 / 2 pointer 2 / 3; 3 Reishi 15 % and P1's Konpaku 6; 4 the flash
/// step empty; 5 at half; 6 the awakening ready; 7 P1 awakened in KESSA with DRIVE 60; 8 SUBLIMATION 60 over a full awakening; 9 the
/// clock at 9 s; the mash probe off.
fn lhud_review(m: &mut Match, k: i64) {
    m.probe.set(None);
    place(m, 2.2);
    if m.fatal.is_some() {
        return; // (PLACE's error without fighters)
    }
    let (fs_max, awaken_max) = (m.knobs.fs_max, m.knobs.awaken_max);
    for e in [m.p1, m.p2] {
        full_gauges(m, e, None);
        m.fighter.get_mut(e).expect("fighter").ptr = match k {
            1 => 2,
            2 => 3,
            _ => 1,
        };
        let g = m.gauges.get_mut(e).expect("gauges");
        (g.awaken, g.sub, g.awakened, g.aw_full, g.drive) = (0.0, 0.0, false, false, 0.0);
        match k {
            3 => g.reishi = Num::I(crate::cl::round_f32(0.15 * g.reishi_max as f32)), // ((round (* 0.15 max)): half to even)
            4 => g.fs = 0.0,
            5 => g.fs = 0.5 * fs_max,
            6 | 8 => {
                g.awaken = awaken_max;
                if k == 8 {
                    g.sub = 60.0;
                }
            }
            _ => {}
        }
    }
    let p1 = m.p1;
    match k {
        3 => m.gauges.get_mut(p1).unwrap().konpaku = 6,
        7 => {
            force_form(m, p1, Form::Kessa);
            let g = m.gauges.get_mut(p1).unwrap();
            (g.awakened, g.drive) = (true, 60.0);
        }
        9 => m.timer = 9 * 60,
        _ => {}
    }
}

/// port: debug.lisp PORTRAIT-TEST (2700+k): 0 the frame probe and its lines, 4 the portrait camera's and dolly's consing (both the
/// drawer's: `LookEvent`s), 1 / 3 the fighters 24 / 1 m apart, 2 P2 flashed 4 m to P1's left, facing each other.
fn portrait_test(m: &mut Match, k: i64) {
    match k {
        0 => m.look(crate::look::LookEvent::PortraitProbe),
        1 => place(m, 24.0),
        2 => {
            let (p1, p2) = (m.p1, m.p2);
            let (p, yaw) = (crate::fighter::pos_of(m, p1), crate::fighter::yaw_of(m, p1));
            let x = p[0] + 4.0 * crate::math::fwd_z(yaw); // ((f32 (+ px (* 4 (fwd-z yaw)))))
            let z = p[2] - 4.0 * crate::math::fwd_x(yaw);
            m.transform.get_mut(p2).expect("P2").pos = [x, 0.0, z];
            crate::cine::face_each_other(m, p2, p1, None);
        }
        3 => place(m, 1.0),
        4 => {
            let (p, q) = (crate::fighter::pos_of(m, m.p1), crate::fighter::pos_of(m, m.p2));
            let behind_yaw = m.behind_yaw;
            m.look(crate::look::LookEvent::PortraitConsing { p, q, behind_yaw });
        }
        _ => {} // (CASE: no clause)
    }
}

/// debug.lisp `*cine-names*` (FORCE-CINE's numbering; the NILs: retired kits' and removed cinematics).
fn cine_name(k: i64) -> Option<crate::cine::CineName> {
    use crate::cine::CineName;
    use crate::ken::cine::KenCine;
    match k {
        1 => Some(CineName::Ken(KenCine::Nozarashi)),
        6 => Some(CineName::SoulBreak),
        7 => Some(CineName::Intro),
        8 => Some(CineName::Ko),
        9 => Some(CineName::Ken(KenCine::Bankai)),
        _ => None,
    }
}

/// port: debug.lisp's (2209 2209) range (narrower than FORCE-CINE's 2200-2299, so it wins): Ichigo vs Kenpachi 3 m apart, then
/// MATCH-OVER with P1 the winner (the K.O. cinematic, played: `*cine-hold*` cleared).
fn match_over_scene(m: &mut Match, s: &mut Search) {
    m.cine_hold = false;
    ensure_battle(m, s, Ichigo, Kenpachi, false);
    place(m, 3.0);
    let p1 = m.p1;
    crate::flow::match_over(m, Some(p1));
}

/// port: debug.lisp LM-RESULTS-SCENE (2401+k) — a K.O. now into RESULTS for the menus' review: human Ichigo (P1) vs Kenpachi (P2), VS
/// CPU, P1 Konpaku 6 / best combo 12 / 2 Kikons / 3 perfect Hohos, P2 4 / 7 / 1 / 0, then K 0 P1 wins, 1 P2 wins, 2 a draw (the K.O.
/// cinematic plays, RESULTS follows); K 3 SELECT with P1 Hisagi and P2 Ichigo (VS CPU).
fn lm_results_scene(m: &mut Match, s: &mut Search, k: i64) {
    if k == 3 {
        (m.picks, m.mode) = ([Hisagi, Ichigo], Mode::VsCpu);
        crate::screens::go_select(m);
        return;
    }
    m.cine_hold = false;
    ensure_battle(m, s, Ichigo, Kenpachi, false);
    place(m, 3.0);
    for (e, (kon, best, kik, per)) in [(m.p1, (6, 12, 2, 3)), (m.p2, (4, 7, 1, 0))] {
        let g = m.gauges.get_mut(e).expect("gauges");
        (g.konpaku, g.best_combo, g.kikons, g.perfects) = (kon, best, kik, per);
    }
    let w = match k {
        0 => Some(m.p1),
        1 => Some(m.p2),
        _ => None,
    };
    crate::flow::match_over(m, w);
}

/// port: debug.lisp FORCE-CINE (2200+k): cinematic K of `*cine-names*` now, held at its `:hold` frame.
fn force_cine(m: &mut Match, s: &mut Search, k: i64) {
    use crate::cine::{start_cine, CineName};
    use crate::ken::cine::KenCine;
    m.cine_hold = false;
    match k {
        1 | 9 => {
            ensure_battle(m, s, Kenpachi, Ichigo, false);
            place(m, 5.0);
            let p1 = m.p1;
            force_form(m, p1, if k == 1 { Form::Nozarashi } else { Form::Bankai });
            start_cine(m, CineName::Ken(if k == 1 { KenCine::Nozarashi } else { KenCine::Bankai }), m.p1, m.p2, None);
        }
        6 | 8 => {
            let (c1, c2, name) = if k == 6 { (Kenpachi, Ichigo, CineName::SoulBreak) } else { (Ichigo, Kenpachi, CineName::Ko) };
            ensure_battle(m, s, c1, c2, false);
            place(m, 3.0);
            start_cine(m, name, m.p1, m.p2, None);
        }
        7 => crate::flow::start_match(m, s),
        _ => {} // (CASE: no clause; `*cine-names*`' NILs, Yamamoto's old 0 2 3, Kenpachi's 4 5 10, the retired kits' 11-19)
    }
    m.cine_hold = true;
    if let Some(c) = m.cine.as_mut() {
        c.hold = Some(c.name.hold_frame());
    }
}

/// port: debug.lisp CINE-AT (10000 + 1000 k + f; 35000 + f for k 9): cinematic K held at frame F; when it already runs, it goes on to F.
fn cine_at(m: &mut Match, s: &mut Search, k: i64, f: i64) {
    if m.cine.is_none() || m.cine.as_ref().map(|c| c.name) != cine_name(k) {
        crate::cine::abort_cine(m); // (another one held: its looks end first)
        force_cine(m, s, k);
    }
    if let Some(c) = m.cine.as_mut() {
        m.cine_hold = true;
        c.hold = Some(f);
    }
}

/// `(setf (kit-mult / kit-taken (find-kit C FORM)) X)`: this match's kit row points at a copy with the new factor (the data is shared;
/// the match's KitTable is its own once written, so a snapshot keeps the old one).
/// ponytail: leaks one Kit per command (debug only).
pub(crate) fn set_kit_x(m: &mut Match, c: Character, form: Form, mult: Option<f32>, taken: Option<f32>) {
    let row = std::sync::Arc::make_mut(&mut m.kits).row_mut(c, form).expect("the kit");
    let mut k = row.kit.clone();
    if let Some(x) = mult {
        k.mult = x;
    }
    if let Some(x) = taken {
        k.taken = x;
    }
    row.kit = Box::leak(Box::new(k));
}

/// `(setf (brain-off (brain e)) off)` when E has a brain.
pub(crate) fn brain_off(m: &mut Match, e: Entity, off: bool) {
    if let Some(b) = m.fighter.get_mut(e).and_then(|f| f.brain.as_mut()) {
        b.off = off;
    }
}

/// port: trace.lisp TR-VS-START — a VS CPU match as the menu starts it (MODE's VS CPU row, SELECT's picks and difficulty, NEW-SEED
/// fixed to SEED, START-MATCH): human C1 vs a CPU C2 at DIF, the intro played; `*learn-debug-off*` left as it is.
pub fn vs_start(m: &mut Match, s: &mut Search, c1: Character, c2: Character, dif: crate::components::Difficulty, seed: i64) {
    (m.mode, m.picks, m.difficulty, m.match_seed) = (Mode::VsCpu, [c1, c2], dif, seed);
    crate::flow::start_match(m, s);
}

// ---------------------------------------------------------------- scenario helpers

/// port: ENSURE-BATTLE: a battle of C1 and C2 (CPU vs CPU when CPU, else VS CPU), cinematics skipped into the fight, unless one of
/// exactly those is already in battle; the brains on when CPU, else off (a trace records `:cpu t` only; the debug scenes NIL).
pub fn ensure_battle(m: &mut Match, s: &mut Search, c1: Character, c2: Character, cpu: bool) {
    let ch = |e: Entity| m.fighter.get(e).and_then(|f| f.character);
    if m.flow == Flow::Battle && ch(m.p1) == Some(c1) && ch(m.p2) == Some(c2) {
        return;
    }
    (m.picks, m.mode) = ([c1, c2], if cpu { Mode::CpuCpu } else { Mode::VsCpu });
    let skip = std::mem::replace(&mut m.skip_cines, true); // (let ((*skip-cines* t)) …)
    crate::flow::start_match(m, s);
    m.skip_cines = skip;
    for e in [m.p2, m.p1] {
        brain_off(m, e, !cpu); // ((setf (brain-off …) (not cpu)): P2's brain, then P1's when he has one)
    }
}

/// port: PLACE of P1 and P2: DIST m apart on the x axis around the centre, facing, idle; no hazards (FX-CLEAR, `*punch-t*` and the
/// models' flash / super are looks: `LookEvent::Place`).
pub fn place(m: &mut Match, dist: f32) {
    crate::hazards::clear_hazards(m);
    m.look(crate::look::LookEvent::Place); // look: (fx-clear) (setf *punch-t* 0.0) the models' flash / super 0
    m.time.reset();
    let Some((a, b)) = scenes::sides(m, scenes::NO_MODEL) else { return }; // (no fighters: `(setf (model-flash (model nil)) …)`)
    m.transform.get_mut(a).expect("P1").pos = [-0.5 * dist, 0.0, 0.0];
    m.transform.get_mut(b).expect("P2").pos = [0.5 * dist, 0.0, 0.0];
    crate::cine::face_each_other(m, a, b, None);
    for e in [a, b] {
        crate::fighter::to_idle(m, e, 0.0);
        m.fighter.get_mut(e).unwrap().lock = 0;
    }
}

/// port: FORCE-FORM: SET-FORM, then awakened when the new kit is an awakening.
pub fn force_form(m: &mut Match, e: Entity, form: Form) {
    crate::gauges::set_form(m, e, form); // (SET-FORM's result ignored, as FORCE-FORM does)
    if crate::fighter::kit_of(m, e).awakening {
        m.gauges.get_mut(e).unwrap().awakened = true;
    }
}

/// port: FULL-GAUGES!: cooldowns cleared, flash-step and guard gauges full, not guardless, Reishi at its cap; with METER the kit
/// meter set to it and its idle timer cleared.
pub fn full_gauges(m: &mut Match, e: Entity, meter: Option<f32>) {
    m.fighter.get_mut(e).expect("fighter").cd.fill(0);
    let (fs, gg) = (m.knobs.fs_max, m.knobs.gg_max);
    let g = m.gauges.get_mut(e).expect("gauges");
    (g.fs, g.gg, g.guardless, g.reishi) = (fs, gg, false, Num::I(g.reishi_max));
    if let Some(x) = meter {
        (g.meter, g.meter_idle) = (x, 0);
    }
}

/// A value an E line prints (Lisp-printed): an integer, a single-float, `:KEYWORD`, `T`, `NIL`.
#[derive(Clone, Debug, PartialEq)]
pub enum LispValue {
    Int(i64),
    Float(f32),
    /// The keyword's name, upper case, without the colon.
    Kw(String),
    T,
    Nil,
}

impl LispValue {
    pub fn parse(s: &str) -> Result<LispValue, String> {
        Ok(match s {
            "T" => LispValue::T,
            "NIL" => LispValue::Nil,
            _ if s.starts_with(':') && s.len() > 1 => LispValue::Kw(s[1..].to_string()),
            _ => match s.parse::<i64>() {
                Ok(n) => LispValue::Int(n),
                Err(_) if s.contains(['.', 'e']) => LispValue::Float(s.parse().map_err(|_| format!("not a Lisp value: {s}"))?),
                Err(_) => return Err(format!("not a Lisp value: {s}")),
            },
        })
    }

    pub fn int(&self) -> Result<i64, String> {
        if let LispValue::Int(n) = self { Ok(*n) } else { Err(format!("{self:?}: not an integer")) }
    }
    pub fn float(&self) -> Result<f32, String> {
        if let LispValue::Float(x) = self { Ok(*x) } else { Err(format!("{self:?}: not a single-float")) }
    }
    /// A number as a single-float (a distance, a meter: `(f32 x)`, or a float the reader made).
    pub fn real(&self) -> Result<f32, String> {
        match self {
            LispValue::Int(n) => Ok(*n as f32),
            LispValue::Float(x) => Ok(*x),
            _ => Err(format!("{self:?}: not a number")),
        }
    }
    fn bool(&self) -> Result<bool, String> {
        match self {
            LispValue::T => Ok(true),
            LispValue::Nil => Ok(false),
            _ => Err(format!("{self:?}: not T / NIL")),
        }
    }
    pub fn kw(&self) -> Result<&str, String> {
        if let LispValue::Kw(k) = self { Ok(k) } else { Err(format!("{self:?}: not a keyword")) }
    }
}

/// port: TR-APPLY-EVENT's `set`: SIDE None = a global (`*TR-GLOBALS*`), else that side's field (`*TR-SIDE-FIELDS*`), NAME as the
/// trace prints it (upper case). A value of a type the slot never holds is an error (only Reishi takes an integer or a float: the
/// trials' `:p2-reishi` writes `(f32 x)` into the fixnum slot), and so is a name outside those lists. `HSS-*`: Hisagi's bind flags
/// (`(hs e)` attaches his HSS).
pub fn set_field(m: &mut Match, side: Option<usize>, name: &str, v: &LispValue) -> Result<(), String> {
    let Some(k) = side else {
        match name {
            "*COMBAT-LOG*" => m.log_on = v.bool()?,
            "*SKIP-CINES*" => m.skip_cines = v.bool()?,
            "*TIMER*" => m.timer = v.int()?,
            "SIM-RND-STATE" => m.rng.set_state(u32::try_from(v.int()?).map_err(|e| format!("SIM-RND-STATE: {e}"))?),
            _ => return Err(format!("set: no global {name}")),
        }
        return Ok(());
    };
    let e = if k == 0 { m.p1 } else { m.p2 };
    if let Some(slot) = name.strip_prefix("HSS-") {
        let st = crate::hisagi::state::hs(m, e);
        match slot {
            "BOUND" => st.bound = v.bool()?,
            "BIND-ARM" => st.bind_arm = v.bool()?,
            "UNBIND" => st.unbind = v.bool()?,
            _ => return Err(format!("set: no field {name}")),
        }
        return Ok(());
    }
    if let Some(slot) = name.strip_prefix("GAUGES-") {
        let g = m.gauges.get_mut(e).ok_or("set: no gauges")?;
        match slot {
            "AWAKENED" => g.awakened = v.bool()?,
            "KONPAKU" => g.konpaku = v.int()?,
            "SUB" => g.sub = v.float()?,
            "SUB-S" => g.sub_s = v.float()?,
            "DRIVE" => g.drive = v.float()?,
            "AWAKEN" => g.awaken = v.float()?,
            "METER" => g.meter = v.float()?,
            "FS" => g.fs = v.float()?,
            "BURN" => g.burn = v.float()?,
            "BURST" => {
                g.burst = match v {
                    LispValue::Nil => None,
                    _ => Some(Burst::from_name(v.kw()?).ok_or(format!("set: no burst {v:?}"))?),
                }
            }
            "REISHI" => {
                g.reishi = match v {
                    LispValue::Int(n) => Num::I(*n),
                    _ => Num::F(v.float()?),
                }
            }
            _ => return Err(format!("set: no field {name}")),
        }
        return Ok(());
    }
    if let Some(slot) = name.strip_prefix("FIGHTER-") {
        let f = m.fighter.get_mut(e).ok_or("set: no fighter")?;
        match slot {
            "XCH" => f.xch = v.int()?,
            "XCH-DONE" => f.xch_done = v.bool()?,
            "HOHO-LOCK" => f.hoho_lock = v.int()?,
            "PTR" => f.ptr = v.int()?,
            "GUARD-T" => f.guard_t = v.int()?,
            "STATE" => f.state = State::from_name(v.kw()?).ok_or(format!("set: no state {v:?}"))?,
            _ => return Err(format!("set: no field {name}")),
        }
        return Ok(());
    }
    Err(format!("set: no field {name}"))
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Debug 2105 (`(do-entities (e (b brain)) (setf (brain-off b) (not …)))`): after 2501 the human P1 has no brain and P2's is off;
    /// 2105 turns P2's on, a second 2105 off again (page-log-check row 3's thinking CPU).
    #[test]
    fn debug_2105_toggles_the_brains() {
        let mut m = crate::hashline::tests::new_match();
        let mut s = Search::new();
        crate::flow::go_title(&mut m);
        let off = |m: &Match, e| m.fighter.get(e).unwrap().brain.as_ref().map(|b| b.off);
        debug_command(&mut m, &mut s, 2501);
        assert_eq!((off(&m, m.p1), off(&m, m.p2)), (None, Some(true)));
        debug_command(&mut m, &mut s, 2105);
        assert_eq!((off(&m, m.p1), off(&m, m.p2)), (None, Some(false)));
        debug_command(&mut m, &mut s, 2105);
        assert_eq!(off(&m, m.p2), Some(true));
    }

    /// debug 2123 (`*no-draw*` 3): DRAW-SCENE skips CINE-DRAW, whose DURING forms write sim state, and so does the headless frame:
    /// KEN-KR-KIKON-CINE's DURING (108-130) blows the victim away only when CINE-DRAW runs; 2123 again draws it.
    #[test]
    fn no_draw_3_skips_cine_draw_headless() {
        use crate::cine::CineName;
        use crate::ken::cine::KenCine;
        let run = |cmds: &[i64]| {
            let (mut m, mut s) = title();
            debug_command(&mut m, &mut s, 2503); // (Kenpachi vs an idle Kenpachi)
            for &c in cmds {
                debug_command(&mut m, &mut s, c);
            }
            let (p1, p2) = (m.p1, m.p2);
            crate::cine::start_cine(&mut m, CineName::Ken(KenCine::KrKikon), p1, p2, None);
            while m.cine.as_ref().is_some_and(|c| c.cf < 115) {
                assert!(crate::flow::frame_headless(&mut m, &mut s, &mut crate::flow::NoInput, &mut crate::look::NoLook));
            }
            assert_eq!(m.cine.as_ref().map(|c| c.cf), Some(115));
            (m.no_draw, crate::fighter::pos_of(&m, p2))
        };
        let (on, off, again) = (run(&[]), run(&[2123]), run(&[2123, 2123]));
        assert_eq!((on.0, off.0, again.0), ([false; 4], [false, false, false, true], [false; 4]));
        assert_ne!(on.1, off.1, "the DURING's blow-away skipped under 2123");
        assert_eq!(on.1, again.1);
    }

    fn title() -> (Match, Search) {
        let mut m = crate::hashline::tests::new_match();
        crate::flow::go_title(&mut m);
        (m, Search::new())
    }

    fn move_name(m: &Match, e: Entity) -> Option<&'static str> {
        m.fighter.get(e).unwrap().mv.map(|id| crate::fighter::mv(m, id).name.as_str())
    }

    /// Debug 2100 (`*skip-cines*` toggled; SKIP-CINE when it turns on): a held cinematic is told to skip by the first, the second
    /// turns the flag back off without touching it (the scripts' pair releases a held one).
    #[test]
    fn debug_2100_toggles_skip_cines() {
        let (mut m, mut s) = title();
        debug_command(&mut m, &mut s, 11060); // (ken-nozarashi held at 60)
        assert!(m.cine.as_ref().is_some_and(|c| !c.skip) && !m.skip_cines);
        debug_command(&mut m, &mut s, 2100);
        assert!(m.skip_cines && m.cine.as_ref().unwrap().skip);
        debug_command(&mut m, &mut s, 2100);
        assert!(!m.skip_cines && !m.cine_hold);
        assert_eq!(m.fatal, None);
    }

    /// Debug 2106 (`*perf-log*`) changes nothing the sim or the draw reads (the state hash line); 2107 logs that line while P1 lives
    /// and nothing without him (`(when (entity-alive-p *p1*) …)`).
    #[test]
    fn debug_2106_and_2107() {
        let (mut m, mut s) = title();
        debug_command(&mut m, &mut s, 2501);
        let h0 = crate::hashline::state_hash_line(&m);
        debug_command(&mut m, &mut s, 2106);
        assert_eq!(crate::hashline::state_hash_line(&m), h0);
        m.log.clear();
        debug_command(&mut m, &mut s, 2107);
        assert_eq!(m.log, [h0]);
        let p1 = m.p1;
        m.destroy(p1);
        m.log.clear();
        debug_command(&mut m, &mut s, 2107);
        assert!(m.log.is_empty());
        assert_eq!(m.fatal, None);
    }

    /// Debug 2101 (`*konpaku-start*` 2, M4b Task 8: the Yamamoto Kikon scripts send it): every later START-MATCH gives both 2 Konpaku,
    /// the match already running keeps its own.
    #[test]
    fn debug_2101_konpaku_start() {
        let (mut m, mut s) = title();
        debug_command(&mut m, &mut s, 2501);
        let k = |m: &Match| [m.p1, m.p2].map(|e| m.gauges.get(e).unwrap().konpaku);
        let max = m.knobs.konpaku_max;
        assert!(max > 2 && k(&m) == [max, max]);
        debug_command(&mut m, &mut s, 2101);
        assert_eq!(k(&m), [max, max], "the running match keeps its Konpaku");
        debug_command(&mut m, &mut s, 2501);
        assert_eq!((k(&m), m.fatal), ([2, 2], None), "the next START-MATCH starts both at 2");
    }

    /// Debug 2393: both fighters 2.2 m apart, idle, their vpads cleared and a held CPU press let go; without fighters it is refused
    /// (the Lisp's PLACE errors: the halt, M5-R4 a), never handed to FORCE-SPECIAL's range.
    #[test]
    fn debug_2393_places_or_refuses() {
        let (mut m, mut s) = title();
        debug_command(&mut m, &mut s, 2505);
        m.fighter.get_mut(m.p2).unwrap().brain.as_mut().unwrap().press_left = 9;
        debug_command(&mut m, &mut s, 2393);
        let (p, q) = (crate::fighter::pos_of(&m, m.p1), crate::fighter::pos_of(&m, m.p2));
        assert_eq!((p[0], q[0]), (-1.1, 1.1));
        assert_eq!(m.fighter.get(m.p2).unwrap().brain.as_ref().unwrap().press_left, 0);
        let mut m = crate::hashline::tests::new_match(); // (no fighters spawned)
        debug_command(&mut m, &mut s, 2393);
        assert_eq!(m.fatal, Some("debug 2393 without fighters"));
    }

    /// 2311 (both awakening gauges full, `*cine-hold*` off) and 2510-2512 (P1's SP pointer), on the title's plaza and in a battle.
    #[test]
    fn awaken_full_and_pointer_commands() {
        let (mut m, mut s) = title();
        debug_command(&mut m, &mut s, 2311); // (the title's plaza fighters: the Lisp's *p1* / *p2* are set there too)
        debug_command(&mut m, &mut s, 2512);
        assert_eq!(m.fatal, None);
        let (mut m, mut s) = title();
        debug_command(&mut m, &mut s, 83000);
        m.cine_hold = true;
        debug_command(&mut m, &mut s, 2311);
        let max = m.knobs.awaken_max;
        assert!(!m.cine_hold && [m.p1, m.p2].iter().all(|&e| m.gauges.get(e).unwrap().awaken == max));
        for (c, p) in [(2510, 1), (2512, 3), (2511, 2)] {
            debug_command(&mut m, &mut s, c);
            assert_eq!(m.fighter.get(m.p1).unwrap().ptr, p);
        }
        assert_eq!(m.fatal, None);
    }

    /// FORCE-SPECIAL 5, 6, 8, 9, 10 (2305-2310): P1 Kenpachi against an idle Ichigo at the scene's distance; the kit command's move
    /// started (2305: the Shikai's SP1 is NIL, nothing starts); 2306 holds P2's guard (state, guard-t 30, the brain's :GUARD for 120).
    #[test]
    fn force_special_scenes() {
        for (c, d, mv) in [(2305, 7.0, None), (2306, 3.5, Some("ke-breaker")), (2308, 4.0, Some("ke-stance")), (2309, 5.0, Some("ke-buttagiru")), (2310, 5.0, Some("ke-charge"))] {
            let (mut m, mut s) = title();
            debug_command(&mut m, &mut s, c);
            assert_eq!(m.fatal, None, "{c}");
            let (p1, p2) = (m.p1, m.p2);
            let ch = |e| m.fighter.get(e).unwrap().character;
            assert_eq!((ch(p1), ch(p2)), (Some(Kenpachi), Some(Ichigo)), "{c}");
            assert_eq!(crate::fighter::pos_of(&m, p2)[0] - crate::fighter::pos_of(&m, p1)[0], d, "{c}");
            assert_eq!(move_name(&m, p1), mv, "{c}");
            if c == 2305 {
                assert_eq!(m.fighter.get(p1).unwrap().form, Form::Nozarashi);
                assert_eq!(m.fighter.get(p1).unwrap().state, State::Idle);
            }
            if c == 2306 {
                let f = m.fighter.get(p2).unwrap();
                let b = f.brain.as_ref().unwrap();
                assert_eq!((f.state, f.guard_t, b.press, b.press_left), (State::Guard, 30, Some(crate::components::Sym(":GUARD")), 120));
            }
        }
    }

    /// LHUD-REVIEW 2440+k after 2505: 2.2 m apart, full gauges, pointer 1 (2 / 3 for k 1 / 2), and K's state: 3 Reishi 15 % (half to
    /// even) and P1's Konpaku 6, 4 / 5 the flash step 0 / half, 6 the awakening full, 7 P1 in KESSA awakened with DRIVE 60, 8
    /// SUBLIMATION 60, 9 the clock at 540.
    #[test]
    fn lhud_review_states() {
        for k in 0..10 {
            let (mut m, mut s) = title();
            debug_command(&mut m, &mut s, 2505);
            debug_command(&mut m, &mut s, 2440 + k);
            assert_eq!(m.fatal, None, "{k}");
            let (p1, p2) = (m.p1, m.p2);
            assert_eq!(crate::fighter::pos_of(&m, p2)[0] - crate::fighter::pos_of(&m, p1)[0], 2.2);
            for e in [p1, p2] {
                assert_eq!(m.fighter.get(e).unwrap().ptr, [1, 2, 3, 1, 1, 1, 1, 1, 1, 1][k as usize]);
                assert!(m.fighter.get(e).unwrap().cd.iter().all(|&c| c == 0));
            }
            let g = |e| m.gauges.get(e).unwrap();
            let (fs_max, aw_max) = (m.knobs.fs_max, m.knobs.awaken_max);
            match k {
                3 => {
                    let r = crate::cl::round_f32(0.15 * g(p2).reishi_max as f32);
                    assert_eq!((g(p1).reishi, g(p2).reishi, g(p1).konpaku), (Num::I(r), Num::I(r), 6));
                }
                4 => assert_eq!((g(p1).fs, g(p2).fs), (0.0, 0.0)),
                5 => assert_eq!(g(p1).fs, 0.5 * fs_max),
                6 => assert_eq!((g(p1).awaken, g(p2).awaken, g(p2).sub), (aw_max, aw_max, 0.0)),
                7 => {
                    assert_eq!(m.fighter.get(p1).unwrap().form, Form::Kessa);
                    assert_eq!((g(p1).awakened, g(p1).drive, g(p2).awakened), (true, 60.0, false));
                }
                8 => assert_eq!((g(p1).awaken, g(p1).sub), (aw_max, 60.0)),
                9 => assert_eq!(m.timer, 540),
                _ => assert_eq!((g(p1).fs, g(p1).awaken, g(p1).drive), (fs_max, 0.0, 0.0)),
            }
        }
    }

    /// PORTRAIT-TEST: 2700 / 2704 are the drawer's (their looks queued, nothing moved), 2701 / 2703 PLACE 24 / 1 m, 2702 P2 4 m to
    /// P1's left facing him, 2705-2709 no-ops.
    #[test]
    fn portrait_tests() {
        use crate::look::LookEvent;
        let (mut m, mut s) = title();
        debug_command(&mut m, &mut s, 2505);
        m.looks.clear();
        let h0 = crate::hashline::state_hash_line(&m);
        debug_command(&mut m, &mut s, 2700);
        assert!(m.looks.calls().any(|e| *e == LookEvent::PortraitProbe));
        debug_command(&mut m, &mut s, 2704);
        let (p, q) = (crate::fighter::pos_of(&m, m.p1), crate::fighter::pos_of(&m, m.p2));
        assert!(m.looks.calls().any(|e| *e == LookEvent::PortraitConsing { p, q, behind_yaw: m.behind_yaw }));
        debug_command(&mut m, &mut s, 2709);
        assert_eq!(crate::hashline::state_hash_line(&m), h0);
        debug_command(&mut m, &mut s, 2701);
        assert_eq!(crate::fighter::pos_of(&m, m.p2)[0] - crate::fighter::pos_of(&m, m.p1)[0], 24.0);
        debug_command(&mut m, &mut s, 2703);
        assert_eq!(crate::fighter::pos_of(&m, m.p2)[0] - crate::fighter::pos_of(&m, m.p1)[0], 1.0);
        debug_command(&mut m, &mut s, 2702);
        let (p, q) = (crate::fighter::pos_of(&m, m.p1), crate::fighter::pos_of(&m, m.p2));
        let d = ((q[0] - p[0]).powi(2) + (q[2] - p[2]).powi(2)).sqrt();
        assert!((d - 4.0).abs() < 1e-5 && q[1] == 0.0, "{p:?} {q:?}");
        assert_eq!(m.fatal, None);
    }

    /// LM-RESULTS-SCENE 3 (debug 2404, the brief's "2403": 2401-2403 are the three outcomes) puts SELECT up with P1 Hisagi; since M4a
    /// Task 10 his confirm is taken and the match starts: `duel-sim/tests/screens.rs` `results_scene_hisagi_starts`.
    #[test]
    fn debug_2404_selects_hisagi() {
        let (mut m, mut s) = title();
        debug_command(&mut m, &mut s, 2404);
        assert_eq!((m.flow, m.picks, m.fatal), (Flow::Select, [Hisagi, Ichigo], None));
    }

    #[test]
    fn lisp_value_parses() {
        let p = |s| LispValue::parse(s).unwrap();
        let LispValue::Float(z) = p("-0.0") else { panic!() };
        assert!(z == 0.0 && z.is_sign_negative());
        assert_eq!(p("300"), LispValue::Int(300));
        assert_eq!(p("300.0"), LispValue::Float(300.0));
        assert_eq!(p("1.6"), LispValue::Float(1.6));
        assert_eq!(p(":NOZARASHI"), LispValue::Kw("NOZARASHI".into()));
        assert_eq!((p("NIL"), p("T")), (LispValue::Nil, LispValue::T));
        assert!(LispValue::parse("BOGUS").is_err());
    }

    #[test]
    fn set_unknown_field_is_error() {
        let mut m = crate::hashline::tests::new_match();
        crate::flow::go_title(&mut m);
        assert!(set_field(&mut m, Some(0), "GAUGES-NOPE", &LispValue::Int(1)).is_err());
        assert!(set_field(&mut m, Some(0), "FIGHTER-NOPE", &LispValue::Int(1)).is_err());
        assert!(set_field(&mut m, None, "*NOPE*", &LispValue::Int(1)).is_err());
        assert!(set_field(&mut m, Some(0), "GAUGES-KONPAKU", &LispValue::Float(9.0)).is_err()); // a fixnum slot
        assert!(set_field(&mut m, Some(0), "GAUGES-FS", &LispValue::Int(300)).is_err()); // a single-float slot
        set_field(&mut m, Some(1), "GAUGES-REISHI", &LispValue::Float(300.0)).unwrap();
        assert_eq!(m.gauges.get(m.p2).unwrap().reishi, Num::F(300.0));
        set_field(&mut m, Some(1), "FIGHTER-STATE", &LispValue::Kw("GUARD".into())).unwrap();
        set_field(&mut m, None, "SIM-RND-STATE", &LispValue::Int(1779033703)).unwrap();
        assert_eq!((m.fighter.get(m.p2).unwrap().state, m.rng.state()), (State::Guard, 1779033703));
        assert_eq!(set_field(&mut m, Some(0), "HSS-BOUND", &LispValue::T), Ok(()));
        assert!(m.hss.get(m.p1).unwrap().bound && m.fatal.is_none()); // (Hisagi's bind flags: M4a Task 3)
        assert!(set_field(&mut m, Some(0), "HSS-NOPE", &LispValue::T).is_err());
    }

    /// A debug command between two rollouts of one CPU job: the second rollout reads the command's knob, kit and `*god*` writes (the
    /// Lisp's globals, no snapshot roots), not the values the job's snapshot was taken with.
    #[test]
    fn a_pending_job_sees_a_commands_globals() {
        let (mut m, mut s) = title();
        debug_command(&mut m, &mut s, 4005); // (Ichigo vs Kenpachi, both NORMAL CPUs: full-sim jobs)
        let mut frames = 0;
        while !s.mc_jobs.first().is_some_and(|j| j.n == 1) {
            assert!(crate::flow::frame_headless(&mut m, &mut s, &mut crate::flow::NoInput, &mut crate::look::NoLook) && frames < 20_000);
            frames += 1;
        }
        let r0 = m.knobs.red_threshold;
        debug_command(&mut m, &mut s, 2625);
        debug_command(&mut m, &mut s, 74125);
        debug_command(&mut m, &mut s, 2400);
        debug_command(&mut m, &mut s, 74507); // (the parry window f2..f8: `:ic-k-parry`'s :window, written in the move's params)
        assert!(r0 != 0.25 && m.window_override.is_some());
        let j = &s.mc_jobs[0];
        let (e, rng, dif) = (j.e, j.rng, j.dif);
        let snap = s.mc_jobs[0].snap.take().unwrap();
        let (sc, _) = crate::cpu::mcts::rollout_start(&mut s, &snap.0, rng, e, dif);
        let r = &*sc.0;
        assert_eq!((r.knobs.red_threshold, r.kits.row(Ichigo, Form::Base).kit.mult, r.god), (0.25, 0.75, true));
        let parry = crate::fighter::id_of(&m, crate::kit::find_move(m.data, "ic-k-parry").unwrap());
        assert_eq!(r.window_override, Some((parry, (2, 8))));
    }
}
