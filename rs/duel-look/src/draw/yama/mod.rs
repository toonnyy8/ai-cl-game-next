//! port: duel/lisp/yama-art.lisp YAMA-POSE / YAMA-DRAW and duel/lisp/yama-look.lisp — Yamamoto's in-match looks (docs/bevy/M4B_NOTES.md
//! §6): the hem's swing (hem-spring.lisp), the garb's trailing spring, the Shikai's and 爆炎's fire on the blade, the pointer stances,
//! the moves' own looks, the scars, the fire hazards' looks (`shikai`, `blaze`), the Bankai's dead of 南, 東's tear, 西's garb and flame,
//! 天地灰尽's band and ash (`bankai`), and the kit hooks :planted, :armored-fx, :victim-look. Cosmetic: reads the drawn places, the
//! sim's state and the clips; draws the cosmetic stream only where the Lisp calls RND.
//!
//! The Lisp's look globals that outlive a call (`*ya-hem*`, `*ya-lean*`, `*ya-garb-args*`, `*ya-rdt*`, `*ya-dead-n*`, `*ya-as4-hit*`,
//! `*ya-as4-at*`, `*ya-footprints*`) are one `YaLook` in the Lisp's layout: the per-side ones side-indexed inside, the others shared by
//! both fighters as in the Lisp (a mirror reads what the Lisp reads). The scratch vectors written before they are read (`*ya-tip*`,
//! `*ya-cone*`, `*ya-dead-at*`, `*ya-arc-**` ...) are locals.
// the Lisp's literals as written (CL single-floats: 6.2832, 3.1416 ...), not the f32 consts
#![allow(clippy::approx_constant, clippy::excessive_precision, clippy::too_many_arguments)]
pub mod bankai;
pub mod blaze;
pub mod probe;
pub mod shikai;
pub mod vfx;

use crate::draw::fighter::Sides;
use crate::draw::hem::{hem_pose, hem_step, HemKnobs};
use crate::fx::shapes::{away_from_eye, toon_a, Toon, INK, PAL_EMBER, PAL_FIRE, PAL_HIT};
use crate::fx::Ctx;
use crate::kits::{DrawIn, Shake};
use crate::rig::{joint_index, joint_point, Mat4, Proportions, NJ};
use crate::scene::{Model, Scene};
use duel_data::{Clip, Data, Move};
use duel_sim::components::{Cls, Fighter, Form, HzData, Phase, State, YaData};
use duel_sim::ecs::Entity;
use duel_sim::math::{f_hypot, f_max, f_min};
use duel_sim::state::Match;

/// The rig's joints his looks read.
#[derive(Clone, Copy, Debug)]
pub struct YaJi {
    pub weapon_r: usize,
    pub hand_r: usize,
    pub lower_arm_r: usize,
    pub pelvis: usize,
}

/// His clips the looks compare by address (CLIP-NAME).
#[derive(Clone, Copy)]
pub struct YaClips<'d> {
    pub st_cane: &'d Clip,
    pub shiranui: &'d Clip,
    pub st_enjo: &'d Clip,
    pub st_minami: &'d Clip,
    pub sk_grab: &'d Clip,
    pub sk_crawl: &'d Clip,
}

/// yama-look.lisp's / yama-art.lisp's tables and knobs (tuning.json, never retyped), the bodies his looks pose (the skeleton for the
/// dead, his three for 西's arc) with their proportions.
pub struct Knobs<'d> {
    pub hem: HemKnobs,
    /// `*ya-scar-v*`: per scar the joint, the centre x y z (z 4 mm out along the normal), the half-length's x y.
    pub scar_v: [(usize, [f32; 5]); 12],
    pub ash_tints: [[f32; 3]; 8],
    pub ash_flash: [f32; 8],
    pub ash_joints: [usize; 9],
    /// `*ya-plants*`: (move, from, to, (ahead right)).
    pub plants: Vec<(&'d str, i64, i64, (f32, f32))>,
    pub reach_moves: Vec<&'d str>,
    pub charge_reach: [f32; 2],
    pub garb_sizes: [f32; 3],
    pub dead_cap: usize,
    pub s5_cines: Vec<&'d str>,
    pub clips: YaClips<'d>,
    /// The skeleton's body and proportions (YA-DEAD), his bodies' proportions (YA-WEST-ARC's FK).
    pub skeleton: (&'d duel_data::Body, Proportions),
    pub bodies: Vec<(&'d str, Proportions)>,
    pub ji: YaJi,
    /// 西's garb's height (+YA-GARB-H+, 1.1 x his hurt height: a look literal, pinned by tests/yama_look.rs).
    pub garb_h: f32,
    /// The sim numbers the looks take as constants (yama-look.lisp's host-checked defconstants, read here from the data as art.lisp's
    /// constants block checks them): +YA-WAVE-HALF+ (`*wave-box*`'s second), +YA-SPIRAL-SPEED+ / +YA-TORNADO-SPEED+ (NS1a's / NS1c's
    /// :speed), +YA-DOME-NEAR+ / -FAR+ (爆炎 NS2b's :near / :far), +YA-ARENA-IN+ (`*arena-radius*` less 0.5), +YA-RING-BAND+, +YA-COL-DELAY+
    /// (NS1b's :delay), +YA-FIRE-H+, +YA-TOWER-AHEAD+, +YA-TOWER-H+, +YA-TOWER-L2+, +YA-GARB-S1+ / S2+ (`*ya-garb-size*`), +YA-TOWER-RAISE2+
    /// (`*ya-tower-stand*` + NSb's frames after its S), `*ya-heat-ns*` (YA-STANCE-TIER's cap).
    pub wave_half: f32,
    pub spiral_speed: f32,
    pub tornado_speed: f32,
    pub dome_near: f32,
    pub dome_far: f32,
    pub arena_in: f32,
    pub ring_band: f32,
    pub col_delay: f32,
    pub fire_h: f32,
    pub tower_ahead: f32,
    pub tower_h: f32,
    pub tower_l2: f32,
    pub garb_s: [f32; 2],
    pub tower_raise2: i64,
    pub heat_ns: f32,
}

impl<'d> Knobs<'d> {
    pub fn new(d: &'d Data) -> Knobs<'d> {
        let t = |k: &str| d.tuning.get(k).unwrap_or_else(|| panic!("tuning {k}"));
        let x = |v: &duel_data::tuning::Value| v.as_f64().unwrap() as f32;
        let rows = |k: &str| t(k).as_array().unwrap_or_else(|| panic!("tuning {k}")).iter().map(|r| r.as_array().unwrap().as_slice());
        let names = |k: &str| t(k).as_array().unwrap().iter().map(|v| v.as_str().unwrap()).collect::<Vec<_>>();
        let j = |n: &str| joint_index(&d.rig, n);
        // *ya-scar-v*: (* a (/ pi 180)) is a double, so the half-length's x y are doubles rounded once
        let mut scar_v = [(0usize, [0.0f32; 5]); 12];
        for (i, r) in rows("*YA-SCARS*").enumerate() {
            let (p, sx, sy, sz, len, a) = (r[0].as_str().unwrap(), x(&r[1]), x(&r[2]), x(&r[3]), x(&r[4]), r[5].as_f64().unwrap());
            let rr = a * (std::f64::consts::PI / 180.0);
            let h = 0.5 * len;
            let sg = if sz > 0.0 { 1.0 } else if sz < 0.0 { -1.0 } else { 0.0 };
            scar_v[i] = (j(p), [sx, sy, sz + 0.004 * sg, (h as f64 * libm::cos(rr)) as f32, (h as f64 * libm::sin(rr)) as f32]);
        }
        let tints: Vec<[f32; 3]> = rows("*YA-ASH-TINTS*").map(|r| [x(&r[0]), x(&r[1]), x(&r[2])]).collect();
        let fl: Vec<f32> = t("*YA-ASH-FLASH*").as_array().unwrap().iter().map(x).collect();
        let aj: Vec<usize> = t("*YA-ASH-JOINTS*").as_array().unwrap().iter().map(|v| v.as_i64().unwrap() as usize).collect();
        let cr: Vec<f32> = t("*YA-CHARGE-REACH*").as_array().unwrap().iter().map(x).collect();
        let gs: Vec<f32> = t("*YA-GARB-SIZES*").as_array().unwrap().iter().map(x).collect();
        let gsz: Vec<f32> = t("*YA-GARB-SIZE*").as_array().unwrap().iter().map(x).collect();
        let clip = |n: &str| d.clips.get(n).unwrap_or_else(|| panic!("clip {n}"));
        let props = |n: &str| Proportions::of(&d.rig, &d.bodies[n]);
        let f = |k: &str| duel_data::tuning::knob::<f32>(&d.tuning, k).unwrap();
        let mv = |form: &str, n: &str| duel_sim::kit::kit_move(d, duel_sim::kit::find_kit(d, "yamamoto", form), n).unwrap_or_else(|| panic!("{form} {n}"));
        let n3b = mv("bankai", "ya-e-n3b");
        let bodies = ["yamamoto", "yamamoto-bare", "yamamoto-tybw"].map(|n| (d.bodies.get_key_value(n).expect("his body").0.as_str(), props(n))).into_iter().collect();
        Knobs {
            hem: crate::draw::hem::knobs(d),
            scar_v,
            ash_tints: tints.try_into().unwrap(),
            ash_flash: fl.try_into().unwrap(),
            ash_joints: aj.try_into().unwrap(),
            plants: rows("*YA-PLANTS*")
                .map(|r| {
                    let sp = r[3].as_array().unwrap();
                    (r[0].as_str().unwrap(), r[1].as_i64().unwrap(), r[2].as_i64().unwrap(), (x(&sp[0]), x(&sp[1])))
                })
                .collect(),
            reach_moves: names("*YA-REACH-MOVES*"),
            charge_reach: cr.try_into().unwrap(),
            garb_sizes: gs.try_into().unwrap(),
            dead_cap: t("*YA-DEAD-CAP*").as_i64().unwrap() as usize,
            s5_cines: names("*YA-S5-CINES*"),
            clips: YaClips {
                st_cane: clip("ya-st-cane"),
                shiranui: clip("ya-shiranui"),
                st_enjo: clip("ya-st-enjo"),
                st_minami: clip("ya-st-minami"),
                sk_grab: clip("sk-grab"),
                sk_crawl: clip("sk-crawl"),
            },
            skeleton: (&d.bodies["skeleton"], props("skeleton")),
            bodies,
            ji: YaJi { weapon_r: j("weapon-r"), hand_r: j("hand-r"), lower_arm_r: j("lower-arm-r"), pelvis: j("pelvis") },
            garb_h: 1.815,
            wave_half: x(&t("*WAVE-BOX*").as_array().unwrap()[1]),
            spiral_speed: mv("base", "ya-n1a").params.speed.expect("NS1a :speed"),
            tornado_speed: mv("base", "ya-n1c").params.speed.expect("NS1c :speed"),
            dome_near: mv("blaze", "ya-b-n2b").params.near.expect("爆炎 NS2b :near"),
            dome_far: mv("blaze", "ya-b-n2b").params.far.expect("爆炎 NS2b :far"),
            arena_in: f("*ARENA-RADIUS*") - 0.5,
            ring_band: f("*YA-RING-BAND*"),
            col_delay: mv("base", "ya-n1b").params.delay.expect("NS1b :delay") as f32,
            fire_h: f("*YA-FIRE-H*"),
            tower_ahead: f("*YA-TOWER-AHEAD*"),
            tower_h: f("*YA-TOWER-H*"),
            tower_l2: f("*YA-TOWER-L2*"),
            garb_s: gsz.try_into().unwrap(),
            tower_raise2: duel_data::tuning::knob::<i64>(&d.tuning, "*YA-TOWER-STAND*").unwrap() + (duel_sim::kit::mv_total(n3b) - n3b.s as i64),
            heat_ns: f("*YA-HEAT-NS*"),
        }
    }
}

/// yama-look.lisp's / yama-art.lisp's look globals that outlive a call (the Lisp's layout; see the module note).
#[derive(Clone, Debug)]
pub struct YaLook {
    /// `*ya-hem*`: the hem spring, 16 floats a side.
    pub hem: [f32; 32],
    /// `*ya-rdt*` [0]: the last YAMA-DRAW's effect seconds (his cinematics' looks read it: Task 7).
    pub rdt: f32,
    /// `*ya-footprints*` (debug 87481).
    pub footprints: bool,
    /// `*ya-lean*`: the garb's trailing spring, 8 floats a side.
    pub lean: [f32; 16],
    /// `*ya-garb-args*`: x z k, the lean x z, the wings' flatness.
    pub garb_args: [f32; 6],
    /// `*ya-as4-hit*`: per side the noted 天地灰尽 hit's CLS-T and the match tick it was first drawn on (-1: none).
    pub as4_hit: [i64; 4],
    /// `*ya-as4-at*`: per side where he stood (x z) and his yaw.
    pub as4_at: [f32; 6],
    /// `*ya-dead-n*`: the dead drawn this frame.
    pub dead_n: usize,
}

impl Default for YaLook {
    fn default() -> Self {
        YaLook { hem: [0.0; 32], rdt: 0.0, footprints: false, lean: [0.0; 16], garb_args: [0.0; 6], as4_hit: [-1; 4], as4_at: [0.0; 6], dead_n: 0 }
    }
}

// ---------------------------------------------------------------- shared helpers (yama-look.lisp's macros)

/// %YA-K: a fade K as the presence of a low-heat ribbon (0.69 .. 0.97).
pub(crate) fn ya_k(k: f32) -> f32 {
    0.69 + 0.29 * k
}
/// %YA-HF: the tier's share of the height and of the tongues.
pub(crate) fn hf(tier: i64) -> f32 {
    match tier {
        0 => 0.6,
        1 => 0.8,
        _ => 1.0,
    }
}
/// %YA-CORE: the tier's white core, a share of the width.
pub(crate) fn core(tier: i64) -> f32 {
    match tier {
        0 => 0.0,
        1 => 0.3,
        _ => 0.6,
    }
}
/// %YA-UP: the tier's growth over batch 1's silhouette.
pub(crate) fn up(tier: i64) -> f32 {
    0.55 + 0.75 * hf(tier)
}
/// port: yama-look.lisp YA-HEAT-TIER — 2 in 爆炎 or for a full spend (25), 1 for part of it, 0 for none.
pub fn heat_tier(paid: f32, blaze: bool) -> i64 {
    if blaze || paid >= 24.99 {
        2
    } else if paid > 0.001 {
        1
    } else {
        0
    }
}

/// TOON-RIBBON with :PAL (both ends' presence (TOON-A PAL K)).
pub(crate) fn rib(c: &mut Ctx, p: [f32; 3], a: [f32; 3], w0: f32, w1: f32, heat: [f32; 2], seed: f32, wob: f32, pal: f32, k: f32, ph: f32, sway: f32, segs: usize) {
    crate::fx::paint::flame_ribbon(c, p, a, w0, w1, &Toon { heat, wob, ph, sway, segs, ..Toon::new(seed, toon_a(pal, k)) }); // (PAINT FLAMES)
}

/// port: yama-look.lisp %YA-TONGUE — one tongue of his fire from P along A, base half-width W: an EMBER backing behind it (BACK), the PAL
/// mass, and for TIER 1 / 2 a white core over its lower half in front.
pub(crate) fn ya_tongue(c: &mut Ctx, p: [f32; 3], a: [f32; 3], w: f32, tier: i64, k: f32, seed: f32, ph: f32, segs: usize, back: bool, pal: f32) {
    let (k, sd) = (ya_k(k), -1.0 - seed.abs());
    let paint = c.fx.paint_mesh != 0; // (painted: one strip in the palette's paints, no backing, no core)
    if back && !paint {
        let b = away_from_eye(c.cam, p, 0.05);
        rib(c, b, [1.12 * a[0], 1.12 * a[1], 1.12 * a[2]], 1.25 * w, 0.0, [0.3, 0.12], sd - 300.0, 0.3, PAL_EMBER, k, ph, 0.04, segs);
    }
    rib(c, p, a, w, 0.0, [0.3, 0.12], sd, 0.3, pal, k, ph, 0.04, segs);
    if tier > 0 && !paint {
        let cw = if tier == 1 { 0.3 } else { 0.6 };
        let cp = away_from_eye(c.cam, p, -0.03);
        rib(c, cp, [0.5 * a[0], 0.5 * a[1], 0.5 * a[2]], cw * w, 0.0, [0.3, 0.12], sd - 600.0, 0.2, PAL_HIT, k, ph, 0.04, 3);
    }
}

/// %YA-TONGUE with its defaults (:segs 4 :back t :pal FIRE).
pub(crate) fn ya_tongue4(c: &mut Ctx, p: [f32; 3], a: [f32; 3], w: f32, tier: i64, k: f32, seed: f32, ph: f32) {
    ya_tongue(c, p, a, w, tier, k, seed, ph, 4, true, PAL_FIRE);
}

/// port: yama-look.lisp %YA-SEG — a strand of his fire from P0 to P1, half-widths W0 .. W1: the PAL mass, the tier's white core inside.
pub(crate) fn ya_seg(c: &mut Ctx, p0: [f32; 3], p1: [f32; 3], w0: f32, w1: f32, tier: i64, k: f32, seed: f32, ph: f32, pal: f32) {
    let a = [p1[0] - p0[0], p1[1] - p0[1], p1[2] - p0[2]];
    let (k, sd) = (ya_k(k), -1.0 - seed.abs());
    // (an ink strand carries its load in the heat lane: fire's low heat would read as a split dry tail end to end)
    let heat = if pal >= INK { [0.9, 0.6] } else { [0.3, 0.2] };
    rib(c, p0, a, w0, w1, heat, sd, 0.25, pal, k, ph, 0.02, 2);
    if tier > 0 && c.fx.paint_mesh == 0 {
        let cw = if tier == 1 { 0.3 } else { 0.6 };
        let cp = away_from_eye(c.cam, p0, -0.03);
        rib(c, cp, a, cw * w0, cw * w1, [0.3, 0.2], sd - 600.0, 0.15, PAL_HIT, k, ph, 0.02, 2);
    }
}

/// `(getf (hazard-data hz) KEY 0)` of his fire's plist (:garb, :level, :tower-garb; 0 when absent).
pub(crate) fn hz_get(hz: &duel_sim::components::Hazard, key: &str) -> i64 {
    match (&hz.data, key) {
        (HzData::Ya(YaData::Fire { garb, .. } | YaData::Tower { garb, .. } | YaData::Heap { garb, .. }), "garb") => *garb,
        (HzData::Ya(YaData::Tower { level, .. } | YaData::Heap { level, .. }), "level") => *level,
        (HzData::Ya(YaData::Fire { fall: Some((lv, _)), .. }), "level") => *lv,
        (HzData::Ya(YaData::Fire { fall: Some((_, tg)), .. }), "tower-garb") => *tg,
        _ => 0,
    }
}

/// port: yama-look.lisp YA-HZ-TIER — the tier of his fire hazard: its data's :heat, 2 while its owner is in 爆炎.
pub(crate) fn hz_tier(m: &Match, hz: &duel_sim::components::Hazard) -> i64 {
    let heat = match hz.data {
        HzData::Ya(d) => d.heat(),
        _ => 0.0,
    };
    let o = hz.owner;
    heat_tier(heat, m.ents.alive(o) && m.fighter.get(o).is_some_and(|f| f.form == Form::Blaze))
}

// ---------------------------------------------------------------- the kit hooks

/// port: yama-art.lisp YAMA-POSE (KIT-HOOK :pose) — the hem's swing on the posed joints (none in the Bankai's robe).
pub fn yama_pose(m: &Match, e: Entity, md: &mut Model, ya: &mut YaLook, clock: f32) {
    let f = m.fighter.get(e).expect("a fighter");
    let on = f.kit.expect("a kit").form != Form::Bankai;
    hem_pose(&mut md.joints, &mut ya.hem, 16 * f.side as usize, on, clock);
}

/// port: yama-look.lisp YAMA-PLANTED (KIT-HOOK :planted) — the constant (ahead right) of `*ya-plants*` while MV's main phase is inside
/// its window, else none.
pub fn yama_planted(kn: &Knobs, f: &Fighter, mv: Option<&Move>) -> Option<(f32, f32)> {
    let mv = mv.filter(|_| f.phase == Some(Phase::Main))?;
    let p = kn.plants.iter().find(|p| p.0 == mv.name)?;
    (p.1 <= f.sf && f.sf < p.2).then_some(p.3)
}

/// port: yama-look.lisp YAMA-VICTIM-LOOK (KIT-HOOK :victim-look; ATT is Yamamoto) — the victim's tint and flash while 天地灰尽's ash
/// lasts, else none.
pub fn yama_victim_look(m: &Match, ya: &YaLook, kn: &Knobs, att: Entity) -> (Option<[f32; 3]>, Option<f32>) {
    let side = m.fighter.get(att).map_or(0, |f| f.side as usize);
    let age = bankai::as4_age(m, ya, side);
    let lv = if age >= 0 && m.cine.is_none() { bankai::ash_level(age) } else { 0 };
    if lv > 0 { (Some(kn.ash_tints[lv as usize]), Some(kn.ash_flash[lv as usize])) } else { (None, None) }
}

/// port: yama-look.lisp YAMA-ARMORED-FX (KIT-HOOK :armored-fx) — an NA absorbed on 西's armour: the garb's block facing the attacker
/// and the scorch on the attacker's sword hand.
pub fn yama_armored_fx(sc: &mut Scene, m: &Match, def: Entity, x: f32, y: f32, z: f32) {
    if m.fighter.get(def).is_none_or(|f| f.form != Form::Bankai) {
        return;
    }
    let att = duel_sim::fighter::opp_of(m, def);
    let (dx, dz) = crate::fx::feedback::hit_dir(m, def, att);
    let hand = sc.fl.kn.kits.ya.ji.hand_r;
    let v = sc.models.iter().find(|md| md.e == att).map_or([0.0; 3], |md| joint_point(&md.joints[hand], [0.0, 0.0, 0.0]));
    let c = &mut sc.em();
    vfx::vfx_garb_block(c, x, y, z, dx, dz);
    vfx::vfx_scorch(c, v[0], v[1], v[2]);
}

/// port: yama-cine.lisp YAMA-S5-CINE-P — is E the attacker of a running Shikai Kikon cinematic (its look draws the blade's fire)?
fn s5_cine_p(m: &Match, kn: &Knobs, e: Entity) -> bool {
    m.cine.as_ref().is_some_and(|c| c.a == e && kn.s5_cines.contains(&c.name.lisp()))
}

/// port: yama-look.lisp YA-SK-TIER — the tier of E's own move: 2 in 爆炎; in the Shikai the heat his NS segment paid, 0 else.
fn sk_tier(m: &Match, e: Entity, f: &Fighter, mv: Option<&Move>) -> i64 {
    let paid = if mv.is_some() && f.cls == Some(Cls::Ns) { duel_sim::yama::heat::seg_heat(m, e) } else { 0.0 };
    heat_tier(paid, f.form == Form::Blaze)
}

/// port: yama-look.lisp YA-STANCE-TIER — the heat his next NS segment would pay (up to 25); 2 in 爆炎.
fn stance_tier(m: &Match, kn: &Knobs, e: Entity, blaze: bool) -> i64 {
    heat_tier(f_min(m.gauges.get(e).map_or(0.0, |g| g.meter), kn.heat_ns), blaze)
}

/// port: yama-look.lisp YAMA-LEAN-STEP — step side SIDE's garb spring to his pelvis at X Z after DT effect seconds; VT the velocity's
/// seconds (DT without a cinematic's slow motion).
fn lean_step(v: &mut [f32; 16], side: usize, x: f32, z: f32, dt: f32, vt: f32) {
    let o = 8 * side;
    let (dx, dz) = (x - v[o], z - v[o + 1]);
    let d = f_hypot(dx, dz);
    (v[o], v[o + 1]) = (x, z);
    if dt > 0.0 {
        if d <= 0.6 {
            let sp = d / vt;
            let s = if sp > 10.0 { 10.0 / sp } else { 1.0 };
            let a = f_min(1.0, 25.0 * dt);
            v[o + 2] += a * (s * (dx / vt) - v[o + 2]);
            v[o + 3] += a * (s * (dz / vt) - v[o + 3]);
        }
        let (tx, tz) = (-0.09 * v[o + 2], -0.09 * v[o + 3]);
        let tl = f_hypot(tx, tz);
        let c = if tl > 0.6 { 0.6 / tl } else { 1.0 };
        let n = duel_sim::cl::floor_f32(0.99 + 60.0 * dt).clamp(1, 4);
        let h = dt / n as f32;
        let (tx, tz) = (c * tx, c * tz);
        for _ in 0..n {
            v[o + 6] += h * (100.0 * (tx - v[o + 4]) - 8.0 * v[o + 6]);
            v[o + 7] += h * (100.0 * (tz - v[o + 5]) - 8.0 * v[o + 7]);
            v[o + 4] += h * v[o + 6];
            v[o + 5] += h * v[o + 7];
        }
    }
}

/// port: yama-look.lisp YAMA-LEAN-DRAW — step side SIDE's garb spring to his posed pelvis on `*ya-rdt*`, then make it the lean of the
/// garbs he draws (YAMA-LEAN-USE). TS the cinematic's time scale (`*cine-time-scale*`).
pub fn lean_draw(ya: &mut YaLook, kn: &Knobs, jm: &[Mat4; NJ], side: usize, ts: f32) {
    let p = &jm[kn.ji.pelvis];
    let dt = ya.rdt;
    let vt = dt / f_max(0.05, ts);
    lean_step(&mut ya.lean, side, p[12], p[14], dt, vt);
    lean_use(ya, side);
}

/// port: yama-look.lisp YAMA-LEAN-USE — the next garbs drawn lean as side SIDE's spring says (the wings upright).
pub fn lean_use(ya: &mut YaLook, side: usize) {
    let o = 8 * side;
    (ya.garb_args[3], ya.garb_args[4], ya.garb_args[5]) = (ya.lean[o + 4], ya.lean[o + 5], 0.0);
}

/// port: yama-art.lisp YAMA-DRAW (KIT-HOOK :draw) — the hem spring, the garb spring, a new frame for the dead; the Bankai: 西's form
/// aura, the moves' own looks, 西's flame, 天地灰尽's burn, band and ash, 南's cracks, East's smoke; the Shikai / 爆炎: the scars, the
/// blade's fire, the stances' fire, the entry, the pommel, the moves' own looks, IKKOTSU's fist, NS2b's ring closing; the footprints.
pub fn yama_draw(c: &mut Ctx, _shake: Shake, m: &Match, e: Entity, sides: &Sides, di: &mut DrawIn, d: &Data, rdt: f32) {
    let f = m.fighter.get(e).expect("a fighter");
    let kn = &di.kn.kits.ya;
    let side = f.side as usize;
    let form = f.kit.expect("a kit").form;
    let bankai = form == Form::Bankai;
    let mv = duel_sim::fighter::current_move(f).map(|id| duel_sim::fighter::mv(m, id));
    let (pos, yaw) = sides.at(m, e);
    {
        let ya = &mut di.ks.ya;
        hem_step(&mut ya.hem, 16 * side, rdt, &kn.hem);
        ya.rdt = rdt;
        lean_draw(ya, kn, &di.md.joints, side, di.cine_ts);
        ya.dead_n = 0;
    }
    let md: &Model = di.md;
    let garb = duel_sim::yama::state::yss(m, e).map_or(0, |s| s.garb);
    if bankai
        && (f.ptr == 2 || (f.tmp == 2 && f.state == State::Move) || garb > 0)
        && md.alpha > 0.5
        && di.aura_off != Some(e)
        && !m.cine.as_ref().is_some_and(|cn| cn.name.lisp() == "YAMA-NISHI-CINE")
    {
        bankai::garb_at(c, m, &mut di.ks.ya, kn, &md.joints, f, garb, duel_sim::fighter::yaw_of(m, e));
    }
    if let Some(mv) = mv
        && bankai
    {
        let code = bankai::bk_code(mv);
        if code > 0 {
            let cm = f.charge_mult;
            let lv = if cm >= 1.65 { 2 } else if cm >= 1.35 { 1 } else { 0 };
            bankai::bk_moves(c, pos, yaw, code, f.sf, rdt, mv, lv);
        }
        bankai::west_flame(c, m, kn, di.kn.key_ease, d, e, f, md, mv, pos, yaw);
        if mv.name == "ya-e-as4" && f.phase == Some(Phase::Main) && f.sf <= 10 && !md.weapon.is_empty() {
            let w = &d.weapons[md.weapon];
            let (tip, base) = (crate::rig::body_weapon_point(&md.joints, w.len), crate::rig::body_weapon_point(&md.joints, w.base));
            bankai::blade_burn(c, tip, base, 2 * f.sf);
        }
    }
    bankai::as4_look(c, m, &mut di.ks.ya, kn, e, f, pos, yaw, di.ojm, &mut *di.grade_cut, di.win);
    if mv.is_none() && bankai && md.alpha > 0.5 {
        bankai::stance_look(c, kn, pos, md.anim.clip);
    }
    let planted = yama_planted(kn, f, mv);
    if !bankai {
        let main = mv.is_some() && f.phase == Some(Phase::Main);
        let ti = sk_tier(m, e, f, mv);
        let jm = &md.joints;
        let blaze = form == Form::Blaze;
        let clip = md.anim.clip;
        let is = |cl: &Clip| clip.is_some_and(|c| std::ptr::eq(c, cl));
        if blaze && md.alpha > 0.5 {
            blaze::scar_glow(c, kn, jm, m.gauges.get(e).map_or(0.0, |g| g.meter));
        }
        let wr = kn.ji.weapon_r;
        if md.weapon == "ryujin-jakka" && md.alpha > 0.5 && !(mv.is_none() && is(kn.clips.st_cane)) && planted.is_none() && !s5_cine_p(m, kn, e) {
            let tip = joint_point(&jm[wr], [0.0, 0.0, -0.95]);
            let base = joint_point(&jm[wr], [0.0, 0.0, -0.25]);
            let strike = main && mv.is_some_and(|mv| f.sf <= (mv.s + mv.a) as i64);
            let mode = (if blaze { 10 } else { 0 }) + if !strike { 0 } else if f.cls == Some(Cls::Ns) { 2 } else { 1 };
            shikai::blade_fire(c, tip, base, mode, ti, rdt);
            if mv.is_none() && (is(kn.clips.shiranui) || is(kn.clips.st_enjo)) {
                shikai::stance_fire(c, tip, base, if is(kn.clips.shiranui) { 1 } else { 2 }, stance_tier(m, kn, e, blaze));
            }
            if main && mv.is_some_and(|mv| mv.name == "ya-blaze-in") {
                blaze::blaze_in_look(c, tip, base, f.sf);
            }
            if main && mv.is_some_and(|mv| mv.name == "ya-j3") && (7..=12).contains(&f.sf) {
                shikai::pommel_fire(c, joint_point(&jm[wr], [0.0, 0.0, 0.285]));
            }
        }
        if mv.is_none() && is(kn.clips.st_cane) && md.weapon == "ryujin-jakka" && md.alpha > 0.5 && planted.is_none() && !s5_cine_p(m, kn, e) {
            let tip = joint_point(&jm[wr], [0.0, 0.0, -0.95]);
            let base = joint_point(&jm[wr], [0.0, 0.0, -0.25]);
            shikai::stance_fire(c, tip, base, 3, 0);
        }
        if main && let Some(mv) = mv {
            let code = shikai::sk_code(mv);
            if code > 0 {
                shikai::sk_moves(c, pos, yaw, code, f.sf, ti);
            }
            match mv.name.as_str() {
                "ya-b-j3" if (9..=13).contains(&f.sf) => blaze::fist_fire(c, joint_point(&jm[kn.ji.hand_r], [0.0; 3]), yaw, f.sf),
                "ya-b-n2b" if (12..=15).contains(&f.sf) => blaze::ring_close(c, kn, m, e, sides, f.sf),
                _ => {}
            }
        }
    }
    if di.ks.ya.footprints {
        shikai::footprints(c, kn, m, e);
    }
    if bankai && !md.weapon.is_empty() && md.alpha > 0.5 && planted.is_none() {
        let tp = crate::rig::body_weapon_point(&md.joints, d.weapons[md.weapon].len);
        bankai::smoke(c, tp);
    }
}

// ---------------------------------------------------------------- his hazard looks, as `kits::LOOKS` binds them (`kits::HzLookFn`)

type Hb<'a, 'b, 'd> = &'a mut crate::fx::hazard::HzBodies<'b, 'd>;
type Hz = duel_sim::components::Hazard;
type Pos<'a> = &'a dyn Fn(Entity) -> [f32; 3];

/// port: yama-look.lisp YAMA-SPIRAL-LOOK.
pub fn hz_spiral(c: &mut Ctx, w: Hb, m: &Match, hz: &Hz, _pos: Pos, _rdt: f32) {
    shikai::spiral_look(c, &w.fl.kn.kits.ya, m, hz);
}
/// port: yama-look.lisp YAMA-LANCE-LOOK.
pub fn hz_lance(c: &mut Ctx, w: Hb, m: &Match, hz: &Hz, _pos: Pos, rdt: f32) {
    shikai::lance_look(c, &w.fl.kn.kits.ya, m, hz, rdt);
}
/// port: yama-look.lisp YAMA-COLUMN-LOOK.
pub fn hz_column(c: &mut Ctx, w: Hb, m: &Match, hz: &Hz, _pos: Pos, _rdt: f32) {
    shikai::column_look(c, &w.fl.kn.kits.ya, m, hz);
}
/// port: yama-look.lisp YAMA-TORNADO-LOOK.
pub fn hz_tornado(c: &mut Ctx, w: Hb, m: &Match, hz: &Hz, pos: Pos, _rdt: f32) {
    shikai::tornado_look(c, &w.fl.kn.kits.ya, m, hz, pos);
}
/// port: yama-look.lisp YAMA-RING-LOOK.
pub fn hz_ring(c: &mut Ctx, w: Hb, m: &Match, hz: &Hz, _pos: Pos, rdt: f32) {
    shikai::ring_look(c, &w.fl.kn.kits.ya, m, hz, rdt);
}
/// port: yama-look.lisp YAMA-DOME-LOOK.
pub fn hz_dome(c: &mut Ctx, _w: Hb, m: &Match, hz: &Hz, _pos: Pos, rdt: f32) {
    shikai::dome_look(c, m, hz, rdt);
}
/// port: yama-look.lisp YAMA-ENNETSU-LOOK.
pub fn hz_ennetsu(c: &mut Ctx, w: Hb, m: &Match, hz: &Hz, _pos: Pos, rdt: f32) {
    blaze::ennetsu_look(c, &w.fl.kn.kits.ya, m, hz, rdt);
}
/// port: yama-look.lisp YAMA-HANDS-LOOK.
pub fn hz_hands(c: &mut Ctx, w: Hb, _m: &Match, hz: &Hz, _pos: Pos, rdt: f32) {
    bankai::hands_look(c, w.fl, hz, rdt);
}
/// port: yama-look.lisp YAMA-SWARM-LOOK.
pub fn hz_swarm(c: &mut Ctx, w: Hb, _m: &Match, hz: &Hz, _pos: Pos, rdt: f32) {
    bankai::swarm_look(c, w.fl, hz, rdt);
}
/// port: yama-look.lisp YAMA-TOWER-LOOK.
pub fn hz_tower(c: &mut Ctx, w: Hb, m: &Match, hz: &Hz, pos: Pos, rdt: f32) {
    bankai::tower_look(c, w.fl, m, hz, pos, rdt);
}
/// port: yama-look.lisp YAMA-TOPPLE-LOOK.
pub fn hz_topple(c: &mut Ctx, w: Hb, _m: &Match, hz: &Hz, _pos: Pos, rdt: f32) {
    bankai::topple_look(c, w.fl, hz, rdt);
}
/// port: yama-look.lisp YAMA-SHATTER-LOOK.
pub fn hz_shatter(c: &mut Ctx, w: Hb, _m: &Match, hz: &Hz, _pos: Pos, rdt: f32) {
    bankai::shatter_look(c, &w.fl.kn.kits.ya, hz, rdt);
}
/// port: yama-look.lisp YAMA-AS3B-LOOK.
pub fn hz_as3b(c: &mut Ctx, _w: Hb, _m: &Match, hz: &Hz, _pos: Pos, rdt: f32) {
    bankai::as3b_look(c, hz, rdt);
}
/// port: yama-look.lisp YAMA-PILE-LOOK.
pub fn hz_pile(c: &mut Ctx, w: Hb, _m: &Match, hz: &Hz, _pos: Pos, rdt: f32) {
    bankai::pile_look(c, w.fl, hz, rdt);
}
/// port: yama-vfx.lisp YAMA-NADE-LOOK (NADEGIRI's split entity): nothing since art S1.
pub fn hz_nade(_c: &mut Ctx, _w: Hb, _m: &Match, _hz: &Hz, _pos: Pos, _rdt: f32) {
}

/// STYLE_OIL §7.1 (the user, 2026-12-21: 「為什麼山本揮刀時，刀的軌跡不是火焰的顏料片？」, then 「照你建議的做」): his blade's trail of
/// flakes in his flame's paints, never a gush (rate 0: the body sheds as ever): the Shikai and 爆炎 the fire's three paints, the
/// Bankai (Zanka no Tachi, the flame drawn into the blade) ink black and ember. Bound as `YAMA-GUSH` (kits.json `gush`).
pub fn fire_trail(m: &Match, e: Entity, md: &Model, _: &crate::kits::KitState, _: &crate::draw::fighter::Knobs, _: &Data) -> Option<crate::draw::flakes::Gush> {
    if md.weapon.is_empty() {
        return None;
    }
    let bankai = duel_sim::fighter::kit_of(m, e).form == "bankai";
    let paints = if bankai { crate::fx::paint::EMBER_INK } else { crate::fx::paint::paints_of(PAL_FIRE) };
    Some(crate::draw::flakes::Gush { segs: [[[0.0; 3]; 2]; 2], n: 0, paints, rate: 0.0 })
}
