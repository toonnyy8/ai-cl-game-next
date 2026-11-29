//! port: duel/lisp/cpu-hisagi-range.lisp — Hisagi's distance control in the Bankai's ranged mode (HISAGI-RANGE-STYLE, a strategy's
//! :FN), the merged style (HISAGI-MERGED-STYLE: the range style in the ranged mode, KEN-KI-STYLE elsewhere, each on its own state in
//! an HMS) and the check scenes (debug 83800-83810, HISAGI-RANGE-SCENE). A style runs on every step its CPU is free to press and says
//! whether it decided; every chance is rolled once per event from the sim stream in the Lisp's order. ponytail: *hr-counts* (a tool's
//! counters, strat-run.lisp STRAT_HRANGE, never read in play) are not kept.
use super::core_ai::{cai_dswitch, cai_next_ok_p, cai_press, cai_sp, cai_switch_press, chance_roll, mc_plan_drop, mc_press};
use super::glue::{strat_out, style_knob};
use super::perceive::Snap;
use super::style::{take_style, StyleState};
use super::{Brain, Search};
use crate::cl::{expt2, fmt_fixed_f32, max_f32, Num};
use crate::components::{Cls, Contact, Form, State, Sym};
use crate::ecs::Entity;
use crate::fighter::{fighter, kit_of, mv, opp_of, pos_of, side_name};
use crate::hashline::Enc;
use crate::kit::{kit_core_move, kit_sp_start_p, Role};
use crate::state::Match;
use duel_data::{Data, Kit};

const QUICK: Sym = Sym(":QUICK");

/// port: (DEFSTRUCT HRS) — HISAGI-RANGE-STYLE's state.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Hrs {
    pub on: bool,
    pub go: bool,
    pub taba: bool,
    pub seg: i64,
    pub hk: i64,
    pub pd: f32,
    pub tb: bool,
    pub tick: i64,
}

impl Hrs {
    /// port: (MAKE-HRS).
    pub fn new() -> Hrs {
        Hrs { on: false, go: false, taba: false, seg: -1, hk: -1, pd: 99.0, tb: false, tick: 0 }
    }
}

impl Default for Hrs {
    fn default() -> Self {
        Hrs::new()
    }
}

/// The slots, comma separated (TR-B-ENC's `#HRS{…}` without its frame).
impl Enc for Hrs {
    fn enc(&self, d: &Data, s: &mut String) {
        enc_slots(&[&self.on, &self.go, &self.taba, &self.seg, &self.hk, &self.pd, &self.tb, &self.tick], d, s);
    }
}

/// port: (DEFSTRUCT HMS) — HISAGI-MERGED-STYLE's state: the range style's and KEN-KI-STYLE's, each kept while the other plays.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Hms {
    pub range: Option<Hrs>,
    pub ken: Option<super::ken_ki::Kks>,
    pub dseg: i64,
}

impl Hms {
    /// port: (MAKE-HMS).
    pub fn new() -> Hms {
        Hms { range: None, ken: None, dseg: -1 }
    }
}

impl Default for Hms {
    fn default() -> Self {
        Hms::new()
    }
}

impl Enc for Hms {
    fn enc(&self, d: &Data, s: &mut String) {
        enc_nested("HRS", self.range.as_ref(), d, s);
        s.push(',');
        enc_nested("KKS", self.ken.as_ref(), d, s);
        s.push(',');
        self.dseg.enc(d, s);
    }
}

/// SLOTS comma separated.
pub(crate) fn enc_slots(slots: &[&dyn Enc], d: &Data, s: &mut String) {
    for (i, x) in slots.iter().enumerate() {
        if i > 0 {
            s.push(',');
        }
        x.enc(d, s);
    }
}

/// A slot holding a struct or NIL: `#TAG{…}` / `NIL`.
pub(crate) fn enc_nested<T: Enc>(tag: &str, x: Option<&T>, d: &Data, s: &mut String) {
    match x {
        None => s.push_str("NIL"),
        Some(x) => {
            s.push('#');
            s.push_str(tag);
            s.push('{');
            x.enc(d, s);
            s.push('}');
        }
    }
}

// ---------------------------------------------------------------- helpers the other Hisagi styles share

/// STYLE-KNOB of a single-float knob: KEY's value, else DEFAULT.
pub(crate) fn sknob(m: &Match, b: &Brain, key: &str, default: f32) -> f32 {
    style_knob(&m.knobs, b, key, Num::F(default)).f()
}

/// STYLE-ROLL of the style knob KEY over its plist (PLIST picks it from the knobs: no copy).
pub(crate) fn sroll(m: &mut Match, b: &Brain, key: &str, plist: fn(&crate::knobs::Knobs) -> &crate::knobs::KwNums) -> bool {
    let p = super::glue::style_dif(&m.knobs, b, key, plist(&m.knobs)).f();
    chance_roll(m, p)
}

/// One roll (CHANCE-ROLL) of PLIST's chance at B's difficulty (BRAIN-ROLL).
pub(crate) fn broll(m: &mut Match, b: &Brain, plist: fn(&crate::knobs::Knobs) -> &crate::knobs::KwNums) -> bool {
    let p = plist(&m.knobs).chance(b.difficulty).f();
    chance_roll(m, p)
}

/// `~,1f` of D.
pub(crate) fn d1(d: f32) -> String {
    fmt_fixed_f32(d, 1)
}

/// A strategy plist's own KEY, `(getf (car (brain-now b)) key)`: true unless absent or NIL.
pub(crate) fn now_flag(b: &Brain, key: &str) -> bool {
    b.now.as_ref().and_then(|n| n.st.get(key)).is_some_and(|v| v.as_bool() != Some(false))
}

/// port: HR-CORNERED-P — would E's back Step run into the wall (within EDGE m of it, the opponent between him and the centre)?
pub(crate) fn hr_cornered_p(m: &Match, e: Entity, edge: f32) -> bool {
    let (p, q) = (pos_of(m, e), pos_of(m, opp_of(m, e)));
    let (x, z) = (p[0], p[2]);
    x * x + z * z > expt2(m.knobs.arena_radius - edge) && 0.0 < x * (x - q[0]) + z * (z - q[2])
}

/// port: HR-TAKEN — he pressed: the MCTS plan made a reaction time ago is dropped, the event is over.
pub(crate) fn hr_taken(m: &mut Match, e: Entity, b: &mut Brain) {
    mc_plan_drop(m, fighter(m, e).side);
    b.decide_t = b.decide_t.max(2);
}

/// port: HR-SP — start his pointer's NS (a tap: no Kikon hold), as the generic neutral does.
pub(crate) fn hr_sp(m: &Match, e: Entity, b: &mut Brain) {
    (b.own_key, b.r_kikon) = (-1, 1.0);
    cai_sp(m, e, b, 1, false);
}

// ---------------------------------------------------------------- the range style's rules

/// port: HR-CLOSE — free in the ranged mode: the close rule. T when it pressed.
fn hr_close(m: &mut Match, e: Entity, b: &mut Brain, s: &Snap, d: f32, st: &mut Hrs) -> bool {
    let v = if st.pd > 50.0 { 0.0 } else { max_f32(0.0, st.pd - d) }; // (his perceived closing speed, m a step)
    let closing = v > 0.004;
    let (hc, hn) = (sknob(m, b, "hr-close", m.knobs.hr_close), sknob(m, b, "hr-near", m.knobs.hr_near));
    let near = d >= hc && closing && d < hn; // ((not (< d hc)): d is never NaN)
    let cine = matches!(s.state, State::Cine | State::Intro);
    let close = near || d < hc;
    st.pd = d;
    if cine || d >= hn {
        st.on = false;
        return false;
    }
    if !(close || st.on) {
        return false;
    }
    if !st.on {
        st.on = true;
        st.go = sroll(m, b, "hr-p", |k| &k.hr_p);
        st.taba = sroll(m, b, "hr-taba-p", |k| &k.hr_taba_p);
    }
    if !(st.go && close) {
        return false;
    }
    let reel = matches!(s.state, State::Stun | State::Air | State::Down | State::Wakeup);
    let attack = s.state == State::Move && s.mv.is_some() && s.sf < s.s + 2 && d < s.reach + 0.5;
    let corner = hr_cornered_p(m, e, sknob(m, b, "hr-edge", m.knobs.hr_edge));
    let ptr = fighter(m, e).ptr;
    let name = side_name(m, e);
    if attack && !corner {
        crate::clog!(m, "{name} hr back-step (his attack) at {}", d1(d));
        mc_press(b, "step-out");
    } else if ptr == 1 && !reel && (!near || d - v * (b.delay + 14) as f32 <= sknob(m, b, "hr-wa-pred", m.knobs.hr_wa_pred)) {
        crate::clog!(m, "{name} hr WA at {}", d1(d)); // (WA S 14: where he will be)
        hr_sp(m, e, b);
    } else if ptr == 2 && !reel && !near && st.taba && {
        let (lo, hi) = (sknob(m, b, "hr-taba-lo", m.knobs.hr_taba_band.0), sknob(m, b, "hr-taba-hi", m.knobs.hr_taba_band.1));
        lo <= d && d <= hi
    } {
        crate::clog!(m, "{name} hr TABA at {}", d1(d));
        hr_sp(m, e, b);
    } else if !corner {
        crate::clog!(m, "{name} hr back-step at {}", d1(d));
        mc_press(b, "step-out");
    } else {
        crate::clog!(m, "{name} hr side-step at {}", d1(d));
        mc_press(b, "step-side");
    }
    hr_taken(m, e, b);
    true
}

/// port: HR-TABA-N — free at pointer 2 with him free in TABA's tip band: NS2a TABA from neutral, one roll of the arm's :HR-TABA-N per
/// stay in the band. No :HR-TABA-N: NIL, nothing drawn. T when it pressed.
fn hr_taba_n(m: &mut Match, e: Entity, b: &mut Brain, kit: &Kit, s: &Snap, d: f32, st: &mut Hrs) -> bool {
    let Some(p) = strat_out(&m.knobs, b, "hr-taba-n") else { return false };
    let mvd = kit_core_move(m.data, kit, Role::Ns, 2);
    let (lo, hi) = (sknob(m, b, "hr-taba-lo", m.knobs.hr_taba_band.0), sknob(m, b, "hr-taba-hi", m.knobs.hr_taba_band.1));
    if !(mvd.is_some() && fighter(m, e).ptr == 2 && !matches!(s.state, State::Move | State::Cine | State::Intro) && lo <= d && d <= hi) {
        st.tb = false;
        return false;
    }
    if st.tb {
        return false;
    }
    st.tb = true;
    let g = m.gauges.get(e).expect("gauges");
    let (fs, burst) = (g.fs, g.burst.is_some());
    if chance_roll(m, p.f()) && kit_sp_start_p(kit, mvd.unwrap(), fs, burst) {
        crate::clog!(m, "{} hr TABA (neutral) at {}", side_name(m, e), d1(d));
        hr_sp(m, e, b);
        hr_taken(m, e, b);
        return true;
    }
    false
}

/// port: HR-GAP — in his own WA (NS1a) / TABA (NS2a) segment: wait for its active frames, then the route. T while it owns the
/// segment's decision (BRAIN-DECIDED keeps the generic CPU off it), NIL for any other move.
fn hr_gap(m: &mut Match, e: Entity, b: &mut Brain, kit: &Kit, st: &mut Hrs) -> bool {
    let f = fighter(m, e);
    let Some(mvd) = f.mv.map(|id| mv(m, id)) else { return false };
    let (sf, cls_t) = (f.sf, f.cls_t);
    let n1a = mvd.name == "hs-r-n1a";
    if !((n1a || mvd.name == "hs-r-n2a") && f.cls == Some(Cls::Ns) && sf >= mvd.s as i64 && st.seg != cls_t) {
        return false;
    }
    b.decided = cls_t; // (the generic CPU keeps off this segment)
    if sf >= (mvd.s + mvd.a) as i64 {
        st.seg = cls_t;
        let (d, hit) = (f.dist, f.contact == Some(Contact::Hit));
        if n1a {
            let p = strat_out(&m.knobs, b, "dswitch");
            if hit
                && p.is_some_and(|p| p.f() > 0.0)
                && crate::core_sim::core_switch_open_p(m, e)
                && kit_core_move(m.data, kit, Role::Ns, 2).is_some()
                && m.rng.rnd01() < p.unwrap().f() * m.knobs.cai_dswitch_dif.chance(b.difficulty)
            {
                cai_switch_press(m, e, b, kit, 2);
            } else if !hit && d < 3.0 {
                crate::clog!(m, "{} hr WA whiffed at {}: stop", side_name(m, e), d1(d));
            } else if {
                let p = m.knobs.cai_cont_p.chance(b.difficulty);
                chance_roll(m, p)
            } && cai_next_ok_p(m, e, kit, mvd)
            {
                cai_press(b, QUICK, 1, true); // (ŌGI: he is at 4.5 m, or he backed off; refused at 0: no press)
            }
        } else if d < sknob(m, b, "hr-close", m.knobs.hr_close) {
            if cai_next_ok_p(m, e, kit, mvd) {
                cai_press(b, QUICK, 1, true); // (TATAKI: the push to 3.5 m)
            }
        } else if m.knobs.hr_sa_band.0 <= d && d <= m.knobs.hr_sa_band.1 {
            cai_press(b, QUICK, 1, false); // (the gathered SA)
        }
    }
    true
}

/// port: HR-HOME — in his ranged J string: J2 landed, the SP (AS1, pointer 1), one roll per string. T when it pressed.
fn hr_home(m: &mut Match, e: Entity, b: &mut Brain, st: &mut Hrs) -> bool {
    let f = fighter(m, e);
    let cls_t = f.cls_t;
    if !(f.cls == Some(Cls::Na) && f.contact == Some(Contact::Hit) && f.presses == 2 && !f.as_done && b.decided != cls_t && st.hk != cls_t) {
        return false;
    }
    st.hk = cls_t;
    if !sroll(m, b, "hr-home-p", |k| &k.hr_home_p) {
        return false;
    }
    b.decided = cls_t; // (the generic CPU's AS / link roll for this link is taken)
    crate::clog!(m, "{} hr home: AS1", side_name(m, e));
    cai_sp(m, e, b, 1, false);
    true
}

/// port: HISAGI-RANGE-STYLE's body over its state slot SLOT (NIL or a later match's: a fresh HRS). T when it decided.
pub(crate) fn range_on(m: &mut Match, e: Entity, b: &mut Brain, s: &Snap, d: f32, slot: &mut Option<Hrs>) -> bool {
    let tick = m.match_tick;
    let st = match slot {
        Some(st) if tick >= st.tick => st,
        _ => slot.insert(Hrs::new()),
    };
    st.tick = tick;
    let f = fighter(m, e);
    if f.form != Form::Bankai {
        st.on = false;
        return false;
    }
    let kit = kit_of(m, e);
    match f.state {
        State::Idle | State::Run => hr_close(m, e, b, s, d, st) || hr_taba_n(m, e, b, kit, s, d, st),
        State::Move => {
            (st.on, st.pd) = (false, 99.0);
            hr_home(m, e, b, st) || hr_gap(m, e, b, kit, st)
        }
        _ => {
            (st.on, st.pd) = (false, 99.0);
            false
        }
    }
}

/// port: HISAGI-RANGE-STYLE — Hisagi's distance control in the ranged mode: T when it decided this step, NIL for the MCTS / generic CPU.
pub fn hisagi_range_style(m: &mut Match, _: &mut Search, e: Entity, b: &mut Brain, s: Snap, d: f32) -> bool {
    let tick = m.match_tick;
    let st = take_style(b, |x| matches!(x, StyleState::Hrs(h) if tick >= h.tick), || StyleState::Hrs(Hrs::new()));
    let StyleState::Hrs(h) = st else { unreachable!() };
    let mut slot = Some(h);
    let r = range_on(m, e, b, &s, d, &mut slot);
    b.style = slot.map(StyleState::Hrs);
    r
}

// ---------------------------------------------------------------- the merged style (DUEL_AI_STRATEGY §8.17)

/// port: HMS-SHIKAI-SWITCH — in his own NS segment's gap, once per segment: the strategy's DRIVE switch (CAI-DSWITCH). T when it
/// pressed.
fn hms_shikai_switch(m: &mut Match, e: Entity, b: &mut Brain, kit: &Kit, st: &mut Hms) -> bool {
    let f = fighter(m, e);
    let Some(mvd) = f.mv.map(|id| mv(m, id)) else { return false };
    let cls_t = f.cls_t;
    if !(f.state == State::Move && f.cls == Some(Cls::Ns) && f.sf >= mvd.s as i64 && st.dseg != cls_t) {
        return false;
    }
    st.dseg = cls_t;
    if cai_dswitch(m, e, b, kit) {
        b.decided = cls_t;
        return true;
    }
    false
}

/// port: HISAGI-MERGED-STYLE's body over an HMS (its own, or the one an HKS / HBS includes). T when it decided.
pub(crate) fn merged_on(m: &mut Match, e: Entity, b: &mut Brain, s: Snap, d: f32, st: &mut Hms) -> bool {
    let ranged = fighter(m, e).form == Form::Bankai;
    let mut r = false;
    if ranged {
        r = range_on(m, e, b, &s, d, &mut st.range);
    }
    if !r && !ranged && now_flag(b, "shikai-dswitch") {
        let kit = kit_of(m, e); // (the Shikai's DRIVE switch, off without the key)
        r = hms_shikai_switch(m, e, b, kit, st);
    }
    if !r && (!ranged || now_flag(b, "ken-ranged")) {
        r = super::ken_ki::ken_ki_on(m, e, b, &mut st.ken, s, d);
    }
    r
}

/// port: HISAGI-MERGED-STYLE — the range style in the ranged mode (:bankai), KEN-KI-STYLE elsewhere. T when it decided.
pub fn hisagi_merged_style(m: &mut Match, _: &mut Search, e: Entity, b: &mut Brain, s: Snap, d: f32) -> bool {
    let mut st = take_style(b, |x| x.hms().is_some(), || StyleState::Hms(Hms::new()));
    let r = merged_on(m, e, b, s, d, st.hms_mut().expect("an HMS"));
    b.style = Some(st);
    r
}

// ---------------------------------------------------------------- the check scenes (debug 83800-83810)

/// port: HS-AWAKEN-NOW! — a scene's awakening (no cinematic, no heal): E in the Bankai's ranged mode, the gauge spent. ponytail: Task 4
/// ports the same helper for its scenes; the merge keeps one.
fn awaken_now(m: &mut Match, e: Entity) {
    let g = m.gauges.get_mut(e).expect("gauges");
    (g.awakened, g.awaken, g.evolution) = (true, 0.0, false);
    crate::gauges::set_form(m, e, Form::Bankai);
    crate::fighter::to_idle(m, e, 0.0);
}

/// port: HISAGI-RANGE-SCENE — 83800+K: P1 a HARD CPU Hisagi in the ranged mode playing the library's :h1-range (4: none; 5: without
/// :DSWITCH; 9 / 10: the merged style with / without :SHIKAI-DSWITCH), P2 a HARD CPU Kenpachi (see the Lisp docstring for each K).
pub fn range_scene(m: &mut Match, s: &mut Search, k: i64) {
    use crate::components::{Character, Difficulty};
    use super::strategy::{strat_by_id, Strat};
    use duel_data::tuning::Value;
    let lib = strat_by_id(m.data, "h1-range");
    let leak = |v: Value| Strat(Box::leak(Box::new(v))); // ponytail: a scene's literal strategy, leaked (debug only)
    let parse = |t: &str| t.parse::<Value>().expect("a scene's strategy");
    let strat = match k {
        4 => None,
        5 => lib.map(|l| {
            // ((list* :base (list :dswitch 0.0) lib): its own :BASE first, GETF's match)
            let Value::Object(mut o) = parse(r#"{"base": {"dswitch": 0.0}}"#) else { unreachable!() };
            if let Value::Object(lo) = l.0 {
                for (key, v) in lo {
                    o.entry(key.clone()).or_insert_with(|| v.clone());
                }
            }
            leak(Value::Object(o))
        }),
        9 => Some(leak(parse(
            r#"{"id": "scene-sdswitch", "fn": "HISAGI-MERGED-STYLE", "ken-ranged": true, "shikai-dswitch": true, "base": {"dswitch": 1.0}, "dswitch-map": [["base", 1, 3]]}"#,
        ))),
        10 => Some(leak(parse(
            r#"{"id": "scene-nosdswitch", "fn": "HISAGI-MERGED-STYLE", "ken-ranged": true, "base": {"dswitch": 1.0}, "dswitch-map": [["base", 1, 3]]}"#,
        ))),
        _ => lib,
    };
    let shikai = matches!(k, 6 | 7 | 9 | 10);
    crate::debug::ensure_battle(m, s, Character::Hisagi, Character::Kenpachi, true);
    crate::debug::place(m, match k {
        3 => 1.8,
        6 | 7 | 9 | 10 => 4.5,
        8 => 5.0,
        _ => 2.0,
    });
    let (p1, p2) = (m.p1, m.p2);
    crate::hisagi::hooks::reset(m, p1);
    crate::debug::full_gauges(m, p1, None);
    crate::debug::full_gauges(m, p2, None);
    let delay = m.knobs.ai_delay.get("hard", 0);
    for e in [p1, p2] {
        let b = m.fighter.get_mut(e).unwrap().brain.as_mut().expect("a CPU");
        (b.difficulty, b.delay, b.off) = (Difficulty::Hard, delay, false);
    }
    if matches!(k, 0 | 1 | 4 | 5 | 6 | 7 | 9 | 10) {
        m.fighter.get_mut(p2).unwrap().brain.as_mut().unwrap().off = true;
    }
    if shikai {
        if fighter(m, p1).form != Form::Base {
            crate::gauges::set_form(m, p1, Form::Base);
            m.gauges.get_mut(p1).unwrap().awakened = false;
        }
        m.gauges.get_mut(p1).unwrap().sub = if k == 7 { 20.0 } else { 60.0 };
    } else {
        awaken_now(m, p1);
        m.gauges.get_mut(p1).unwrap().drive = if k == 1 { 20.0 } else { 60.0 };
    }
    m.fighter.get_mut(p1).unwrap().ptr = if k == 2 { 2 } else { 1 };
    {
        let b = m.fighter.get_mut(p1).unwrap().brain.as_mut().unwrap();
        (b.strat, b.style) = (strat, None);
    }
    m.fighter.get_mut(p2).unwrap().brain.as_mut().unwrap().strat = None;
    match k {
        3 => crate::debug::force_cmd(m, p2, "q"),
        6 | 7 | 9 | 10 => {
            crate::core_sim::core_sp_start(m, p1);
        }
        2 | 8 => {
            // (he walks in: the dash act's stick toward P1, let go at 1.2 m)
            let b2 = m.fighter.get_mut(p2).unwrap().brain.as_mut().unwrap();
            super::perceive::ai_press(b2, Sym(":NONE"), 200, false, Sym(":DASH"));
            (b2.dash, b2.dash_to) = (1.0, 1.2);
        }
        _ => {}
    }
    let (f1, g1) = (fighter(m, p1), m.gauges.get(p1).unwrap());
    let id = strat.and_then(|st| st.get("id")).and_then(|v| v.as_str()).map_or("NIL".to_string(), str::to_uppercase);
    let line = format!("duel hrange scene {k} ptr {} drive {} sub {} strat {id}", f1.ptr, fmt_fixed_f32(g1.drive, 0), fmt_fixed_f32(g1.sub, 0));
    m.log.push(line); // log-msg
}
