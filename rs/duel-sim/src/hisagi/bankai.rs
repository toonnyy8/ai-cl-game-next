//! port: duel/lisp/hisagi.lisp — the Bankai's two modes on the core system (§28-§30, lines 1077-1328): the ranged mode's chain tip
//! (HS-DIST-MULT, HS-DMG-BASE, HS-TIP-NOW-P, HS-SP-GAIN-MULT), its Step onto a tip (HS-STEP-LENGTH / -DIST), the gathered J
//! (HS-R-LINK-MOVE), the switch (HS-BK-HIT arms the bind, HS-BK-TICK starts / ends it out of a move), the bind's clash balance
//! (HS-BIND-EVEN / -CLASH), the moves' pulls and pushes (:on-frame / :on-land / :tick / :seg-fn hooks) and the per-tick trace line of
//! the §30 scenes (`Match.hs_trace`, `*hs-trace*`). PACE (the gate's counters, not in B): `crate::gate::pace`.
use super::hooks::{cur, is_his_move, kin_mult, kin_note, kin_on, kin_step};
use super::state::{hs, Sickle};
use crate::cl::{fmt_fixed_f32, max_f32, min_f32, Num};
use crate::components::{Contact, Form, State};
use crate::ecs::Entity;
use crate::fighter::{fighter, kit_of, opp_of, pos_of, pull_opp_to, push_apart, side_name, yaw_of};
use crate::kit::HitCx;
use crate::knobs::Knobs;
use crate::math::{fwd_x, fwd_z, hypot};
use crate::state::Match;
use duel_data::{Move, MoveClass};

// ---------------------------------------------------------------- pure rules

/// port: HS-DIST-MULT — a hit's damage x by distance: in the ranged mode the chain tip (`*hs-r-tip-mult*` within `*hs-r-tip*` of the
/// volume's far EDGE or past it: an arc by his distance D, a line (CAP) along it), in the bind `*hs-b-close-mult*` within `*hs-b-close*`.
pub fn dist_mult(k: &Knobs, form: Form, cap: bool, edge: Option<f32>, d: f32, along: f32) -> f32 {
    match form {
        Form::Bankai => match edge {
            Some(edge) if (if cap { along } else { d }) >= edge - k.hs_r_tip => k.hs_r_tip_mult,
            _ => 1.0,
        },
        Form::BankaiBind if d <= k.hs_b_close => k.hs_b_close_mult,
        _ => 1.0,
    }
}

/// port: HS-STEP-LENGTH — the ranged Step's hop with the opponent D0 m away and the hop's cosine C toward him: forward the nearest tip
/// band inward, back the nearest outward, 0.05 m inside its edges, its middle when the hop reaches it; LEN shortened to at least
/// `*hs-step-min*`, never lengthened. A side Step or no band in reach: LEN.
pub fn step_length(k: &Knobs, d0: f32, c: f32, len: f32) -> f32 {
    if c.abs() < 0.7 {
        return len;
    }
    let dist = |l: f32| libm::sqrtf(max_f32(0.0, d0 * d0 + -2.0 * l * d0 * c + l * l));
    let (a, b) = (dist(k.hs_step_min), dist(len));
    let (lo, hi, m) = (min_f32(a, b), max_f32(a, b), 0.05f32);
    let bands = [(k.hs_r_k_reach - k.hs_r_tip, k.hs_r_k_reach), (k.hs_r_j_reach - k.hs_r_tip, k.hs_r_j_reach)];
    let order: [usize; 2] = if c > 0.0 { [1, 0] } else { [0, 1] };
    for i in order {
        let (b0, b1) = bands[i];
        let (x, y) = (max_f32(lo, b0 + m), min_f32(hi, b1 - m));
        if x <= y {
            let tt = min_f32(y, max_f32(x, 0.5 * (b0 + b1)));
            let disc = libm::sqrtf(max_f32(0.0, tt * tt - d0 * d0 * (1.0 - c * c)));
            return min_f32(len, max_f32(k.hs_step_min, if c > 0.0 { d0 * c - disc } else { d0 * c + disc }));
        }
    }
    len
}

/// port: HS-BIND-EVEN — one clash's balance: Reishi A and B move toward each other by the gap x SHARE / 2 each (CL ROUND once, the total
/// kept), the lower at most up to his own max (MAX-A / MAX-B).
pub fn bind_even(a: Num, b: Num, max_a: i64, max_b: i64, share: f32) -> (Num, Num) {
    let gap = a - b;
    let gap = if gap.lt(Num::I(0)) { Num::I(0) - gap } else { gap };
    let m = Num::I(crate::cl::round_f32(gap.f() * share * 0.5));
    if !a.lt(b) {
        let m = Num::I(0).max(m.min(Num::I(max_b) - b));
        (a - m, b + m)
    } else {
        let m = Num::I(0).max(m.min(Num::I(max_a) - a));
        (a + m, b - m)
    }
}

// ---------------------------------------------------------------- the kit's hooks

/// port: HS-STEP-DIST — the ranged mode's :step-dist hook: HS-STEP-LENGTH for the stick TO / ST and the opponent where the Step reads him.
pub fn step_dist(m: &mut Match, e: Entity, to: f32, st: f32, len: f32) -> f32 {
    let (p, f) = (pos_of(m, e), fighter(m, e));
    let d0 = hypot(f.ox - p[0], f.oz - p[2]);
    let n = hypot(to, st);
    if n < 1e-4 { len } else { step_length(&m.knobs, d0, to / n, len) }
}

/// port: HS-BIND-CLASH — while E binds, a clash evens his and O's Reishi by `*hs-bind-even*` of their gap; once an exchange (the same two
/// moves' FIGHTER-CLS-T); in the mirror with both bound, side 0 balances for the pair. O's HSS is read, never attached (`(hss o)`).
fn bind_clash(m: &mut Match, e: Entity, o: Entity) {
    let (ka, kb) = (fighter(m, e).cls_t, fighter(m, o).cls_t);
    let o_first = m.hss.get(o).is_some_and(|os| os.bound) && fighter(m, o).side < fighter(m, e).side;
    let st = hs(m, e);
    if st.bound && !o_first && !(ka == st.even_a && kb == st.even_b) {
        (st.even_a, st.even_b) = (ka, kb);
        let (g, go) = (m.gauges.get(e).expect("gauges"), m.gauges.get(o).expect("gauges"));
        let (a, b) = (g.reishi, go.reishi);
        let (a2, b2) = bind_even(a, b, g.reishi_max, go.reishi_max, m.knobs.hs_bind_even);
        m.gauges.get_mut(e).unwrap().reishi = a2;
        m.gauges.get_mut(o).unwrap().reishi = b2;
        crate::gate::pace(m, e, crate::gate::PaceKey::kw("BIND-EVEN"), 1);
        crate::clog!(m, "{} BIND EVEN {a} -> {a2}, {} {b} -> {b2}", side_name(m, e), side_name(m, o));
    }
}

/// port: HS-BK-CLASH — the bind mode's :clash hook: the unlock (§29), then the Reishi's balance.
pub fn bk_clash(m: &mut Match, e: Entity, o: Entity) {
    kin_on(m, e);
    bind_clash(m, e, o);
}

/// port: HS-BIND-START! — the bind starts (the ranged AS3's KAKE hit, at that move's end): bound, the bind mode next.
pub fn bind_start(m: &mut Match, e: Entity) {
    let t = m.match_tick;
    let st = hs(m, e);
    (st.bound, st.bind_from) = (true, t);
    crate::gate::pace(m, e, crate::gate::PaceKey::kw("BINDS"), 1);
    m.emit(crate::look::Event::Sfx { key: "chain-snap", e }); // look: emit :sfx :chain-snap
    let (a, b) = (m.gauges.get(e).expect("gauges").reishi, m.gauges.get(opp_of(m, e)).expect("gauges").reishi);
    crate::clog!(m, "{} BIND START reishi {a} / {b}", side_name(m, e));
}

/// port: HS-BIND-END! — the bind ends (the bind AS3's last segment over): the ranged mode next.
pub fn bind_end(m: &mut Match, e: Entity) {
    hs(m, e).bound = false;
    crate::gate::pace(m, e, crate::gate::PaceKey::kw("UNBINDS"), 1);
    m.emit(crate::look::Event::Sfx { key: "chain-snap", e }); // look: emit :sfx :chain-snap
    let (a, b) = (m.gauges.get(e).expect("gauges").reishi, m.gauges.get(opp_of(m, e)).expect("gauges").reishi);
    crate::clog!(m, "{} BIND END reishi {a} / {b}", side_name(m, e));
}

/// port: HS-DMG-BASE — the Bankai's tip read for ATT's hit of window HW (D2 the squared distance from the hit's source): in the ranged
/// mode by class (an AS the combo's last hit's, the SA its own, any other the last hit's or its own), marking the hit's no-scaling flag
/// and its SP-gain factor; x1.0 for L SAHARAI, the bind's SP2, the Breaker and a window without a move.
fn dmg_base(m: &mut Match, cx: &HitCx, d2: f32) -> f32 {
    let att = cx.e;
    let st = hs(m, att);
    (st.tip_now, st.sp_x) = (false, 1.0);
    let Some(x) = cx.mv.filter(|x| x.kind != "breaker" && !matches!(x.name.as_str(), "hs-r-l" | "hs-b-sp2")) else { return 1.0 };
    let form = fighter(m, att).form;
    let bk = form == Form::Bankai;
    let own = if x.params.no_tip {
        1.0
    } else {
        let v = cx.hw.vol;
        let cap = v.is_some_and(|v| v[0] > 0.5);
        let edge = v.map(|v| if cap { v[2] + v[4] } else { v[1] });
        let (yaw, p, q) = (yaw_of(m, att), pos_of(m, att), pos_of(m, cx.other));
        let along = (q[0] - p[0]) * fwd_x(yaw) + (q[2] - p[2]) * fwd_z(yaw);
        dist_mult(&m.knobs, form, cap, edge, libm::sqrtf(d2), along)
    };
    let route_tip = hs(m, att).route_tip;
    let k = &m.knobs;
    let xm = if bk {
        let tip = match crate::kit::kit_class(kit_of(m, att), Some(x)) {
            Some(MoveClass::As) => route_tip,
            Some(MoveClass::Sa) => own > 1.0,
            _ => route_tip || own > 1.0,
        };
        if tip { k.hs_r_tip_mult } else { 1.0 }
    } else {
        own
    };
    let tip = xm > 1.0;
    let spread = k.hs_r_spread_moves.has(&x.name);
    let (tip_sp, spread_sp) = (k.hs_r_tip_sp_mult, k.hs_r_spread_sp_mult);
    let st = hs(m, att);
    if bk {
        st.route_tip = tip;
    }
    (st.tip_hit, st.tip_now) = (bk && tip, bk && tip);
    if bk {
        st.sp_x = (if tip { tip_sp } else { 1.0 }) * if spread { spread_sp } else { 1.0 };
    }
    xm
}

/// port: HS-DMG-MULT — the Bankai's :dmg-mult hook: HS-DMG-BASE x the unlock's (HS-KIN-MULT, §29.8).
pub fn dmg_mult(m: &mut Match, cx: &HitCx, d2: f32) -> f32 {
    dmg_base(m, cx, d2) * kin_mult(m, cx.e, cx.hw.min)
}

/// port: HS-SP-GAIN-MULT — the Bankai's :sp-gain-mult hook: the factor HS-DMG-BASE just marked for this hit.
pub fn sp_gain_mult(m: &mut Match, att: Entity) -> f32 {
    hs(m, att).sp_x
}

/// port: HS-TIP-NOW-P — the ranged mode's :unscaled hook: is this hit on the chain tip (it skips the combo scaling)?
pub fn tip_now_p(m: &mut Match, att: Entity) -> bool {
    hs(m, att).tip_now
}

/// port: HS-BK-HIT — the Bankai's :hit hook: the ranged AS3's last segment KAKE really hitting arms the bind and yanks him to
/// `*hs-kubi-yank*` m (the bind starts when the move ends, HS-BK-TICK); §29's note of a hit the unlock let in.
pub fn bk_hit(m: &mut Match, cx: &HitCx) {
    kin_note(m, cx);
    let att = cx.e;
    let (Some(x), Some(res)) = (cx.mv, cx.res) else { return };
    let bound = hs(m, att).bound;
    if crate::rules::contact_of(Some(res)) == Some(Contact::Hit)
        && x.params.bind_start
        && is_his_move(m, att, x)
        && fighter(m, att).form == Form::Bankai
        && !bound
    {
        hs(m, att).bind_arm = true;
        pull_opp_to(m, att, m.knobs.hs_kubi_yank, m.knobs.hs_kubi_yank_frames);
        crate::gate::pace(m, att, crate::gate::PaceKey::kw("BIND-ARM"), 1);
        crate::clog!(m, "{} KAKE: the bind armed", side_name(m, att));
    }
}

/// port: HS-R-LINK-MOVE — the ranged mode's :link-move hook: after a 聚 segment in this combo the spread link NEXT is its gathered copy
/// (`*hs-r-gather-swap*`), else NEXT.
pub fn r_link_move(m: &mut Match, e: Entity, next: &'static Move) -> &'static Move {
    if !hs(m, e).gather {
        return next;
    }
    match m.knobs.hs_r_gather_swap.assoc(&next.name) {
        Some(g) => crate::kit::kit_move(m.data, kit_of(m, e), g).unwrap_or(next), // (KIT-MOVE's NIL: NEXT as it is)
        None => next,
    }
}

/// port: HS-TRACE-LINE — a §30 scene's per-tick line (log-msg; its `p1` literal whichever side E is).
fn trace_line(m: &mut Match, e: Entity) {
    let o = opp_of(m, e);
    let (f, fo) = (fighter(m, e), fighter(m, o));
    let name = if f.state == State::Move { crate::fighter::mv(m, f.mv.expect("a move")).name.to_uppercase() } else { "-".into() };
    let line = format!(
        "duel trace t {} p1 {} {} sf {} | p2 {} sf {} | d {}",
        m.match_tick,
        f.state,
        name,
        f.sf,
        fo.state,
        fo.sf,
        fmt_fixed_f32(f.dist, 2)
    );
    m.log.push(line);
}

/// port: HS-BK-TICK — the Bankai's :tick hook (every step, after the hits): the scythes back in hand, §29's unlock off in neutral, the
/// 聚 flag (set by a :gather segment, cleared with the tip read in neutral), the bind armed by KAKE starts and a running bind AS3c ends
/// once he is out of the move, the form = the bind, (a SET-FORM only out of a move and a cinematic), the §30 trace.
pub fn bk_tick(m: &mut Match, e: Entity) {
    let s = fighter(m, e).state;
    let x = if s == State::Move { cur(m, e) } else { None };
    hs(m, e).state = Sickle::In;
    // The user's ruling (2026-11-30: 「卍解後就清除」, DIVERGENCES §1; `Rulings::hs_clear_shikai`, off for the answer key): the
    // Shikai's run state goes with the awakening, 餘電 included (the frozen Lisp leaves it, so its look stayed on the opponent for the
    // match). Only Shikai hooks write these slots and no Bankai path reads them, so clearing them every Bankai tick is clearing them
    // once at the awakening.
    if m.rulings.hs_clear_shikai {
        let st = hs(m, e);
        (st.out_t, st.ret_t, st.anchored, st.kaza, st.charge, st.kstr, st.leapt, st.zan, st.zan_pend) = (0, 0, false, false, 0, false, false, 0, false);
    }
    kin_step(m, e, x.is_some());
    let st = hs(m, e);
    match x {
        None => (st.gather, st.route_tip) = (false, false),
        Some(x) if x.params.gather => st.gather = true,
        _ => {}
    }
    if x.is_some_and(|x| x.params.bind_end) && st.bound {
        st.unbind = true;
    }
    let busy = matches!(s, State::Move | State::Cine);
    if !busy {
        if st.bind_arm {
            st.bind_arm = false;
            bind_start(m, e);
        } else if st.unbind {
            st.unbind = false;
            bind_end(m, e);
        }
    }
    let want = if hs(m, e).bound { Form::BankaiBind } else { Form::Bankai };
    if fighter(m, e).form != want && !busy {
        crate::gauges::set_form(m, e, want);
    }
    if m.hs_trace {
        trace_line(m, e);
    }
    if m.pacing_log {
        let d = fighter(m, e).dist;
        let near = |m: &Match, k| crate::gate::pace(m, e, crate::gate::PaceKey::kw(k), 1);
        if hs(m, e).bound {
            near(m, "BIND-FRAMES");
            if d < 2.0 {
                near(m, "B-NEAR");
            }
        } else {
            near(m, "R-FRAMES");
            if d < 2.0 {
                near(m, "R-NEAR");
            } else if (3.5..=9.0).contains(&d) {
                near(m, "R-MID");
            }
        }
    }
}

// ---------------------------------------------------------------- the moves' hooks

/// port: HS-PUSH-TO — push E's opponent out to TO m from E over FRAMES (PUSH-APART).
fn push_to(m: &mut Match, e: Entity, to: f32, frames: i64) {
    let o = opp_of(m, e);
    let (p, q) = (pos_of(m, e), pos_of(m, o));
    let d = hypot(p[0] - q[0], p[2] - q[2]);
    if d < to {
        push_apart(m, e, o, to - d, frames);
    }
}

/// port: HS-R-PUSH — SAHARAI's hit: pushed to `*hs-saharai-hit*` m.
pub fn r_push(m: &mut Match, e: Entity) {
    push_to(m, e, m.knobs.hs_saharai_hit, m.knobs.hs_saharai_frames);
    crate::gate::pace(m, e, crate::gate::PaceKey::kw("SAHARAI-HIT"), 1);
}

/// port: HS-R-WA-PUSH — 環 WA's first real hit (:on-land): to `*hs-r-wa-push*` m.
pub fn r_wa_push(m: &mut Match, e: Entity) {
    push_to(m, e, m.knobs.hs_r_wa_push, m.knobs.hs_saharai_frames);
}

/// port: HS-R-TATAKI-PUSH — NS2b 叩's first real hit (:on-land): to `*hs-r-tataki-push*` m.
pub fn r_tataki_push(m: &mut Match, e: Entity) {
    push_to(m, e, m.knobs.hs_r_tataki_push, m.knobs.hs_saharai_frames);
}

/// port: HS-R-J3-PUSH — J3 旋鎖's first real hit (:on-land): to `*hs-r-j3-push*` m.
pub fn r_j3_push(m: &mut Match, e: Entity) {
    push_to(m, e, m.knobs.hs_r_j3_push, m.knobs.ender_push_frames);
    crate::gate::pace(m, e, crate::gate::PaceKey::kw("J3-PUSH"), 1);
}

/// port: HS-B-YOSE — the bind SA HIKIYOSE's frame 0: the chain drags him to `*hs-b-pull-to*` m, wherever he is.
pub fn b_yose(m: &mut Match, e: Entity) {
    pull_opp_to(m, e, m.knobs.hs_b_pull_to, 6);
}

/// port: HS-B-HOOK — KAGIYOSE's first real hit (:on-land): the hook drags him to `*hs-b-pull-to*` m.
pub fn b_hook(m: &mut Match, e: Entity) {
    pull_opp_to(m, e, m.knobs.hs_b_pull_to, 8);
}

/// port: HS-B-DRAG — MATOI's first real hit (:on-land): the wrapped chain drags him 1 m in (not inside `*hs-b-pull-to*`).
pub fn b_drag(m: &mut Match, e: Entity) {
    let to = max_f32(m.knobs.hs_b_pull_to, fighter(m, e).dist - 1.0);
    pull_opp_to(m, e, to, 8);
}

/// port: HS-R-AME-AIM — KUSARI-AME's :tick: the lane aims for its first `*hs-ame-aim*` frames, then it is locked.
pub fn r_ame_aim(m: &mut Match, e: Entity) {
    let f = fighter(m, e);
    let aim = f.sf <= crate::fighter::mv(m, f.mv.expect("KUSARI-AME")).enter as i64 + m.knobs.hs_ame_aim;
    let y = m.transform.get(e).expect("a transform").yaw;
    let st = hs(m, e);
    if aim {
        st.aim_yaw = y;
    } else {
        let a = st.aim_yaw;
        m.transform.get_mut(e).unwrap().yaw = a;
    }
}

/// port: HS-R-LINK-SEG — the ranged route links' :seg-fn: the chain to the victim within `*hs-r-link-reach*` (HS-CHAIN-SEG-TO).
pub fn r_link_seg(m: &mut Match, e: Entity) -> [f32; 7] {
    super::chain::chain_seg_to(m, e, m.knobs.hs_r_link_reach)
}

/// port: HS-B-HOOK-SEG — KAGIYOSE's :seg-fn: the chain to the victim within `*hs-b-hook-reach*` (HS-CHAIN-SEG-TO).
pub fn b_hook_seg(m: &mut Match, e: Entity) -> [f32; 7] {
    super::chain::chain_seg_to(m, e, m.knobs.hs_b_hook_reach)
}
