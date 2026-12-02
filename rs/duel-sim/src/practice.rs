//! port: duel/lisp/practice.lisp — PRACTICE's sim side: its options in one record (`PracticeOpts`, *PRACTICE*), the dummy's input
//! (P2's brain presses: the guard, GUARD ALL's cancel, COUNTER), the refill (PRACTICE-REFILL, pure) and the P1 AWAKEN row; `step` is
//! the one place that writes them, each sim frame of a PRACTICE battle (flow.rs `match_system`). Also flow.lisp PRACTICE-RESET
//! (`reset`), the pause rows' labels (flow.lisp PAUSE-LABEL's option rows: `option_label`, for the screens) and debug.lisp
//! PRACTICE-CANCEL-SCENE (`debug_scene`). The dummy's pure rules are control.rs's.
//!
//! Ruling M5-R3: the options live outside the snapshot, as the Lisp's global does. A rollout plays on `Search.scratch`, another
//! `Match`, so the record is shared (`Shared`: one value behind an `Arc`, which every clone and restore copies as a pointer): the live
//! match, every snapshot slot and the scratch read and write the same options, and a rollout's write to `aw_done` stays in the live
//! match (a Lisp bug kept: DIVERGENCES §1; the page plays the user's fix, `Rulings::practice_aw_live`, in `step`).
use crate::cl::Num;
use crate::components::{Character, Cls, Gauges, HazardKind, Phase, State, Sym};
use crate::control::{dummy_cancel_press, dummy_counter_now_p, dummy_guard_left, practice_reishi, wave_arrival, Press, Start};
use crate::cpu::Search;
use crate::ecs::Entity;
use crate::fighter::{hooks_of, hurt_r, kit_of, mv, pos_of};
use crate::kit::{kit_class, kit_command_move, kit_core_move, kit_next, kit_sa_move, kit_sp_start_p, mv_ns_next, mv_sa_move, mv_total, next_window_lead, Role};
use crate::knobs::Knobs;
use crate::look::LookEvent;
use crate::screens::Msg;
use crate::state::{Match, Mode};
use duel_data::{Data, Move};
use std::fmt;
use std::sync::{Arc, Mutex};

pub use crate::control::Dummy; // (defined beside control.lisp's dummy rules, which read it: no control <-> practice cycle)

/// port: practice.lisp PRACTICE-OPTS (conc `po-`): the pause menu's rows and the P1 AWAKEN latch.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct PracticeOpts {
    pub dummy: Dummy,
    /// COUNTER: J1 (true) / OFF.
    pub counter: bool,
    /// HP REFILL: AUTO (true) / OFF.
    pub refill: bool,
    /// GAUGES: INFINITE (true) / NORMAL.
    pub inf: bool,
    /// FLASH STEP: the index in `*practice-fs-levels*`.
    pub fs: u8,
    /// P1 HP (%), P1 KONPAKU, DUMMY HP (%), DUMMY KONPAKU: index side * 2 (+ 1 Konpaku).
    pub rows: [i32; 4],
    /// P1 AWAKEN: the index in `*practice-aw-levels*`.
    pub aw: u8,
    /// Has that level been applied to P1 (a DRIVE level waits until he is awakened)?
    pub aw_done: bool,
}

impl PracticeOpts {
    /// MAKE-PRACTICE-OPTS: the slots' initforms.
    pub fn new(k: &Knobs) -> PracticeOpts {
        let kn = k.konpaku_max as i32;
        PracticeOpts { dummy: Dummy::Stand, counter: false, refill: true, inf: false, fs: 0, rows: [100, kn, 100, kn], aw: 0, aw_done: true }
    }
}

/// `*practice*` as the port holds it (ruling M5-R3, the module's header): one record behind a shared pointer. `Clone` (and so a
/// snapshot, a restore, the scratch's restore) copies the pointer; nothing allocates after `Match::new`. A clone is the same run's
/// state (a rollout, a snapshot): code that forks a `Match` into a second, independent run (the Lisp: another process) gives the copy
/// its own record (`Shared::new`) or starts from `Match::new`.
#[derive(Clone, Debug)]
pub struct Shared(Arc<Mutex<PracticeOpts>>);

impl Shared {
    pub fn new(k: &Knobs) -> Shared {
        Shared(Arc::new(Mutex::new(PracticeOpts::new(k))))
    }
    pub fn get(&self) -> PracticeOpts {
        *self.0.lock().unwrap_or_else(|e| e.into_inner())
    }
    pub fn update<R>(&self, f: impl FnOnce(&mut PracticeOpts) -> R) -> R {
        f(&mut self.0.lock().unwrap_or_else(|e| e.into_inner()))
    }
}

// ---------------------------------------------------------------- the tables (tuning.json, read where used: no step reads them but
// the AWAKEN row's while a DRIVE level waits)

fn tun(d: &'static Data, key: &str) -> &'static [duel_data::tuning::Value] {
    d.tuning.get(key).and_then(|v| v.as_array()).unwrap_or_else(|| panic!("tuning: {key}"))
}

/// `(cdr (assoc dummy *dummies*))`.
pub fn dummy_label(d: &'static Data, dm: Dummy) -> &'static str {
    tun(d, "*DUMMIES*")[dm as usize][1].as_str().expect("a dummy's label")
}

/// `(nth i *practice-fs-levels*)`; the count is `fs_levels(d)`.
pub fn fs_label(d: &'static Data, i: u8) -> &'static str {
    tun(d, "*PRACTICE-FS-LEVELS*")[i as usize].as_str().expect("a FLASH STEP level")
}
pub fn fs_levels(d: &'static Data) -> usize {
    tun(d, "*PRACTICE-FS-LEVELS*").len()
}

/// A `*practice-aw-levels*` row's kind.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum AwKind {
    Gauge,
    Sub,
    Drive,
}

/// `(nth i *practice-aw-levels*)`: (label kind value); the count is `aw_levels(d)`.
pub fn aw_level(d: &'static Data, i: u8) -> (&'static str, AwKind, i64) {
    let r = &tun(d, "*PRACTICE-AW-LEVELS*")[i as usize];
    let kind = match r[1].as_str() {
        Some("gauge") => AwKind::Gauge,
        Some("sub") => AwKind::Sub,
        Some("drive") => AwKind::Drive,
        k => panic!("an AWAKEN level's kind {k:?}"),
    };
    (r[0].as_str().expect("an AWAKEN level's label"), kind, r[2].as_i64().expect("an AWAKEN level's value"))
}
pub fn aw_levels(d: &'static Data) -> usize {
    tun(d, "*PRACTICE-AW-LEVELS*").len()
}

// ---------------------------------------------------------------- the refill

// port: practice.lisp PRACTICE-FS-VALUE
pub fn practice_fs_value(k: &Knobs, o: &PracticeOpts) -> Option<f32> {
    match o.fs {
        1 => Some(k.fs_max),
        2 => Some(k.fs_cell),
        3 => Some(0.0),
        _ => None,
    }
}

/// PRACTICE-REFILL's values, each None = left as it is.
#[derive(Clone, Copy, Debug, PartialEq, Default)]
pub struct Refill {
    pub reishi: Option<i64>,
    pub konpaku: Option<i64>,
    /// Some also clears GUARDLESS.
    pub gg: Option<f32>,
    pub fs: Option<f32>,
    pub awaken: Option<f32>,
    pub sub: Option<f32>,
    pub drive: Option<f32>,
}

// port: practice.lisp PRACTICE-REFILL (pure: SIDE 0 P1, 1 the dummy; G only read)
pub fn practice_refill(k: &Knobs, o: &PracticeOpts, side: usize, g: &Gauges, state: State) -> Refill {
    let hp = practice_reishi(g.reishi_max, o.rows[2 * side] as i64);
    let fv = practice_fs_value(k, o);
    let inf = side == 0 && o.inf;
    let aw = inf && g.awakened;
    Refill {
        reishi: if side == 1 {
            (o.refill && !matches!(state, State::Stun | State::Air | State::Down | State::Wakeup | State::GuardHit)).then_some(hp)
        } else {
            inf.then_some(hp)
        },
        konpaku: (side == 1).then_some(o.rows[3] as i64),
        gg: inf.then_some(k.gg_max),
        fs: if g.burst.is_some() {
            None
        } else {
            fv.or(inf.then_some(k.fs_max))
        },
        awaken: (inf && !aw).then_some(k.awaken_max),
        sub: (inf && !aw).then_some(k.sub_max),
        drive: aw.then_some(k.drive_max),
    }
}

// port: practice.lisp PRACTICE-REFILL!
fn refill_apply(m: &mut Match, e: Entity, o: &PracticeOpts, state: State) {
    let side = m.fighter.get(e).expect("a fighter").side as usize;
    let r = practice_refill(&m.knobs, o, side, m.gauges.get(e).expect("gauges"), state);
    let g = m.gauges.get_mut(e).expect("gauges");
    if let Some(v) = r.reishi {
        g.reishi = Num::I(v);
    }
    if let Some(v) = r.konpaku {
        g.konpaku = v;
    }
    if let Some(v) = r.gg {
        (g.gg, g.guardless) = (v, false);
    }
    if let Some(v) = r.fs {
        g.fs = v;
    }
    if let Some(v) = r.awaken {
        g.awaken = v;
    }
    if let Some(v) = r.sub {
        g.sub = v;
    }
    if let Some(v) = r.drive {
        g.drive = v;
    }
}

/// port: practice.lisp PRACTICE-AW-APPLY! — P1's awakening gauge, SUBLIMATION and SPIRIT DRIVE to the P1 AWAKEN row; its log line
/// (every call: each step while a DRIVE level waits, as the Lisp prints it; muted in a rollout).
pub fn aw_apply(m: &mut Match) {
    let o = m.practice.get();
    let (label, kind, v) = aw_level(m.data, o.aw);
    let k = (m.knobs.awaken_max, m.knobs.sub_max, m.knobs.drive_max);
    let x = v as f32 * 0.01; // ((* v 0.01 max): left to right)
    let g = m.gauges.get_mut(m.p1).expect("P1's gauges");
    let done = match kind {
        AwKind::Gauge => {
            if !g.awakened {
                (g.awaken, g.sub, g.aw_full) = (x * k.0, 0.0, false);
            }
            true
        }
        AwKind::Sub => {
            if !g.awakened {
                (g.awaken, g.sub) = (k.0, x * k.1);
            }
            true
        }
        AwKind::Drive if g.awakened => {
            g.drive = x * k.2;
            true
        }
        AwKind::Drive => {
            g.awaken = k.0;
            false
        }
    };
    let (awaken, sub, drive, awakened) = (g.awaken, g.sub, g.drive, g.awakened);
    m.practice.update(|o| o.aw_done = done);
    m.look(LookEvent::Log(Msg::Practice(PMsg::Awaken { label, awaken, sub, drive, awakened })));
}

// port: practice.lisp PRACTICE-HP
fn practice_hp(m: &Match, e: Entity, o: &PracticeOpts) -> i64 {
    let side = m.fighter.get(e).expect("a fighter").side as usize;
    practice_reishi(m.gauges.get(e).expect("gauges").reishi_max, o.rows[2 * side] as i64)
}

/// port: practice.lisp PRACTICE-SET! — side SIDE's (0 P1, 1 the dummy) Reishi and Konpaku to its rows.
pub fn set(m: &mut Match, side: usize) {
    let (o, e) = (m.practice.get(), [m.p1, m.p2][side]);
    let hp = practice_hp(m, e, &o);
    let g = m.gauges.get_mut(e).expect("gauges");
    (g.reishi, g.konpaku) = (Num::I(hp), o.rows[2 * side + 1] as i64);
}

/// The Lisp's error when P2 has no brain (`(setf (brain-off nil) …)`, `(setf (brain-press-left nil) …)`): ECL's text as SHOW-FATAL
/// prints it (its newline dropped by SHOW-FATAL's filter; checked on the host ECL against the native image, M5_NOTES §9).
pub const NO_BRAIN: &str = "In function STRUCTURE-SET, the value of the first argument is  NILwhich is not of the expected type BRAIN";

/// The Lisp's error in DUMMY-CANCEL-PRESS's DESTRUCTURING-BIND on DUMMY-STARTS' NIL entry (control.lisp 247), as SHOW-FATAL prints it.
pub const NIL_START: &str = "Too few arguments supplied to a inlined lambda form.";

/// P2 without a brain at a PRACTICE-DUMMY! / DUMMY-PRESS! write: a brainless replay's detached seat writes nothing (the trace's vpad
/// holds what the brain would write: `Match.brains_detached`); anywhere else (the title's pair, VS PLAYER's P2: debug 2809-2815 /
/// 2832 sent there; 2800-2808 and 83811-83814 start a match first, which spawns its brain) the Lisp's error halts the game.
fn brainless(m: &mut Match) {
    if !m.brains_detached {
        m.halt.get_or_insert(NO_BRAIN);
    }
}

/// port: practice.lisp PRACTICE-DUMMY! — P2's brain for the DUMMY option: the CPU, or switched off holding nothing. Without P2's brain:
/// `brainless` (the Lisp's error, or a detached seat).
pub fn dummy_apply(m: &mut Match) {
    let cpu = m.practice.get().dummy == Dummy::Cpu;
    let p2 = m.p2;
    match m.fighter.get_mut(p2).and_then(|f| f.brain.as_mut()) {
        Some(b) => (b.off, b.press_left, b.act) = (!cpu, 0, None),
        None => brainless(m),
    }
}

// ---------------------------------------------------------------- the dummy's press

/// DUMMY-STARTS' list: at most two entries; None is a NIL the Lisp's `(and nx (list (opt …)))` / `(list (opt …))` leaves in it.
type Starts = ([Option<Start>; 2], usize);

/// port: practice.lisp DUMMY-STARTS — what a press could start for the dummy E (gauges G) now.
fn dummy_starts(m: &Match, e: Entity, g: &Gauges) -> Starts {
    let (d, kit) = (m.data, kit_of(m, e));
    let f = m.fighter.get(e).expect("the dummy");
    let opt = |press: Press, mvd: Option<&Move>, dmin: i64, dmax: i64| {
        let mvd = mvd.filter(|x| kit_sp_start_p(kit, x, g.fs, g.burst.is_some()))?;
        let hf = if mvd.hits.is_empty() { 999 } else { crate::kit::mv_first_hit(mvd) - mvd.enter as i64 };
        Some(Start { press, cls: kit_class(kit, Some(mvd)).map(Cls::from), dmin, dmax, len: (mvd.s + mvd.a - mvd.enter) as i64, hf })
    };
    let mut out: Starts = ([None; 2], 0);
    let mut push = |x: Option<Start>, keep_nil: bool| {
        if x.is_some() || keep_nil {
            out.0[out.1] = x;
            out.1 += 1;
        }
    };
    if matches!(f.state, State::Idle | State::Run) && f.lock == 0 && f.guard_exit == 0 {
        push(opt(Press::J, kit_command_move(d, kit, "q"), 1, i64::MAX), false);
        push(opt(Press::Sp, kit_core_move(d, kit, Role::Ns, f.ptr), 1, i64::MAX), false);
    } else if f.state == State::Move && f.phase == Some(Phase::Main) && f.queued.is_none() {
        let mvd = mv(m, f.mv.expect("a move"));
        let (sf, s_a) = (f.sf, (mvd.s + mvd.a) as i64);
        let (dmin, dmax) = (1.max(s_a - sf), mv_total(mvd) - sf - 1);
        let nx = mv_ns_next(d, kit, mvd);
        if dmin <= dmax {
            match f.cls {
                Some(Cls::Ns) => {
                    push(nx.filter(|x| crate::core_sim::core_seg_ok_p(f, x)).and_then(|x| opt(Press::Sp, Some(x), dmin, dmax)), false);
                    let sa = f.csa.map(|id| mv(m, id)).or_else(|| mv_sa_move(d, kit, mvd)).or_else(|| kit_sa_move(d, kit));
                    push(opt(Press::J, sa, dmin, dmax), false);
                }
                Some(Cls::As) if nx.is_some() => push(opt(Press::Sp, nx, dmin, dmax), true),
                Some(Cls::Na | Cls::Sa) if f.contact == Some(crate::components::Contact::Hit) => {
                    push(opt(Press::J, kit_next(d, kit, &mvd.name, "q"), dmin, dmax), true)
                }
                _ => {}
            }
        }
    }
    out
}

/// port: practice.lisp DUMMY-WAVE-THREAT — the soonest of O's classed waves to reach E standing, or of the cuts his kit's :threat hook
/// sees coming: (frames, class).
fn dummy_wave_threat(m: &mut Match, e: Entity, o: Entity) -> Option<(i64, Option<Cls>)> {
    let (q, r) = (pos_of(m, e), hurt_r(m, e));
    let th = hooks_of(m, o).threat;
    let hl = m.knobs.wave_box.1;
    let mut best: Option<(i64, Option<Cls>)> = None;
    for slot in 0..m.ents.top {
        let Some(h) = m.ents.at(slot) else { continue };
        let Some(hz) = m.hazard.get(h) else { continue };
        if hz.owner == o && hz.kind == Some(HazardKind::Wave) && hz.cls.is_some() && crate::hazards::hazard_active_p(hz) {
            let k = wave_arrival(q[0] - hz.x, q[2] - hz.z, hz.yaw, hz.speed * crate::time::STEP, hz.size, hl, r, hz.life - hz.age);
            if let Some(k) = k
                && best.is_none_or(|b| k < b.0)
            {
                best = Some((k, hz.cls));
            }
        }
    }
    if let Some(th) = th {
        let reach = m.knobs.dummy_cancel_reach;
        if let Some((k, c)) = th(m, o, e, reach)
            && best.is_none_or(|b| k < b.0)
        {
            best = Some((k, Some(c)));
        }
    }
    best
}

/// DUMMY-CANCEL-PRESS over DUMMY-STARTS' list: Err when its loop reaches a NIL entry (the Lisp's DESTRUCTURING-BIND on NIL: an error).
fn cancel_press(k: &Knobs, hit_in: i64, gap: i64, p_cls: Option<Cls>, own: Option<Cls>, own_left: i64, st: &Starts) -> Result<Option<Press>, ()> {
    let mut full = [Start { press: Press::J, cls: None, dmin: 0, dmax: 0, len: 0, hf: 0 }; 2];
    for (i, x) in st.0[..st.1].iter().enumerate() {
        match x {
            Some(x) => full[i] = *x,
            // (the loop destructures each entry before its tests: a NIL errors once the loop runs at all)
            None if crate::control::dummy_covered_p(hit_in, p_cls, own, own_left) => return Ok(None),
            None => return Err(()),
        }
    }
    Ok(dummy_cancel_press(k, Some(hit_in), gap, p_cls, own, own_left, &full[..st.1]))
}

/// port: practice.lisp DUMMY-CANCEL-INPUT — GUARD ALL with a :core dummy F against P1: this frame's press. Err: a Lisp error (above).
fn dummy_cancel_input(m: &mut Match) -> Result<Option<Press>, ()> {
    let (p1, p2) = (m.p1, m.p2);
    let (f, pf) = (m.fighter.get(p2).expect("the dummy"), m.fighter.get(p1).expect("P1"));
    let pm = pf.mv.map(|id| mv(m, id));
    let psf = pf.sf;
    let reach = m.knobs.dummy_cancel_reach;
    let h = match pm {
        Some(pm) if pf.state == State::Move && pf.phase == Some(Phase::Main) && f.dist <= pm.reach + pm.slide + reach => {
            next_window_lead(pm, psf, pf.hits)
        }
        _ => None,
    };
    let own = crate::core_sim::core_window_class(m, f);
    let own_left = match (own, f.mv) {
        (Some(_), Some(id)) => (mv(m, id).s + mv(m, id).a) as i64 - f.sf,
        _ => 0,
    };
    let p_cls = pf.cls;
    let wave = dummy_wave_threat(m, p2, p1); // (the :threat hook takes the match mutably: the reads above are copies)
    let k = &m.knobs;
    let g = m.gauges.get(p2).expect("the dummy's gauges");
    match (wave, h) {
        (Some((wk, wc)), h) if h.is_none_or(|h| wk < h) => cancel_press(k, wk, 0, wc, own, own_left, &dummy_starts(m, p2, g)),
        (_, Some(h)) => {
            let pm = pm.expect("his move");
            let gap = 0.max((pm.s + pm.a) as i64 - psf - h);
            cancel_press(k, h, gap, p_cls, own, own_left, &dummy_starts(m, p2, g))
        }
        _ => Ok(None),
    }
}

const QUICK: Sym = Sym(":QUICK");
const GUARD: Sym = Sym(":GUARD");

/// port: practice.lisp DUMMY-PRESS! — the dummy's press this frame for the DUMMY and COUNTER options (none with DUMMY CPU).
fn dummy_press(m: &mut Match, o: &PracticeOpts) {
    if o.dummy == Dummy::Cpu {
        return;
    }
    // ponytail: every kit is :core (duel_data's Kit.core is not optional), so KIT-CORE is always true here
    let cancel = if o.dummy == Dummy::GuardAll {
        match dummy_cancel_input(m) {
            Ok(c) => c,
            // The user's ruling (2026-12-02 「照建議」, M5_NOTES §11.6 q2; `Rulings::dummy_nil_no_cancel`, off for the answer key): the
            // dummy just does not cancel. The same as DUMMY-STARTS dropping its NIL entry: only the AS and NA / SA branches keep one,
            // each the list's only entry, so the list without it is empty and DUMMY-CANCEL-PRESS would answer NIL.
            Err(()) if m.rulings.dummy_nil_no_cancel => None,
            Err(()) => {
                m.halt.get_or_insert(NIL_START); // (a Lisp error inside the step: it unwinds from here, `flow::sim_step`)
                return;
            }
        }
    } else {
        None
    };
    let p2 = m.p2;
    let k = m.knobs.clone(); // (an Arc: a pointer copy)
    let f = m.fighter.get_mut(p2).expect("the dummy");
    let (state, sf, stun, glock) = (f.state, f.sf, f.stun, f.glock);
    let Some(b) = f.brain.as_mut() else {
        brainless(m); // (DUMMY-PRESS!'s first SETF on (brain *p2*))
        return;
    };
    match cancel {
        Some(c) => (b.press, b.press_mod, b.press_left) = (Some(QUICK), c == Press::Sp, 1),
        None if o.dummy == Dummy::GuardAll => b.press_left = 0,
        None => (b.press, b.press_mod, b.press_left) = (Some(GUARD), false, dummy_guard_left(&k, o.dummy, state, b.press_left)),
    }
    if o.counter && cancel.is_none() && dummy_counter_now_p(&k, state, sf, stun, glock) {
        (b.press, b.press_mod, b.press_left) = (Some(QUICK), false, 1);
    }
}

/// port: practice.lisp PRACTICE-STEP — each sim frame of a PRACTICE battle: the dummy's press, its refill, P1's AWAKEN row while a
/// DRIVE level waits for his awakening, then P1's refill.
pub fn step(m: &mut Match) {
    let o = m.practice.get();
    dummy_press(m, &o);
    if m.halt.is_some() {
        return; // (the Lisp error unwinds PRACTICE-STEP)
    }
    let (p1, p2) = (m.p1, m.p2);
    let st2 = m.fighter.get(p2).expect("the dummy").state;
    refill_apply(m, p2, &o, st2);
    // The user's ruling (2026-12-02 「照建議」, M5_NOTES §11.6 q1; `Rulings::practice_aw_live`, off for the answer key): the row and its
    // latch follow the live P1 only, so a rollout neither applies it nor sets the latch the live P1 still waits on.
    if !o.aw_done && !(m.rulings.practice_aw_live && m.in_rollout) {
        aw_apply(m);
    }
    let st1 = m.fighter.get(p1).expect("P1").state;
    let o = m.practice.get(); // (the AWAKEN row may have written the latch; the refill reads the rest, unchanged)
    refill_apply(m, p1, &o, st1);
}

/// port: flow.lisp PRACTICE-RESET (RESET POSITION) — a fresh pair at the start (full resources, first forms), straight into the fight.
pub fn reset(m: &mut Match) {
    m.paused = false;
    m.pending.clear();
    m.soul_breaks.clear();
    crate::cine::abort_cine(m);
    m.look(LookEvent::ClearWords); // look: (clear-words)
    crate::flow::spawn_pair(m, false, true);
    dummy_apply(m);
    set(m, 0);
    set(m, 1);
    aw_apply(m);
    m.look(LookEvent::Log(Msg::Practice(PMsg::Reset))); // log-msg "duel practice reset"
    crate::flow::begin_battle(m);
}

// ---------------------------------------------------------------- the log lines and the pause rows' labels

/// PRACTICE's LOG-MSG lines (Copy: queued as looks, formatted by the page).
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum PMsg {
    /// PRACTICE-AW-APPLY!'s `duel practice awaken level L: awaken A sub S drive D awakened T|NIL` (`~,0f`).
    Awaken { label: &'static str, awaken: f32, sub: f32, drive: f32, awakened: bool },
    /// MATCH-OVER's `duel practice K.O. -> reset`.
    KoReset,
    /// PRACTICE-RESET's `duel practice reset`.
    Reset,
    /// PRACTICE-CANCEL-SCENE's `duel practice scene P1 vs P2 DUMMY D COUNTER J1|OFF`.
    Scene { p1: Option<Character>, p2: Option<Character>, dummy: &'static str, counter: bool },
    /// PAUSE-DO's `duel practice <the row's label>` after an option row changed.
    Option(LabelBuf),
}

impl fmt::Display for PMsg {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        let tn = |b: bool| if b { "T" } else { "NIL" };
        let ch = |c: Option<Character>| c.map_or("NIL", Character::name);
        match *self {
            PMsg::Awaken { label, awaken, sub, drive, awakened } => {
                let f0 = |x| crate::cl::fmt_fixed_f32(x, 0);
                write!(f, "duel practice awaken level {label}: awaken {} sub {} drive {} awakened {}", f0(awaken), f0(sub), f0(drive), tn(awakened))
            }
            PMsg::KoReset => f.write_str("duel practice K.O. -> reset"),
            PMsg::Reset => f.write_str("duel practice reset"),
            PMsg::Option(l) => write!(f, "duel practice {}", l.as_str()),
            PMsg::Scene { p1, p2, dummy, counter } => {
                write!(f, "duel practice scene {} vs {} DUMMY {dummy} COUNTER {}", ch(p1), ch(p2), if counter { "J1" } else { "OFF" })
            }
        }
    }
}

/// `*practice-option-keys*`: the pause menu's option rows, in its order.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Opt {
    Dummy,
    Counter,
    Refill,
    Gauges,
    Fs,
    P1Aw,
    P1Hp,
    P1Kon,
    DmHp,
    DmKon,
}

impl Opt {
    pub const ALL: [Opt; 10] = [Opt::Dummy, Opt::Counter, Opt::Refill, Opt::Gauges, Opt::Fs, Opt::P1Aw, Opt::P1Hp, Opt::P1Kon, Opt::DmHp, Opt::DmKon];
    /// The data's key (`*practice-option-keys*`).
    pub fn key(self) -> &'static str {
        ["dummy", "counter", "refill", "gauges", "fs", "p1-aw", "p1-hp", "p1-kon", "dm-hp", "dm-kon"][self as usize]
    }
}

/// A pause row's label, written without allocating (the longest is 27 bytes: "P1 AWAKEN  SUBLIMATION FULL").
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct LabelBuf {
    b: [u8; 32],
    n: u8,
}

impl LabelBuf {
    pub fn as_str(&self) -> &str {
        std::str::from_utf8(&self.b[..self.n as usize]).unwrap_or("")
    }
}

impl fmt::Write for LabelBuf {
    fn write_str(&mut self, s: &str) -> fmt::Result {
        let n = self.n as usize;
        let end = n + s.len();
        if end > self.b.len() {
            return Err(fmt::Error);
        }
        self.b[n..end].copy_from_slice(s.as_bytes());
        self.n = end as u8;
        Ok(())
    }
}

/// port: flow.lisp PAUSE-LABEL's option rows — KEY's label into BUF (cleared first).
pub fn option_label(m: &Match, key: Opt, buf: &mut LabelBuf) {
    use fmt::Write;
    let o = m.practice.get();
    let d = m.data;
    *buf = LabelBuf::default();
    let onoff = |b: bool, on: &'static str, off: &'static str| if b { on } else { off };
    let _ = match key {
        Opt::Dummy => write!(buf, "DUMMY  {}", dummy_label(d, o.dummy)),
        Opt::Counter => buf.write_str(onoff(o.counter, "COUNTER  J1", "COUNTER  OFF")),
        Opt::Refill => buf.write_str(onoff(o.refill, "HP REFILL  AUTO", "HP REFILL  OFF")),
        Opt::Gauges => buf.write_str(onoff(o.inf, "GAUGES  INFINITE", "GAUGES  NORMAL")),
        Opt::Fs => write!(buf, "FLASH STEP  {}", fs_label(d, o.fs)),
        Opt::P1Aw => write!(buf, "P1 AWAKEN  {}", aw_level(d, o.aw).0),
        Opt::P1Hp | Opt::P1Kon | Opt::DmHp | Opt::DmKon => {
            let i = key as usize - Opt::P1Hp as usize;
            let (who, what) = (if i < 2 { "P1" } else { "DUMMY" }, if i.is_multiple_of(2) { "HP" } else { "KONPAKU" });
            write!(buf, "{who} {what}  {}{}", o.rows[i], if i.is_multiple_of(2) { "%" } else { "" })
        }
    };
}

/// flow.lisp CYCLE over a list of integers (tuning data, read in place: no allocation): the element DIR places after ITEM in LIST (a
/// wrap); ITEM not in LIST: from its start.
fn cycle_i(item: i64, list: &[duel_data::tuning::Value], dir: i64) -> i64 {
    let at = list.iter().position(|x| x.as_i64() == Some(item)).map_or(if dir > 0 { -1 } else { 0 }, |i| i as i64);
    list[(at + dir).rem_euclid(list.len() as i64) as usize].as_i64().expect("an HP step")
}

/// port: flow.lisp PAUSE-DO's option rows — option KEY moved by DIR (-1 / 1; a row chosen is 1): the record written, the dummy's
/// brain, the AWAKEN row or the side's rows applied, then the `duel practice <label>` line. (RESET POSITION is `reset`; the screens'
/// `*pause-dirty*` is theirs.)
pub fn option_do(m: &mut Match, key: Opt, dir: i64) {
    let d = m.data;
    let step = if dir < 0 { -1 } else { 1 };
    let kmax = m.knobs.konpaku_max;
    let o = m.practice.get();
    match key {
        Opt::Dummy => {
            let i = o.dummy as i64;
            m.practice.update(|o| o.dummy = Dummy::ALL[(i + dir).rem_euclid(4) as usize]);
            dummy_apply(m);
            if m.halt.is_some() {
                return; // (PRACTICE-DUMMY!'s error: no label line)
            }
        }
        Opt::Counter => m.practice.update(|o| o.counter = !o.counter),
        Opt::Refill => m.practice.update(|o| o.refill = !o.refill),
        Opt::Gauges => m.practice.update(|o| o.inf = !o.inf),
        Opt::Fs => {
            let n = fs_levels(d) as i64;
            m.practice.update(|o| o.fs = (o.fs as i64 + step).rem_euclid(n) as u8);
        }
        Opt::P1Aw => {
            let n = aw_levels(d) as i64;
            m.practice.update(|o| o.aw = (o.aw as i64 + step).rem_euclid(n) as u8);
            aw_apply(m);
        }
        Opt::P1Hp | Opt::P1Kon | Opt::DmHp | Opt::DmKon => {
            let i = key as usize - Opt::P1Hp as usize;
            let v = o.rows[i] as i64;
            let nv = if i.is_multiple_of(2) {
                cycle_i(v, tun(d, "*PRACTICE-HP*"), dir)
            } else {
                crate::control::konpaku_step(v, dir, kmax)
            };
            m.practice.update(|o| o.rows[i] = nv as i32);
            set(m, if i < 2 { 0 } else { 1 });
        }
    }
    let mut l = LabelBuf::default();
    option_label(m, key, &mut l);
    m.look(LookEvent::Log(Msg::Practice(PMsg::Option(l))));
}

// ---------------------------------------------------------------- the debug scenes

/// port: debug.lisp PRACTICE-CANCEL-SCENE (2800-2815): 2800 + 3a + b (a / b 0-2: Kenpachi, Ichigo, Hisagi) a PRACTICE with human P1
/// a against dummy b on GUARD ALL, cinematics skipped; 2809 both 2.2 m apart, idle; 2810+k the DUMMY option k now; 2814 both 6 m
/// apart; 2815 COUNTER toggled. (Without P2's brain, the title's pair or VS PLAYER's, PRACTICE-DUMMY!'s error halts it: `dummy_apply`.)
pub fn debug_scene(m: &mut Match, s: &mut Search, c: i64) {
    if c <= 2808 {
        let cs = [Character::Kenpachi, Character::Ichigo, Character::Hisagi];
        (m.picks, m.mode, m.match_seed) = ([cs[((c - 2800) / 3) as usize], cs[((c - 2800) % 3) as usize]], Mode::Practice, 1);
        m.probe.set(None); // (*probe* nil)
        m.practice.update(|o| o.dummy = Dummy::GuardAll);
        let skip = std::mem::replace(&mut m.skip_cines, true); // (let ((*skip-cines* t)) …)
        crate::flow::start_match(m, s);
        m.skip_cines = skip;
        crate::debug::brain_off(m, m.p1, true); // ((when (brain *p1*) …))
    } else if (2810..=2813).contains(&c) {
        m.practice.update(|o| o.dummy = Dummy::ALL[(c - 2810) as usize]);
    } else if c == 2815 {
        m.practice.update(|o| o.counter = !o.counter);
    }
    dummy_apply(m);
    if m.halt.is_some() {
        return; // (PRACTICE-DUMMY!'s error ends the handler)
    }
    if c != 2815 {
        crate::debug::place(m, if c == 2814 { 6.0 } else { 2.2 });
    }
    let o = m.practice.get();
    let ch = |e: Entity| m.fighter.get(e).and_then(|f| f.character);
    let (p1, p2, dummy) = (ch(m.p1), ch(m.p2), dummy_label(m.data, o.dummy));
    m.look(LookEvent::Log(Msg::Practice(PMsg::Scene { p1, p2, dummy, counter: o.counter })));
}

/// port: debug.lisp 2832 — the DUMMY CPU from now, in mid-fight (no reset).
pub fn debug_dummy_cpu(m: &mut Match) {
    m.practice.update(|o| o.dummy = Dummy::Cpu);
    dummy_apply(m);
}
