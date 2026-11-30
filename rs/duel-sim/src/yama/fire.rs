//! port: duel/lisp/yama.lisp — his fire (lines 639-740): hazards spawned by his moves' :on-frame / :on-land hooks, judged with the class
//! of the segment that fired them (SPAWN-HAZARD freezes its class, SP scale and start tick at the fire frame): the generic :wave (NS1a /
//! NS1c), and his own kinds through YAMA-HZ: :ya-col (a column at a point, NS1b, ENNETSU), :ya-ring (the burning ring, one at a time),
//! :ya-dome (the walls closed on the ring), :ya-fall (南's topple's line); the Bankai's 南: :ya-tower (the hitless tower, its data
//! `YaData::Tower`), YAMA-TOWER-FIRE / -TOPPLE-FIRE / -SHATTER-FIRE (lines 742-798). NADEGIRI's split and the shatter's heap are
//! look-only hazards.
use super::heat::{seg_heat, seg_x};
use super::state::{bearing_point, garb_size, garb_x, ring_touch_p, topple_dir, tower_height, ys};
use crate::cl::{expt2, fmt_fixed_f32, round_f32};
use crate::components::{HazardKind, HitWin, HzData, Phase, Sym, YaData};
use crate::ecs::Entity;
use crate::fighter::{ahead, fighter, move_param, mv, opp_of, pos_of, side_name, yaw_of};
use crate::hazards::{hazard_target, spawn_hazard, spawn_look, HzArgs};
use crate::look::Event;
use crate::state::Match;

/// port: YAMA-FIRE-HW — the HITWIN of his fire: DMG, REACT, the move's :kb and :stun, a heavy hitstop; the move's :keep-bind as its flag.
fn fire_hw(m: &Match, e: Entity, dmg: i32, react: &str) -> HitWin {
    let p = move_param(m, e);
    HitWin {
        from: 0,
        to: 0,
        dmg: dmg as i64,
        vols: Default::default(),
        react: Phase::from_name(react).unwrap_or_else(|| panic!("a fire's react {react}")),
        kb: p.kb.unwrap_or(0.0),
        hs: m.knobs.hitstop_heavy,
        chip: None,
        stun: p.stun.map(i64::from),
        guard: None,
        seg: None,
        min: None,
        steal: None,
        flags: if p.keep_bind { [Sym(":KEEP-BIND")].into_iter().collect() } else { Default::default() },
    }
}

/// The current move's :dmg / :react, the keys every fire reads.
fn dmg_react(m: &Match, e: Entity, key_dmg: Option<i32>) -> HitWin {
    let p = move_param(m, e);
    fire_hw(m, e, key_dmg.expect("a fire's :dmg"), p.react.as_deref().expect("a fire's :react"))
}

/// YAMA-FIRE's keys (its defaults written out by each caller).
pub struct Fire {
    pub size: f32,
    pub life: i64,
    pub delay: i64,
    pub hits: i64,
    /// Frames it may hit after its delay (the Lisp's default: LIFE).
    pub hot: i64,
    pub look: Sym,
    pub hw: HitWin,
    /// The hazard's facing (the Lisp's default: his).
    pub yaw: Option<f32>,
    /// The topple's DATA `(:level :tower-garb)` (YAMA-TOPPLE-FIRE).
    pub fall: Option<(i64, i64)>,
}

/// port: YAMA-FIRE — spawn his fire hazard KIND at (X Z), in his segment now (SPAWN-HAZARD's defaults), its segment x frozen (YAMA-SEG-X
/// x 西's garb x now: the data's :x; the garb level as :garb). YSS is attached here.
pub fn fire(m: &mut Match, e: Entity, kind: HazardKind, x: f32, z: f32, a: Fire) -> Entity {
    let g = ys(m, e).garb;
    let cur = fighter(m, e).mv.map(|id| mv(m, id));
    let sx = seg_x(m, e, cur) * garb_x(&m.knobs, g);
    let data = YaData::Fire { hot: a.hot, x: sx, heat: seg_heat(m, e), mark: move_param(m, e).mark.map(i64::from), garb: g, fall: a.fall };
    let yaw = a.yaw.unwrap_or_else(|| yaw_of(m, e));
    let args = HzArgs {
        x,
        z,
        yaw,
        size: a.size,
        life: a.life,
        delay: a.delay,
        hits: a.hits,
        look: Some(a.look),
        hook: Some(Sym("YAMA-HZ")),
        hw: Some(a.hw),
        data: HzData::Ya(data),
        ..HzArgs::default()
    };
    spawn_hazard(m, kind, e, args)
}

/// port: YAMA-HZ :step — closes the hit after its HOT frames (the look stays); 爆炎's tornado (:track) turns after him. Never skips the
/// generic step.
pub fn hz_step(m: &mut Match, h: Entity) -> bool {
    let z = m.hazard.get(h).unwrap();
    let ya = match z.data {
        HzData::Ya(d) => Some(d),
        _ => None,
    };
    let hot = ya.map_or(0, |d| d.hot()); // ((getf data :hot 0))
    let close = z.delay <= 0 && z.age >= hot;
    let turn = ya.and_then(|d| d.track()).zip(hazard_target(m, z));
    let (zx, zz, yaw) = (z.x, z.z, z.yaw);
    let turned = turn.map(|(tr, o)| {
        let q = pos_of(m, o);
        crate::math::turn_toward(yaw, crate::math::dir_yaw(q[0] - zx, q[2] - zz), crate::rules::track_step(tr))
    });
    let z = m.hazard.get_mut(h).unwrap();
    if close {
        z.hits_left = 0;
    }
    if let Some(y) = turned {
        z.yaw = y;
    }
    false
}

/// port: YAMA-HZ :touches — his fire's shape, up to `*ya-fire-h*`: the ring's band, the topple's 2 m wide line, else a disc.
pub fn hz_touches(m: &Match, h: Entity, tx: f32, ty: f32, tz: f32, tr: f32, th: f32) -> bool {
    let z = m.hazard.get(h).unwrap();
    let k = &m.knobs;
    ty <= k.ya_fire_h
        && match z.kind {
            Some(HazardKind::YaRing) => ring_touch_p(z.x, z.z, z.size, k.ya_ring_band, tx, tz, tr),
            Some(HazardKind::YaFall) => crate::hitvol::obox_cyl_hit_p(z.x, 1.0, z.z, z.yaw, 1.0, 1.2, z.size, tx, ty, tz, tr, th),
            _ => crate::hitvol::cyl_cyl_hit_p(z.x, 0.0, z.z, z.size, k.ya_fire_h, tx, ty, tz, tr, th),
        }
}

/// port: YAMA-WAVE-FIRE — NS1a / NS1c: a :wave from the move's :params (:width :speed :range :dmg :react :kb :look :track), 1 m ahead.
pub fn wave_fire(m: &mut Match, e: Entity) {
    let p = move_param(m, e);
    let speed = p.speed.expect("a wave's :speed");
    let (x, z) = ahead(m, e, 1.0);
    let cur = fighter(m, e).mv.map(|id| mv(m, id));
    let data = YaData::Wave { hot: 9999, x: seg_x(m, e, cur), heat: seg_heat(m, e), track: p.track, mark: p.mark.map(i64::from) };
    let args = HzArgs {
        x,
        z,
        yaw: yaw_of(m, e),
        speed,
        size: 0.5 * p.width.expect("a wave's :width"),
        life: round_f32(60.0 * (p.range.expect("a wave's :range") / speed)),
        look: p.look.as_deref().map(Sym),
        hw: Some(dmg_react(m, e, p.dmg)),
        hook: Some(Sym("YAMA-HZ")),
        data: HzData::Ya(data),
        ..HzArgs::default()
    };
    spawn_hazard(m, HazardKind::Wave, e, args);
    m.emit(Event::Sfx { key: "whoosh-heavy", e }); // look: emit :sfx :whoosh-heavy
}

/// The point at the victim's bearing, clamped to the move's :near .. :far.
fn bearing(m: &Match, e: Entity) -> (f32, f32) {
    let p = move_param(m, e);
    let (a, b) = (pos_of(m, e), pos_of(m, opp_of(m, e)));
    bearing_point(&m.knobs, a[0], a[2], b[0], b[2], p.near.expect(":near"), p.far.expect(":far"))
}

/// port: YAMA-COLUMN-FIRE — NS1b on S (ENNETSU, 南's hands and AS3 the same way): the point at the victim's bearing taken now; the
/// column erupts there :delay frames later, hot 6 frames; its disc x 西's garb size.
pub fn column_fire(m: &mut Match, e: Entity) {
    let (x, z) = bearing(m, e);
    let p = move_param(m, e);
    let g = ys(m, e).garb;
    let a = Fire {
        size: p.radius.expect(":radius") * garb_size(&m.knobs, g),
        life: 30,
        delay: p.delay.expect(":delay") as i64,
        hits: 1,
        hot: 6,
        look: Sym(p.look.as_deref().unwrap_or("YAMA-COLUMN-LOOK")),
        hw: dmg_react(m, e, p.dmg),
        yaw: None,
        fall: None,
    };
    fire(m, e, HazardKind::YaCol, x, z, a);
}

/// port: YAMA-LIVE-HZ — E's live hazard of KIND now (the last in entity order), or None.
pub fn live_hz(m: &Match, e: Entity, kind: HazardKind) -> Option<Entity> {
    m.hazard.iter().filter(|(_, z)| z.kind == Some(kind) && z.owner == e && z.age < z.life).map(|(h, _)| h).last()
}

/// port: YAMA-RING-AT — a burning ring round (X Z) from the move's :params (:radius :life :hits :ring-dmg :react); one at a time.
fn ring_at(m: &mut Match, e: Entity, x: f32, z: f32) {
    if let Some(old) = live_hz(m, e, HazardKind::YaRing) {
        m.destroy(old);
        crate::clog!(m, "{} ring out (one at a time)", side_name(m, e));
    }
    let p = move_param(m, e);
    let life = p.life.expect(":life") as i64;
    let a = Fire {
        size: p.radius.expect(":radius"),
        life,
        delay: 0,
        hits: p.hits.expect(":hits") as i64,
        hot: life,
        look: Sym("YAMA-RING-LOOK"),
        hw: dmg_react(m, e, p.ring_dmg),
        yaw: None,
        fall: None,
    };
    fire(m, e, HazardKind::YaRing, x, z, a);
    let q = pos_of(m, e);
    let d = libm::sqrtf(expt2(x - q[0]) + expt2(z - q[2]));
    crate::clog!(m, "{} ring at {} {}, {} m from him", side_name(m, e), fmt_fixed_f32(x, 2), fmt_fixed_f32(z, 2), fmt_fixed_f32(d, 2));
    m.emit(Event::Sfx { key: "explode", e }); // look: emit :sfx :explode
}

/// port: YAMA-RING-FIRE — NS2b on S: the ring lands round the victim at his bearing (:near .. :far).
pub fn ring_fire(m: &mut Match, e: Entity) {
    let (x, z) = bearing(m, e);
    ring_at(m, e, x, z);
}

/// port: YAMA-RING-SNAP — AS2a's hit (:on-land): the ring snaps round the victim where he stands.
pub fn ring_snap(m: &mut Match, e: Entity) {
    let q = pos_of(m, opp_of(m, e));
    ring_at(m, e, q[0], q[2]);
}

/// port: YAMA-DOME-FIRE — NS2c / AS2b on S: the walls close into a dome on his ring (spent by it), or at the victim's bearing when none
/// stands; hot 4 frames.
pub fn dome_fire(m: &mut Match, e: Entity) {
    let ring = live_hz(m, e, HazardKind::YaRing);
    let (x, z) = match ring {
        Some(r) => {
            let z = m.hazard.get(r).unwrap();
            (z.x, z.z)
        }
        None => bearing(m, e),
    };
    if let Some(r) = ring {
        m.destroy(r);
    }
    crate::clog!(
        m,
        "{} dome at {} {}{}",
        side_name(m, e),
        fmt_fixed_f32(x, 2),
        fmt_fixed_f32(z, 2),
        if ring.is_some() { " (on the ring)" } else { "" }
    );
    let p = move_param(m, e);
    let a = Fire {
        size: p.radius.expect(":radius"),
        life: 40,
        delay: 0,
        hits: 1,
        hot: 4,
        look: Sym("YAMA-DOME-LOOK"),
        hw: dmg_react(m, e, p.dmg),
        yaw: None,
        fall: None,
    };
    fire(m, e, HazardKind::YaDome, x, z, a);
    m.emit(Event::Sfx { key: "explode", e }); // look: emit :sfx :explode
}

/// port: YAMA-NADE-SPLIT — NADEGIRI on S: the hit is the move's own; the split is a look, drawn 24 f later where the cut ran.
pub fn nade_split(m: &mut Match, e: Entity) {
    let (x, z) = ahead(m, e, 0.4);
    let yaw = yaw_of(m, e);
    spawn_look(m, e, Sym("YAMA-NADE-LOOK"), Some(x), Some(z), yaw, 1.0, 2, 24, HzData::Nil);
    m.emit(Event::Sfx { key: "kikon-slash", e }); // look: emit :sfx :kikon-slash
}

// ---------------------------------------------------------------- 南's skeleton tower (§30.3): a hitless :ya-tower, one at a time

/// port: YAMA-TOWER-SPOT — where 南's tower rises: `*ya-tower-ahead*` m before E at the victim's bearing, inside the arena.
fn tower_spot(m: &Match, e: Entity) -> (f32, f32) {
    let (a, b) = (pos_of(m, e), pos_of(m, opp_of(m, e)));
    let d = m.knobs.ya_tower_ahead;
    bearing_point(&m.knobs, a[0], a[2], b[0], b[2], d, d)
}

/// The standing tower's data `(:level :garb :h)`.
fn tower_data(m: &Match, h: Entity) -> (i64, i64, f32) {
    match m.hazard.get(h).unwrap().data {
        HzData::Ya(YaData::Tower { level, garb, h }) => (level, garb, h),
        d => panic!("a tower's data: {d:?}"),
    }
}

/// port: YAMA-TOWER-FIRE — 南 NSa / NSb on S: the tower rises at YAMA-TOWER-SPOT (or the standing one climbs) to the move's :level (1 by
/// default) and stands `*ya-tower-stand*` frames after this segment ends; the dead clawing up at its base are the hit (r :radius, :delay
/// frames later, hot 6). Its data: :level, :garb (西's garb level now), :h (YA-TOWER-HEIGHT: the topple's line).
pub fn tower_fire(m: &mut Match, e: Entity) {
    let tw = live_hz(m, e, HazardKind::YaTower);
    let p = move_param(m, e);
    let lv = p.level.map_or(1, i64::from);
    let g = ys(m, e).garb;
    let h = tower_height(&m.knobs, lv, g);
    let r = p.radius.expect(":radius") * garb_size(&m.knobs, g);
    let f = fighter(m, e);
    let life = (crate::kit::mv_total(mv(m, f.mv.expect("a segment"))) - f.sf) + m.knobs.ya_tower_stand;
    let data = HzData::Ya(YaData::Tower { level: lv, garb: g, h });
    let (x, z) = match tw {
        Some(t) => {
            let z = m.hazard.get_mut(t).unwrap();
            (z.life, z.data) = (z.age + life, data);
            (z.x, z.z)
        }
        None => {
            let (x, z) = tower_spot(m, e);
            let args = HzArgs {
                x,
                z,
                yaw: yaw_of(m, e),
                size: r,
                life,
                hook: Some(Sym("YAMA-HZ")),
                look: Some(Sym("YAMA-TOWER-LOOK")),
                data,
                ..HzArgs::default()
            };
            spawn_hazard(m, HazardKind::YaTower, e, args);
            (x, z)
        }
    };
    let a = Fire {
        size: r,
        life: 30,
        delay: p.delay.expect(":delay") as i64,
        hits: 1,
        hot: 6,
        look: Sym(p.look.as_deref().expect(":look")),
        hw: dmg_react(m, e, p.dmg),
        yaw: None,
        fall: None,
    };
    fire(m, e, HazardKind::YaCol, x, z, a);
    let q = pos_of(m, e);
    let dd = libm::sqrtf(expt2(x - q[0]) + expt2(z - q[2]));
    crate::clog!(
        m,
        "{} tower level {lv} at {} {}, {} m from him ({life} f): {} m tall, disc r {}, garb {g}",
        side_name(m, e),
        fmt_fixed_f32(x, 2),
        fmt_fixed_f32(z, 2),
        fmt_fixed_f32(dd, 2),
        fmt_fixed_f32(h, 2),
        fmt_fixed_f32(r, 2)
    );
    m.emit(Event::Sfx { key: "ground-crack", e }); // look: emit :sfx :ground-crack
}

/// port: YAMA-TOPPLE-FIRE — 南 NSc on S: the tower (or, none standing, a level-1 one at YAMA-TOWER-SPOT under the garb now) topples toward
/// the victim: a line from its base as long as it is tall, 2 m wide (YAMA-HZ :ya-fall), :dmg at level 1, :dmg-2 at level 2, hot 4; the
/// tower is spent. The fall's data carries the tower's :level and :tower-garb.
pub fn topple_fire(m: &mut Match, e: Entity) {
    let tw = live_hz(m, e, HazardKind::YaTower);
    let td = tw.map(|t| tower_data(m, t));
    let lv = td.map_or(1, |d| d.0);
    let tg = match td {
        Some(d) => d.1,
        None => ys(m, e).garb,
    };
    let q = pos_of(m, opp_of(m, e));
    let (bx, bz) = match tw {
        Some(t) => {
            let z = m.hazard.get(t).unwrap();
            (z.x, z.z)
        }
        None => tower_spot(m, e),
    };
    if let Some(t) = tw {
        m.destroy(t);
    }
    let (ux, uz) = topple_dir(bx, bz, q[0], q[2], yaw_of(m, e));
    let half = 0.5 * td.map_or_else(|| tower_height(&m.knobs, 1, tg), |d| d.2);
    let p = move_param(m, e);
    let a = Fire {
        size: half,
        life: 30,
        delay: 0,
        hits: 1,
        hot: 4,
        look: Sym("YAMA-TOPPLE-LOOK"),
        hw: dmg_react(m, e, if lv >= 2 { p.dmg_2 } else { p.dmg }),
        yaw: Some(crate::math::dir_yaw(ux, uz)),
        fall: Some((lv, tg)),
    };
    fire(m, e, HazardKind::YaFall, bx + half * ux, bz + half * uz, a);
    if m.log_on {
        let g = ys(m, e).garb;
        crate::clog!(
            m,
            "{} tower topples: level {lv}, {} m from {} {}, garb {g}",
            side_name(m, e),
            fmt_fixed_f32(2.0 * half, 2),
            fmt_fixed_f32(bx, 2),
            fmt_fixed_f32(bz, 2)
        );
    }
    m.emit(Event::Sfx { key: "ground-crack", e }); // look: emit :sfx :ground-crack
}

/// port: YAMA-SHATTER-FIRE — 南's SA (the shatter) on S: the tower, if one stands, is spent (its hit is the move's own window); the
/// skeletons flung over the sector's 6 m, a look carrying the spent tower's level and garb (level 1, garb 0 when none stood).
pub fn shatter_fire(m: &mut Match, e: Entity) {
    let tw = live_hz(m, e, HazardKind::YaTower);
    let (level, garb) = tw.map_or((1, 0), |t| {
        let d = tower_data(m, t);
        (d.0, d.1)
    });
    if let Some(t) = tw {
        m.destroy(t);
    }
    let (x, z) = ahead(m, e, 3.0);
    let yaw = yaw_of(m, e);
    spawn_look(m, e, Sym("YAMA-SHATTER-LOOK"), Some(x), Some(z), yaw, 3.0, 30, 0, HzData::Ya(YaData::Heap { level, garb }));
    crate::clog!(m, "{} shatter{}", side_name(m, e), if tw.is_some() { " (the tower spent)" } else { "" });
    m.emit(Event::Sfx { key: "ground-crack", e }); // look: emit :sfx :ground-crack
}
