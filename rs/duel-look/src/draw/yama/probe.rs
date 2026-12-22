//! port: duel/lisp/yama.lisp YAMA-DEBUG's look halves (`LookEvent::KitProbe` of Yamamoto): YAMA-CINE-AT's STAMPS-CLEAR (87450-87452,
//! 87482-87487), YAMA-TOPDOWN-CAM (87480), the footprints' toggle (87481) and yama-look.lisp's consing probes YAMA-LOOK-CONSING (87448)
//! and YAMA-SHIKAI-CONSING (87449): each row runs its look 20 times (%YA-CONS-PER: 10 warm-up, 10 measured), rewinding only the draw
//! queue and the three fx streams after each run, so what the runs leave (the cosmetic stream, the particles, the lights, his look
//! globals, the screen split) stays, as in the Lisp; the rows that only read (the tier readers, PLANTED, the victim's ash tint,
//! YAMA-S5-CINE-P) draw nothing and are left out. Their draws go into `Scene.pre_out` (the command runs after BEGIN-FRAME). The consing
//! lines (every count 0: the port allocates nothing) and 87448's `yama garb` line are `Scene.lines`.
#![allow(clippy::too_many_arguments)]
use crate::draw::fighter::{FighterLooks, Sides};
use crate::draw::frame::DQ_RESERVE;
use crate::draw::FrameOut;
use crate::fx::vfx::{trail_push, vfx_smear, Trail, TRAIL_N};
use crate::fx::Ctx;
use crate::rig::{Mat4, NJ};
use crate::scene::Scene;
use duel_sim::components::{Fighter, Hazard, HazardKind, HzData, Phase, State, YaData};
use duel_sim::ecs::Entity;
use duel_sim::fighter::{pos_of, yaw_of};
use duel_sim::math::{fwd_x, fwd_z};
use duel_sim::state::Match;
use duel_sim::yama::cine::YaCine;

/// The look half of his debug command CODE.
pub fn probe(sc: &mut Scene, m: &Match, code: i64) {
    match code {
        87448 | 87449 => {
            let mut pre = sc.pre_out.take().unwrap_or_default();
            if code == 87448 {
                look_consing(sc, m, &mut pre);
            } else {
                shikai_consing(sc, m, &mut pre);
            }
            pre.dq.reserve(DQ_RESERVE); // (the frame's own draws follow in this queue: no growth inside `draw_frame`)
            sc.pre_out = Some(pre);
        }
        87480 => topdown_cam(sc, m),
        87481 => sc.fl.kits.ya.footprints = !sc.fl.kits.ya.footprints,
        // YAMA-CINE-AT: (stamps-clear), the last still's stamps
        _ => sc.fx.stamps.clear(),
    }
}

/// port: yama.lisp YAMA-TOPDOWN-CAM — a camera looking down on the stage 4.5 m ahead of P1 from 9.5 m up, or the game's camera again
/// (a shot outside a cinematic: the next cinematic drops it).
fn topdown_cam(sc: &mut Scene, m: &Match) {
    if sc.cine.cam {
        sc.cine.cam = false;
    } else {
        let (p, yaw) = (duel_sim::fighter::pos_of(m, m.p1), duel_sim::fighter::yaw_of(m, m.p1));
        let (cx, cz) = (p[0] + 4.5 * fwd_x(yaw), p[2] + 4.5 * fwd_z(yaw));
        sc.cine_cam(cx - 1.2 * fwd_x(yaw), 9.5, cz - 1.2 * fwd_z(yaw), cx, 0.0, cz);
    }
}

// ---------------------------------------------------------------- the consing probes (87448, 87449)

/// port: %YA-CONS-PER — F run 20 times, the draw queue and the fx streams rewound after each run, `*fx-dropped*` given back at the end;
/// its row "NAME 0" pushed on ROWS.
fn per(sc: &mut Scene, out: &mut FrameOut, rows: &mut Vec<String>, name: &str, mut f: impl FnMut(&mut Scene, &mut FrameOut)) {
    let (n0, f0, f1, f2, d0) = (out.dq.len(), out.ft.len(), out.fxb.len(), out.fxa.len(), out.fx_dropped);
    for _ in 0..20 {
        f(sc, out);
        out.dq.truncate(n0);
        out.ft.truncate(f0);
        out.fxb.truncate(f1);
        out.fxa.truncate(f2);
    }
    out.fx_dropped = d0;
    rows.push(format!("{name} 0"));
}

/// The frame's drawing context on OUT and the fighter looks (a look that poses the dead needs both).
fn cx<'a, 'd>(sc: &'a mut Scene<'d>, out: &'a mut FrameOut) -> (Ctx<'a, 'd>, &'a mut FighterLooks<'d>) {
    let Scene { draw, cos, fx, fl, .. } = sc;
    (Ctx { out, cam: &draw.camera, cos, fx, clock: draw.post.fx_clock }, fl)
}

/// MAKE-HAZARD with the probes' keys (the rest the component's defaults).
fn hz(kind: HazardKind, z: f32, size: f32, life: i64, age: i64, delay: i64, data: HzData) -> Hazard {
    Hazard { kind: Some(kind), z, size, life, age, delay, data, ..Hazard::default() }
}

/// A Bankai stand-in's data: `(:level L :garb G)` (a tower), `(:garb G)` (a column), none.
fn tower(level: i64, garb: i64) -> HzData {
    HzData::Ya(YaData::Tower { level, garb, h: 0.0 })
}
fn fire(heat: f32, garb: i64, hot: i64, fall: Option<(i64, i64)>) -> HzData {
    HzData::Ya(YaData::Fire { hot, x: 1.0, heat, mark: None, garb, fall })
}

/// `(model-joints (model e))`.
fn jm<'a>(sc: &'a Scene, e: Entity) -> &'a [Mat4; NJ] {
    &sc.model(e).expect("a fighter's model").joints
}

/// A stand-in trail: five samples (base 0 1 -0.3-0.1i, tip 0.25i 1.5 -1.2).
fn trail() -> Trail {
    let mut tr = [0.0f32; 6 * TRAIL_N + 1];
    for i in 0..5 {
        trail_push(&mut tr, [0.0, 1.0, -0.3 - 0.1 * i as f32], [0.25 * i as f32, 1.5, -1.2]);
    }
    tr
}

/// The probes' hazard looks: one hazard look of his by its function, on MC (the stand-in's owner's state), P's drawn places.
fn hz_look(sc: &mut Scene, mc: &Match, out: &mut FrameOut, h: &Hazard, f: crate::kits::HzLookFn) {
    let models = std::mem::take(&mut sc.models);
    let data = sc.data;
    {
        let (mut c, fl) = cx(sc, out);
        let w = &mut crate::fx::hazard::HzBodies { models: &models, fl, data };
        f(&mut c, w, mc, h, &|e| pos_of(mc, e), 0.016);
    }
    sc.models = models;
}

/// E's fighter on a copy of M set by SET (the Lisp sets the live one and puts it back: no sim step runs between).
fn with_fighter(m: &Match, e: Entity, set: impl FnOnce(&mut Fighter)) -> Match {
    let mut mc = m.clone();
    set(mc.fighter.get_mut(e).expect("a fighter"));
    mc
}

/// port: yama-look.lisp YAMA-LOOK-CONSING (debug 87448): the Bankai's looks on stand-ins, the moves' looks, 天地灰尽's band, cinders,
/// split and look, 西's garb, flame and arc, the stance's cracks, the smear, the planted blade, 北's burn, the dead, and the 東 / 西 / 南
/// Kikon cinematics' looks at their busiest frames (P1 the actor, P2 the victim).
fn look_consing(sc: &mut Scene, m: &Match, out: &mut FrameOut) {
    use crate::draw::yama as y;
    let d = m.data;
    let (p1, p2) = (m.p1, m.p2);
    let yd = |n: &str| duel_sim::kit::kit_move(d, duel_sim::kit::find_kit(d, "yamamoto", "bankai"), n).unwrap_or_else(|| panic!("no move {n}"));
    let (mv_n3c, n1c, as1, mv_as2) = (yd("ya-e-n3c"), yd("ya-e-n1c"), yd("ya-e-as1"), yd("ya-e-as2"));
    let reach = |n: &str, lv: i64| duel_sim::yama::state::reach_copy(d, &m.knobs, n, lv).unwrap_or_else(|| panic!("no copy {n} {lv}"));
    let (j2c, as2bc) = (reach("ya-e-j2", 2), reach("ya-e-as2b", 1));
    let sac = yd("ya-e-sa-c1");
    let garb2 = duel_sim::yama::state::garb_copy(d, 2).expect("NS1c's garb-2 copy"); // ((svref *ya-garb-copies* 1): level 2)
    let hands = hz(HazardKind::YaCol, -5.0, 1.2, 30, 3, 0, HzData::Nil);
    let tell = hz(HazardKind::YaCol, -5.0, 1.2, 30, 0, 5, HzData::Nil);
    let swarm = Hazard { pz: -3.9, speed: 6.0, ..hz(HazardKind::Wave, -4.0, 1.0, 80, 20, 0, HzData::Nil) };
    let tw = |size: f32, life: i64, age: i64, lv: i64, g: i64| hz(HazardKind::YaTower, -1.5, size, life, age, 0, tower(lv, g));
    let (tw_rise, tw_1, tw_climb, tw_2, tw_ash) = (tw(1.2, 127, 6, 1, 0), tw(1.2, 127, 40, 1, 0), tw(1.2, 155, 49, 2, 0), tw(1.2, 155, 80, 2, 0), tw(1.2, 155, 148, 2, 0));
    let tw_lean = Hazard { owner: p1, ..tw(1.2, 155, 90, 2, 0) };
    let fall_0 = hz(HazardKind::YaFall, -3.5, 2.0, 30, 0, 0, HzData::Nil);
    let fall = hz(HazardKind::YaFall, -3.5, 2.0, 30, 5, 0, HzData::Nil);
    let shat_0 = hz(HazardKind::Fx, -3.0, 3.0, 30, 0, 0, HzData::Nil);
    let shat = hz(HazardKind::Fx, -3.0, 3.0, 30, 3, 0, HzData::Nil);
    let as3b = hz(HazardKind::YaCol, -3.0, 1.4, 30, 8, 0, HzData::Nil);
    let pile = hz(HazardKind::YaCol, -1.0, 1.4, 30, 17, 0, HzData::Nil);
    let tw_garb = tw(1.26, 155, 80, 2, 2);
    let fall_garb = hz(HazardKind::YaFall, -3.5, 2.06, 30, 5, 0, fire(0.0, 2, 0, Some((2, 2))));
    let hands_garb = hz(HazardKind::YaCol, -5.0, 1.68, 30, 3, 0, fire(0.0, 2, 0, None));
    let as3b_garb = hz(HazardKind::YaCol, -3.0, 1.96, 30, 8, 0, fire(0.0, 2, 0, None));
    let pile_garb = hz(HazardKind::YaCol, -1.0, 1.96, 30, 17, 0, fire(0.0, 2, 0, None));
    let (pos, yaw) = (pos_of(m, p1), yaw_of(m, p1));
    let clip = |n: &str| d.clips.get(n).unwrap_or_else(|| panic!("no clip {n}"));
    let tr = trail();
    let mut sm = [0.0f32; 12];
    let sp = sc.fl.kn.kits.ya.plants[0].3;
    let (tp, bs) = ([0.4, 0.2, 0.6], [0.3, 0.8, 0.1]);
    let zb = &d.bodies["yamamoto-tybw"];
    let zw_len = d.weapons["zanka"].len;
    let win = [sc.inputs.width, sc.inputs.height];
    let ya_side = |sc: &mut Scene| sc.fl.kits.ya.as4_at;
    let tick = m.match_tick;
    (sc.fl.kits.ya.as4_hit[0], sc.fl.kits.ya.as4_hit[1]) = (-2, tick - 20); // (a stand-in 天地灰尽 hit 20 f ago, cleared below)
    let mut rows = Vec::new();
    let r = &mut rows;
    let fresh = |sc: &mut Scene| sc.fl.kits.ya.dead_n = 0;
    macro_rules! hzr {
        ($name:expr, $mc:expr, $h:expr, $f:expr, $fresh:expr) => {
            per(sc, out, r, $name, |sc, out| {
                if $fresh {
                    fresh(sc);
                }
                hz_look(sc, $mc, out, $h, $f);
            })
        };
    }
    hzr!("hands", m, &hands, y::hz_hands, true);
    hzr!("tell", m, &tell, y::hz_hands, true);
    hzr!("swarm", m, &swarm, y::hz_swarm, true);
    hzr!("tower-rise", m, &tw_rise, y::hz_tower, true);
    hzr!("tower", m, &tw_1, y::hz_tower, true);
    hzr!("tower-climb", m, &tw_climb, y::hz_tower, true);
    hzr!("tower-2", m, &tw_2, y::hz_tower, true);
    hzr!("tower-ash", m, &tw_ash, y::hz_tower, true);
    let id_n3c = duel_sim::fighter::id_of(m, mv_n3c);
    let mc = with_fighter(m, p1, |f| (f.mv, f.sf) = (Some(id_n3c), y::bankai::TOWER_CUT));
    hzr!("tower-cut", &mc, &tw_lean, y::hz_tower, true);
    let mc = with_fighter(m, p1, |f| (f.mv, f.sf) = (Some(id_n3c), 14));
    hzr!("tower-lean", &mc, &tw_lean, y::hz_tower, true);
    hzr!("topple-fall", m, &fall_0, y::hz_topple, true);
    hzr!("topple", m, &fall, y::hz_topple, true);
    hzr!("shatter-0", m, &shat_0, y::hz_shatter, false);
    hzr!("shatter", m, &shat, y::hz_shatter, false);
    hzr!("as3b-tower", m, &as3b, y::hz_as3b, false);
    hzr!("tower-garb", m, &tw_garb, y::hz_tower, true);
    hzr!("fall-garb", m, &fall_garb, y::hz_topple, true);
    hzr!("hands-garb", m, &hands_garb, y::hz_hands, true);
    hzr!("as3b-garb", m, &as3b_garb, y::hz_as3b, false);
    hzr!("pile-garb", m, &pile_garb, y::hz_pile, true);
    hzr!("pile", m, &pile, y::hz_pile, true);
    for (name, code, sf, mv, lv) in [
        ("lance", 1, 21, as1, 0),
        ("void", 2, 30, n1c, 0),
        ("void-grow", 2, 19, n1c, 0),
        ("void-dust", 2, 18, n1c, 0),
        ("void-burst", 2, 21, n1c, 0),
        ("void-garb", 2, 21, garb2, 0),
        ("notch", 3, 12, as1, 2),
        ("notch-dust", 3, 10, as1, 0),
        ("flare", 4, 17, as1, 0),
        ("rise", 7, 12, as1, 0),
    ] {
        per(sc, out, r, name, |sc, out| y::bankai::bk_moves(&mut cx(sc, out).0, pos, yaw, code, sf, 0.016, mv, lv));
    }
    per(sc, out, r, "as4-split", |sc, out| {
        let at = ya_side(sc);
        let Scene { draw, cos, fx, .. } = sc;
        let c = Ctx { out, cam: &draw.camera, cos, fx, clock: draw.post.fx_clock };
        y::bankai::as4_split(&c, &mut draw.post.grade_cut, win, &at, 6);
    });
    per(sc, out, r, "tenchi-split", |sc, _| y::bankai::tenchi_split(&mut sc.draw.post.grade_cut, win, 5));
    per(sc, out, r, "as4-band", |sc, out| {
        let at = ya_side(sc);
        y::bankai::as4_band(&mut cx(sc, out).0, &at, 1);
    });
    per(sc, out, r, "as4-band-full", |sc, out| {
        let at = ya_side(sc);
        y::bankai::as4_band(&mut cx(sc, out).0, &at, 20);
    });
    per(sc, out, r, "as4-cinders", |sc, out| {
        let j = *jm(sc, p2);
        let (mut c, fl) = cx(sc, out);
        y::bankai::as4_cinders(&mut c, &fl.kn.kits.ya, &j, 20);
    });
    per(sc, out, r, "as4-look", |sc, out| {
        let oj = *jm(sc, p2);
        let f = m.fighter.get(p1).expect("P1");
        let Scene { draw, cos, fx, fl, .. } = sc;
        let mut c = Ctx { out, cam: &draw.camera, cos, fx, clock: draw.post.fx_clock };
        y::bankai::as4_look(&mut c, m, &mut fl.kits.ya, &fl.kn.kits.ya, p1, f, pos, yaw, Some(&oj), &mut draw.post.grade_cut, win);
    });
    r.push("victim-ash 0".into()); // (YAMA-VICTIM-LOOK reads only)
    let garb = |sc: &mut Scene, out: &mut FrameOut| {
        let j = *jm(sc, p1);
        let f = m.fighter.get(p1).expect("P1");
        let (mut c, fl) = cx(sc, out);
        y::bankai::garb_at(&mut c, m, &mut fl.kits.ya, &fl.kn.kits.ya, &j, f, 2, 0.0);
    };
    per(sc, out, r, "garb", garb);
    per(sc, out, r, "garb-lean", |sc, out| {
        let j = *jm(sc, p1);
        let ts = sc.cine_time_scale;
        let fl = &mut sc.fl;
        (fl.kits.ya.lean[4], fl.kits.ya.lean[5]) = (0.4, 0.2);
        y::lean_draw(&mut fl.kits.ya, &fl.kn.kits.ya, &j, 0, ts);
        garb(sc, out);
    });
    per(sc, out, r, "garb-flare", |sc, out| y::bankai::bk_moves(&mut cx(sc, out).0, pos, yaw, 5, 17, 0.016, as1, 0));
    per(sc, out, r, "garb-throw", |sc, out| y::bankai::bk_moves(&mut cx(sc, out).0, pos, yaw, 6, 13, 0.016, as1, 0));
    let bk = duel_sim::kit::find_kit(d, "yamamoto", "bankai");
    let mut an_m = crate::anim::Anim::default();
    an_m.play(clip("ya-st-minami"), 0.0, 1.0, 0.0, true);
    let mut an_q2 = crate::anim::Anim::default();
    an_q2.play(clip("ya-e-q2"), 0.0, 1.0, 8.0 / 60.0, true);
    let zpr = sc.fl.kn.kits.ya.bodies.iter().find(|b| b.0 == "yamamoto-tybw").expect("his Bankai body's proportions").1.clone();
    let key_ease = sc.fl.kn.key_ease;
    for (name, cl, mv, sf, add, hand, wlen, an) in [
        ("west-arc-2", clip(duel_sim::kit::kit_move_clip(bk, &j2c.clip)), j2c, 9, 1.6, false, zw_len, &an_m),
        ("west-arc-anim", clip("ya-e-q2"), j2c, 7, 1.6, false, zw_len, &an_q2),
        ("west-arc-sa1", clip(duel_sim::kit::kit_move_clip(bk, &sac.clip)), sac, 8, 0.8, false, zw_len, &an_m),
        ("west-arc-hand", clip("ya-e-grab"), mv_as2, 13, 0.8, true, 0.0, &an_m),
    ] {
        per(sc, out, r, name, |sc, out| {
            let (mut c, fl) = cx(sc, out);
            y::bankai::west_arc(&mut c, &fl.kn.kits.ya, key_ease, pos, yaw, cl, mv, sf, add, hand, zb, &zpr, wlen, an);
        });
    }
    per(sc, out, r, "west-ring", |sc, out| y::bankai::west_ring(&mut cx(sc, out).0, pos, as2bc, 13));
    let mc = with_fighter(m, p1, |f| (f.state, f.phase, f.mv, f.sf, f.charge_mult) = (State::Move, Some(Phase::Main), Some(duel_sim::fighter::id_of(m, j2c)), 8, 1.7));
    per(sc, out, r, "west-flame", |sc, out| {
        // port: YAMA-WEST-FLAME on P1 put in a charged J2 (its copy's :charge-mult level): YA-WEST-ARC from the blade on P1's drawn
        // body (BODY-PROPS of whatever body P1 wears: on the title not his)
        let lv = j2c.params.charge_mult.map_or(0, duel_sim::yama::state::charge_level);
        let f = mc.fighter.get(p1).expect("P1");
        let models = std::mem::take(&mut sc.models);
        let md = models.iter().find(|md| md.e == p1).expect("P1's model");
        if lv > 0 && f.state == State::Move && f.phase == Some(Phase::Main) && md.alpha > 0.5 && !md.weapon.is_empty() {
            let (mut c, fl) = cx(sc, out);
            let kn = &fl.kn.kits.ya;
            let add = kn.charge_reach[(lv - 1) as usize];
            let cl = &d.clips[duel_sim::kit::kit_move_clip(duel_sim::fighter::kit_of(&mc, p1), &j2c.clip)];
            let pr = fl.props(md.body).expect("a built body's proportions");
            y::bankai::west_arc(&mut c, kn, key_ease, pos, yaw, cl, j2c, f.sf, add, false, &d.bodies[md.body], pr, d.weapons[md.weapon].len, &md.anim);
        }
        sc.models = models;
    });
    per(sc, out, r, "cracks", |sc, out| {
        let (mut c, fl) = cx(sc, out);
        y::bankai::stance_look(&mut c, &fl.kn.kits.ya, pos, an_m.clip);
    });
    per(sc, out, r, "smear", |sc, out| {
        vfx_smear(&mut cx(sc, out).0, &tr, &mut sm, 3);
    });
    per(sc, out, r, "planted", |sc, out| {
        let FighterLooks { ids, toon_y, .. } = &mut sc.fl;
        crate::draw::fighter::draw_planted_weapon(out, ids, toon_y, d, "zanka", pos[0], pos[2], yaw, sp.0, sp.1);
    });
    per(sc, out, r, "burn", |sc, out| y::bankai::blade_burn(&mut cx(sc, out).0, tp, bs, 9));
    r.push("plant-spot 0".into()); // (YAMA-PLANTED reads only)
    let grab = clip("sk-grab");
    per(sc, out, r, "dead x8", |sc, out| {
        fresh(sc);
        let (mut c, fl) = cx(sc, out);
        for _ in 0..8 {
            y::bankai::ya_dead(&mut c, fl, grab, 10, [0.0; 4]); // (AT: its draws are rewound; `toon_y`, DRAW-BODY's feet lane, is left as this draw sets it)
        }
    });
    for (name, k, cf) in [
        ("east-void", YaCine::Higashi, 90),
        ("east-open", YaCine::Higashi, 86),
        ("east-full", YaCine::Higashi, 120),
        ("east-dust", YaCine::Higashi, 88),
        ("west-ash", YaCine::Nishi, 46),
        ("west-leap", YaCine::Nishi, 58),
        ("west-step1", YaCine::Nishi, 116),
        ("west-step2", YaCine::Nishi, 165),
        ("west-walk", YaCine::Nishi, 140),
        ("west-step3", YaCine::Nishi, 214),
        ("west-pass", YaCine::Nishi, 220),
        ("west-column", YaCine::Nishi, 232),
        ("south-web", YaCine::Minami, 56),
        ("south-rise", YaCine::Minami, 90),
        ("south-sea", YaCine::Minami, 150),
        ("south-struggle", YaCine::Minami, 194),
        ("south-flow", YaCine::Minami, 240),
        ("south-burst", YaCine::Minami, 260),
        ("south-sink", YaCine::Minami, 280),
    ] {
        per(sc, out, r, name, |sc, out| sc.yama_probe_look(m, k, cf, out));
    }
    (sc.fl.kits.ya.as4_hit[0], sc.fl.kits.ya.as4_hit[1]) = (-1, -1);
    fresh(sc);
    sc.lines.push(format!("yama look consing (10 draws, B): {}", rows.join(", ")));
    let a = 57.29578 * crate::fx::vfx::garb_tilt_angle(1.0);
    sc.lines.push(format!(
        "yama garb: the Kikon wings flat at {} deg off upright ({} above the horizontal; want >= 65 / <= 25)",
        duel_sim::cl::fmt_fixed_f32(a, 1),
        duel_sim::cl::fmt_fixed_f32(90.0 - a, 1)
    ));
}

/// port: yama-look.lisp YAMA-SHIKAI-CONSING (debug 87449): the Shikai's / 爆炎's looks per tier on stand-ins, the blade's fire, the
/// pommel, the moves' looks, the smear's looks 4 and 5, the stances' fire, 爆炎's scars, disc, lean, ring, entry, fist and seam, and the
/// S5 Kikon cinematics' looks at their busiest frames (P1 the actor, P2 the victim).
fn shikai_consing(sc: &mut Scene, m: &Match, out: &mut FrameOut) {
    use crate::draw::yama as y;
    let p1 = m.p1;
    let h = |kind: HazardKind, z: f32, size: f32, life: i64, age: i64, delay: i64, heat: f32, hits: i64, owner: Entity, track: Option<f32>| {
        let data = if kind == HazardKind::Wave {
            HzData::Ya(YaData::Wave { hot: 9999, x: 1.0, heat, track, mark: None })
        } else {
            fire(heat, 0, 9999, None)
        };
        Hazard { owner, hits_left: hits, ..hz(kind, z, size, life, age, delay, data) }
    };
    let n = Entity::NIL;
    let t3 = |kind, z, size, life, age| [0.0, 12.0, 25.0].map(|heat| h(kind, z, size, life, age, 0, heat, 1, n, None));
    let sp = t3(HazardKind::Wave, -4.0, 1.0, 34, 15);
    let ln = t3(HazardKind::Wave, -5.0, 0.6, 33, 10);
    let cl = t3(HazardKind::YaCol, -5.0, 1.2, 30, 3);
    let tell = h(HazardKind::YaCol, -5.0, 1.2, 30, 0, 5, 0.0, 1, n, None);
    let tn = t3(HazardKind::Wave, -4.0, 1.75, 48, 20);
    let rg = [2, 1, 0].map(|hits| h(HazardKind::YaRing, -4.0, 1.6, 90, 30, 0, 0.0, hits, n, None));
    let dm = t3(HazardKind::YaDome, -4.0, 1.6, 40, 6);
    let own = h(HazardKind::Wave, -4.0, 1.0, 34, 15, 0, 0.0, 1, p1, None);
    let (pos, yaw) = (pos_of(m, p1), yaw_of(m, p1));
    let (tp, bs) = ([0.4, 1.2, -0.6], [0.3, 1.0, -0.1]);
    let tr = trail();
    let mut sm = [0.0f32; 12];
    let mut rows = Vec::new();
    let r = &mut rows;
    let ring = |l: &[Hazard; 3]| [l[2], l[1], l[0]]; // (REVERSE: ring-hits-0 is the ring with no hits left)
    for (name, l, f) in [
        ("spiral-t", sp, y::hz_spiral as crate::kits::HzLookFn),
        ("lance-t", ln, y::hz_lance),
        ("column-t", cl, y::hz_column),
    ] {
        for (i, hz) in l.iter().enumerate() {
            per(sc, out, r, &format!("{name}-{i}"), |sc, out| hz_look(sc, m, out, hz, f));
        }
    }
    per(sc, out, r, "column-tell", |sc, out| hz_look(sc, m, out, &tell, y::hz_column));
    for (name, l, f) in [("tornado-t", tn, y::hz_tornado as crate::kits::HzLookFn), ("ring-hits", ring(&rg), y::hz_ring), ("dome-t", dm, y::hz_dome)] {
        for (i, hz) in l.iter().enumerate() {
            per(sc, out, r, &format!("{name}-{i}"), |sc, out| hz_look(sc, m, out, hz, f));
        }
    }
    for (name, hzd, f) in [
        ("ring-rise", h(HazardKind::YaRing, -4.0, 1.6, 90, 1, 0, 0.0, 2, n, None), y::hz_ring as crate::kits::HzLookFn),
        ("ring-t2", h(HazardKind::YaRing, -4.0, 1.6, 90, 30, 0, 25.0, 2, n, None), y::hz_ring),
        ("dome-seethe", h(HazardKind::YaDome, -4.0, 1.6, 40, 0, 0, 0.0, 1, n, None), y::hz_dome),
        ("dome-seethe-t2", h(HazardKind::YaDome, -4.0, 1.6, 40, 1, 0, 25.0, 1, n, None), y::hz_dome),
        ("dome-boom", h(HazardKind::YaDome, -4.0, 1.6, 40, 3, 0, 0.0, 1, n, None), y::hz_dome),
        ("dome-boom-t2", h(HazardKind::YaDome, -4.0, 1.6, 40, 4, 0, 25.0, 1, n, None), y::hz_dome),
        ("lance-flash", h(HazardKind::Wave, -5.0, 0.6, 33, 0, 0, 0.0, 1, n, None), y::hz_lance),
        ("spiral-owned", own, y::hz_spiral),
    ] {
        per(sc, out, r, name, |sc, out| hz_look(sc, m, out, &hzd, f));
    }
    for (name, mode, ti) in [("blade-rest", 0, 0), ("blade-move", 1, 0), ("blade-ns-t2", 2, 2), ("blade-blaze", 11, 2)] {
        per(sc, out, r, name, |sc, out| y::shikai::blade_fire(&mut cx(sc, out).0, tp, bs, mode, ti, 0.016));
    }
    per(sc, out, r, "pommel", |sc, out| y::shikai::pommel_fire(&mut cx(sc, out).0, tp));
    let sk = |sc: &mut Scene, out: &mut FrameOut, code: i64, sf: i64, ti: i64| y::shikai::sk_moves(&mut cx(sc, out).0, pos, yaw, code, sf, ti);
    for (name, code, sf, ti) in [
        ("nade-cut", 1, 14, 0),
        ("nade-seam-t0", 1, 42, 0),
        ("nade-seam-t2", 1, 42, 2),
        ("halo", 2, 18, 0),
        ("halo-blaze", 3, 18, 2),
        ("as1", 5, 11, 0),
        ("n2a-fan-sweep", 9, 19, 0),
        ("n2a-fan-t0", 9, 20, 0),
        ("n2a-fan-t1", 9, 20, 1),
        ("n2a-fan-t2", 9, 20, 2),
        ("n2a-fan-out", 9, 26, 2),
    ] {
        per(sc, out, r, name, |sc, out| sk(sc, out, code, sf, ti));
    }
    r.extend(["tier-move 0".to_string(), "tier-hz 0".to_string()]); // (YA-SK-TIER, YA-HZ-TIER read only)
    per(sc, out, r, "smear-4", |sc, out| {
        vfx_smear(&mut cx(sc, out).0, &tr, &mut sm, 4);
    });
    for (name, code, ti) in [
        ("stance-1-t0", 1, 0),
        ("stance-1-t1", 1, 1),
        ("stance-1-t2", 1, 2),
        ("stance-2-t0", 2, 0),
        ("stance-2-t1", 2, 1),
        ("stance-2-t2", 2, 2),
        ("stance-3-ember", 3, 0),
    ] {
        per(sc, out, r, name, |sc, out| y::shikai::stance_fire(&mut cx(sc, out).0, tp, bs, code, ti));
    }
    r.push("tier-stance 0".into()); // (YA-STANCE-TIER reads only)
    let j = *jm(sc, p1);
    for (name, heat) in [("scars-100", 100.0), ("scars-60", 60.0), ("scars-20", 20.0), ("scars-5", 5.0)] {
        per(sc, out, r, name, |sc, out| {
            let (mut c, fl) = cx(sc, out);
            y::blaze::scar_glow(&mut c, &fl.kn.kits.ya, &j, heat);
        });
    }
    for (name, age) in [("ennetsu-rise", 0), ("ennetsu-full", 8), ("ennetsu-dying", 24)] {
        let en = Hazard { z: 0.0, ..h(HazardKind::YaCol, 0.0, 2.5, 30, age, 0, 25.0, 1, n, None) };
        per(sc, out, r, name, |sc, out| hz_look(sc, m, out, &en, y::hz_ennetsu));
    }
    let tl = h(HazardKind::Wave, -4.0, 1.75, 48, 20, 0, 25.0, 1, p1, Some(60.0));
    per(sc, out, r, "tornado-lean", |sc, out| hz_look(sc, m, out, &tl, y::hz_tornado));
    per(sc, out, r, "ring-close", |sc, out| {
        let sides = Sides::of(sc, m);
        let (mut c, fl) = cx(sc, out);
        y::blaze::ring_close(&mut c, &fl.kn.kits.ya, m, p1, &sides, 13);
    });
    per(sc, out, r, "blaze-in-edge", |sc, out| y::blaze::blaze_in_look(&mut cx(sc, out).0, tp, bs, 8));
    per(sc, out, r, "blaze-in-ring", |sc, out| y::blaze::blaze_in_look(&mut cx(sc, out).0, tp, bs, 14));
    per(sc, out, r, "fist", |sc, out| y::blaze::fist_fire(&mut cx(sc, out).0, tp, yaw, 10));
    per(sc, out, r, "nade-seam-8m", |sc, out| sk(sc, out, 8, 44, 2));
    per(sc, out, r, "smear-5", |sc, out| {
        vfx_smear(&mut cx(sc, out).0, &tr, &mut sm, 5);
    });
    r.push("plant-spot-ikkotsu 0".into()); // (YAMA-PLANTED reads only)
    for (name, k, cfs) in [
        ("shiranui", YaCine::Shiranui, &[30, 50, 60, 100, 118, 124, 130, 160][..]),
        ("ennetsu", YaCine::Ennetsu, &[26, 50, 62, 100, 114, 132, 150, 168][..]),
        ("nadegiri", YaCine::Nadegiri, &[40, 86, 100, 130][..]),
    ] {
        for &cf in cfs {
            per(sc, out, r, &format!("{name}-{cf}"), |sc, out| sc.yama_probe_look(m, k, cf, out));
        }
    }
    r.push("s5-cine-p 0".into()); // (YAMA-S5-CINE-P reads only)
    sc.lines.push(format!("yama shikai consing (10 draws, B): {}", rows.join(", ")));
}
