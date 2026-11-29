//! port: duel/lisp/yama.lisp — heat and 爆炎 in the sim (lines 479-502, 531-636; §3, §7.4): the NS segment's spend and frozen x
//! (YAMA-NS-START, YAMA-SEG-X), his :dmg-mult, the gains of a hit or a cancel (YAMA-HIT, YAMA-CANCEL), a cancelled segment's refund, 爆炎's
//! cancel burn, its decay and drain and the form change at his next neutral (YAMA-TICK, YAMA-BLAZE-IN!). Heat is the kit meter
//! (GAUGES-METER); his own state is YSS.
use super::state::{as4_x, blaze_decay, burn_amount, form_next, gains_p, garb_x, heat_gain, heat_refund, ns_spend, ys, yss};
use crate::cl::fmt_fixed_f32;
use crate::components::{Cls, Form, HzData, MoveId, State};
use crate::ecs::Entity;
use crate::fighter::{fighter, fighter_mut, id_of, kit_of, mv, side_name};
use crate::kit::{mv_sp_damage, HitCx};
use crate::look::Event;
use crate::rules::Res;
use crate::state::Match;
use duel_data::Move;

/// port: YAMA-SEG-X — the damage x a segment of E's (MV) carries, frozen when it started: his heat boost while MV is the NS segment the
/// boost was stored for, else 1.0. (YSS read, never attached.)
pub fn seg_x(m: &Match, e: Entity, x: Option<&Move>) -> f32 {
    let Some(s) = yss(m, e) else { return 1.0 };
    let f = fighter(m, e);
    match x {
        Some(x) if f.mv == Some(id_of(m, x)) && s.seg_t == f.cls_t => s.x,
        _ => 1.0,
    }
}

/// port: YAMA-DMG-MULT — KIT-HOOK :dmg-mult: a hazard's segment x as frozen at its fire frame (its data :x), else his own move's
/// (YAMA-SEG-X); AS4's x by the marks held (§31); 東's NS segments x 西's garb level (`*ya-garb-moves*`, 2026-11-23).
pub fn dmg_mult(m: &mut Match, cx: &HitCx, _d2: f32) -> f32 {
    let att = cx.e;
    if let Some(h) = cx.hazard {
        return match m.hazard_of(h).map(|z| z.data) {
            Some(HzData::Ya(d)) => d.x(),
            _ => 1.0,
        };
    }
    match cx.mv {
        Some(x) if x.params.as4 => {
            let marks = ys(m, att).marks;
            as4_x(&m.knobs, marks)
        }
        Some(x) if m.knobs.ya_garb_moves.has(&x.name) => {
            let sx = seg_x(m, att, Some(x));
            let g = ys(m, att).garb;
            sx * garb_x(&m.knobs, g)
        }
        x => seg_x(m, att, x),
    }
}

/// port: YAMA-NS-START — every NS segment's frame 0 (:on-frame): the heat it spends and the damage x it carries, frozen now (YA-NS-SPEND).
/// A copy of an NS segment played as an AS (AS2b, AS3c) spends nothing.
pub fn ns_start(m: &mut Match, e: Entity) {
    let f = fighter(m, e);
    if f.cls != Some(Cls::Ns) {
        return;
    }
    let (cls_t, blaze) = (f.cls_t, f.form == Form::Blaze);
    let x = mv(m, f.mv.expect("an NS segment's move"));
    let heat = m.gauges.get(e).expect("gauges").meter;
    let (paid, sx) = ns_spend(&m.knobs, heat, mv_sp_damage(x) > 0, blaze);
    m.gauges.get_mut(e).unwrap().meter = heat - paid;
    let s = ys(m, e);
    (s.seg_t, s.paid, s.x, s.back) = (cls_t, paid, sx, false);
    crate::clog!(
        m,
        "{} HEAT {} spends {} x{} (heat {})",
        side_name(m, e),
        x.name.to_uppercase(),
        fmt_fixed_f32(paid, 1),
        fmt_fixed_f32(sx, 2),
        fmt_fixed_f32(heat - paid, 1)
    );
}

/// port: YAMA-PART — the class and start tick of E's part in a hit or a cancel: his hazard HZ (the segment that fired it), or his own
/// move MV while he is in it (not the Kikon's follow-up strike); None when neither, or the part has no class.
pub(super) fn part(m: &Match, e: Entity, x: Option<MoveId>, hz: Option<Entity>) -> Option<(Cls, i64)> {
    if let Some(h) = hz {
        let z = m.hazard_of(h).expect("a hazard of the hit");
        return z.cls.map(|c| (c, z.sp_src));
    }
    let f = fighter(m, e);
    match x {
        Some(id) if f.mv == Some(id) && !f.follow => f.cls.map(|c| (c, f.cls_t)),
        _ => None,
    }
}

/// port: YAMA-HEAT-GAIN! — E's move or segment of class CLS started on TICK hit or took part in a cancel (WHY): its heat, once, in the
/// Shikai only, never during his burst.
fn heat_gain_bang(m: &mut Match, e: Entity, cls: Cls, tick: i64, why: &str) {
    let gain_t = ys(m, e).gain_t;
    let (form, burst) = (fighter(m, e).form, m.gauges.get(e).expect("gauges").burst);
    if form != Form::Base || burst.is_some() || !gains_p(&m.knobs, Some(cls)) || tick == gain_t {
        return;
    }
    // ponytail: one guard (the last gainer); a segment's hazard hitting after a later one gained could add twice (as the Lisp)
    let h0 = m.gauges.get(e).unwrap().meter;
    let h1 = heat_gain(&m.knobs, h0, Some(cls));
    ys(m, e).gain_t = tick;
    m.gauges.get_mut(e).unwrap().meter = h1;
    crate::clog!(
        m,
        "{} HEAT +{} {} {} (heat {})",
        side_name(m, e),
        fmt_fixed_f32(h1 - h0, 1),
        cls.name().to_lowercase(),
        why,
        fmt_fixed_f32(h1, 1)
    );
}

/// port: YAMA-HIT — KIT-HOOK :hit (the end of APPLY-HIT): a real hit of his NA / SA / AS adds its heat (Y1).
pub fn hit(m: &mut Match, cx: &HitCx) {
    if !matches!(cx.res, Some(Res::Hit | Res::Counter)) {
        return;
    }
    let x = cx.mv.map(|x| id_of(m, x));
    if let Some((cls, tick)) = part(m, cx.e, x, cx.hazard) {
        heat_gain_bang(m, cx.e, cls, tick, "hit");
    }
}

/// port: YAMA-CANCEL — KIT-HOOK :cancel (CORE-CANCEL-HOOK!): his move MV or hazard HZ took part in a cancel with OTHER. An NA / SA / AS
/// adds its heat; a cancelled NS segment gets back the heat it paid, once; in 爆炎 OTHER is burnt (Y10).
pub fn cancel(m: &mut Match, e: Entity, other: Entity, x: Option<MoveId>, hz: Option<Entity>) {
    let Some((cls, tick)) = part(m, e, x, hz) else { return };
    heat_gain_bang(m, e, cls, tick, "cancel");
    if cls == Cls::Ns {
        heat_back(m, e, tick, hz);
    }
    if fighter(m, e).form == Form::Blaze {
        burn_bang(m, e, other, x, hz);
    }
}

/// port: YAMA-SEG-HEAT — the heat E's NS segment in play paid and has not got back (0 for any other move): what a hazard it fires
/// carries for its refund.
pub fn seg_heat(m: &Match, e: Entity) -> f32 {
    let f = fighter(m, e);
    match yss(m, e) {
        Some(s) if f.cls == Some(Cls::Ns) && s.seg_t == f.cls_t && !s.back => s.paid,
        _ => 0.0,
    }
}

/// port: YAMA-HEAT-BACK! — a cancelled NS segment (started on TICK) gets back the heat it paid, once: through its hazard HZ's own copy
/// (data :heat, zeroed), else the segment's while it is the one in play. Either way the other path is closed: the segment marked BACK,
/// its live hazards' copies zeroed.
fn heat_back(m: &mut Match, e: Entity, tick: i64, hz: Option<Entity>) {
    let s = ys(m, e);
    let (seg_t, back, spaid) = (s.seg_t, s.back, s.paid);
    let paid = match hz {
        Some(h) => match m.hazard_of(h).expect("a hazard of the cancel").data {
            HzData::Ya(d) => d.heat(),
            _ => 0.0,
        },
        None if tick == seg_t && !back => spaid,
        None => 0.0,
    };
    if paid <= 0.0 {
        return;
    }
    if tick == seg_t {
        ys(m, e).back = true;
    }
    if let Some(HzData::Ya(d)) = hz.and_then(|h| m.hazard_of_mut(h)).map(|z| &mut z.data) {
        d.set_heat(0.0);
    }
    m.do_entities(|m, x| m.hazard.has(x), |m, x| {
        let z = m.hazard.get_mut(x).unwrap();
        if let HzData::Ya(d) = &mut z.data
            && z.owner == e
            && z.sp_src == tick
        {
            d.set_heat(0.0);
        }
    });
    let g = m.gauges.get_mut(e).unwrap();
    g.meter = heat_refund(&m.knobs, g.meter, paid);
    let h = g.meter;
    crate::clog!(m, "{} HEAT refund {} (heat {})", side_name(m, e), fmt_fixed_f32(paid, 1), fmt_fixed_f32(h, 1));
}

/// port: YAMA-BURN! — 爆炎's cancel burn (Y10): OTHER loses YA-BURN-AMOUNT of E's cancelled part's base damage (a hazard's hit, else the
/// move's MV-SP-DAMAGE), his Reishi never below 1; once a step.
fn burn_bang(m: &mut Match, e: Entity, other: Entity, x: Option<MoveId>, hz: Option<Entity>) {
    let t = m.match_tick;
    if ys(m, e).burn_t == t {
        return;
    }
    let base = match (hz, x) {
        (Some(h), _) => m.hazard_of(h).expect("a hazard of the cancel").hw.map_or(0, |w| w.dmg),
        (None, Some(id)) => mv_sp_damage(mv(m, id)),
        (None, None) => 0,
    };
    let n = burn_amount(&m.knobs, base);
    ys(m, e).burn_t = t;
    let g = m.gauges.get_mut(other).expect("gauges");
    let r0 = g.reishi;
    g.reishi = crate::rules::burn(r0, n);
    let r1 = g.reishi;
    m.emit(Event::Sfx { key: "explode", e: other }); // look: emit :sfx :explode
    crate::clog!(m, "{} GOKUEN BURN {n} (base {base}) on {}: reishi {r0} -> {r1}", side_name(m, e), side_name(m, other));
}

/// port: YAMA-FREE-P — can E act (neutral, guarding or running, no input lock)? A form change waits for it.
pub fn free_p(m: &Match, e: Entity) -> bool {
    let f = fighter(m, e);
    matches!(f.state, State::Idle | State::Guard | State::Run) && f.lock == 0
}

/// port: YAMA-TICK — KIT-HOOK :tick (GAUGE-SYSTEM: live sim steps only): in 爆炎 outside its entry pose the heat decays and the Reishi
/// drains (the form's :burn, never below 1: Y4); then the form change due at his next neutral (YA-FORM-NEXT).
pub fn tick(m: &mut Match, e: Entity) {
    let f = fighter(m, e);
    // (EQ to (find-move :ya-blaze-in): the one move of that name)
    if f.form == Form::Blaze && f.mv.is_none_or(|id| mv(m, id).name != "ya-blaze-in") {
        let burn = kit_of(m, e).burn;
        let k = &m.knobs;
        let g = m.gauges.get_mut(e).expect("gauges");
        g.meter = blaze_decay(k, g.meter);
        let r0 = g.reishi;
        g.reishi = crate::rules::burn(r0, crate::rules::burn_amount(g.reishi_max, burn, g.burn_step));
        g.burn_step += 1;
        if !r0.le(1) && g.reishi == 1 {
            crate::clog!(m, "{} GOKUEN drain held at reishi 1", side_name(m, e));
        }
    }
    let (form, heat) = (fighter(m, e).form, m.gauges.get(e).expect("gauges").meter);
    match form_next(&m.knobs, form, heat, free_p(m, e)) {
        Some(Form::Blaze) => blaze_in(m, e),
        Some(_) => {
            if !crate::gauges::set_form(m, e, Form::Base) {
                return;
            }
            m.gauges.get_mut(e).unwrap().meter = 0.0;
            crate::clog!(m, "{} GOKUEN over: the Shikai, heat 0", side_name(m, e));
        }
        None => {}
    }
}

/// port: YAMA-BLAZE-IN! — heat at the top and he is free: 爆炎, heat full, the entry pose (`*ya-blaze-in-frames*` invulnerable; the decay
/// and the drain wait for its end).
fn blaze_in(m: &mut Match, e: Entity) {
    if !crate::gauges::set_form(m, e, Form::Blaze) {
        return;
    }
    m.gauges.get_mut(e).unwrap().meter = m.knobs.ya_heat_max;
    let pose = crate::kit::find_move(m.data, "ya-blaze-in").expect("the entry pose");
    let id = id_of(m, pose);
    crate::fighter::start_move(m, e, id, None);
    let n = m.knobs.ya_blaze_in_frames;
    fighter_mut(m, e).invuln = n;
    m.emit(Event::Hellfire { e }); // look: emit :hellfire
    crate::clog!(m, "{} GOKUEN: the entry pose, invulnerable {n} f", side_name(m, e));
}
