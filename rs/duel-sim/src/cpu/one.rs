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
use crate::components::{Contact, Difficulty, Flow, State, Sym};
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
    /// Which habits play: 1 what he starts, 2 what he answers, 4 what he goes on to.
    pub parts: i64,
}
impl Default for Cfg {
    fn default() -> Cfg {
        Cfg { rolls: [28; 3], focus: [0.35, 0.6, 1.0], horizon: 130, ucb: 0.5, margin: 0.0, w_fs: 0.3, w_aw: 0.3, extra: 0, trust: 300.0, parts: 7 }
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
/// Which way he goes meanwhile: in, out, across, not at all.
const WAYS: usize = 4;
/// His situations while he is free: the distance (3 bands) x what I am doing (free, a live attack, recovering, reeling) x how long he has
/// been free (just now, a while). His own moves' follow-ups are the generic CPU's: a ghost that dropped his combos made being hit look
/// cheap.
const SITS: usize = 3 * 4 * 2;
/// Just free: this many steps. Beyond FAR metres the generic CPU's approach stands for his.
const FRESH: i64 = 10;
const FAR: f32 = 6.0;

/// How the opponent plays, counted from what this side's brain has seen (its delayed SNAPs, never his pad): in each situation the steps
/// spent, what he started, and which way he went.
#[derive(Clone, Debug)]
pub struct Habits {
    pub seen: f32,
    steps: [f32; SITS],
    starts: [[f32; KINDS]; SITS],
    ways: [[f32; WAYS]; SITS],
    last: Option<Snap>,
    /// What followed each of his own moves, by its class (NA NS AS SA) x what it touched (nothing, a cancel, a hit): a start of his
    /// (KINDS) or, last, nothing.
    after: [[f32; KINDS + 1]; 4 * 3],
    /// What he answered to an attack of mine begun while he was free, by its class x the distance (3 bands): as `after`; and how long
    /// after it began his answers did, summed (his own steps).
    reply: [[f32; KINDS + 1]; 4 * 3],
    late: [f32; 4 * 3],
    /// The attack of mine he has yet to answer: its cell and how many steps he has seen of it.
    ask: Option<(usize, i64)>,
    asked: i64,
    /// How long he has been free, as seen.
    free: i64,
    /// What I was doing in my last 32 brain steps (`doing`, my attack's start and class), newest at HEAD - 1: his SNAP is as old as my
    /// delay.
    mine: [(u8, i64, usize); 32],
    head: usize,
}
impl Default for Habits {
    fn default() -> Habits {
        Habits { seen: 0.0, steps: [0.0; SITS], starts: [[0.0; KINDS]; SITS], ways: [[0.0; WAYS]; SITS], after: [[0.0; KINDS + 1]; 12], reply: [[0.0; KINDS + 1]; 12], late: [0.0; 12], ask: None, asked: -1, last: None, free: 0, mine: [(0, -1, 0); 32], head: 0 }
    }
}

/// What fighter E is doing, as another sees it: 0 free, 1 an attack still to hit, 2 recovering from it, 3 reeling.
fn doing(m: &Match, e: Entity) -> u8 {
    let f = fighter(m, e);
    match (f.state, f.mv) {
        (State::Move, Some(id)) => {
            let x = crate::fighter::mv(m, id);
            if f.sf < (x.s + x.a) as i64 { 1 } else { 2 }
        }
        (State::Stun | State::Air | State::Down | State::Wakeup | State::GuardHit, _) => 3,
        _ => 0,
    }
}
fn band(d: f32) -> usize {
    if d < 2.0 { 0 } else if d < 3.5 { 1 } else { 2 }
}
fn sit(d: f32, me: u8, free: i64) -> usize {
    8 * band(d) + 2 * me as usize + (free > FRESH) as usize
}

/// A class's row (NA NS AS SA), if the move has one.
fn cls_ix(c: Option<MoveClass>) -> Option<usize> {
    c.map(|c| match c {
        MoveClass::Na => 0,
        MoveClass::Ns => 1,
        MoveClass::As => 2,
        MoveClass::Sa => 3,
    })
}
/// `after`'s column: nothing touched, a cancel, a hit.
fn touch_ix(f: Option<Contact>) -> usize {
    match f {
        None => 0,
        Some(Contact::Hit) => 2,
        Some(_) => 1,
    }
}
/// Fighter E's attack now: its start and class, or (-1, 0).
fn attack(m: &Match, e: Entity) -> (i64, usize) {
    let f = fighter(m, e);
    match cls_ix(f.cls.map(MoveClass::from)).filter(|_| f.state == State::Move) {
        Some(c) => (crate::fighter::act_start(f), c),
        None => (-1, 0),
    }
}
/// The rolls of a table's row, when it has been seen often enough to go by: K of KINDS, or KINDS for nothing.
fn row(ws: &[f32; KINDS + 1], u: f32) -> Option<usize> {
    let n = ws.iter().sum::<f32>();
    (n >= 4.0).then(|| pick(ws, n, u).unwrap_or(KINDS))
}

impl Habits {
    /// What S starts that W had not (KINDS), if anything.
    fn started(m: &Match, o: Entity, w: &Snap, s: &Snap) -> Option<usize> {
        match s.state {
            State::Step => (w.state != State::Step).then_some(2), // (a step has no start of its own: ACT-START)
            _ if s.start == w.start => None,
            State::Move => super::core_ai::cai_class_of(m, o, s).map(|c| if matches!(c, MoveClass::Na | MoveClass::Sa) { 0 } else { 1 }),
            State::Hoho => Some(3),
            _ => None,
        }
    }
    /// One step seen by E's brain (a step his ring moved on): his SNAP of a reaction time ago against E as E was then.
    fn watch(&mut self, m: &Match, e: Entity) {
        let f = fighter(m, e);
        let Some(b) = f.brain.as_ref() else { return };
        let Some(s) = super::perceive::brain_snap_ago(b, b.delay) else { return };
        if self.last == Some(s) && b.head as usize == self.head {
            return; // (a hitstop, a slow motion: nobody moved)
        }
        let (st, c) = attack(m, e);
        self.mine[self.head % 32] = (doing(m, e), st, c);
        self.head = b.head as usize;
        let (me, my_start, my_cls) = self.mine[(self.head + 64 - 1 - b.delay as usize) % 32];
        let Some(w) = self.last.replace(s) else { return };
        let kind = Habits::started(m, f.opp, &w, &s);
        let (p, d) = (crate::fighter::pos_of(m, e), super::perceive::snap_dist(m, &w, e));
        if w.state == State::Move {
            // (his move just ended, into another or not)
            if (s.start != w.start || s.state != State::Move)
                && let Some(c) = cls_ix(super::core_ai::cai_class_of(m, f.opp, &w))
            {
                self.after[3 * c + touch_ix(w.contact)][kind.unwrap_or(KINDS)] += 1.0;
            }
        }
        let free = matches!(w.state, State::Idle | State::Run);
        if my_start >= 0 && my_start != self.asked {
            self.asked = my_start;
            self.ask = (free && d < FAR).then_some((3 * my_cls + band(d), 0));
        }
        if let Some((i, n)) = self.ask {
            let over = n >= 25 || !free;
            if let Some(k) = kind.filter(|_| free) {
                self.reply[i][k] += 1.0;
                self.late[i] += n as f32;
            } else if over {
                self.reply[i][KINDS] += 1.0;
            }
            self.ask = (kind.is_none() && !over).then_some((i, n + 1));
        }
        if !free {
            self.free = 0;
            return;
        }
        self.free += 1;
        if !(0.01..FAR).contains(&d) {
            return;
        }
        let i = sit(d, me, self.free);
        self.seen += 1.0;
        self.steps[i] += 1.0;
        if let Some(k) = kind {
            self.starts[i][k] += 1.0;
        }
        // (his step along and across the line between them; a walk is about 5 cm)
        let (ux, uz) = ((p[0] - w.x) / d, (p[2] - w.z) / d);
        let (dx, dz) = (s.x - w.x, s.z - w.z);
        let (along, across) = (dx * ux + dz * uz, dx * uz - dz * ux);
        let way = if along > 0.015 { 0 } else if along < -0.015 { 1 } else if across.abs() > 0.015 { 2 } else { 3 };
        self.ways[i][way] += 1.0;
    }
}

/// The index of the row U (0-1) falls in, by the weights WS out of N.
fn pick(ws: &[f32], n: f32, u: f32) -> Option<usize> {
    let mut r = n * u;
    ws.iter().position(|w| {
        r -= w;
        r < 0.0
    })
}

/// Press what a habit says he starts (KINDS: nothing).
fn press_kind(m: &mut Match, e: Entity, b: &mut Brain, k: usize) {
    match k {
        0 => ai_press(b, Sym(":QUICK"), 1, false, Sym(":QUICK")),
        1 => {
            b.r_kikon = m.rng.rnd01();
            super::core_ai::cai_sp(m, e, b, 1, false); // (held into a Kikon as the generic CPU would)
        }
        2 => ai_press(b, Sym(":STEP"), 1, false, Sym(":STEP")),
        3 => ai_press(b, Sym(":STEP"), 1, true, Sym(":HOHO")),
        _ => {}
    }
}

/// The ghost's steps (`core_ai::core_brain_step`, before the generic CPU's think; B out of its fighter): T when his habits decide this
/// step. In his own move: once, when it has touched or its active frames are over, what he does after such a move. An attack of mine
/// begun while he is free: once, what he answers, as late as he is seen to. Else free and near: what he starts, step by step, and the way
/// he goes. A row hardly seen leaves it to the generic CPU.
pub fn ghost_think(m: &mut Match, h: &Habits, parts: i64, e: Entity, b: &mut Brain) -> bool {
    let f = fighter(m, e);
    let (o, sf, state) = (f.opp, f.sf, f.state);
    if b.press_left > 0 {
        return false; // (a press goes on: the generic CPU's step holds it)
    }
    if state == State::Move {
        if parts & 4 == 0 {
            return false;
        }
        let (Some(c), Some(id)) = (cls_ix(f.cls.map(MoveClass::from)), f.mv) else { return false };
        let (key, touched, x) = (f.cls_t, f.contact, crate::fighter::mv(m, id));
        if b.g_key == key {
            return true; // (decided: nothing more in this move)
        }
        if touched.is_none() && sf < (x.s + x.a) as i64 {
            return false;
        }
        let Some(k) = row(&h.after[3 * c + touch_ix(touched)], m.rng.rnd01()) else { return false };
        b.g_key = key;
        press_kind(m, e, b, k);
        return true;
    }
    if !matches!(state, State::Idle | State::Run) || f.lock > 0 || f.dist >= FAR {
        return false;
    }
    let d = f.dist;
    let (st, c) = attack(m, o);
    let me = doing(m, o);
    if st >= 0 && me == 1 {
        if parts & 2 == 0 {
            return false;
        }
        if b.g_ask != st {
            // (his answer to this attack, rolled as it begins)
            b.g_ask = st;
            let i = 3 * c + band(d);
            b.g_reply = row(&h.reply[i], m.rng.rnd01()).map(|k| {
                let n = h.reply[i][..KINDS].iter().sum::<f32>();
                (k, if n > 0.0 { (h.late[i] / n) as i64 } else { 0 })
            });
        }
        let Some((k, wait)) = b.g_reply else { return false };
        if wait <= 0 {
            b.g_reply = Some((KINDS, i64::MAX));
            press_kind(m, e, b, k);
        } else {
            b.g_reply = Some((k, wait - 1));
        }
    } else if parts & 1 == 0 {
        return false;
    } else {
        let i = sit(d, me, sf);
        // (a situation hardly seen: the rest of its 20 steps he does nothing of his own)
        let n = h.steps[i] + 20.0;
        let u = m.rng.rnd01();
        if let Some(k) = pick(&h.starts[i], n, u) {
            press_kind(m, e, b, k);
        }
        b.decide_t -= 1;
        if b.decide_t <= 0 {
            b.decide_t = 12;
            (b.strafe, b.dash) = match pick(&h.ways[i], n, m.rng.rnd01()) {
                Some(0) => (0.0, 1.0),
                Some(1) => (0.0, -1.0),
                Some(2) => (if u < 0.5 { 1.0 } else { -1.0 }, 0.0),
                _ => (0.0, 0.0),
            };
        }
    }
    m.pilot.get_mut(e).unwrap().vpad.stick(b.strafe, b.dash);
    true
}
