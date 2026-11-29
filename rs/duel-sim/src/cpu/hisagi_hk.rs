//! port: duel/lisp/cpu-hk-hisagi.lisp — Hisagi's style against Kenpachi (HISAGI-HK-STYLE, a strategy's :FN): three one-job rules,
//! each under its own strategy key (:HK-WAKE the wake-up punish / guard, :HK-POT the Reishi pot, :HK-KITE the kite; every rule's
//! tracking runs on every call), then an OWN rule (HISAGI-OWN-STYLE's), then his merged style. Its state is an HKS (:include HMS).
use super::core_ai::{cai_press, cpu_q_move, mc_press, mv_min_reach};
use super::glue::{mc_ptr, strat_out, strat_reach, style_knob};
use super::hisagi_range::{d1, enc_slots, hr_sp, hr_taken, merged_on, sknob, sroll, broll, Hms};
use super::perceive::{snap_left_seen, snap_recovering_p, Snap};
use super::style::{take_style, StyleState};
use super::{Brain, Search};
use crate::cl::{max_f32, Num};
use crate::components::{Burst, Form, State, Sym};
use crate::ecs::Entity;
use crate::fighter::{fighter, kit_of, reishi_frac, side_name};
use crate::hashline::Enc;
use crate::kit::{kit_core_move, Role};
use crate::state::Match;
use duel_data::{Data, Move};

/// port: (DEFSTRUCT (HKS (:INCLUDE HMS))) — HISAGI-HK-STYLE's state.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Hks {
    pub h: Hms,
    pub hk_was: State,
    pub hk_armed: bool,
    pub hk_tick: i64,
    pub k_on: bool,
    pub k_go: bool,
    pub k_at: i64,
    pub k_pd: f32,
}

impl Hks {
    /// port: (MAKE-HKS).
    pub fn new() -> Hks {
        Hks { h: Hms::new(), hk_was: State::Idle, hk_armed: true, hk_tick: 0, k_on: false, k_go: false, k_at: -999, k_pd: 99.0 }
    }
}

impl Default for Hks {
    fn default() -> Self {
        Hks::new()
    }
}

impl Enc for Hks {
    fn enc(&self, d: &Data, s: &mut String) {
        self.h.enc(d, s);
        s.push(',');
        enc_slots(&[&self.hk_was, &self.hk_armed, &self.hk_tick, &self.k_on, &self.k_go, &self.k_at, &self.k_pd], d, s);
    }
}

/// port: HKW-FITS-P — does MV, started now by E, reach the opponent at D (out of its dead zone as it is now) and land before his
/// perceived recovery ends?
pub(crate) fn hkw_fits_p(m: &mut Match, e: Entity, mvd: Option<&Move>, s: &Snap, b: &Brain, d: f32) -> bool {
    let Some(mvd) = mvd else { return false };
    mvd.reach > 0.0
        && mv_min_reach(m, mvd, Some(e)) + 0.1 <= d
        && d <= strat_reach(Some(mvd)) - m.knobs.hkw_margin
        && snap_left_seen(s, b) >= mvd.s as i64 + m.knobs.hkw_lead
}

/// port: HKW-STEP — his first free frame after a knockdown: J1 (else the pointer's NS) onto a recovering opponent in reach, else a
/// short Guard with him close. T when it pressed.
fn hkw_step(m: &mut Match, e: Entity, b: &mut Brain, s: &Snap, d: f32, st: &mut Hks) -> bool {
    let f = fighter(m, e);
    let (fs, ptr) = (f.state, f.ptr);
    if !(matches!(st.hk_was, State::Air | State::Down | State::Wakeup) && matches!(fs, State::Idle | State::Run) && snap_recovering_p(s)) {
        return false;
    }
    let q = cpu_q_move(m, e);
    let ns = kit_core_move(m.data, kit_of(m, e), Role::Ns, mc_ptr(ptr));
    let how = if hkw_fits_p(m, e, q, s, b, d) {
        Some(true) // (:j1)
    } else if hkw_fits_p(m, e, ns, s, b, d) {
        Some(false) // (:ns)
    } else {
        None
    };
    if how.is_none() && d < m.knobs.hkw_guard_d && broll(m, b, |k| &k.hkw_p) {
        crate::clog!(m, "{} hk guard at {} left {}", side_name(m, e), d1(d), snap_left_seen(s, b));
        mc_press(b, "guard");
        return true;
    }
    let Some(j1) = how else { return false };
    if !broll(m, b, |k| &k.hkw_p) {
        return false;
    }
    crate::clog!(m, "{} hk punish {} at {}", side_name(m, e), if j1 { "J1" } else { "NS" }, d1(d));
    if j1 {
        b.own_key = -1;
        cai_press(b, Sym(":QUICK"), 1, false);
    } else {
        hr_sp(m, e, b);
    }
    hr_taken(m, e, b);
    true
}

/// The Reishi pot's condition: a WHITE Burst open and his Reishi at or below *HKB-BELOW*.
fn hkb_open(m: &Match, e: Entity) -> bool {
    crate::gauges::burst_ok_p(m, e) == Some(Burst::White) && reishi_frac(m.gauges.get(e).expect("gauges")) <= m.knobs.hkb_below
}

/// port: HKB-STEP — the Reishi pot: one roll per episode (Reishi down, flash-step up), Kenpachi far and not mid-move: a free WHITE
/// Burst. T when pressed.
fn hkb_step(m: &mut Match, e: Entity, b: &mut Brain, s: &Snap, d: f32, st: &mut Hks) -> bool {
    if !hkb_open(m, e) {
        st.hk_armed = true;
        return false;
    }
    if !(st.hk_armed && d >= m.knobs.hkb_range && !matches!(s.state, State::Move | State::Cine | State::Intro)) {
        return false;
    }
    st.hk_armed = false;
    if !broll(m, b, |k| &k.hkb_p) {
        return false;
    }
    cai_press(b, Sym(":AWAKEN"), 1, false);
    true
}

/// port: HKK-STEP — the kite (Shikai, and the ranged mode's early back Step). T when it pressed.
fn hkk_step(m: &mut Match, e: Entity, b: &mut Brain, s: &Snap, d: f32, st: &mut Hks) -> bool {
    let k = &m.knobs;
    let near = if fighter(m, e).form == Form::Bankai {
        sknob(m, b, "hkk-near-bankai", k.hkk_near_bankai)
    } else {
        sknob(m, b, "hkk-near", k.hkk_near)
    };
    let v = if st.k_pd > 50.0 { 0.0 } else { max_f32(0.0, st.k_pd - d) };
    let closing = v > 0.004;
    let ss = s.state;
    let reel = matches!(ss, State::Stun | State::Air | State::Down | State::Wakeup | State::Cine | State::Intro);
    st.k_pd = d;
    if reel {
        st.k_on = false;
        return false;
    }
    let since = m.match_tick - st.k_at;
    if st.k_go && 0 < since && Num::I(since).lt(style_knob(&m.knobs, b, "hkk-window", Num::I(m.knobs.hkk_window))) {
        // (the poke after the back-step)
        let (lo, hi) = (sknob(m, b, "hkk-poke-min", m.knobs.hkk_poke_min), sknob(m, b, "hkk-poke-max", m.knobs.hkk_poke_max));
        if lo <= d && d <= hi && ss != State::Move {
            st.k_go = false;
            crate::clog!(m, "{} hk kite poke at {}", side_name(m, e), d1(d));
            hr_sp(m, e, b);
            hr_taken(m, e, b);
            return true;
        }
        return false;
    }
    if d >= near {
        (st.k_on, st.k_go) = (false, false);
        return false;
    }
    if !st.k_on && closing && d >= sknob(m, b, "hkk-far", m.knobs.hkk_far) {
        st.k_on = true;
        st.k_go = sroll(m, b, "hkk-p", |k| &k.hkk_p);
        if st.k_go {
            st.k_at = m.match_tick;
            crate::clog!(m, "{} hk kite back-step at {}", side_name(m, e), d1(d));
            mc_press(b, "step-out");
            hr_taken(m, e, b);
            return true;
        }
    }
    false
}

/// port: HKB-GATED — the Reishi pot under its key :HK-POT; off, its episode tracking still runs.
fn hkb_gated(m: &mut Match, e: Entity, b: &mut Brain, s: &Snap, d: f32, st: &mut Hks) -> bool {
    if strat_out(&m.knobs, b, "hk-pot").is_some() {
        return hkb_step(m, e, b, s, d, st);
    }
    if !hkb_open(m, e) {
        st.hk_armed = true;
    }
    false
}

/// port: HKK-GATED — the kite under its key :HK-KITE (Hisagi idle / running); off, its perceived-distance tracking still runs.
fn hkk_gated(m: &mut Match, e: Entity, b: &mut Brain, s: &Snap, d: f32, st: &mut Hks) -> bool {
    if !matches!(fighter(m, e).state, State::Idle | State::Run) {
        return false;
    }
    if strat_out(&m.knobs, b, "hk-kite").is_some() {
        return hkk_step(m, e, b, s, d, st);
    }
    (st.k_pd, st.k_on, st.k_go) = (d, false, false);
    false
}

/// HISAGI-HK-STYLE's OWN rule: HISAGI-OWN-STYLE's HB-SHIKAI over the HBS's own slots.
pub(crate) type Own<'a> = &'a mut super::hisagi_own::HbsOwn;

/// port: HISAGI-HK-STYLE's body over an HKS (its own, or the one an HBS includes); OWN: the HBS's slots for HB-SHIKAI. T when it decided.
#[allow(clippy::too_many_arguments)]
pub(crate) fn hk_on(m: &mut Match, e: Entity, b: &mut Brain, s: Snap, d: f32, st: &mut Hks, own: Option<Own>) -> bool {
    st.hk_tick = m.match_tick;
    let r = (strat_out(&m.knobs, b, "hk-wake").is_some() && hkw_step(m, e, b, &s, d, st))
        || hkb_gated(m, e, b, &s, d, st)
        || hkk_gated(m, e, b, &s, d, st)
        || own.is_some_and(|o| super::hisagi_own::hb_shikai(m, e, b, &s, d, o))
        || merged_on(m, e, b, s, d, &mut st.h);
    st.hk_was = fighter(m, e).state;
    r
}

/// port: HISAGI-HK-STYLE — Hisagi's style against Kenpachi: T when it decided this step, NIL for the MCTS / the generic core CPU.
pub fn hisagi_hk_style(m: &mut Match, _: &mut Search, e: Entity, b: &mut Brain, s: Snap, d: f32) -> bool {
    let tick = m.match_tick;
    let mut st = take_style(b, |x| x.hks().is_some_and(|h| tick >= h.hk_tick), || StyleState::Hks(Hks::new()));
    let r = hk_on(m, e, b, s, d, st.hks_mut().expect("an HKS"), None);
    b.style = Some(st);
    r
}
