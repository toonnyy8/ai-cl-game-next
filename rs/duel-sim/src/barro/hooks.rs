//! Lille Barro's base-form hooks (DUEL_LILLE_CORE §12): the pips, pointer 2's flash-step restore, the snipe's hold, the back-slides.
use super::state::{
    br_mut, br_ref, pip_load, pips_load, pips_spend, restores_more_p, restores_p, snipe_level, snipe_move, BACK_3, BACK_6, FS_HIT, FS_SPEND,
    NEAR_M, PIP_DMG, PIP_MAX, SNIPE_MIN,
};
use crate::components::Phase;
use crate::ecs::Entity;
use crate::fighter::{enter_main, fighter, fighter_mut, id_of, kit_of, opp_of, pos_of, set_slide, side_name, turn_to_opp, yaw_of};
use crate::kit::{kit_move, HitCx};
use crate::rules::Res;
use crate::state::Match;

/// His pips now (0..=3): the HUD reads this.
pub fn pips(m: &Match, e: Entity) -> i64 {
    m.gauges.get(e).map_or(0, |g| (g.meter.round() as i64).clamp(0, PIP_MAX))
}

fn set_pips(m: &mut Match, e: Entity, n: i64) {
    m.gauges.get_mut(e).expect("gauges").meter = n.clamp(0, PIP_MAX) as f32;
}

/// `BR-SPEND` (a segment's frame 1): spend a pip if he has one; its damage then carries `PIP_DMG`. At 0 pips: no bonus, no cost.
pub fn spend(m: &mut Match, e: Entity) {
    let (left, spent) = pips_spend(pips(m, e));
    if !spent {
        return;
    }
    set_pips(m, e, left);
    let t = fighter(m, e).cls_t;
    br_mut(m, e).spent_t = Some(t);
    crate::clog!(m, "{} pip spent ({} left)", side_name(m, e), left);
}

/// The landed move's name when it is his own move in play (no hazard).
fn own_move(m: &Match, cx: &HitCx) -> Option<&'static str> {
    let x = cx.mv?;
    (cx.hazard.is_none() && fighter(m, cx.e).mv == Some(id_of(m, x))).then_some(x.name.as_str())
}

/// Did the segment in play spend a pip?
fn spent_p(m: &Match, e: Entity) -> bool {
    br_ref(m, e).and_then(|b| b.spent_t) == Some(fighter(m, e).cls_t)
}

/// `BR-DMG-MULT`: +40 % on a segment that spent a pip.
pub fn dmg_mult(m: &mut Match, cx: &HitCx, _d2: f32) -> f32 {
    if own_move(m, cx).is_some() && spent_p(m, cx.e) { 1.0 + PIP_DMG } else { 1.0 }
}

/// `BR-HIT`: a landed hit of his own move loads pips (pointer 1, the SA) or restores flash step (pointer 2); a miss, a cancel and a
/// hazard do nothing.
pub fn hit(m: &mut Match, cx: &HitCx) {
    let Some(name) = own_move(m, cx) else { return };
    if !matches!(cx.res, Some(Res::Hit | Res::Counter | Res::Blocked)) {
        return;
    }
    let near = fighter(m, cx.e).dist < NEAR_M;
    let n = pip_load(name, near);
    if n > 0 {
        let now = pips_load(pips(m, cx.e), n);
        set_pips(m, cx.e, now);
        crate::clog!(m, "{} pips +{} ({})", side_name(m, cx.e), n, now);
    }
    let fs = if restores_p(name) { FS_HIT } else if restores_more_p(name) && spent_p(m, cx.e) { FS_SPEND } else { 0.0 };
    if fs > 0.0 {
        crate::gauges::pay_gauges(m, cx.e, fs);
    }
}

/// `BR-HASH`: the segment that spent a pip (his state-hash line).
pub fn hash(m: &Match, e: Entity, out: &mut String) {
    use std::fmt::Write;
    let _ = write!(out, " br({})", br_ref(m, e).and_then(|b| b.spent_t).unwrap_or(-1));
}

/// A slide of DIST metres over FRAMES straight away from his opponent.
fn back_slide(m: &mut Match, e: Entity, (dist, frames): (f32, i64)) {
    let (p, q) = (pos_of(m, e), pos_of(m, opp_of(m, e)));
    let (dx, dz) = (p[0] - q[0], p[2] - q[2]);
    let (dx, dz) = if crate::math::hypot(dx, dz) > 1e-3 {
        (dx, dz)
    } else {
        let y = yaw_of(m, e);
        (-crate::math::fwd_x(y), -crate::math::fwd_z(y))
    };
    set_slide(m, e, dist, frames, dx, dz);
}

/// `BR-BACK-3` (TAISHA's frame 1): the 3 m back-slide.
pub fn back_3(m: &mut Match, e: Entity) {
    back_slide(m, e, BACK_3);
}

/// `BR-BACK-6` (HIRENKYAKU's frame 1): the 6 m low back-slide.
pub fn back_6(m: &mut Match, e: Entity) {
    back_slide(m, e, BACK_6);
}

/// `BR-AIM` (the frame before each of SANREN's shots): turn the muzzle on the opponent where he stands now (the shoulder turns).
pub fn aim(m: &mut Match, e: Entity) {
    turn_to_opp(m, e, std::f32::consts::PI); // (a full turn: the whole step, not one frame's 6 degrees)
}

/// `BR-SNIPE-TICK` (the snipe's tick, every Hold-phase step): the SP button let go (the phone: the thumb out of the SP zone) after
/// `SNIPE_MIN` frames fires it, at the level the hold reached; a tap is up long before (R2). The generic hold ends it at 90 f.
pub fn snipe_tick(m: &mut Match, e: Entity) {
    let f = fighter(m, e);
    if f.phase != Some(Phase::Hold) || f.hold < SNIPE_MIN || crate::core_sim::core_held_p(m, e) {
        return;
    }
    fighter_mut(m, e).charge = f.hold;
    snipe_release(m, e);
    if fighter(m, e).phase == Some(Phase::Hold) {
        enter_main(m, e);
    }
}

/// `BR-SNIPE-RELEASE` (the hold's end): level 2 / 3 swap the move in play for its copy (the same frames, 90 / 120 damage, level 3 knocks
/// down) and enter its startup; level 1 is the move itself (the generic hold enters it).
pub fn snipe_release(m: &mut Match, e: Entity) {
    let held = fighter(m, e).hold - 1; // (the step that saw the let-go is not a held one)
    let level = snipe_level(held);
    if level == 1 {
        return;
    }
    let Some(to) = kit_move(m.data, kit_of(m, e), snipe_move(level)).map(|x| id_of(m, x)) else { return };
    let f = fighter_mut(m, e);
    let old = f.mv;
    if f.dead_mv == old {
        f.dead_mv = Some(to);
    }
    f.mv = Some(to);
    enter_main(m, e);
    crate::clog!(m, "{} snipe level {} (held {})", side_name(m, e), level, held);
}
