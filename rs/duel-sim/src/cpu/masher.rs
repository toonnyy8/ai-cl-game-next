//! port: duel/lisp/masher.lisp — the seeded random button-masher (亂按): the difficulty ladder's bottom rung, a test opponent only (debug
//! 81030+s; no menu entry). Not a CPU tier: no perception, no MCTS, no strategy, no kit CPU help. One decision per press event, from three
//! SIM-RND01 draws taken inside the step when the event starts: a button (or nothing) held 2-12 frames, every button up for the release
//! step and 0-10 idle frames after it, and a stick held for the whole event. Its state (the event's frames left `m_left`, the stick
//! `m_stick`; the button in the brain's PRESS slots, as AI-PRESS sets them) lives in the brain, so a snapshot keeps it.
//!
//! The tables are tuning.json's `*MASHER-BUTTONS*` / `*MASHER-STICKS*` / `*MASHER-HOLD*` / `*MASHER-GAP*`, typed once at load into
//! `Knobs` (`masher_buttons`, `masher_sticks`, `masher_hold`, `masher_gap`; M6 Task 7): a step walks two short slices.
use super::perceive::{ai_press, ai_press_write};
use super::Search;
use crate::cl::floor_f32;
use crate::components::Sym;
use crate::ecs::Entity;
use crate::look::LookEvent;
use crate::screens::Msg;
use crate::flow::PilotInput;
use crate::knobs::{Knobs, Window};
use crate::state::Match;
use duel_data::tuning::{Knob, Value};

const NEUTRAL: Sym = Sym(":NEUTRAL");
const MASH: Sym = Sym(":MASH");

/// A `*MASHER-BUTTONS*` row: (name chance vpad-action modded); NIL name = nothing pressed.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct ButtonRow {
    pub name: Option<Sym>,
    pub chance: f32,
    pub action: Option<Sym>,
    pub modded: bool,
}

/// A `*MASHER-STICKS*` row: (name chance strafe toward), relative to the opponent (VPAD-STICK! x = strafe, y = toward).
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct StickRow {
    pub name: Sym,
    pub chance: f32,
    pub strafe: f32,
    pub toward: f32,
}

/// MASHER-PICK's (button frames gap stick).
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Pick {
    pub button: Option<Sym>,
    pub frames: i64,
    pub gap: i64,
    pub stick: Sym,
}

fn f(v: &Value) -> Option<f32> {
    v.as_f64().map(|x| x as f32) // (serde's f64 then `as f32`, as Knob for f32)
}

/// A table name as its keyword, the text the A line prints (`brain-m-stick`, `brain-press`). ponytail: a fixed list of the tables'
/// names; a new name in the data fails the knob load (its `Err` names the table), never silently.
fn kw(name: &str) -> Option<Sym> {
    Some(Sym(match name {
        "j" => ":J",
        "sp" => ":SP",
        "step" => ":STEP",
        "hoho" => ":HOHO",
        "burst" => ":BURST",
        "awaken" => ":AWAKEN",
        "quick" => ":QUICK",
        "toward" => ":TOWARD",
        "away" => ":AWAY",
        "left" => ":LEFT",
        "right" => ":RIGHT",
        "neutral" => ":NEUTRAL",
        _ => return None,
    }))
}

/// A row's optional keyword (NIL: none).
fn opt_kw(v: &Value) -> Option<Option<Sym>> {
    match v.as_str() {
        Some(n) => kw(n).map(Some),
        None => Some(None),
    }
}

/// The `*masher-buttons*` knob: its rows (name chance vpad-action modded).
#[derive(Clone, Debug, Default)]
pub struct Buttons(pub Vec<ButtonRow>);

impl Knob for Buttons {
    const KIND: &'static str = "a list of (name chance action modded) rows";
    fn from_value(v: &Value) -> Option<Buttons> {
        let row = |r: &Value| match r.as_array()?.as_slice() {
            [n, c, a, m] => Some(ButtonRow { name: opt_kw(n)?, chance: f(c)?, action: opt_kw(a)?, modded: *m == Value::Bool(true) }),
            _ => None,
        };
        v.as_array()?.iter().map(row).collect::<Option<Vec<_>>>().map(Buttons)
    }
}

/// The `*masher-sticks*` knob: its rows (name chance strafe toward).
#[derive(Clone, Debug, Default)]
pub struct Sticks(pub Vec<StickRow>);

impl Knob for Sticks {
    const KIND: &'static str = "a list of (name chance strafe toward) rows";
    fn from_value(v: &Value) -> Option<Sticks> {
        let row = |r: &Value| match r.as_array()?.as_slice() {
            [n, c, s, t] => Some(StickRow { name: kw(n.as_str()?)?, chance: f(c)?, strafe: f(s)?, toward: f(t)? }),
            _ => None,
        };
        v.as_array()?.iter().map(row).collect::<Option<Vec<_>>>().map(Sticks)
    }
}

/// `*masher-buttons*`' rows.
pub fn buttons(k: &Knobs) -> impl Iterator<Item = ButtonRow> + '_ {
    k.masher_buttons.0.iter().copied()
}

/// `*masher-sticks*`' rows.
pub fn sticks(k: &Knobs) -> impl Iterator<Item = StickRow> + '_ {
    k.masher_sticks.0.iter().copied()
}

/// port: MASHER-WEIGHTED — the row U in [0,1) falls in by cumulative chance (single-float), the last one past rounding.
fn weighted<T>(u: f32, rows: impl Iterator<Item = T>, chance: impl Fn(&T) -> f32) -> T {
    let mut acc = 0.0f32;
    let mut last = None;
    for r in rows {
        acc += chance(&r);
        if u < acc {
            return r;
        }
        last = Some(r);
    }
    last.expect("masher: an empty table")
}

/// port: MASHER-PICK — one press event's decision from three uniforms: None unless READY. U2 gives the hold and the gap together
/// (k = floor(U2 nh ng), the product left to right in single-float, as `(* u2 nh ng)`).
pub fn pick(kn: &Knobs, u1: f32, u2: f32, u3: f32, ready: bool) -> Option<Pick> {
    if !ready {
        return None;
    }
    let (Window(h0, h1), Window(g0, g1)) = (kn.masher_hold, kn.masher_gap);
    let (nh, ng) = (1 + h1 - h0, 1 + g1 - g0);
    let k = (nh * ng - 1).min(floor_f32(u2 * nh as f32 * ng as f32));
    Some(Pick {
        button: weighted(u1, buttons(kn), |r| r.chance).name,
        frames: h0 + k.rem_euclid(nh),
        gap: g0 + k.div_euclid(nh),
        stick: weighted(u3, sticks(kn), |r| r.chance).name,
    })
}

/// port: MASHER-NEXT — one step of the event clock, LEFT = the steps left in the event: (None, LEFT-1) inside one, else a new event:
/// (its pick, frames + gap), the event lasting frames + 1 + gap steps. DRAW is called three times per event (U1, U2, U3 in that order)
/// and never otherwise.
pub fn next(k: &Knobs, left: i64, mut draw: impl FnMut() -> f32) -> (Option<Pick>, i64) {
    if left > 0 {
        return (None, left - 1);
    }
    let (u1, u2, u3) = (draw(), draw(), draw());
    let p = pick(k, u1, u2, u3, true).expect("ready");
    (Some(p), p.frames + p.gap)
}

/// port: MASHER-STEP — brain E's step as the masher (CORE-BRAIN-STEP routes a masher brain here first): VPAD-BEGIN-STEP! (with its
/// reader, as CORE-BRAIN-STEP's), the event clock on SIM-RND01, a new event's press held through AI-PRESS (`:MASH`), the event's
/// stick. A brain switched off presses nothing.
pub fn step(m: &mut Match, input: &mut dyn PilotInput, e: Entity) {
    let side = m.fighter.get(e).expect("a fighter").side as usize;
    m.pilot.get_mut(e).expect("a pilot").vpad.begin_step();
    input.read(m, side);
    let k: &Knobs = &m.knobs; // (a field borrow beside `m.fighter` / `m.rng`: no Arc clone)
    let b = m.fighter.get_mut(e).and_then(|f| f.brain.as_mut()).expect("a brain");
    if b.off {
        (b.press_left, b.m_stick) = (0, NEUTRAL);
    } else {
        let rng = &mut m.rng;
        let (p, left) = next(k, b.m_left, || rng.rnd01());
        b.m_left = left;
        match p {
            Some(p) => {
                let row = buttons(k).find(|r| r.name == p.button).expect("the pick's row"); // (assoc (first p) *masher-buttons*)
                b.m_stick = p.stick;
                match row.action {
                    Some(a) => ai_press(b, a, p.frames, row.modded, MASH),
                    None => b.press_left = 0,
                }
            }
            None if b.press_left > 0 => b.press_left -= 1,
            None => {}
        }
    }
    let vp = &mut m.pilot.get_mut(e).expect("a pilot").vpad;
    ai_press_write(b, vp);
    let st = sticks(k).find(|r| r.name == b.m_stick);
    vp.stick(st.map_or(0.0, |r| r.strafe), st.map_or(0.0, |r| r.toward));
}

/// port: MASHER-APPLY! — `*masher-seats*` onto both fighters' brains (a seat without a brain, a human's, stays human), their event
/// clocks afresh; one log line per masher (none otherwise). START-MATCH's, after the strategies and FQ-ATTACH!.
pub fn apply(m: &mut Match) {
    for e in [m.p1, m.p2] {
        let seats = m.masher_seats;
        let Some(f) = m.fighter.get_mut(e) else { continue };
        let side = f.side as usize;
        let Some(b) = f.brain.as_mut() else { continue };
        (b.masher, b.m_left, b.press_left) = (seats[side], 0, 0);
        if seats[side] {
            m.look(LookEvent::Log(Msg::Masher(side))); // log-msg "duel masher ~a" (SIDE-NAME)
        }
    }
}

/// port: the masher's DEFINE-DEBUG-RANGE (81030 81033): the seats (P1), (P2), (P1 P2), none; applied at once when both fighters exist.
pub fn debug(m: &mut Match, _: &mut Search, c: i64) {
    m.masher_seats = [[true, false], [false, true], [true, true], [false, false]][(c - 81030) as usize];
    if m.p1 != Entity::NIL && m.p2 != Entity::NIL {
        apply(m);
    }
}
