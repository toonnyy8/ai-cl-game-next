//! Rukia's Shikai `kit::Hooks` (DUEL_RUKIA_CORE §8–§12):
//! - `aw_mult`: ×1.15 awakening gauge fill rate (R11);
//! - `switch_route`: the 6 bespoke Shikai temporary-switch routes (R10, §11.3);
//! - `opp_speed_mult`: ×0.7 walk/run slow when opponent stands inside 月白 circle or is chilled by 氷縛;
//! - `tick` / `reset` / `hit` / `hash`: `Rus` timer lifecycle and frost-hit trigger.
use super::state::{circle_contains, opp_slow_mult, ru_mut, ru_ref, switch_route_name, tick_rus, AW_MULT, FROST_SLOW_FRAMES, TSUKISHIRO_R};
use crate::components::{HzData, MoveId};
use crate::ecs::Entity;
use crate::fighter::{id_of, kit_of, pos_of};
use crate::kit::{kit_move, HitCx};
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

/// `RU-TICK`: advance her `Rus` timers once per sim step.
pub fn tick(m: &mut Match, e: Entity) {
    if let Some(r) = m.rus.get_mut(e) {
        tick_rus(r);
    }
}

/// `RU-RESET`: clear circle, mark and frost slow on a Kikon / Soul Break reset.
pub fn reset(m: &mut Match, e: Entity) {
    if let Some(r) = m.rus.get_mut(e) {
        *r = Default::default();
    }
}

/// `RU-HIT`: if one of Rukia's frost hazards (`RuData.frost != 0`) landed, chill the opponent for `FROST_SLOW_FRAMES`.
pub fn hit(m: &mut Match, cx: &HitCx) {
    let frost = cx
        .hazard
        .and_then(|h| m.hazard_of(h))
        .is_some_and(|hz| matches!(hz.data, HzData::Ru(r) if r.frost != 0));
    if frost {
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
