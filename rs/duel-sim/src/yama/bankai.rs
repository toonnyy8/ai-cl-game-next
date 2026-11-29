//! port: duel/lisp/yama.lisp — the Bankai ZANKA NO TACHI in the sim (lines 801-875; §4, §7.4, §30, §31): the awakening's :enter-hook
//! (heat leaves with the Shikai), the marks (YAMA-MARK!, YAMA-BK-HIT), 西's charged reach and NS1c's garb copy (YAMA-REACH-SWAP), 西's
//! garb level (YAMA-GARB-SET / -SPENT), AS4 (YAMA-AS4-START / -SPENT, YAMA-KIKON-N) and the form's :tick (YAMA-BK-TICK). 南's tower,
//! topple and shatter are his fire (`fire`).
use super::heat::{free_p, part};
use super::state::{as4_konpaku, charge_level, copy_p, garb_copy, mark_add, reach_copy, ys};
use crate::cl::fmt_fixed_f32;
use crate::components::{Cls, Form, HzData};
use crate::ecs::Entity;
use crate::fighter::{fighter, fighter_mut, id_of, move_param, mv, side_name};
use crate::kit::HitCx;
use crate::rules::Res;
use crate::state::Match;

/// port: YAMA-BANKAI-ENTER — the Bankai's :enter-hook (SET-FORM, by the awakening): heat leaves with the Shikai (§3). (The log line's
/// YS attaches his YSS, as the Lisp's, only while the log is on.)
pub fn bankai_enter(m: &mut Match, e: Entity) {
    if m.log_on {
        let marks = ys(m, e).marks;
        let heat = m.gauges.get(e).expect("gauges").meter;
        crate::clog!(m, "{} ZANKA NO TACHI: heat {} -> 0 (marks {marks})", side_name(m, e), fmt_fixed_f32(heat, 1));
    }
    m.gauges.get_mut(e).expect("gauges").meter = 0.0;
}

/// port: YAMA-MARK! — E's AS N landed: its mark (YA-MARK-ADD).
pub fn mark_bang(m: &mut Match, e: Entity, n: i64) {
    let s = ys(m, e);
    let mk = mark_add(s.marks, n);
    if mk != s.marks {
        s.marks = mk;
        crate::clog!(m, "{} MARK {} (marks {mk})", side_name(m, e), ["", "EAST", "WEST", "SOUTH"][n as usize]);
    }
}

/// port: YAMA-BK-HIT — the Bankai's KIT-HOOK :hit: a real hit of an AS segment (or of the hazard it fired) gives its :mark (a cancel, a
/// block or the Kikon's follow-up strike gives none; AS4 has no mark). A hit of 西's charged string logs its x, reach and distance.
pub fn bk_hit(m: &mut Match, cx: &HitCx) {
    if !matches!(cx.res, Some(Res::Hit | Res::Counter)) {
        return;
    }
    let att = cx.e;
    let f = fighter(m, att);
    if let Some(x) = cx.mv
        && cx.hazard.is_none()
        && charge_level(f.charge_mult) > 0
    {
        crate::clog!(
            m,
            "{} WEST charge x{}: {} reach {} at {} m",
            side_name(m, att),
            fmt_fixed_f32(f.charge_mult, 1),
            x.name.to_uppercase(),
            fmt_fixed_f32(x.reach, 2),
            fmt_fixed_f32(f.dist, 2)
        );
    }
    let x = cx.mv.map(|x| id_of(m, x));
    let Some((cls, _)) = part(m, att, x, cx.hazard) else { return };
    if cls != Cls::As || fighter(m, att).form != Form::Bankai {
        return;
    }
    let n = match cx.hazard {
        Some(h) => match m.hazard_of(h).expect("a hazard of the hit").data {
            HzData::Ya(d) => d.mark(),
            _ => None,
        },
        None => cx.mv.and_then(|x| x.params.mark).map(i64::from),
    };
    if let Some(n) = n {
        mark_bang(m, att, n);
    }
}

/// port: YAMA-REACH-SWAP — 西's charged string: while E carries a charge (YA-CHARGE-LEVEL of FIGHTER-CHARGE-MULT), a move of
/// `*ya-reach-moves*` in play is swapped for its copy at the level's reach (a cancel's dead mark follows it); NS1c the same way by 西's
/// garb level (`*ya-garb-copies*`). Every live step; YS attaches. 0 B: the copy is looked up only when the move in play is not it.
pub fn reach_swap(m: &mut Match, e: Entity) {
    let g = ys(m, e).garb;
    let f = fighter(m, e);
    let Some(cur) = f.mv.map(|id| mv(m, id)) else { return };
    let lv = charge_level(f.charge_mult);
    let (table, lv) = if lv > 0 && m.knobs.ya_reach_moves.has(&cur.name) {
        ("var/ya-reach-copies/", lv)
    } else if g > 0 && cur.name == "ya-e-n1c" {
        ("var/ya-garb-copies/", g)
    } else {
        return;
    };
    if copy_p(cur, table, &cur.name, lv) {
        return; // (already the copy: EQ to MV)
    }
    let c = if table == "var/ya-garb-copies/" { garb_copy(m.data, lv) } else { reach_copy(m.data, &m.knobs, &cur.name, lv) };
    let Some(c) = c else { return };
    let (old, new) = (id_of(m, cur), id_of(m, c));
    let f = fighter_mut(m, e);
    if f.dead_mv == Some(old) {
        f.dead_mv = Some(new);
    }
    f.mv = Some(new);
}

/// port: YAMA-BK-TICK — the Bankai's KIT-HOOK :tick (live sim steps only): 西's charged reach and NS1c's garb copy, the marks spent at
/// his neutral after AS4, 西's garb level cleared at his neutral.
pub fn bk_tick(m: &mut Match, e: Entity) {
    reach_swap(m, e);
    as4_spent(m, e);
    garb_spent(m, e);
}

/// port: YAMA-GARB-SET — 西 NSa / NSb's S (on-frame): 西's garb level := the higher of it and the move's :garb, kept until his next
/// neutral.
pub fn garb_set(m: &mut Match, e: Entity) {
    let want = move_param(m, e).garb.map_or(0, i64::from);
    let s = ys(m, e);
    let (g0, g) = (s.garb, s.garb.max(want));
    if g != g0 {
        crate::clog!(m, "{} GARB {g0} -> {g}", side_name(m, e));
        ys(m, e).garb = g;
    }
}

/// port: YAMA-GARB-SPENT — at E's next neutral (YAMA-FREE-P) 西's garb level clears.
pub fn garb_spent(m: &mut Match, e: Entity) {
    let g = ys(m, e).garb;
    if g > 0 && free_p(m, e) {
        crate::clog!(m, "{} GARB {g} -> 0 (neutral)", side_name(m, e));
        ys(m, e).garb = 0;
    }
}

/// port: YAMA-AS4-START — AS4's frame 0: AS4 is used (the next neutral clears the marks).
pub fn as4_start(m: &mut Match, e: Entity) {
    ys(m, e).as4 = true;
}

/// port: YAMA-AS4-SPENT — at E's first neutral after AS4 the marks clear.
pub fn as4_spent(m: &mut Match, e: Entity) {
    if ys(m, e).as4 && free_p(m, e) {
        ys(m, e).as4 = false;
        let mk = ys(m, e).marks;
        crate::clog!(m, "{} AS4 spent: marks {mk} -> 0", side_name(m, e));
        ys(m, e).marks = 0;
    }
}

/// port: YAMA-KIKON-N — KIT-HOOK :kikon-n (CORE-SET-KIKON-N!): a Kikon off AS4 takes YA-AS4-KONPAKU by the marks held; else the
/// profile's N.
pub fn kikon_n(m: &mut Match, att: Entity, n: i64) -> i64 {
    match fighter(m, att).mv.map(|id| mv(m, id)) {
        Some(x) if x.params.as4 => {
            let marks = ys(m, att).marks;
            as4_konpaku(&m.knobs, marks, n)
        }
        _ => n,
    }
}
