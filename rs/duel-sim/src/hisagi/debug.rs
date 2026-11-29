//! port: duel/lisp/hisagi.lisp HISAGI-DEBUG (83000-83999) — the Shikai's part: HISAGI-TEST's Shikai scenes 83000-83009 and 83019
//! (83003 sets up Ichigo, whatever its docstring says; 83007's `:sig` latch reaches MOVE-COMMANDS' L release), 83100+k / 83200+k (the
//! Shikai's damage dealt / taken x), 83900's probe lines. The rest of the range (the Bankai's scenes, 833xx / 834xx, the switch routes, PRACTICE's) is Task
//! 4's and M5's: `unported!` names the command.
use super::hooks;
use super::state::{hs, hs_ref, Sickle};
use crate::components::{Character, Form, Queued};
use crate::cpu::Search;
use crate::debug::{brain_off, ensure_battle, force_cmd, full_gauges, place};
use crate::state::Match;

/// The command's scene, or `unported!` for one outside this task's part.
pub fn hisagi_debug(m: &mut Match, s: &mut Search, c: i64) {
    match c {
        83000..=83009 | 83019 => test(m, s, c - 83000),
        83100..=83199 => set_kit_x(m, Form::Base, Some(0.5 + (c - 83100) as f32 / 100.0), None),
        83200..=83299 => set_kit_x(m, Form::Base, None, Some(0.5 + (c - 83200) as f32 / 100.0)),
        83800..=83810 => crate::cpu::hisagi_range::range_scene(m, s, c - 83800), // (Task 5: HISAGI-RANGE-SCENE)
        83900 => probe_line(m, "probe"),
        _ => crate::unported!(m, Box::leak(format!("debug {c}").into_boxed_str())),
    }
}

/// `(setf (kit-mult / kit-taken (find-kit :hisagi FORM)) X)`: this match's kit row points at a copy with the new factor (the data is
/// shared; the match's KitTable is its own once written, so a snapshot keeps the old one).
/// ponytail: leaks one Kit per command (debug only).
fn set_kit_x(m: &mut Match, form: Form, mult: Option<f32>, taken: Option<f32>) {
    let row = std::sync::Arc::make_mut(&mut m.kits).row_mut(Character::Hisagi, form).expect("his kit");
    let mut k = row.kit.clone();
    if let Some(x) = mult {
        k.mult = x;
    }
    if let Some(x) = taken {
        k.taken = x;
    }
    row.kit = Box::leak(Box::new(k));
}

/// HISAGI-TEST's SETUP: a battle of Hisagi (P1, human unless CPU) and C2 DIST m apart, his state reset, unbound, in the Shikai, both
/// gauges full.
fn setup(m: &mut Match, s: &mut Search, c2: Character, dist: f32, cpu: bool) {
    ensure_battle(m, s, Character::Hisagi, c2, cpu);
    let p1 = m.p1;
    brain_off(m, p1, !cpu);
    place(m, dist);
    hooks::reset(m, p1);
    let st = hs(m, p1);
    (st.bound, st.bind_arm, st.unbind) = (false, false, false);
    if m.fighter.get(p1).expect("P1").form != Form::Base {
        crate::gauges::set_form(m, p1, Form::Base);
        m.gauges.get_mut(p1).unwrap().awakened = false;
    }
    let p2 = m.p2;
    full_gauges(m, p1, None);
    full_gauges(m, p2, None);
}

/// port: HISAGI-TEST's Shikai scenes (83000+k): 0 / 1 / 2 2 / 6 / 4 m from an idle Kenpachi (2: the sickle out, anchored 3 m ahead);
/// 3 8 m from Ichigo, his L then the windmill started; 4 5 m, NAGI started; 5 the mirror, both CPUs, 6 m; 6 2 m, J1 started; 7 2 m, J1
/// started with L latched (the bridge); 8 8 m, the windmill started; 9 / 19 5 m, K1 started with J / K latched. Then the probe lines.
fn test(m: &mut Match, s: &mut Search, k: i64) {
    let ken = Character::Kenpachi;
    match k {
        0 => setup(m, s, ken, 2.0, false),
        1 => setup(m, s, ken, 6.0, false),
        2 => {
            setup(m, s, ken, 4.0, false);
            let (p1, t) = (m.p1, m.match_tick);
            let st = hs(m, p1);
            (st.state, st.out_t, st.throw_t) = (Sickle::Out, 0, t);
            let (p, yaw) = (crate::fighter::pos_of(m, p1), crate::fighter::yaw_of(m, p1));
            let (x, z) = super::chain::anchor_point(&m.knobs, p[0], p[2], yaw, 3.0);
            super::chain::set_anchor(m, p1, x, z);
        }
        3 => {
            setup(m, s, Character::Ichigo, 8.0, false);
            force_cmd(m, m.p2, "sig");
            force_cmd(m, m.p1, "sig");
        }
        4 => {
            setup(m, s, ken, 5.0, false);
            force_cmd(m, m.p1, "f");
        }
        5 => setup(m, s, Character::Hisagi, 6.0, true),
        6 => {
            setup(m, s, ken, 2.0, false);
            force_cmd(m, m.p1, "q");
        }
        7 => {
            setup(m, s, ken, 2.0, false);
            force_cmd(m, m.p1, "q");
            let p1 = m.p1;
            m.fighter.get_mut(p1).unwrap().queued = Some(Queued::Sig);
        }
        8 => {
            setup(m, s, ken, 8.0, false);
            force_cmd(m, m.p1, "sig");
        }
        9 | 19 => {
            setup(m, s, ken, 5.0, false);
            force_cmd(m, m.p1, "f");
            let p1 = m.p1;
            m.fighter.get_mut(p1).unwrap().queued = Some(if k == 9 { Queued::Q } else { Queued::F });
        }
        _ => unreachable!("debug 83000+{k}: the dispatch sends 0-9, 19"),
    }
    probe_line(m, &format!("test {k}"));
}

/// A Reishi as `~d` prints it (a trial's float Reishi as `~a`).
fn num(n: crate::cl::Num) -> String {
    n.to_string()
}

/// port: HISAGI-PROBE-LINE — the two `duel probe hisagi` lines (log-msg) of TAG.
pub fn probe_line(m: &mut Match, tag: &str) {
    use crate::cl::fmt_fixed_f32 as f2;
    let (p1, p2) = (m.p1, m.p2);
    let st = hs_ref(m, p1);
    let (f1, f2_) = (m.fighter.get(p1).expect("P1"), m.fighter.get(p2).expect("P2"));
    let (g1, g2) = (m.gauges.get(p1).expect("gauges"), m.gauges.get(p2).expect("gauges"));
    let a = format!(
        "duel probe hisagi {tag} t {} p1 {} {} sickle {} anchor {} {} out {} ret {} charge {}{} | p2 {} r{} gg {} | d {}",
        m.match_tick,
        f1.form,
        f1.state,
        st.state.name(),
        f2(st.anchor[0], 2),
        f2(st.anchor[1], 2),
        st.out_t,
        st.ret_t,
        st.charge,
        if st.kstr { " K" } else { "" },
        f2_.state,
        num(g2.reishi),
        crate::cl::round_f32(g2.gg),
        f2(f1.dist, 2)
    );
    let b = |x: bool| if x { "T" } else { "NIL" };
    let l = format!(
        "duel probe hisagi-bind {tag} t {} form {} bound {} arm {} unbind {} gather {} ptr {} kin {} | p1 rei {} k {} | p2 rei {} k {} {}",
        m.match_tick,
        f1.form,
        b(st.bound),
        b(st.bind_arm),
        b(st.unbind),
        b(st.gather),
        f1.ptr,
        b(st.kin),
        num(g1.reishi),
        g1.konpaku,
        num(g2.reishi),
        g2.konpaku,
        f2_.state
    );
    m.log.push(a); // log-msg
    m.log.push(l);
}
