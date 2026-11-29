//! port: duel/lisp/cpu-hisagi-own.lisp — Hisagi's own play (HISAGI-OWN-STYLE, a strategy's :FN): S2's J clash (:HB-JCLASH) and S4's
//! bind rules (:HB-BIND) first, then HISAGI-HK-STYLE with S1, the chain's band (:HB-BAND, I1 against Ichigo :HB-ICH), as its OWN
//! rule before Kenpachi's KI code. Each rule under its own arm key (STYLE-ON; no key: off, *HB-OFF*). Its state is an HBS (:include
//! HKS); `HbsOwn` holds the HBS's own slots so HISAGI-HK-STYLE can run on the included HKS beside them.
use super::core_ai::{cai_class_of, cai_margin, cai_press, cai_sp, cls_name, gauges_awakened_ok_p, mc_plan_drop, mc_press, mv_min_reach};
use super::glue::{mc_ptr, style_knob, style_on};
use super::hisagi_hk::{hk_on, hkw_fits_p, Hks};
use super::hisagi_range::{d1, enc_slots, hr_cornered_p, hr_sp, hr_taken, sknob, sroll};
use super::perceive::{ai_dash, ai_press, ai_walk, brain_snap_ago, snap_dist, snap_near_p, snap_recovering_p, Snap};
use super::style::{take_style, StyleState};
use super::xch_ai::clash_window;
use super::{Brain, Search};
use crate::cl::{floor_f32, max_f32, Num};
use crate::components::{Cls, Contact, Form, State, Sym};
use crate::ecs::Entity;
use crate::fighter::{fighter, hoho_ready_p, kit_of, mv, side_name};
use crate::hashline::Enc;
use crate::kit::{kit_core_move, kit_sp_start_p, Role};
use crate::state::Match;
use duel_data::{Data, Kit, Move, MoveClass};

const QUICK: Sym = Sym(":QUICK");

/// The HBS's own slots (after the HKS it includes).
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct HbsOwn {
    pub pd: f32,
    pub ev: bool,
    pub go: bool,
    pub inside: bool,
    pub step: bool,
    pub rkey: i64,
    pub rgo: bool,
    pub oki: i64,
    /// The match's awaken roll: None unmade, :GO, :NO.
    pub aw: Option<Sym>,
    pub ckey: i64,
    pub bkey: i64,
    pub bt: i64,
}

/// port: (DEFSTRUCT (HBS (:INCLUDE HKS))) — HISAGI-OWN-STYLE's state.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Hbs {
    pub k: Hks,
    pub o: HbsOwn,
}

impl Hbs {
    /// port: (MAKE-HBS).
    pub fn new() -> Hbs {
        let o = HbsOwn { pd: 99.0, ev: false, go: false, inside: false, step: false, rkey: -1, rgo: false, oki: -1, aw: None, ckey: -1, bkey: -1, bt: 0 };
        Hbs { k: Hks::new(), o }
    }
}

impl Default for Hbs {
    fn default() -> Self {
        Hbs::new()
    }
}

impl Enc for Hbs {
    fn enc(&self, d: &Data, s: &mut String) {
        self.k.enc(d, s);
        s.push(',');
        let o = &self.o;
        enc_slots(&[&o.pd, &o.ev, &o.go, &o.inside, &o.step, &o.rkey, &o.rgo, &o.oki, &o.aw, &o.ckey, &o.bkey, &o.bt], d, s);
    }
}

/// STYLE-ON of KEY over *HB-OFF* (off at every difficulty without the arm's key).
fn on(m: &Match, b: &Brain, key: &str) -> bool {
    style_on(&m.knobs, b, key, m.knobs.hb_off.chance(b.difficulty))
}

/// port: HB-NS — start MV (his pointer's NS, a tap) when he is out of its dead zone and NSMIN, both now and at its first hit (the
/// perceived D less his closing speed V times the delay, then its startup too), and his gauge pays. T when it pressed.
#[allow(clippy::too_many_arguments)]
fn hb_ns(m: &mut Match, e: Entity, b: &mut Brain, kit: &Kit, d: f32, mvd: Option<&Move>, nsmin: f32, v: f32) -> bool {
    let Some(mvd) = mvd else { return false };
    let lo = max_f32(nsmin, mv_min_reach(m, mvd, Some(e)) + 0.1);
    let g = m.gauges.get(e).expect("gauges");
    if !(d - v * b.delay as f32 >= lo && d - v * (b.delay + mvd.s as i64) as f32 >= lo && kit_sp_start_p(kit, mvd, g.fs, g.burst.is_some())) {
        return false;
    }
    crate::clog!(m, "{} hb {} at {}", side_name(m, e), mvd.name, d1(d));
    hr_sp(m, e, b);
    hr_taken(m, e, b);
    true
}

/// port: HB-REACH-OK-P — does pointer PTR's Shikai NS reach D from the band?
fn hb_reach_ok_p(m: &Match, ptr: i64, d: f32, nmin: f32) -> bool {
    let k = &m.knobs;
    match ptr {
        1 => nmin <= d && d <= k.hb_nagi_max,
        2 => d <= k.hb_ns2_max,
        _ => d <= k.hb_ns3_max,
    }
}

/// port: HB-BEHIND-P — is E behind in Reishi by the arm's :HB-BIND-GAP?
fn hb_behind_p(m: &Match, e: Entity, b: &Brain) -> bool {
    let o = fighter(m, e).opp;
    let diff = m.gauges.get(o).expect("gauges").reishi - m.gauges.get(e).expect("gauges").reishi;
    !diff.lt(style_knob(&m.knobs, b, "hb-bind-gap", Num::I(m.knobs.hb_bind_gap)))
}

/// port: HB-REACT — one roll of *HB-REACT-P* per move of his (SNAP-START): T while this move's roll says yes.
fn hb_react(m: &mut Match, b: &Brain, s: &Snap, st: &mut HbsOwn) -> bool {
    if st.rkey != s.start {
        st.rkey = s.start;
        st.rgo = sroll(m, b, "hb-react-p", |k| &k.hb_react_p);
    }
    st.rgo
}

/// port: HB-ICH — I1 against Ichigo's two long threats. (pressed, no-nagi): NO-NAGI while NAGI must wait (his rush starting, his
/// charge past its first 20 frames).
#[allow(clippy::too_many_arguments)]
fn hb_ich(m: &mut Match, e: Entity, b: &mut Brain, kit: &Kit, s: &Snap, d: f32, st: &mut HbsOwn, nsmin: f32) -> (bool, bool) {
    let name = match s.mv {
        Some(id) if s.state == State::Move => mv(m, id).name.as_str(),
        _ => return (false, false),
    };
    let fr = s.sf + b.delay;
    let ptr = mc_ptr(fighter(m, e).ptr);
    let (charge, wave) = (m.knobs.hb_ich_charge.has(name), m.knobs.hb_ich_wave.has(name));
    if name == "ic-n3a" {
        if fr < s.s && d <= 5.5 && hb_react(m, b, s, st) {
            let ns2 = ptr == 2 && d <= m.knobs.hb_ns2_max && hb_ns(m, e, b, kit, d, kit_core_move(m.data, kit, Role::Ns, 2), nsmin, 0.0);
            if !ns2 {
                crate::clog!(m, "{} hb J1 into his rush at {}", side_name(m, e), d1(d));
                b.own_key = -1;
                cai_press(b, QUICK, 1, false);
                hr_taken(m, e, b);
            }
            return (true, true);
        }
        (false, true)
    } else if charge {
        let age = if matches!(name, "ic-n2a" | "ic-k-n2a") { fr } else { 20 + fr };
        if age <= 20 && ptr == 1 && (4.0..=6.0).contains(&d) && hb_react(m, b, s, st) {
            let nm = max_f32(nsmin, m.knobs.hb_nagi_min);
            return (hb_ns(m, e, b, kit, d, kit_core_move(m.data, kit, Role::Ns, 1), nm, 0.0), true);
        }
        (false, true)
    } else if wave {
        if !Num::I(fr).lt(style_knob(&m.knobs, b, "hb-ich-hoho", Num::I(m.knobs.hb_ich_hoho)))
            && hoho_ready_p(m, e)
            && hb_react(m, b, s, st)
        {
            crate::clog!(m, "{} hb Hoho through the wave at {}", side_name(m, e), d1(d));
            mc_press(b, "hoho");
            hr_taken(m, e, b);
            return (true, true);
        }
        (false, true)
    } else {
        (false, false)
    }
}

/// port: HB-BAND — S1, the Shikai's free step. T: it owns every free Shikai step but his reel (stun), a cinematic or his intro.
fn hb_band(m: &mut Match, e: Entity, b: &mut Brain, s: &Snap, d: f32, st: &mut HbsOwn) -> bool {
    let kit = kit_of(m, e);
    let ss = s.state;
    let fo = fighter(m, fighter(m, e).opp);
    let oalt = fo.form != Form::Base; // (his form: the HUD shows it)
    let (mut lo, mut hi) = (sknob(m, b, "hb-lo", m.knobs.hb_lo), sknob(m, b, "hb-hi", m.knobs.hb_hi));
    if oalt {
        (lo, hi) = (sknob(m, b, "hb-olo", lo), sknob(m, b, "hb-ohi", hi));
    }
    let nsmin = if oalt { sknob(m, b, "hb-ons-min", 0.0) } else { 0.0 };
    let nmin = max_f32(nsmin, sknob(m, b, "hb-nagi-min", m.knobs.hb_nagi_min));
    let v = if st.pd > 50.0 { 0.0 } else { max_f32(0.0, st.pd - d) }; // (his perceived closing speed, m a step)
    let closing = v > 0.004;
    let walk = v > 0.03; // (walking in or faster: 3.8 m/s is 0.063 a step; a strafe's drift is less)
    let ptr = mc_ptr(fighter(m, e).ptr);
    let ns = kit_core_move(m.data, kit, Role::Ns, ptr);
    let down = matches!(ss, State::Air | State::Down | State::Wakeup);
    let dp = d - v * (b.delay + 20) as f32; // (where he will be at NAGI's hit, S 20)
    st.pd = d;
    if matches!(ss, State::Cine | State::Intro | State::Stun) {
        return false; // (his reel: the follow-up is the string code's, HISAGI-MERGED-STYLE)
    }
    let tick = m.match_tick;
    st.oki = if down { if st.oki < 0 { tick } else { st.oki } } else { -1 };
    if !closing {
        st.ev = false;
    }
    if d >= lo {
        st.inside = false;
    }
    if gauges_awakened_ok_p(m, e, Some(&*b)) && st.aw.is_none() {
        // (the awakening: one roll a match)
        st.aw = Some(Sym(if sroll(m, b, "hb-awaken-p", |k| &k.hb_awaken_p) { ":GO" } else { ":NO" }));
    }
    let (ich, hold) = if !down && on(m, b, "hb-ich") { hb_ich(m, e, b, kit, s, d, st, nsmin) } else { (false, false) };
    let pmin = if ptr == 1 { nmin } else { nsmin };
    if ich {
        return true;
    }
    if st.aw == Some(Sym(":GO")) && gauges_awakened_ok_p(m, e, Some(&*b)) {
        crate::clog!(m, "{} hb awaken", side_name(m, e));
        ai_press(b, Sym(":AWAKEN"), 1, true, Sym(":AWAKEN"));
        return true;
    }
    // okizeme: the pointer's NS *HB-OKI-AT* frames after he is free with the opponent down
    if down
        && !Num::I(tick - st.oki).lt(style_knob(&m.knobs, b, "hb-oki-at", Num::I(m.knobs.hb_oki_at)))
        && hb_reach_ok_p(m, ptr, d, nmin)
        && hb_ns(m, e, b, kit, d, ns, pmin, v)
    {
        return true;
    }
    // his whiff: the pointer's NS when it lands before he recovers
    if !down
        && !hold
        && snap_recovering_p(s)
        && s.contact.is_none()
        && hkw_fits_p(m, e, ns, s, b, d)
        && hb_react(m, b, s, st)
        && hb_ns(m, e, b, kit, d, ns, pmin, v)
    {
        return true;
    }
    // his charge (a segment with no hit of its own, no parry): NAGI into it
    if !hold
        && ptr == 1
        && ss == State::Move
        && s.mv.is_some_and(|id| {
            let x = mv(m, id);
            x.hits.is_empty() && !s.has_flag(m.data, "parry") && x.params.hit_at.is_none() && !m.knobs.hb_ich_wave.has(&x.name)
        })
        && nmin <= d
        && d <= m.knobs.hb_nagi_max
        && hb_react(m, b, s, st)
        && hb_ns(m, e, b, kit, d, ns, nmin, v)
    {
        return true;
    }
    // his walk / run-in: NAGI when its hit meets him in the band (one roll per approach)
    if !hold
        && walk
        && ptr == 1
        && ss != State::Move
        && {
            if !st.ev {
                st.ev = true;
                st.go = sroll(m, b, "hb-react-p", |k| &k.hb_react_p);
            }
            st.go
        }
        && nmin <= dp
        && dp <= 6.0
        && d <= m.knobs.hb_nagi_max
        && hb_ns(m, e, b, kit, d, ns, nmin, v)
    {
        st.go = false;
        return true;
    }
    // inside the floor while he closes (or well inside it): the back Step, one roll per stay; cornered: the side Step
    if !hold && d < lo && (closing || d < lo - 0.5) && !down && {
        if !st.inside {
            st.inside = true;
            st.step = sroll(m, b, "hb-step-p", |k| &k.hb_step_p);
        }
        st.step
    } {
        st.step = false;
        if hr_cornered_p(m, e, sknob(m, b, "hr-edge", m.knobs.hr_edge)) {
            crate::clog!(m, "{} hb side-step at {}", side_name(m, e), d1(d));
            mc_press(b, "step-side");
        } else {
            crate::clog!(m, "{} hb back-step at {}", side_name(m, e), d1(d));
            mc_press(b, "step-out");
        }
        hr_taken(m, e, b);
        return true;
    }
    // the think timer: the opener, the run-in from afar
    b.decide_t -= 1;
    if b.decide_t <= 0 {
        b.decide_t = m.knobs.cai_think.get(b.difficulty.name(), 22) + floor_f32(12.0 * m.rng.rnd01());
        if d > 8.0 {
            ai_dash(&m.knobs, b, 1.0, hi);
        } else if !down
            && !hold
            && ss != State::Move
            && lo <= d
            && d <= hi + 0.5
            && hb_reach_ok_p(m, ptr, d, nmin)
            && sroll(m, b, "hb-poke-p", |k| &k.hb_poke_p)
        {
            hb_ns(m, e, b, kit, d, ns, pmin, v);
        }
    }
    if b.press_left <= 0 {
        ai_walk(b, &mut m.pilot.get_mut(e).expect("a pilot").vpad, d, lo, hi);
    }
    true
}

/// port: HB-SHIKAI — HISAGI-HK-STYLE's own rule: S1 on his free Shikai steps (and his Steps there: held). NIL elsewhere or without
/// :HB-BAND.
pub(crate) fn hb_shikai(m: &mut Match, e: Entity, b: &mut Brain, s: &Snap, d: f32, st: &mut HbsOwn) -> bool {
    let f = fighter(m, e);
    let state = f.state;
    if f.form == Form::Base && matches!(state, State::Idle | State::Run | State::Step) && on(m, b, "hb-band") {
        state == State::Step || hb_band(m, e, b, s, d, st)
    } else {
        (st.pd, st.ev) = (99.0, false);
        false
    }
}

/// port: HB-JCLASH — S2's J1 into his NS / AS (CAI-CLASH's test, the J opener only; its own event key): free in the Shikai under
/// :HB-JCLASH, or in the bind under :HB-BIND while behind. T when it pressed.
fn hb_jclash(m: &mut Match, e: Entity, b: &mut Brain, s0: &Snap, d0: f32, st: &mut HbsOwn) -> bool {
    let f = fighter(m, e);
    let (o, side) = (f.opp, f.side);
    if !(matches!(f.state, State::Idle | State::Run)
        && match f.form {
            Form::Base => on(m, b, "hb-jclash"),
            Form::BankaiBind => on(m, b, "hb-bind") && hb_behind_p(m, e, b),
            _ => false,
        })
    {
        return false;
    }
    let dl = b.delay.min(m.knobs.cai_clash_delay.chance(b.difficulty));
    let ago = if dl < b.delay { brain_snap_ago(b, dl) } else { None };
    let (s, d) = match ago {
        Some(s) => (s, snap_dist(m, &s, e)), // (another ring slot than S0: never EQ)
        None => (*s0, d0),
    };
    let Some(mvd) = s.mv.map(|id| mv(m, id)) else { return false };
    let hits = mvd.hits.len() as i64;
    let Some((end, reach)) = clash_window(hits, s.active_end, s.reach, mvd.params.hit_at.map(i64::from), mvd.params.hit_reach) else { return false };
    let oc = cai_class_of(m, o, &s);
    if !(super::xch_ai::clash_opener(oc) == Some(MoveClass::Na) && st.ckey != s.start) {
        return false;
    }
    let reach = reach.expect("a clash window's reach"); // (:hit-at without :hit-reach: the Lisp's PLUSP of NIL errors)
    if !(reach > 0.0 && !s.has_flag(m.data, "parry") && end - s.sf - dl >= 1) {
        return false;
    }
    let margin = cai_margin(m, b);
    if !(if hits > 0 { snap_near_p(m, &s, e, d, margin) } else { d < reach + margin }) {
        return false;
    }
    st.ckey = s.start;
    if !sroll(m, b, "hb-jclash-p", |k| &k.hb_jclash_p) {
        return false;
    }
    mc_plan_drop(m, side);
    crate::clog!(m, "{} hb J1 into his {} at {}", side_name(m, e), cls_name(oc), d1(d));
    (b.own_key, b.r_kikon) = (-1, 1.0);
    cai_press(b, QUICK, 1, false);
    true
}

/// port: HB-BIND-LINK — S4 (:HB-BIND) in his ranged / bind J string, on each link that lands (once): behind, the ranged string runs to
/// J5 > AS3 (the bind) and the bind's stops at AS2 (J4); ahead, the reverse. T when it pressed.
fn hb_bind_link(m: &mut Match, e: Entity, b: &mut Brain, st: &mut HbsOwn) -> bool {
    let f = fighter(m, e);
    let (cls_t, n, form, o) = (f.cls_t, f.presses, f.form, f.opp);
    if !(f.state == State::Move
        && f.cls == Some(Cls::Na)
        && f.contact == Some(Contact::Hit)
        && !f.as_done
        && matches!(form, Form::Bankai | Form::BankaiBind)
        && b.decided != cls_t
        && st.bkey != cls_t
        && on(m, b, "hb-bind"))
    {
        return false;
    }
    st.bkey = cls_t;
    let behind = hb_behind_p(m, e, b);
    let ahead = m.gauges.get(o).expect("gauges").reishi.lt(m.gauges.get(e).expect("gauges").reishi);
    let bind = form == Form::BankaiBind;
    let act = if if bind { ahead } else { behind } {
        Some(if n >= 5 { "as" } else { "j" }) // (to AS3: the bind in, or out)
    } else if (if bind { behind } else { ahead }) && n == 4 {
        Some("as") // (AS2 at J4: never AS3)
    } else {
        None
    };
    let Some(act) = act else { return false };
    b.decided = cls_t;
    crate::clog!(m, "{} hb bind {act} at J{n} ({})", side_name(m, e), if behind { "behind" } else { "ahead" });
    if act == "j" {
        cai_press(b, QUICK, 1, false);
    } else {
        let kit = kit_of(m, e);
        let nk = kit_core_move(m.data, kit, Role::As, crate::core_sim::core_next_as(m, e)).is_some_and(|a| a.params.no_kikon);
        cai_sp(m, e, b, 1, nk);
    }
    true
}

/// port: HB-BIND-SEEK — S4 (:HB-BIND) free in the ranged mode and behind: J1 from where it reaches (3.2-6.2 m), once every 30 steps.
/// T when it pressed.
fn hb_bind_seek(m: &mut Match, e: Entity, b: &mut Brain, s: &Snap, d: f32, st: &mut HbsOwn) -> bool {
    let f = fighter(m, e);
    if !(f.form == Form::Bankai
        && matches!(f.state, State::Idle | State::Run)
        && m.match_tick >= st.bt
        && on(m, b, "hb-bind")
        && hb_behind_p(m, e, b)
        && (3.2..=6.2).contains(&d)
        && !matches!(s.state, State::Move | State::Cine | State::Intro))
    {
        return false;
    }
    st.bt = m.match_tick + 30;
    crate::clog!(m, "{} hb bind seek J1 at {}", side_name(m, e), d1(d));
    b.own_key = -1;
    cai_press(b, QUICK, 1, false);
    hr_taken(m, e, b);
    true
}

/// port: HISAGI-OWN-STYLE — S2's J clash and S4's bind rules first, then HISAGI-HK-STYLE with S1 as its own rule. T when it decided.
pub fn hisagi_own_style(m: &mut Match, _: &mut Search, e: Entity, b: &mut Brain, s: Snap, d: f32) -> bool {
    let tick = m.match_tick;
    let st = take_style(b, |x| matches!(x, StyleState::Hbs(h) if tick >= h.k.hk_tick), || StyleState::Hbs(Hbs::new()));
    let StyleState::Hbs(mut st) = st else { unreachable!() };
    let r = if hb_jclash(m, e, b, &s, d, &mut st.o) || hb_bind_link(m, e, b, &mut st.o) || hb_bind_seek(m, e, b, &s, d, &mut st.o) {
        (st.k.hk_tick, st.k.hk_was) = (tick, fighter(m, e).state); // (as HISAGI-HK-STYLE leaves them)
        true
    } else {
        hk_on(m, e, b, s, d, &mut st.k, Some(&mut st.o))
    };
    b.style = Some(StyleState::Hbs(st));
    r
}
