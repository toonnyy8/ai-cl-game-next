//! port: duel/lisp/hisagi.lisp — his state component HSS (`Hss`, `Match.hss`) and his pure rules (lines 740-779, 858-861,
//! 1143-1172): plain functions of their arguments, host-tested (tests/hisagi.rs).
use crate::ecs::Entity;
use crate::knobs::Knobs;
use crate::state::Match;
use duel_data::Move;

/// HSS-STATE: the sickle IN (in hand), OUT (thrown), RET (the auto-retrieve's flight), §7.1.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Sickle {
    In,
    Out,
    Ret,
}

impl Sickle {
    /// The keyword's name (the B line's `:IN`).
    pub fn name(self) -> &'static str {
        match self {
            Sickle::In => "IN",
            Sickle::Out => "OUT",
            Sickle::Ret => "RET",
        }
    }
}

/// port: hisagi.lisp DEFCOMPONENT HSS — Hisagi's state on his fighter entity, every slot in its order (the B line prints them so).
#[derive(Clone, Debug, PartialEq)]
pub struct Hss {
    pub state: Sickle,
    /// The anchor x z (a fixed world point).
    pub anchor: [f32; 2],
    pub anchored: bool,
    pub out_t: i64,
    pub ret_t: i64,
    pub throw_t: i64,
    pub kaza: bool,
    pub charge: i64,
    pub kstr: bool,
    pub kz_let: bool,
    pub leapt: bool,
    pub zan: i64,
    pub zan_pend: bool,
    pub route_tip: bool,
    pub tip_hit: bool,
    pub tip_now: bool,
    pub sp_x: f32,
    pub throw_n: i64,
    pub bound: bool,
    pub bind_arm: bool,
    pub unbind: bool,
    pub gather: bool,
    pub even_a: i64,
    pub even_b: i64,
    pub kin: bool,
    pub kin_t: i64,
    pub bind_from: i64,
    pub aim_yaw: f32,
}

impl Default for Hss {
    /// MAKE-HSS's slot defaults.
    fn default() -> Hss {
        Hss {
            state: Sickle::In,
            anchor: [0.0; 2],
            anchored: false,
            out_t: 0,
            ret_t: 0,
            throw_t: -1,
            kaza: false,
            charge: 0,
            kstr: false,
            kz_let: false,
            leapt: false,
            zan: 0,
            zan_pend: false,
            route_tip: false,
            tip_hit: false,
            tip_now: false,
            sp_x: 1.0,
            throw_n: 0,
            bound: false,
            bind_arm: false,
            unbind: false,
            gather: false,
            even_a: -1,
            even_b: -1,
            kin: false,
            kin_t: -1,
            bind_from: -1,
            aim_yaw: 0.0,
        }
    }
}

/// port: HS — E's HSS, attached on the first call (a new fighter entity starts fresh).
pub fn hs(m: &mut Match, e: Entity) -> &mut Hss {
    if !m.hss.has(e) {
        m.hss.insert(e, Hss::default());
    }
    m.hss.get_mut(e).unwrap()
}

/// E's HSS as `(hs e)` reads it without writing: a fighter without one reads the defaults (attaching changes no value).
pub fn hs_ref(m: &Match, e: Entity) -> Hss {
    m.hss.get(e).cloned().unwrap_or_default()
}

/// port: HS-THROW-NAME-P.
pub fn throw_name_p(k: &Knobs, name: &str) -> bool {
    k.hs_throws.has(name)
}

/// port: HS-OUT-NEXT — the sickle's next state and out timer one step on (§7.1): OUT counts a frame only out of his moves and starts
/// RETURNING at `*hs-out-frames*`, or at once when FAR (out of his moves); IN / RETURNING stay.
pub fn out_next(k: &Knobs, state: Sickle, out_t: i64, in_move: bool, far: bool) -> (Sickle, i64) {
    match state {
        Sickle::Out => {
            let n = if in_move { out_t } else { out_t + 1 };
            if !in_move && (far || n >= k.hs_out_frames) { (Sickle::Ret, n) } else { (Sickle::Out, n) }
        }
        _ => (state, out_t),
    }
}

/// HS-COMMAND-FOR's answer: a move name or :HOLD.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum OutCmd {
    Move(&'static str),
    Hold,
}

/// port: HS-COMMAND-FOR — the OUT graph (§7.2): the move kit command CMD starts from neutral in sickle STATE, :HOLD, or None.
pub fn command_for(state: Sickle, cmd: &str) -> Option<OutCmd> {
    if state == Sickle::In {
        return None;
    }
    match cmd {
        "q" => Some(OutCmd::Move("hs-j1-1h")),
        "f" => Some(if state == Sickle::Ret { OutCmd::Hold } else { OutCmd::Move("hs-modoshi") }),
        _ => None,
    }
}

/// port: HS-REFUSED-P — L and SP2 refused while the sickle is out or returning (Q4 A).
pub fn refused_p(state: Sickle, cmd: &str) -> bool {
    state != Sickle::In && matches!(cmd, "sig" | "sp2")
}

/// port: HS-KAZA-RELEASE-P.
pub fn kaza_release_p(k: &Knobs, sf: i64, s: i64, top: i64, held: bool) -> bool {
    sf >= s + k.hs_kaza_min && sf < top && !held
}

/// port: HS-CHARGE-NEXT (S1, §23.1).
pub fn charge_next(k: &Knobs, n: i64, held: bool, let_go: bool, sf: i64, s: i64, top: i64) -> i64 {
    if held && !let_go && s <= sf && sf < top { k.hs_charge_max.min(n + 1) } else { n }
}

/// port: HS-KSTR-KEEP-P — the charge lives on with his move NAME: in a windmill, or in the K string one started (KSTR).
pub fn kstr_keep_p(k: &Knobs, name: Option<&str>, kstr: bool) -> bool {
    name.is_some_and(|n| k.hs_kazas.has(n) || (kstr && k.hs_k_string.has(n)))
}

/// port: HS-LEAP-SPEED (S2, §23.5).
pub fn leap_speed(k: &Knobs, d: f32, reach: f32, s: i64, sf: i64) -> f32 {
    if sf < s { crate::rules::string_chase_speed(k, d, reach, s - sf, 60.0 * k.hs_leap_max / (1.max(s - 1)) as f32) } else { 0.0 }
}

/// port: HS-CHARGE-SCALE — the reach x of a charge of N frames.
pub fn charge_scale(k: &Knobs, n: i64) -> f32 {
    1.0 + k.hs_charge_step * n.min(k.hs_charge_max) as f32
}

/// port: HS-SCALED-TIP.
pub fn scaled_tip(k: &Knobs, drawn: f32, line: f32, n: i64) -> f32 {
    drawn + line * (charge_scale(k, n) - 1.0)
}

/// port: HS-HODEN-X — 放電's distance x at D m (§27.2).
pub fn hoden_x(k: &Knobs, d: f32) -> f32 {
    use crate::cl::{max_f32, min_f32};
    let kk = (min_f32(max_f32(d, k.hs_hoden_near), k.hs_core_chain) - k.hs_hoden_near) / (k.hs_core_chain - k.hs_hoden_near);
    k.hs_hoden_near_x + kk * (1.0 - k.hs_hoden_near_x)
}

/// port: HS-DEAD-ZONE (§29).
pub fn dead_zone(kin: bool, mn: Option<f32>) -> Option<f32> {
    if kin { None } else { mn }
}

/// port: HS-KIN-AFTER — kept while he is in a move, off in neutral.
pub fn kin_after(kin: bool, in_move: bool) -> bool {
    kin && in_move
}

/// port: HS-KIN-HIT-P (§29.8).
pub fn kin_hit_p(kin: bool, mn: Option<f32>, d: f32) -> bool {
    kin && mn.is_some_and(|mn| d < mn)
}

/// port: HS-LOOK-NAME — the move whose look MV borrows (:look-as), else its own name.
pub fn look_name(mv: &Move) -> &str {
    mv.params.look_as.as_deref().unwrap_or(&mv.name)
}

/// port: HS-ZAN-HIT — a real hit of MV: AS3's last segment sets 餘電, CHIKUDEN holds it pending, 放電 uses it up (§27).
pub fn zan_hit(k: &Knobs, st: &mut Hss, mv: &Move) {
    match mv.params.zan.as_deref() {
        Some("set") => st.zan = k.hs_zan_frames,
        Some("pend") => st.zan_pend = true,
        _ => {}
    }
    if mv.params.hoden {
        st.zan = 0;
    }
}

/// port: HS-HASH's string (`~a ~d ~d o~d r~d b~a~a~a~a k~d~a~a~d z~d~a n~a`).
pub fn hash_into(st: &Hss, s: &mut String) {
    use std::fmt::Write;
    let r100 = |x: f32| crate::cl::round_f32(100.0 * x);
    let c = |b: bool, y: &'static str| if b { y } else { "-" };
    write!(
        s,
        "s{} {} {} o{} r{} b{}{}{}{} k{}{}{}{} z{}{} n{}",
        match st.state {
            Sickle::In => "I",
            Sickle::Out => "O",
            Sickle::Ret => "R",
        },
        r100(st.anchor[0]),
        r100(st.anchor[1]),
        st.out_t,
        st.ret_t,
        st.bound as i64,
        c(st.bind_arm, "A"),
        c(st.unbind, "U"),
        c(st.gather, "G"),
        st.charge,
        c(st.kstr, "K"),
        c(st.kz_let, "L"),
        st.throw_n,
        st.zan,
        c(st.zan_pend, "P"),
        st.kin as i64
    )
    .unwrap();
}
