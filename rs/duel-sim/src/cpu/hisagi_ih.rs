//! port: duel/lisp/cpu-ih-hisagi-ihr1b2a0.lisp — dream-rsi IH round 1's cell b2_a0, a strategy arm's style (HISAGI-IHR1B2A0-STYLE)
//! on HISAGI-RANGE-STYLE: attack into Ichigo's shut Hoho (her CPU's AI-HOHO-SPARE-P refuses it), else the range style.
//! ponytail: cpu-ih-hisagi-ihr1b2a1.lisp (HISAGI-IHR1B2A1-STYLE, b2_a0 with a chase budget) is not ported: no strategy names it.
use super::core_ai::{cai_press, cpu_q_move, mv_min_reach};
use super::glue::{mc_ptr, strat_reach};
use super::hisagi_range::{d1, enc_nested, enc_slots, hr_sp, hr_taken, range_on, sknob, sroll, Hrs};
use super::perceive::{ai_walk, snap_punishable_p, Snap};
use super::style::{take_style, StyleState};
use super::{Brain, Search};
use crate::components::{State, Sym};
use crate::ecs::Entity;
use crate::fighter::{fighter, hoho_ready_p, kit_of, reishi_frac, side_name};
use crate::hashline::Enc;
use crate::kit::{kit_core_move, Role};
use crate::state::Match;
use duel_data::{Data, Move};

/// port: (DEFSTRUCT IHX) — HISAGI-IHR1B2A0-STYLE's state: the range style's HRS and the window's roll.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Ihx {
    pub range: Option<Hrs>,
    pub open: bool,
    pub go: bool,
    pub tick: i64,
}

impl Ihx {
    /// port: (MAKE-IHX).
    pub fn new() -> Ihx {
        Ihx { range: None, open: false, go: false, tick: 0 }
    }
}

impl Default for Ihx {
    fn default() -> Self {
        Ihx::new()
    }
}

impl Enc for Ihx {
    fn enc(&self, d: &Data, s: &mut String) {
        enc_nested("HRS", self.range.as_ref(), d, s);
        s.push(',');
        enc_slots(&[&self.open, &self.go, &self.tick], d, s);
    }
}

/// port: IHX-SHUT-P — is opponent O's Hoho shut for her CPU: HOHO-READY-P false, or AI-HOHO-SPARE-P's need over her flash-step (the
/// low-Reishi reserve widened by :ihx-reishi)?
fn ihx_shut_p(m: &Match, b: &Brain, o: Entity) -> bool {
    let k = &m.knobs;
    let g = m.gauges.get(o).expect("gauges");
    let low = k.ai_burst_low + sknob(m, b, "ihx-reishi", k.ihx_reishi);
    !hoho_ready_p(m, o) || g.fs < k.fs_hoho + if reishi_frac(g) < low { k.fs_burst } else { 0.0 }
}

/// port: IHX-FITS-P — does MV, started now by E, reach D (out of its dead zone, within its reach + slide less MARGIN)?
fn ihx_fits_p(m: &mut Match, e: Entity, mvd: Option<&Move>, d: f32, margin: f32) -> bool {
    mvd.is_some_and(|mvd| mvd.reach > 0.0 && mv_min_reach(m, mvd, Some(e)) + 0.1 <= d && d <= strat_reach(Some(mvd)) - margin)
}

/// port: IHX-STEP — free, her Hoho shut: J1 / the pointer's NS in reach, else walk in. T when it pressed or walked.
fn ihx_step(m: &mut Match, e: Entity, b: &mut Brain, s: &Snap, d: f32, st: &mut Ihx) -> bool {
    let f = fighter(m, e);
    let (o, ptr) = (f.opp, f.ptr);
    if !(matches!(f.state, State::Idle | State::Run)
        && ihx_shut_p(m, b, o)
        && (matches!(s.state, State::Idle | State::Run | State::Guard) || snap_punishable_p(s)))
    {
        st.open = false;
        return false;
    }
    if !st.open {
        st.open = true;
        st.go = sroll(m, b, "ihx-p", |k| &k.ihx_p);
    }
    if !st.go {
        return false;
    }
    let mg = sknob(m, b, "ihx-margin", m.knobs.ihx_margin);
    let q = cpu_q_move(m, e);
    let ns = kit_core_move(m.data, kit_of(m, e), Role::Ns, mc_ptr(ptr));
    if ihx_fits_p(m, e, q, d, mg) {
        crate::clog!(m, "{} ihx J1 at {}", side_name(m, e), d1(d));
        b.own_key = -1;
        cai_press(b, Sym(":QUICK"), 1, false);
        hr_taken(m, e, b);
        true
    } else if ihx_fits_p(m, e, ns, d, mg) {
        crate::clog!(m, "{} ihx NS at {}", side_name(m, e), d1(d));
        hr_sp(m, e, b);
        hr_taken(m, e, b);
        true
    } else {
        // (beyond the move's reach only: inside its dead zone the walk would only strafe and starve the range style)
        let hi = crate::cl::max_f32(1.0, strat_reach(q.or(ns)) - mg);
        if hi < d && d < sknob(m, b, "ihx-chase", m.knobs.ihx_chase) {
            ai_walk(b, &mut m.pilot.get_mut(e).expect("a pilot").vpad, d, 0.0, hi);
            true
        } else {
            false
        }
    }
}

/// port: HISAGI-IHR1B2A0-STYLE — attack into Ichigo's shut Hoho (IHX-STEP), else HISAGI-RANGE-STYLE. T when it decided.
pub fn hisagi_ihr1b2a0_style(m: &mut Match, _: &mut Search, e: Entity, b: &mut Brain, s: Snap, d: f32) -> bool {
    let tick = m.match_tick;
    let st = take_style(b, |x| matches!(x, StyleState::Ihx(h) if tick >= h.tick), || StyleState::Ihx(Ihx::new()));
    let StyleState::Ihx(mut st) = st else { unreachable!() };
    st.tick = tick;
    let r = ihx_step(m, e, b, &s, d, &mut st) || range_on(m, e, b, &s, d, &mut st.range);
    b.style = Some(StyleState::Ihx(st));
    r
}
