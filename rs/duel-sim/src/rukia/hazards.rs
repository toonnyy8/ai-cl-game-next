//! Rukia's Shikai hazards and move hooks (DUEL_RUKIA_CORE §11.2, §11.3, §12):
//! - AS1 這縄: pulls the opponent 1.0 m closer on hit (`hainawa_pull`);
//! - 白雷 / 氷縛: thin fast line `Wave` hazard (8 m or 5 m; `byakurai_fire`, `byakurai_back`, `ice_byakurai_fire`);
//! - 蒼火墜: melee cone visual burst (`sokatsui_fx`);
//! - 六杖光牢 / ice rods: delayed ground disc mark (`RuMark`, placed at f2, fires at f18; `rikujo_mark`, `ice_rods_mark`, `ice_rods_shatter`);
//! - 初の舞・月白: persistent ground circle (`RuCircle`, slows ×0.7 inside, stores center in `Rus.circle`) and its pillar (`RuPillar`);
//! - 次の舞・白漣: expanding fan wave (`RuFan`, 0–7 m).
use super::state::{bearing_clamp, ru_mut, ru_ref, CIRCLE_LIFE, RIKUJO_DELAY, TSUKISHIRO_R};
use crate::cl::{expt2, max_f32, round_f32};
use crate::components::{HazardKind, HitWin, HzData, Phase, RuData, Sym};
use crate::ecs::Entity;
use crate::fighter::{ahead, fighter, opp_of, pos_of, pull_opp_to, yaw_of};
use crate::hazards::{spawn_hazard, spawn_look, HzArgs};
use crate::look::Event;
use crate::math::{angle_wrap, f_min, fwd_x, fwd_z};
use crate::state::Match;
use crate::time::STEP;

const RU_FIRE_H: f32 = 3.2;

fn make_hw(m: &Match, dmg: i64, react: Phase, kb: f32, stun: Option<i64>) -> HitWin {
    HitWin {
        from: 0,
        to: 0,
        dmg,
        vols: Default::default(),
        react,
        kb,
        hs: m.knobs.hitstop_heavy,
        chip: None,
        stun,
        guard: None,
        seg: None,
        min: None,
        steal: None,
        flags: Default::default(),
    }
}

/// Destroy any existing live hazard of `kind` owned by `e` (e.g. only one 月白 circle at a time).
fn clear_own_kind(m: &mut Match, e: Entity, kind: HazardKind) {
    m.do_entities(
        |m, h| m.hazard.get(h).is_some_and(|z| z.owner == e && z.kind == Some(kind)),
        |m, h| m.destroy(h),
    );
}

/// `RUKIA-HZ :step` — closes hit window after `hot` active frames (look remains until `life`),
/// and advances expanding `RuFan` waves along their facing.
pub fn hz_step(m: &mut Match, h: Entity) -> bool {
    let arena = m.knobs.arena_radius;
    let Some(z) = m.hazard.get_mut(h) else { return false };
    let (hot, spread) = match z.data {
        HzData::Ru(r) => (r.hot, r.spread),
        _ => (9999, 0.0),
    };
    if z.delay <= 0 && z.age >= hot {
        z.hits_left = 0;
    }
    if z.kind == Some(HazardKind::RuFan) && z.delay <= 0 {
        let d = z.speed * STEP;
        z.x += d * fwd_x(z.yaw);
        z.z += d * fwd_z(z.yaw);
        let frac = f_min(1.0, (z.age + 1) as f32 / (z.life.max(1)) as f32);
        z.size = 0.5 + frac * spread;
        if z.hits_left <= 0 {
            z.life = z.age.min(z.life);
        }
        if expt2(z.x) + expt2(z.z) > expt2(arena + 2.0) {
            z.age = z.life;
        }
    }
    false
}

/// `RUKIA-HZ :touches` — disc for `RuMark` / `RuCircle` / `RuPillar`, expanding box for `RuFan`.
pub fn hz_touches(m: &Match, h: Entity, tx: f32, ty: f32, tz: f32, tr: f32, th: f32) -> bool {
    let z = m.hazard.get(h).unwrap();
    ty <= RU_FIRE_H
        && match z.kind {
            Some(HazardKind::RuFan) => crate::hitvol::obox_cyl_hit_p(z.x, 1.0, z.z, z.yaw, z.size, 0.9, 1.1, tx, ty, tz, tr, th),
            _ => crate::hitvol::cyl_cyl_hit_p(z.x, 0.0, z.z, z.size, RU_FIRE_H, tx, ty, tz, tr, th),
        }
}

/// `RU-HAINAWA-PULL` (`ru-as1` `:on-land`): draws the opponent 1.0 m closer (floor 1.2 m).
pub fn hainawa_pull(m: &mut Match, e: Entity) {
    // R30: an AS1 that burst a frost layer leaps back instead (not while she holds SP for the Kikon follow-up: the rope stays)
    if ru_ref(m, e).is_some_and(|r| r.leap) {
        ru_mut(m, e).leap = false;
        let holding = fighter(m, e).sp_held == crate::components::SpHeld::Held && crate::core_sim::core_held_p(m, e);
        if !holding {
            let o = opp_of(m, e);
            crate::fighter::push_apart(m, o, e, super::state::LEAP_BACK, super::state::LEAP_FRAMES);
            return;
        }
    }
    let to = max_f32(1.2, fighter(m, e).dist - 1.0);
    pull_opp_to(m, e, to, 8);
}

/// Spawn a thin 白雷 `Wave` hazard from `e`.
fn spawn_byakurai(m: &mut Match, e: Entity, yaw: f32, range: f32, dmg: i64, react: Phase, frost: i64) {
    let (x, z) = ahead(m, e, 0.9);
    let speed = 36.0f32;
    let life = round_f32(60.0 * (range / speed)).max(6);
    let args = HzArgs {
        x,
        z,
        yaw,
        speed,
        size: 0.35,
        life,
        hits: 1,
        look: Some(Sym("RU-BYAKURAI-LOOK")),
        hook: Some(Sym("RUKIA-HZ")),
        hw: Some(make_hw(m, dmg, react, 0.0, None)),
        data: HzData::Ru(RuData { hot: life, spread: 0.0, frost }),
        ..HzArgs::default()
    };
    spawn_hazard(m, HazardKind::Wave, e, args);
    m.emit(Event::Sfx { key: "whoosh-light", e });
}

/// `RU-BYAKURAI-FIRE` (`ru-n1a` f20): 8 m thin beam, 50 dmg stagger.
pub fn byakurai_fire(m: &mut Match, e: Entity) {
    spawn_byakurai(m, e, yaw_of(m, e), 8.0, 50, Phase::Stagger, 0);
}

/// `RU-BYAKURAI-THRU` (`ru-sw12a` f16): 5 m thin beam on through him, 20 dmg flinch.
pub fn byakurai_thru(m: &mut Match, e: Entity) {
    spawn_byakurai(m, e, yaw_of(m, e), 5.0, 20, Phase::Flinch, 0);
}

/// `RU-BYAKURAI-BACK` (`ru-sw12c` f18): 5 m thin beam fired back over her shoulder after pass-through, 20 dmg flinch.
pub fn byakurai_back(m: &mut Match, e: Entity) {
    let back = angle_wrap(yaw_of(m, e) + std::f32::consts::PI);
    spawn_byakurai(m, e, back, 5.0, 20, Phase::Flinch, 0);
}

/// `RU-ICE-BYAKURAI-FIRE` (`ru-sw31a` f16): 8 m thin frost beam, 40 dmg stagger + slow ×0.7.
pub fn ice_byakurai_fire(m: &mut Match, e: Entity) {
    spawn_byakurai(m, e, yaw_of(m, e), 8.0, 40, Phase::Stagger, 1);
}

/// `RU-SOKATSUI-FX` (`ru-n1b` / `ru-sw21b`): look-only blue kidō cone burst in front of the palm.
pub fn sokatsui_fx(m: &mut Match, e: Entity) {
    let (x, z) = ahead(m, e, 1.4);
    spawn_look(m, e, Sym("RU-SOKATSUI-LOOK"), Some(x), Some(z), yaw_of(m, e), 2.2, 20, 0, HzData::Nil);
    m.emit(Event::Sfx { key: "whoosh-heavy", e });
}

/// Place a delayed 六杖光牢 disc mark at opponent's current position (clamped 0–7 m).
fn spawn_rikujo(m: &mut Match, e: Entity, delay: i64, dmg: i64, react: Phase, frost: i64) {
    spawn_mark(m, e, delay, 1.1, 7.0, dmg, react, frost);
}

#[allow(clippy::too_many_arguments)]
fn spawn_mark(m: &mut Match, e: Entity, delay: i64, size: f32, far: f32, dmg: i64, react: Phase, frost: i64) {
    let (a, b) = (pos_of(m, e), pos_of(m, opp_of(m, e)));
    let pt = bearing_clamp(a[0], a[2], b[0], b[2], yaw_of(m, e), 0.5, far);
    ru_mut(m, e).mark = Some(pt);
    let args = HzArgs {
        x: pt[0],
        z: pt[1],
        yaw: yaw_of(m, e),
        size,
        life: 26,
        delay,
        hits: 1,
        look: Some(Sym("RU-RIKUJO-LOOK")),
        hook: Some(Sym("RUKIA-HZ")),
        hw: Some(make_hw(m, dmg, react, 0.0, None)),
        data: HzData::Ru(RuData { hot: 4, spread: 0.0, frost }),
        ..HzArgs::default()
    };
    spawn_hazard(m, HazardKind::RuMark, e, args);
}

/// `RU-RIKUJO-MARK` (`ru-n1c` f2): pins where opponent stood at f2, fires at f18 (delay 16), 90 knockdown.
pub fn rikujo_mark(m: &mut Match, e: Entity) {
    spawn_rikujo(m, e, RIKUJO_DELAY, 90, Phase::Knockdown, 0);
}

/// `RU-ICE-RODS-MARK` (`ru-sw31b` f2): delayed ice 六杖光牢 mark (delay 14 -> f16), 60 stagger + frost.
pub fn ice_rods_mark(m: &mut Match, e: Entity) {
    spawn_rikujo(m, e, 14, 60, Phase::Stagger, 1);
}

/// `RU-ICE-RODS-SHATTER` (`ru-sw31c` f16): shatters the ice rods at the marked spot (or opponent clamped 0–7 m), 90 knockdown.
pub fn ice_rods_shatter(m: &mut Match, e: Entity) {
    let pt = ru_ref(m, e).and_then(|r| r.mark).unwrap_or_else(|| {
        let (a, b) = (pos_of(m, e), pos_of(m, opp_of(m, e)));
        bearing_clamp(a[0], a[2], b[0], b[2], yaw_of(m, e), 0.5, 7.0)
    });
    let args = HzArgs {
        x: pt[0],
        z: pt[1],
        yaw: yaw_of(m, e),
        size: 1.5,
        life: 24,
        delay: 0,
        hits: 1,
        look: Some(Sym("RU-PILLAR-LOOK")),
        hook: Some(Sym("RUKIA-HZ")),
        hw: Some(make_hw(m, 90, Phase::Knockdown, 0.0, None)),
        data: HzData::Ru(RuData { hot: 4, spread: 0.0, frost: 1 }),
        ..HzArgs::default()
    };
    spawn_hazard(m, HazardKind::RuPillar, e, args);
    m.emit(Event::Sfx { key: "whoosh-heavy", e });
}

/// `RU-TSUKISHIRO-CIRCLE` (`ru-n3a` f18, `ru-sw13b` f14, `ru-sw23a` f14): draws 月白 circle under foe (0–7 m),
/// deals 20 flinch on placement, slows ×0.7 while inside, and stores center in `Rus.circle`.
pub fn tsukishiro_circle(m: &mut Match, e: Entity) {
    clear_own_kind(m, e, HazardKind::RuCircle);
    let (a, b) = (pos_of(m, e), pos_of(m, opp_of(m, e)));
    let pt = bearing_clamp(a[0], a[2], b[0], b[2], yaw_of(m, e), 0.5, 7.0);
    let r = ru_mut(m, e);
    r.circle = Some(pt);
    r.circle_t = CIRCLE_LIFE;
    let args = HzArgs {
        x: pt[0],
        z: pt[1],
        yaw: yaw_of(m, e),
        size: TSUKISHIRO_R,
        life: CIRCLE_LIFE,
        delay: 0,
        hits: 1,
        look: Some(Sym("RU-TSUKISHIRO-LOOK")),
        hook: Some(Sym("RUKIA-HZ")),
        hw: Some(make_hw(m, 20, Phase::Flinch, 0.0, None)),
        data: HzData::Ru(RuData { hot: 4, spread: 0.0, frost: 0 }),
        ..HzArgs::default()
    };
    spawn_hazard(m, HazardKind::RuCircle, e, args);
    m.emit(Event::Sfx { key: "whoosh-light", e });
}

/// `RU-TSUKISHIRO-CIRCLE-MARK` (`ru-sw23a` f14): places the 月白 circle under the opponent without a separate hit
/// (the spinning slash itself already deals the 30 melee damage).
pub fn tsukishiro_circle_mark(m: &mut Match, e: Entity) {
    clear_own_kind(m, e, HazardKind::RuCircle);
    let (a, b) = (pos_of(m, e), pos_of(m, opp_of(m, e)));
    let pt = bearing_clamp(a[0], a[2], b[0], b[2], yaw_of(m, e), 0.5, 7.0);
    let r = ru_mut(m, e);
    r.circle = Some(pt);
    r.circle_t = CIRCLE_LIFE;
    let args = HzArgs {
        x: pt[0],
        z: pt[1],
        yaw: yaw_of(m, e),
        size: TSUKISHIRO_R,
        life: CIRCLE_LIFE,
        delay: 0,
        hits: 0,
        look: Some(Sym("RU-TSUKISHIRO-LOOK")),
        hook: Some(Sym("RUKIA-HZ")),
        hw: None,
        data: HzData::Ru(RuData { hot: 0, spread: 0.0, frost: 0 }),
        ..HzArgs::default()
    };
    spawn_hazard(m, HazardKind::RuCircle, e, args);
}

/// `RU-TSUKISHIRO-PILLAR` (`ru-n3b` f14, `ru-sw23b` f14): erupts the pillar of light at the circle drawn by `ru-n3a`
/// (falls back to 2.5 m ahead if no circle is active). Whiffs if the opponent left the circle!
pub fn tsukishiro_pillar(m: &mut Match, e: Entity) {
    let pt = ru_ref(m, e).and_then(|r| r.circle).unwrap_or_else(|| {
        let (x, z) = ahead(m, e, 2.5);
        [x, z]
    });
    let args = HzArgs {
        x: pt[0],
        z: pt[1],
        yaw: yaw_of(m, e),
        size: TSUKISHIRO_R,
        life: 28,
        delay: 0,
        hits: 1,
        look: Some(Sym("RU-PILLAR-LOOK")),
        hook: Some(Sym("RUKIA-HZ")),
        hw: Some(make_hw(m, 80, Phase::Stagger, 0.0, None)),
        data: HzData::Ru(RuData { hot: 4, spread: 0.0, frost: 0 }),
        ..HzArgs::default()
    };
    spawn_hazard(m, HazardKind::RuPillar, e, args);
    m.emit(Event::Sfx { key: "whoosh-heavy", e });
}

fn spawn_hakuren(m: &mut Match, e: Entity, dmg: i64) {
    spawn_fan(m, e, dmg, Phase::Knockdown, 6.5);
}

/// A 白漣 fan reaching RANGE m (the spread grows with it, 1.9 m at 6.5).
fn spawn_fan(m: &mut Match, e: Entity, dmg: i64, react: Phase, range: f32) {
    let (x, z) = ahead(m, e, 1.0);
    let speed = 22.0f32;
    let life = round_f32(60.0 * (range / speed)).max(12);
    let args = HzArgs {
        x,
        z,
        yaw: yaw_of(m, e),
        speed,
        size: 0.5,
        life,
        hits: 1,
        look: Some(Sym("RU-HAKUREN-LOOK")),
        hook: Some(Sym("RUKIA-HZ")),
        hw: Some(make_hw(m, dmg, react, 0.0, None)),
        data: HzData::Ru(RuData { hot: life, spread: 1.9 * range / 6.5, frost: 0 }),
        ..HzArgs::default()
    };
    spawn_hazard(m, HazardKind::RuFan, e, args);
    m.emit(Event::Sfx { key: "whoosh-heavy", e });
}

/// `RU-HAKUREN-FIRE` (`ru-n3c` f18): 0–7 m expanding fan wave, 100 knockdown.
pub fn hakuren_fire(m: &mut Match, e: Entity) {
    spawn_hakuren(m, e, 100);
}

/// `RU-SHIRAMAI-PILLAR-WAVE` (`ru-sw13c` f16): 縛月 ender — 月白 pillar (80 stagger) at the circle plus 白漣 wave (60 knockdown).
pub fn shiramai_pillar_wave(m: &mut Match, e: Entity) {
    tsukishiro_pillar(m, e);
    spawn_hakuren(m, e, 60);
}

// ---------------------------------------------------------------- Absolute Zero / the Bankai (§15.2, §16): reach, damage and
// reaction come from the move's own row (`reach`, `params` dmg / react), so the table is tuned in the data.

/// The move E is in, its damage and its reaction.
fn seg(m: &Match, e: Entity) -> (&'static duel_data::Move, i64, Phase) {
    let x = crate::fighter::mv(m, fighter(m, e).mv.expect("a segment of hers"));
    let react = Phase::from_name(x.params.react.as_deref().unwrap_or("flinch")).expect("a row's react");
    (x, i64::from(x.params.dmg.unwrap_or(0)), react)
}

/// Spawn a hazard of KIND centred on her: a disc of radius `reach` (a ground ring, or a pillar).
fn spawn_self_disc(m: &mut Match, e: Entity, kind: HazardKind, look: &'static str) {
    let (x, dmg, react) = seg(m, e);
    let p = pos_of(m, e);
    let args = HzArgs {
        x: p[0],
        z: p[2],
        yaw: yaw_of(m, e),
        size: x.reach,
        life: 28,
        hits: 1,
        look: Some(Sym(look)),
        hook: Some(Sym("RUKIA-HZ")),
        hw: Some(make_hw(m, dmg, react, 0.0, None)),
        data: HzData::Ru(RuData { hot: 4, spread: 0.0, frost: 0 }),
        ..HzArgs::default()
    };
    spawn_hazard(m, kind, e, args);
    m.emit(Event::Sfx { key: "whoosh-heavy", e });
}

/// `RU-LINE` (`ru-z-n2a` f18): a thin fast ground line to the move's reach (the white-beam hazard).
pub fn line_fire(m: &mut Match, e: Entity) {
    let (x, dmg, react) = seg(m, e);
    spawn_byakurai(m, e, yaw_of(m, e), x.reach, dmg, react, 0);
}

/// `RU-MARK` (`ru-z-n2b` / `ru-z-n3c` f2): a frost disc of r 1.5 under the foe (0..reach), firing at the move's S.
pub fn mark_fire(m: &mut Match, e: Entity) {
    let (x, dmg, react) = seg(m, e);
    spawn_mark(m, e, i64::from(x.s) - 2, 1.5, x.reach, dmg, react, 1);
}

/// `RU-RING` (`ru-z-n2c`, `ru-b-n1a`): a ground disc round her of the move's reach.
pub fn ring_fire(m: &mut Match, e: Entity) {
    spawn_self_disc(m, e, HazardKind::RuCircle, "RU-TSUKISHIRO-LOOK");
}

/// `RU-PILLAR-SELF` (`ru-b-n1b`, `ru-b-n1c`): a frost pillar round her of the move's reach.
pub fn pillar_self_fire(m: &mut Match, e: Entity) {
    spawn_self_disc(m, e, HazardKind::RuPillar, "RU-PILLAR-LOOK");
}

/// `RU-FAN` (`ru-b-n2a` / `b` / `c`): the 白漣 fan to the move's reach.
pub fn fan_fire(m: &mut Match, e: Entity) {
    let (x, dmg, react) = seg(m, e);
    spawn_fan(m, e, dmg, react, x.reach);
}
