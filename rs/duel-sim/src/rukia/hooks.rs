//! Rukia's Shikai `kit::Hooks` (DUEL_RUKIA_CORE §8–§12):
//! - `aw_mult`: ×1.15 awakening gauge fill rate (R11);
//! - `switch_route`: the 6 bespoke Shikai temporary-switch routes (R10, §11.3);
//! - `opp_speed_mult`: ×0.7 walk/run slow when opponent stands inside 月白 circle or is chilled by 氷縛;
//! - `tick` / `reset` / `hit` / `hash`: `Rus` timer lifecycle and frost-hit trigger.
use super::state::{
    circle_contains, cold_after, tell_frame, TELL_MAX, kikon_n_for, opp_slow_mult, ru_mut, ru_ref, sp_mult, switch_route_name, tick_rus, AW_MULT, BANKAI_INVULN, COLD_MAX,
    COOL_AS, COOL_SWITCH, FROST_MELEE, FROST_SLOW_FRAMES, TSUKISHIRO_R,
};
use crate::components::{Button, Cls, Form, HzData, MoveId, Phase, State};
use crate::look::LookEvent;
use crate::vpad::Mod;
use crate::ecs::Entity;
use crate::fighter::{fighter, fighter_mut, id_of, kit_of, pos_of};
use crate::kit::{kit_move, HitCx};
use crate::rules::Res;
use crate::state::Match;

/// `RU-AW-MULT`: R11 awakening gauge fill speed ×1.15.
pub fn aw_mult(_m: &Match, _e: Entity) -> f32 {
    AW_MULT
}

/// `RU-SWITCH-ROUTE`: R10 temporary pointer switch `from -> to` returns Rukia's bespoke Shikai route opener.
pub fn switch_route(m: &Match, e: Entity, from: i64, to: i64) -> Option<MoveId> {
    let name = switch_route_name(from, to)?;
    kit_move(m.data, kit_of(m, e), name).map(|mv| id_of(m, mv))
}

/// `RU-OPP-SPEED-MULT`: ×0.7 when opponent is chilled by 氷縛 or standing inside her active 月白 circle.
pub fn opp_speed_mult(m: &Match, owner: Entity, target: Entity) -> f32 {
    let Some(r) = ru_ref(m, owner) else { return 1.0 };
    let in_circle = r.circle.is_some_and(|c| {
        let q = pos_of(m, target);
        circle_contains(c, TSUKISHIRO_R, q[0], q[2])
    });
    opp_slow_mult(r.slow_t, in_circle)
}

/// Is J held now (the key, the pad's finger resting in the attack zone on the phone)?
fn j_held_p(m: &Match, e: Entity) -> bool {
    m.pilot.get(e).is_some_and(|p| p.vpad.down(Button::Quick as usize)) || (m.settings.one_hand && e == m.p1 && m.thumb.atk)
}

/// `RU-TELL` (R19, R23-R25; tick of ru-z-j1..j5): at the tell frame, while J is down, hold the move there (the frame counter put back, the
/// slide stopped, the clip's speed 0) for up to `TELL_MAX` frames; the release, or the cap, strikes. Held, a Step cancels it. No reward
/// for the hold; she is plain startup, so a hit ends it. A tap is up before the tell frame and never freezes.
pub fn tell(m: &mut Match, e: Entity) {
    let f = fighter(m, e);
    let Some(id) = f.mv else { return };
    let mvd = crate::fighter::mv(m, id);
    if f.phase != Some(Phase::Main) || f.sf != tell_frame(mvd.s as i64) {
        return;
    }
    let hold = f.hold;
    let held = hold < TELL_MAX && j_held_p(m, e);
    if held || hold > 0 {
        let step = m.pilot.get(e).is_some_and(|p| p.vpad.command_pressed_p(Button::Step as usize, Mod::No));
        if step {
            m.pilot.get_mut(e).unwrap().vpad.consume(Button::Step as usize);
            fighter_mut(m, e).hold = 0;
            crate::fighter::try_command(m, e, crate::fighter::Cmd::Step, Some(Button::Step));
            return;
        }
    }
    if held {
        let f = fighter_mut(m, e);
        f.hold += 1;
        f.sf -= 1;
        let first = f.hold == 1;
        m.motion.get_mut(e).unwrap().vel = [0.0; 3];
        if first {
            m.look(LookEvent::AnimSpeed { e, speed: 0.0 });
        }
    } else if hold > 0 {
        fighter_mut(m, e).hold = 0;
        m.look(LookEvent::AnimSpeed { e, speed: mvd.clip_speed });
    }
}

/// `RU-TICK`: advance her `Rus` timers once per sim step; in absolute zero, the cold gauge (§15.1).
pub fn tick(m: &mut Match, e: Entity) {
    if let Some(r) = m.rus.get_mut(e) {
        tick_rus(r);
    }
    if fighter(m, e).form == Form::Zero {
        cold_tick(m, e);
    }
}

/// Cooling and warming by the SP segment that started since the last step, read off her own state (no shared hook): an AS that wrote
/// another pointer, or the first segment of a temporary switch, cools; every paid segment warms. Then the Bankai if the gauge is full.
/// (ponytail: seen once a step, so two segments in one step would count as one; the core starts one a step at most.)
fn cold_tick(m: &mut Match, e: Entity) {
    let f = fighter(m, e);
    let (cls, cls_t, ptr, tmp, paid) = (f.cls, f.cls_t, f.ptr, f.tmp, f.sp_cost > 0.0);
    let r = ru_mut(m, e);
    let started = matches!(cls, Some(Cls::Ns | Cls::As)) && r.seg != Some(cls_t);
    let cool = match cls {
        Some(Cls::As) if started && r.ptr != 0 && ptr != r.ptr => COOL_AS,
        Some(Cls::Ns) if started && tmp > 0 && r.tmp == 0 => COOL_SWITCH,
        _ => 0.0,
    };
    if started {
        r.seg = Some(cls_t);
    }
    (r.ptr, r.tmp) = (ptr, tmp);
    let g = m.gauges.get_mut(e).expect("gauges");
    if started {
        g.meter = cold_after(g.meter, cool, paid);
    }
    if g.meter >= COLD_MAX && free_p(m, e) && (ru_ref(m, e).is_some_and(|r| r.hakka_seen) || opp_free_p(m, e)) {
        bankai_in(m, e);
    }
}

/// Is her opponent grounded and out of hitstun, knockdown and any move (neutral, guarding or running)? The first Bankai's release
/// waits for it so the cinematic never erases her combo's launch or knockdown (R21).
fn opp_free_p(m: &Match, e: Entity) -> bool {
    let o = crate::fighter::opp_of(m, e);
    matches!(fighter(m, o).state, State::Idle | State::Guard | State::Run) && pos_of(m, o)[1] <= 0.0
}

/// Can she act (neutral, guarding or running, no input lock)? The Bankai waits for it (as Yamamoto's 爆炎).
fn free_p(m: &Match, e: Entity) -> bool {
    let f = fighter(m, e);
    matches!(f.state, State::Idle | State::Guard | State::Run) && f.lock == 0
}

/// The cold gauge is full and she is free: the Bankai, the gauge pinned. The first one of a match plays the release cinematic
/// (R21, `RU-HAKKA-CINE`, the 10 s starts after it: the match is paused inside); later ones the 23 f entry pose, invulnerable (R22).
pub fn bankai_in(m: &mut Match, e: Entity) {
    if ru_ref(m, e).is_some_and(|r| r.hakka_seen) {
        return bankai_pose(m, e);
    }
    release_cine(m, e);
}

/// R21: the Bankai through its release cinematic (debug 85009 plays it at any time), both fighters idle after it.
pub fn release_cine(m: &mut Match, e: Entity) {
    crate::gauges::set_form(m, e, Form::Bankai);
    m.gauges.get_mut(e).unwrap().meter = COLD_MAX;
    ru_mut(m, e).hakka_seen = true;
    crate::gauges::start_kit_cine(m, e, "RU-HAKKA-CINE");
    crate::clog!(m, "{} HAKKA NO TOGAME: the release cinematic", crate::fighter::side_name(m, e));
}

/// R22: the Bankai's short entry (the second time in a match).
fn bankai_pose(m: &mut Match, e: Entity) {
    crate::gauges::set_form(m, e, Form::Bankai);
    m.gauges.get_mut(e).unwrap().meter = COLD_MAX;
    let pose = crate::kit::find_move(m.data, "ru-hakka-in").expect("the entry pose");
    let id = id_of(m, pose);
    crate::fighter::start_move(m, e, id, None);
    fighter_mut(m, e).invuln = BANKAI_INVULN;
    crate::clog!(m, "{} HAKKA NO TOGAME: the entry pose, invulnerable {BANKAI_INVULN} f", crate::fighter::side_name(m, e));
}

/// `RU-BANKAI-EXIT` (the Bankai's exit hook): back in absolute zero at cold 0, however it ended (R7, R12: no cost).
pub fn bankai_exit(m: &mut Match, e: Entity) {
    m.gauges.get_mut(e).unwrap().meter = 0.0;
}

/// `RU-RESET`: clear circle, mark and frost slow on a Kikon / Soul Break reset. In the Bankai, a reset after HER Kikon (her
/// `Gauges.kikons` rose since the last one) ends it: absolute zero at cold 0, at the reset, so never inside the cinematic (R7).
pub fn reset(m: &mut Match, e: Entity) {
    let kikons = m.gauges.get(e).map_or(0, |g| g.kikons);
    let hers = m.rus.get(e).is_some_and(|r| kikons > r.kikons);
    let r = ru_mut(m, e);
    *r = super::state::Rus { ptr: r.ptr, kikons, hakka_seen: r.hakka_seen, ..Default::default() };
    if hers && fighter(m, e).form == Form::Bankai {
        crate::gauges::set_form(m, e, Form::Zero);
    }
}

/// `RU-DMG-MULT` (absolute zero, the Bankai): her SP's damage x, by the rung or the Bankai, for an NS / AS segment or a hazard one fired.
pub fn dmg_mult(m: &mut Match, cx: &HitCx, _d2: f32) -> f32 {
    let f = fighter(m, cx.e);
    let sp = match cx.hazard {
        Some(h) => m.hazard_of(h).is_some_and(|z| matches!(z.cls, Some(Cls::Ns | Cls::As))),
        None => cx.mv.is_some_and(|x| f.mv == Some(id_of(m, x)) && matches!(f.cls, Some(Cls::Ns | Cls::As)) && !f.follow),
    };
    if !sp {
        return 1.0;
    }
    sp_mult(f.form == Form::Bankai, m.gauges.get(cx.e).map_or(0.0, |g| g.meter))
}

/// `RU-KIKON-N`: +1 Konpaku from rung 2 in absolute zero (the Bankai's 4 is data), capped at 5.
pub fn kikon_n(m: &mut Match, e: Entity, n: i64) -> i64 {
    kikon_n_for(fighter(m, e).form == Form::Bankai, m.gauges.get(e).map_or(0.0, |g| g.meter), n)
}

/// `RU-HIT`: if one of Rukia's frost hazards (`RuData.frost != 0`) landed, chill the opponent for `FROST_SLOW_FRAMES`.
pub fn hit(m: &mut Match, cx: &HitCx) {
    let frost = cx
        .hazard
        .and_then(|h| m.hazard_of(h))
        .is_some_and(|hz| matches!(hz.data, HzData::Ru(r) if r.frost != 0));
    let melee = matches!(cx.res, Some(Res::Hit | Res::Counter))
        && cx.hazard.is_none()
        && cx.mv.is_some_and(|x| FROST_MELEE.contains(&x.name.as_str()) && fighter(m, cx.e).mv == Some(id_of(m, x)));
    if frost || melee {
        ru_mut(m, cx.e).slow_t = FROST_SLOW_FRAMES;
    }
}

/// `RU-HASH`: include Rukia's active `Rus` state in her state-hash line (Rukia only).
pub fn hash(m: &Match, e: Entity, out: &mut String) {
    if let Some(r) = ru_ref(m, e) {
        use std::fmt::Write;
        let _ = write!(out, " ru({},{})", r.circle_t, r.slow_t);
    }
}
