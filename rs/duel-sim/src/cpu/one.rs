//! The one brain (DUEL_AI_ONE, 2026-12-22): the same CPU for every kit. The generic core CPU plays on, step by step; beside it a search
//! keeps asking the full sim "what if he did this instead, one reaction time from now?" over one list of buttons that knows no kit and
//! no state (a button that does nothing where he stands scores as doing nothing), and overrides the CPU only where that is clearly better.
//!
//! Fair play: a question is asked of the match as it is at tick T and its answer pressed at T + his BRAIN-DELAY, so he reacts as late as
//! `perceive` lets him. The rollouts give the opponent a fresh stand-in brain: nothing of a CPU opponent's rolls or a human's habits
//! leaks. Not Lisp's: `Match.one` is false for every key check.
use super::perceive::{ai_press, Snap};
use super::{Brain, Search, Slot};
use crate::cl::Num;
use crate::components::{Difficulty, Flow, State, Sym};
use crate::ecs::Entity;
use crate::fighter::fighter;
use crate::flow::{InRollout, PilotInput};
use crate::state::Match;
use duel_data::MoveClass;

/// One entry of the list: a button (NONE: hands off) held FRAMES, with Mod or not, and the stick's part (`think`'s ACT).
struct Act(&'static str, &'static str, i64, bool, &'static str);
/// The list, entry 0 the CPU's own play (no override). A stick act's direction: STICK.
const ACTS: [Act; 17] = [
    Act("base", ":NONE", 0, false, ":NONE"),
    Act("j", ":QUICK", 1, false, ":QUICK"),
    Act("sp", ":QUICK", 1, true, ":QUICK"),
    Act("sp-hold", ":QUICK", 40, true, ":QUICK"),
    Act("hoho", ":STEP", 1, true, ":HOHO"),
    Act("step-in", ":STEP", 1, false, ":DASH"),
    Act("step-out", ":STEP", 1, false, ":DASH"),
    Act("step-left", ":STEP", 1, false, ":SIDE-STEP"),
    Act("step-right", ":STEP", 1, false, ":SIDE-STEP"),
    Act("wait", ":NONE", 12, false, ":NONE"),
    Act("walk-in", ":NONE", 16, false, ":DASH"),
    Act("walk-out", ":NONE", 16, false, ":DASH"),
    Act("burst", ":AWAKEN", 1, false, ":AWAKEN"),
    Act("awaken", ":AWAKEN", 1, true, ":AWAKEN"),
    Act("ptr-left", ":QUICK", 1, true, ":SWITCH"),
    Act("ptr-right", ":QUICK", 1, true, ":SWITCH"),
    Act("run-in", ":STEP", 30, false, ":DASH"),
];
pub const N: usize = ACTS.len();
pub const fn name(a: usize) -> &'static str {
    ACTS[a].0
}

/// The search's settings (DUEL_AI_ONE §3). ponytail: constants while it is a prototype; tuning.json keys once they are chosen.
#[derive(Clone, Copy, Debug)]
pub struct Cfg {
    /// Rollouts a question, by difficulty, spread over his reaction time.
    pub rolls: [i64; 3],
    /// The chance he thinks at all at a question, by difficulty: a lapse is the CPU's own play until the next one.
    pub focus: [f32; 3],
    /// Steps a rollout plays past the press.
    pub horizon: i64,
    /// UCB's reach, in health units (`health`).
    pub ucb: f32,
    /// What an override must gain over the CPU's own play.
    pub margin: f32,
    /// A full flash-step gauge and a full awakening gauge, in health units.
    pub w_fs: f32,
    pub w_aw: f32,
    /// Steps slower than his difficulty's delay (a test's handicap).
    pub extra: i64,
    /// Steps of the opponent seen before his habits are played in half the rollouts (0: never).
    pub trust: f32,
}
impl Default for Cfg {
    fn default() -> Cfg {
        Cfg { rolls: [28; 3], focus: [0.35, 0.6, 1.0], horizon: 130, ucb: 0.5, margin: 0.05, w_fs: 0.3, w_aw: 0.3, extra: 0, trust: 600.0 }
    }
}

/// One question: the match at its asking, and every answer's rollouts so far.
#[derive(Debug)]
pub struct Job {
    e: Entity,
    dif: Difficulty,
    left: i64,
    snap: Slot,
    rng: u32,
    alive: [bool; N],
    /// Rollouts each answer still alive has or is owed.
    round: u32,
    n: [u32; N],
    sum: [f32; N],
}

/// A side's answer, pressed at his LEFT-th brain step from now (0: none; a hitstop or a slow motion's wait is no brain step, as for
/// `perceive`'s ring). In the `Match`, so a rollout plays it by the same code as the live match.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Plan {
    pub left: i64,
    pub act: usize,
}

/// E's worth: Konpaku, his Reishi bar, and what his gauges will buy.
fn health(m: &Match, c: &Cfg, e: Entity) -> f32 {
    let g = m.gauges.get(e).expect("gauges");
    let r = match g.reishi {
        Num::I(n) => n as f32,
        Num::F(x) => x,
    };
    g.konpaku as f32
        + 1.5 * r / g.reishi_max as f32
        + c.w_fs * g.fs / m.knobs.fs_max
        + if g.awakened { c.w_aw } else { c.w_aw * g.awaken / m.knobs.awaken_max }
}

/// `think`'s first clause: press side SIDE's answer when it is due. T when it pressed.
pub fn apply(m: &mut Match, e: Entity, b: &mut Brain) -> bool {
    let side = fighter(m, e).side as usize;
    let p = &mut m.one_plan[side];
    if p.left == 0 {
        return false;
    }
    p.left -= 1;
    if p.left > 0 {
        return false;
    }
    let p = *p;
    m.one_plan[side] = Plan::default();
    if p.act == 0 {
        return false; // (the CPU's own play)
    }
    let Act(nm, button, frames, modded, act) = ACTS[p.act];
    if nm == "awaken" && !crate::fighter::awaken_ready_p(m, e) {
        return false;
    }
    ai_press(b, Sym(button), frames, modded, Sym(act));
    match nm {
        "step-in" | "walk-in" => (b.dash, b.dash_to) = (1.0, 0.0),
        "run-in" => (b.dash, b.dash_to) = (1.0, 2.0),
        "step-out" | "walk-out" => (b.dash, b.dash_to) = (-1.0, 99.0),
        "step-left" | "ptr-left" => b.strafe = -1.0,
        "step-right" | "ptr-right" => b.strafe = 1.0,
        _ => {}
    }
    true
}

/// What E could try DELAY steps from now. Only what is certain to do nothing is left out: the sim judges the rest.
fn legal(m: &Match, e: Entity) -> [bool; N] {
    let f = fighter(m, e);
    let reel = matches!(f.state, State::Stun | State::Air | State::Down | State::Wakeup);
    std::array::from_fn(|a| match ACTS[a].0 {
        "base" => true,
        "burst" => crate::gauges::burst_ok_p(m, e).is_some(),
        "awaken" => crate::fighter::awaken_ready_p(m, e),
        "j" | "sp" | "wait" => !matches!(f.state, State::Down),
        _ => !reel,
    })
}

/// A step's end (outside every rollout): each side's question gets its rollouts; at its due step the answer goes into the plan and the
/// next question is asked.
pub fn step(m: &mut Match, s: &mut Search, input: &mut dyn PilotInput) {
    if m.in_rollout || m.one == [false; 2] {
        return;
    }
    let dev = &mut InRollout(input);
    for side in 0..2 {
        if !m.one[side] {
            continue;
        }
        let e = if side == 0 { m.p1 } else { m.p2 };
        s.one_habits[side].watch(m, e);
        if !super::mcts::sim_snapshot_ok_p(m) {
            if let Some(j) = s.one_jobs[side].take() {
                s.give_back(Some(j.snap));
            }
            m.one_plan[side] = Plan::default();
            continue;
        }
        if s.one_jobs[side].is_none() {
            if m.one_plan[side].left > 1 {
                continue; // (a lapse goes on)
            }
            let Some(b) = fighter(m, e).brain.as_ref() else { continue };
            let (dif, left) = (b.difficulty, (b.delay + s.one_cfg.extra).max(1));
            m.one_plan[side] = Plan { left, act: 0 };
            let focus = s.one_cfg.focus[dif as usize];
            if focus < 1.0 && m.rng.rnd01() >= focus {
                continue;
            }
            let snap = s.snapshot(m);
            s.one_jobs[side] = Some(Job { e, dif, left, snap, rng: m.rng.state(), alive: legal(m, e), round: 1, n: [0; N], sum: [0.0; N] });
        }
        let mut j = s.one_jobs[side].take().unwrap();
        let want = (s.one_cfg.rolls[j.dif as usize] * (j.left - m.one_plan[side].left + 1) + j.left - 1) / j.left;
        while (j.n.iter().sum::<u32>() as i64) < want {
            let a = j.next(s.one_cfg.rolls[j.dif as usize]);
            let v = roll(s, dev, &j, side, a);
            j.n[a] += 1;
            j.sum[a] += v;
        }
        if m.one_plan[side].left <= 1 {
            let a = j.best(s.one_cfg.margin);
            m.one_plan[side] = Plan { left: 1, act: a };
            s.one_picks[side][a] += 1;
            s.give_back(Some(j.snap));
        } else {
            s.one_jobs[side] = Some(j);
        }
    }
}

impl Job {
    fn mean(&self, a: usize) -> f32 {
        self.sum[a] / self.n[a] as f32
    }
    /// Sequential halving (Karnin 2013), the CPU's own play in every round: each round gives its answers the same count on the same
    /// streams, then keeps the better half, so the last two are compared fairly.
    fn next(&mut self, total: i64) -> usize {
        loop {
            if let Some(a) = (0..N).find(|&a| self.alive[a] && self.n[a] < self.round) {
                return a;
            }
            let live = self.alive.iter().filter(|&&x| x).count();
            let left = total - self.n.iter().sum::<u32>() as i64;
            if live > 2 {
                for _ in 0..(live - 1) / 2 {
                    let a = (1..N).filter(|&a| self.alive[a]).min_by(|&a, &b| self.mean(a).total_cmp(&self.mean(b))).unwrap();
                    self.alive[a] = false;
                }
            }
            let live = self.alive.iter().filter(|&&x| x).count().max(1);
            // (the rolls left, shared over the halvings to come)
            let rounds = (live as u32).ilog2().max(1) as i64;
            self.round += (left / (rounds * live as i64)).max(1) as u32;
        }
    }
    /// The best answer left, when it beats the CPU's own play by MARGIN; else 0.
    fn best(&self, margin: f32) -> usize {
        let a = (0..N).filter(|&a| self.alive[a] && self.n[a] >= self.n[0]).max_by(|&a, &b| self.mean(a).total_cmp(&self.mean(b))).unwrap_or(0);
        if a != 0 && self.n[0] > 0 && self.mean(a) > self.mean(0) + margin { a } else { 0 }
    }
}

/// One rollout of answer A: J's match, a stand-in for the opponent, the answer pressed when due, HORIZON steps on. E's gain on him.
fn roll(s: &mut Search, dev: &mut InRollout, j: &Job, side: usize, a: usize) -> f32 {
    // (the N-th rollout of every answer from the same stream: common random numbers)
    let (mut sc, o) = super::mcts::rollout_start(s, &j.snap.0, j.rng.wrapping_add(7919 * j.n[a]), j.e, j.dif);
    let c = s.one_cfg;
    let r = &mut *sc.0;
    super::mcts::with_rollout(r, true);
    r.one = [side == 0, side == 1];
    (r.one_plan, r.mc_plan) = ([Plan::default(); 2], [0; 10]);
    r.one_plan[side] = Plan { left: j.left, act: a };
    let mut after = 0;
    let delay = r.knobs.ai_delay.get(j.dif.name(), 14);
    let b = r.fighter.get_mut(o).unwrap().brain.as_mut().expect("a stand-in");
    b.reset(j.dif, delay);
    // (the first rollouts of every answer by the same split: common random numbers)
    b.ghost = c.trust > 0.0 && {
        let w = s.one_habits[side].seen / (s.one_habits[side].seen + c.trust);
        crate::rng::crn_seed(j.rng ^ (977 * j.n[a] + 5)) as f32 / u32::MAX as f32 <= w
    };
    while after < c.horizon && r.flow == Flow::Battle && r.cine.is_none() && r.fatal.is_none() {
        crate::flow::sim_step_lean(r, s, dev);
        after += (r.one_plan[side].left == 0) as i64;
    }
    // ponytail: a rollout's Lisp error ends that rollout only (the live match never sees it)
    r.fatal = None;
    let v = health(r, &c, j.e) - health(r, &c, o);
    s.scratch = Some(sc);
    v
}

// ---------------------------------------------------------------- the opponent's habits

/// What he can be seen to start: J (an NA or an SA), SP (an NS or an AS), a step, a Hoho.
const KINDS: usize = 4;
/// His situations: the distance (4 bands) x what he sees of me (free, a live attack, recovering, reeling), while he
/// is free: his own moves' follow-ups are the generic CPU's (a ghost that dropped his combos made being hit look cheap).
const SITS: usize = 4 * 4;

/// How the opponent plays, counted from what this side's brain has seen (its delayed SNAPs, never his pad): in each situation the steps
/// spent, what he started, and which way he walked.
#[derive(Clone, Debug)]
pub struct Habits {
    pub seen: f32,
    steps: [f32; SITS],
    starts: [[f32; KINDS]; SITS],
    /// While free: how much of the time he walked in (+) or out (-), and sideways.
    toward: [f32; SITS],
    side: [f32; SITS],
    last: Option<Snap>,
}
impl Default for Habits {
    fn default() -> Habits {
        Habits { seen: 0.0, steps: [0.0; SITS], starts: [[0.0; KINDS]; SITS], toward: [0.0; SITS], side: [0.0; SITS], last: None }
    }
}

fn band(d: f32) -> usize {
    if d < 2.0 { 0 } else if d < 3.5 { 1 } else if d < 6.0 { 2 } else { 3 }
}
/// The situation of a fighter at distance D from a fighter in (ST, SF, ACTIVE-END).
fn sit(d: f32, st: State, sf: i64, active_end: i64) -> usize {
    let me = match st {
        State::Move if sf < active_end => 1,
        State::Move => 2,
        State::Stun | State::Air | State::Down | State::Wakeup | State::GuardHit => 3,
        _ => 0,
    };
    4 * band(d) + me
}
fn can_act(st: State) -> bool {
    matches!(st, State::Idle | State::Run)
}

impl Habits {
    /// One step seen by E's brain: his SNAP of a reaction time ago against E as E was then (E's own last DELAY steps are his to know;
    /// ponytail: E's state now stands for it, a reaction time off).
    fn watch(&mut self, m: &Match, e: Entity) {
        let f = fighter(m, e);
        let Some(b) = f.brain.as_ref() else { return };
        let Some(s) = super::perceive::brain_snap_ago(b, b.delay) else { return };
        let was = self.last.replace(s);
        let Some(w) = was.filter(|w| *w != s && can_act(w.state)) else { return };
        let (ae, p) = (f.mv.filter(|_| f.state == State::Move).map_or(0, |id| { let x = crate::fighter::mv(m, id); (x.s + x.a) as i64 }), crate::fighter::pos_of(m, e));
        let d = super::perceive::snap_dist(m, &w, e);
        let i = sit(d, f.state, f.sf, ae);
        self.seen += 1.0;
        self.steps[i] += 1.0;
        let kind = if s.start == w.start {
            None
        } else {
            match s.state {
                State::Move => super::core_ai::cai_class_of(m, f.opp, &s).map(|c| if matches!(c, MoveClass::Na | MoveClass::Sa) { 0 } else { 1 }),
                State::Step => Some(2),
                State::Hoho => Some(3),
                _ => None,
            }
        };
        if let Some(k) = kind {
            self.starts[i][k] += 1.0;
        } else if d > 0.01 {
            // (his step along and across the line between them, against a walk's 5 cm)
            let (ux, uz) = ((p[0] - w.x) / d, (p[2] - w.z) / d);
            let (dx, dz) = (s.x - w.x, s.z - w.z);
            self.toward[i] += ((dx * ux + dz * uz) / 0.05).clamp(-1.0, 1.0);
            self.side[i] += ((dx * uz - dz * ux) / 0.05).clamp(-1.0, 1.0).abs();
        }
    }
}

/// The stand-in E playing the habits H (`core_ai::core_brain_step` routes a ghost brain here): in each step he starts what he is seen to
/// start as often as he does in this situation, else walks as he does.
pub fn ghost_step(m: &mut Match, h: &Habits, input: &mut dyn PilotInput, e: Entity) {
    let f = fighter(m, e);
    let (side, o, state, lock) = (f.side as usize, f.opp, f.state, f.lock);
    m.pilot.get_mut(e).expect("a pilot").vpad.begin_step();
    input.read(m, side);
    let g = fighter(m, o);
    let ae = g.mv.filter(|_| g.state == State::Move).map_or(0, |id| { let x = crate::fighter::mv(m, id); (x.s + x.a) as i64 });
    let (p, q) = (crate::fighter::pos_of(m, e), crate::fighter::pos_of(m, o));
    let i = sit(crate::math::hypot(p[0] - q[0], p[2] - q[2]), g.state, g.sf, ae);
    let mut b = m.fighter.get_mut(e).and_then(|f| f.brain.take()).expect("a brain");
    let (mut sx, mut sy) = (0.0, 0.0);
    if b.press_left > 0 {
        b.press_left -= 1;
    }
    if can_act(state) && lock <= 0 && b.press_left == 0 {
        let n = h.steps[i] + 30.0; // (a situation hardly seen: he does little)
        let mut r = n * m.rng.rnd01();
        let kind = (0..KINDS).find(|&k| {
            r -= h.starts[i][k];
            r < 0.0
        });
        match kind {
            Some(0) => ai_press(&mut b, Sym(":QUICK"), 1, false, Sym(":QUICK")),
            Some(1) => ai_press(&mut b, Sym(":QUICK"), 1, true, Sym(":QUICK")),
            Some(2) => ai_press(&mut b, Sym(":STEP"), 1, false, Sym(":STEP")),
            Some(_) => ai_press(&mut b, Sym(":STEP"), 1, true, Sym(":HOHO")),
            None => {}
        }
        (sx, sy) = (b.strafe * h.side[i] / n, h.toward[i] / n);
    }
    let vp = &mut m.pilot.get_mut(e).unwrap().vpad;
    super::perceive::ai_press_write(&b, vp);
    vp.stick(sx, sy);
    m.fighter.get_mut(e).unwrap().brain = Some(b);
}
