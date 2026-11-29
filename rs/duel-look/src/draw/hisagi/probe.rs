//! port: duel/lisp/hisagi-stills.lisp HISAGI-LOOK-CONS-CHECK, HISAGI-LOOK-CONS-2A, HISAGI-LOOK-CONS-4A (debug 83901) and
//! HISAGI-TIP-CHECK (83902): the look half (`LookEvent::KitProbe`). Each measuring call is the Lisp's: P1's model posed (83902: the FK
//! of the move's clip at the frame) and HS-POSE then HISAGI-DRAW run on the match's state at that row, written on a copy of the match
//! (the Lisp writes the live one and undoes it; the sim half makes the writes that stay: hisagi/stills.rs). Their draws go into
//! `Scene.pre_out`, this frame's first draws (the Lisp's commands run after BEGIN-FRAME); their effects on his look globals, the
//! cosmetic RNG and the FX stay, as in the Lisp. 83901's bytes are the port's (0: the sim half prints its lines); 83902's
//! `duel hisagi tip` lines are computed here (`Scene.lines`): what strikes, measured from his feet, against each window's edge.
use super::{hisagi_draw, hs_pose};
use crate::draw::fighter::{model_and_joints, FighterLooks, Sides};
use crate::draw::frame::DQ_RESERVE;
use crate::draw::FrameOut;
use crate::fx::Ctx;
use crate::kits::DrawIn;
use crate::rig::{joint_point, pose_fk};
use crate::scene::Scene;
use duel_sim::cl::{fmt_fixed_f32 as fx, max_f32};
use duel_sim::components::{Contact, Form, Phase, State};
use duel_sim::ecs::Entity;
use duel_sim::fighter::{id_of, mv, pos_of, yaw_of};
use duel_sim::hisagi::state::{hs, Sickle};
use duel_sim::math::{cos_d, f_cos, f_sin, f_sqrt, sin_d};
use duel_sim::state::Match;

/// The look half of debug CODE (83901, 83902).
pub fn probe(sc: &mut Scene, m: &Match, code: i64) {
    let e = m.p1;
    if !(m.ents.alive(e) && m.fighter.get(e).is_some() && sc.model(e).is_some()) {
        return;
    }
    let mut pre = sc.pre_out.take().unwrap_or_default();
    match code {
        83901 => look_cons(sc, m, e, &mut pre),
        83902 => tip_check(sc, m, e, &mut pre),
        _ => unreachable!("no Hisagi probe {code}"),
    }
    pre.dq.reserve(DQ_RESERVE); // (the frame's own draws follow in this queue: no growth inside `draw_frame`)
    sc.pre_out = Some(pre);
}

/// One HS-POSE then HISAGI-DRAW of E on MC (rdt 0.016, `*pose-at*` AT), into OUT.
fn pose_draw(sc: &mut Scene, mc: &Match, e: Entity, at: [f32; 4], out: &mut FrameOut) {
    let sides = Sides::of(sc, mc);
    let o = mc.fighter.get(e).expect("P1").opp;
    let Scene { data, models, cos, fx, draw, fl, inputs, cine_time_scale, cine, .. } = sc;
    let FighterLooks { ids, kn, toon_y, kits, .. } = fl;
    let mi = models.iter().position(|md| md.e == e).expect("P1's model");
    hs_pose(mc, e, &sides, &mut models[mi], &mut kits.hs, &kn.kits.hs, at);
    let (md, ojm) = model_and_joints(models, mi, o);
    let mut c = Ctx { out, cam: &draw.camera, cos, fx, clock: draw.post.fx_clock };
    let shake = (&mut draw.cam.shake, draw.knobs.shake_mult);
    let di = &mut DrawIn {
        md,
        ojm,
        ks: kits,
        kn,
        ids,
        toon_y: *toon_y,
        cine_ts: *cine_time_scale,
        aura_off: cine.aura_off,
        grade_cut: &mut draw.post.grade_cut,
        win: [inputs.width, inputs.height],
    };
    hisagi_draw(&mut c, shake, mc, e, &sides, di, data, 0.016);
}

/// E's model at CLIP's time T, no blend, posed by the FK at P YAW (POSE-FK! of ANIM-EVAL, his body's scale, hunch and proportions).
fn fk<'d>(sc: &mut Scene<'d>, e: Entity, clip: &str, t: f32, p: [f32; 3], yaw: f32) {
    let data: &'d duel_data::Data = sc.data;
    let c = data.clips.get(clip).unwrap_or_else(|| panic!("no clip {clip}"));
    let FighterLooks { kn, props, .. } = &sc.fl;
    let md = sc.models.iter_mut().find(|md| md.e == e).expect("P1's model");
    (md.anim.clip, md.anim.blend, md.anim.time) = (Some(c), 0.0, t);
    let pose = *md.anim.eval(kn.key_ease);
    let b = &data.bodies[md.body];
    let pr = &props.iter().find(|q| q.0 == md.body).expect("a ported body's proportions").1;
    pose_fk(&pose, pr, p[0], p[1], p[2], yaw, b.scale, b.hunch, &mut md.joints);
}

/// `(joint-point! v jm (ji :weapon-r) 0 0 -0.75)`: the held right rod's point.
fn rod_point(sc: &Scene, e: Entity) -> [f32; 3] {
    let md = sc.model(e).expect("P1's model");
    joint_point(&md.joints[sc.fl.kn.ji.weapon_r], [0.0, 0.0, -0.75])
}

/// E's fighter on MC set in FORM (a raw SETF: the kit stays), bound or not.
fn set_form(mc: &mut Match, e: Entity, form: Form, bound: bool) {
    mc.fighter.get_mut(e).expect("P1").form = form;
    hs(mc, e).bound = bound;
}

/// E's fighter on MC in move NAME's main phase (frame SF), CONTACT.
fn set_move(mc: &mut Match, e: Entity, id: duel_sim::components::MoveId, sf: i64, contact: Option<Contact>) {
    let f = mc.fighter.get_mut(e).expect("P1");
    (f.state, f.mv, f.phase, f.sf, f.contact) = (State::Move, Some(id), Some(Phase::Main), sf, contact);
}

/// The move named N (FIND-MOVE) on MC, as an id.
fn find(mc: &Match, n: &str) -> duel_sim::components::MoveId {
    id_of(mc, duel_sim::kit::find_move(mc.data, n).unwrap_or_else(|| panic!("no move {n}")))
}

/// port: HISAGI-TIP-CHECK's measurement (see the module note). Lines: one a move of `*hs-tip-moves*` whose first window has volumes
/// (each hit frame: a chain strike's free end `*hs-tipv*`, else a let-out crescent's point `*hs-lo*`, else the held right rod's point;
/// along his facing for a line, from him for an arc; the windows' far edges), the bind's reels with the victim off his facing (§28.15),
/// and the Shikai's K string, leaps, 刈's let-outs and TSUMUJI (A1, §27.5, §27.10).
fn tip_check(sc: &mut Scene, m: &Match, e: Entity, pre: &mut FrameOut) {
    let d = m.data;
    let mut mc = m.clone();
    let o = m.p2;
    let (p, yaw) = (pos_of(m, e), yaw_of(m, e));
    let at = [p[0], p[1], p[2], yaw];
    let moves = d.tuning.get("*HS-TIP-MOVES*").and_then(|v| v.as_array()).expect("tuning: *HS-TIP-MOVES*");
    let form_of = |s: &str| match s {
        "bankai" => Form::Bankai,
        "bankai-bind" => Form::BankaiBind,
        _ => panic!("tip move form {s}"),
    };
    for r in moves {
        let (form, name) = (r[0].as_str().expect("a form"), r[1].as_str().expect("a move"));
        let x = duel_sim::kit::find_move(d, name).unwrap_or_else(|| panic!("no move {name}"));
        if x.hits[0].vols.is_empty() {
            continue; // (a :seg-fn window has no edge)
        }
        let kit = duel_sim::kit::find_kit(d, "hisagi", form);
        let own = if matches!(x.kind.as_str(), "kikon" | "breaker") { x.clip2.as_deref().expect("a second clip") } else { &x.clip };
        let clip = duel_sim::kit::kit_move_clip(kit, own);
        let cap = x.hits[0].vols[0][0] > 0.5;
        let id = id_of(&mc, x);
        set_form(&mut mc, e, form_of(form), form == "bankai-bind");
        set_move(&mut mc, e, id, 0, None);
        let mut tips = Vec::new();
        for w in &x.hits {
            for sf in w.from..w.to {
                mc.fighter.get_mut(e).unwrap().sf = sf as i64;
                fk(sc, e, clip, sf as f32 * x.clip_speed / 60.0, p, yaw);
                pose_draw(sc, &mc, e, at, pre);
                let s = &sc.fl.kits.hs;
                let (tp, lo) = (s.tipv, s.lo);
                tips.push(if tp[0] > 0.0 || lo[0] > 0.99 || lo[8] > 0.99 {
                    let l0 = if lo[0] > 0.99 { lo[7] } else { 0.0 };
                    let l8 = if lo[8] > 0.99 { lo[15] } else { 0.0 };
                    max_f32(max_f32(tp[if cap { 1 } else { 0 }], l0), l8)
                } else {
                    let v = rod_point(sc, e);
                    let (dx, dz) = (v[0] - p[0], v[2] - p[2]);
                    if cap { dx * -f_sin(yaw) - dz * f_cos(yaw) } else { f_sqrt(dx * dx + dz * dz) }
                });
            }
        }
        let edges: Vec<String> = x.hits.iter().map(|w| w.vols[0]).map(|v| fx(if cap { v[2] + v[4] } else { v[1] }, 2)).collect();
        let line = format!(
            "duel hisagi tip {}: {} | edge {} ({})",
            format!("{form} {name} {clip}").to_lowercase(),
            join(&tips, 2, " "),
            edges.join(" / "),
            if cap { "line" } else { "arc" }
        );
        sc.lines.push(line); // log-msg
    }
    // §28.15: the bind's reels with the victim DEG round him at D m (his yaw kept): the drawn crescent's point off the victim's feet,
    // the worst over the hit window and the 8 f after it; MATOI on a hit at 0 / 7 deg, whiffed at 30 deg
    let q0 = pos_of(m, o);
    set_form(&mut mc, e, Form::BankaiBind, true);
    let hooks: [(&str, bool, f32, [i64; 3]); 5] = [
        ("hs-b-n1a", true, 3.0, [0, 30, 60]),
        ("hs-b-n1a", true, 6.0, [0, 30, 60]),
        ("hs-b-as1", false, 3.0, [0, 30, 60]),
        ("hs-b-as1", false, 6.0, [0, 30, 60]),
        ("hs-b-n2a", false, 2.5, [0, 7, -30]),
    ];
    for (name, right, dd, degs) in hooks {
        let x = duel_sim::kit::find_move(d, name).unwrap_or_else(|| panic!("no move {name}"));
        let (clip, f0) = (x.clip.as_str(), x.hits[0].from as i64);
        let id = id_of(&mc, x);
        let mut offs = Vec::new();
        for deg in degs {
            // (+ yaw (* (abs deg) (/ pi 180))): `pi` makes it a double, and the victim's place (f32 (- … (* d (sin a))))
            let a = yaw as f64 + deg.abs() as f64 * (std::f64::consts::PI / 180.0);
            let q = [(p[0] as f64 - dd as f64 * sin_d(a)) as f32, (p[2] as f64 - dd as f64 * cos_d(a)) as f32];
            let t = &mut mc.transform.get_mut(o).expect("P2").pos;
            (t[0], t[2]) = (q[0], q[1]);
            set_move(&mut mc, e, id, 0, (name == "hs-b-n2a" && deg >= 0).then_some(Contact::Hit));
            let mut worst = 0.0f32;
            for sf in f0..f0 + 8 {
                mc.fighter.get_mut(e).unwrap().sf = sf;
                fk(sc, e, clip, sf as f32 / 60.0, p, yaw);
                pose_draw(sc, &mc, e, at, pre);
                let v = if right {
                    rod_point(sc, e)
                } else {
                    let ml = &sc.fl.kits.hs.ml;
                    [ml[12] + 0.75 * ml[4], 0.0, ml[14] + 0.75 * ml[6]]
                };
                let (dx, dz) = (v[0] - q[0], v[2] - q[1]);
                worst = max_f32(worst, f_sqrt(dx * dx + dz * dz));
            }
            offs.push(format!("{}° {}", deg.abs(), fx(worst, 2)));
        }
        let note = if name == "hs-b-n2a" {
            "on a hit <= 0.15 wanted at 0 / 7 deg; the 30 deg one a whiff, on its line"
        } else {
            "<= 0.15 wanted"
        };
        sc.lines.push(format!(
            "duel hisagi tip hook {name} {clip} at {} m: {} (the drawn point off the victim's feet, f{f0}-{}; {note})",
            fx(dd, 1),
            offs.join(", "),
            f0 + 7
        ));
    }
    let t = &mut mc.transform.get_mut(o).expect("P2").pos;
    (t[0], t[2]) = (q0[0], q0[2]);
    mc.fighter.get_mut(e).unwrap().contact = None;
    // A1 (§24.1): K1's sweep at x1 / x1.6, the leaps against their arcs' r; K2 / K2J / K3 and TSUMUJI (a :seg-fn window, placed on
    // the victim) as how far the drawn sickle sits off his feet
    set_form(&mut mc, e, Form::Base, false);
    let base: [(&str, i64); 13] = [
        ("hs-k1", 0),
        ("hs-k1", 60),
        ("hs-j2k", 0),
        ("hs-j3k", 0),
        ("hs-k2", 0),
        ("hs-k2j", 0),
        ("hs-k3", 0),
        ("hs-n2a", 0),
        ("hs-n2b", 0),
        ("hs-n2c", 0),
        ("hs-as2", 0),
        ("hs-as2b", 0),
        ("hs-as1", 0),
    ];
    for (name, n) in base {
        let id = duel_sim::hisagi::hooks::scaled(&mc, name, n);
        let x = mv(&mc, id);
        let (clip, hw) = (x.clip.as_str(), &x.hits[0]);
        let st = hs(&mut mc, e);
        (st.charge, st.kstr) = (n, n > 0);
        set_move(&mut mc, e, id, 0, None);
        let mut tips = Vec::new();
        for sf in hw.from..hw.to {
            mc.fighter.get_mut(e).unwrap().sf = sf as i64;
            fk(sc, e, clip, sf as f32 / 60.0, p, yaw);
            pose_draw(sc, &mc, e, at, pre);
            let s = &sc.fl.kits.hs;
            tips.push(if hw.seg.is_some() {
                s.foe_d
            } else if s.lo[0] > 0.99 || s.lo[8] > 0.99 {
                max_f32(if s.lo[0] > 0.99 { s.lo[7] } else { 0.0 }, if s.lo[8] > 0.99 { s.lo[15] } else { 0.0 })
            } else {
                let v = rod_point(sc, e);
                let (dx, dz) = (v[0] - p[0], v[2] - p[2]);
                f_sqrt(dx * dx + dz * dz)
            });
        }
        let note = match (hw.seg.is_some(), name) {
            (true, "hs-as1") => format!(
                "off the victim (§27.10: its orbit {}; <= {} wanted, the capsule's r + 0.15)",
                fx(sc.fl.kn.kits.hs.tsumuji_orbit, 2),
                fx(mc.knobs.hs_seg_r + 0.15, 2)
            ),
            (true, _) => "off the victim (0 wanted)".to_string(),
            _ => format!("edge {} (arc)", fx(hw.vols[0][1], 2)),
        };
        let x1 = duel_sim::hisagi::state::charge_scale(&mc.knobs, n);
        sc.lines.push(format!("duel hisagi tip base {name} x{} {clip}: {} | {note}", fx(x1, 2), join(&tips, 2, " ")));
    }
}

/// `~{~,Nf~^SEP~}`.
fn join(v: &[f32], n: u32, sep: &str) -> String {
    v.iter().map(|&x| fx(x, n)).collect::<Vec<_>>().join(sep)
}

/// The cons checks' rows: what each sets before its 10 calls.
#[derive(Clone, Copy)]
enum Row {
    /// AT: the move at its frame (`:move`, `:main`), its clip there when one is named.
    At(&'static str, i64, Option<&'static str>),
    /// Neutral (`:idle`, no move) with CLIP.
    Idle(&'static str),
    /// Only the clip changes.
    Clip(&'static str),
    SickleTo(Sickle),
    Charge(i64),
    /// The move becomes HS-SCALED's copy of NAME at a charge of N.
    Scaled(&'static str, i64),
    Touch(Option<Contact>),
    FormTo(Form),
    Bound(bool),
    Zan(i64),
    /// `*hs-kin*` T, `*hs-kin-t*` this many ticks ago.
    Kin(i64),
    /// The 10 calls.
    Calls,
}

/// port: HISAGI-LOOK-CONS-CHECK, -2A and -4A's measuring calls, in order (their bytes are not kept: the port's are 0).
fn look_cons<'d>(sc: &mut Scene<'d>, m: &Match, e: Entity, pre: &mut FrameOut) {
    use Row::*;
    let (p, yaw) = (pos_of(m, e), yaw_of(m, e));
    let at = [p[0], p[1], p[2], yaw];
    let ct = m.fighter.get(e).expect("P1").contact;
    let (c0, t0) = {
        let a = &sc.model(e).expect("P1's model").anim;
        (a.clip, a.time)
    };
    let restore = |sc: &mut Scene<'d>| {
        let md = sc.models.iter_mut().find(|md| md.e == e).expect("P1's model");
        (md.anim.clip, md.anim.time) = (c0, t0);
    };
    let k = |n: &'static str, f: i64, c: &'static str| At(n, f, Some(c));
    let check: &[Row] = &[
        Calls,
        SickleTo(Sickle::Out),
        Calls,
        k("hs-k1", 18, "hs-s-nagi"),
        Calls,
        k("hs-k2", 21, "hs-s-noko"),
        Calls,
        k("hs-k2", 12, "hs-s-noko"),
        Calls,
        k("hs-k3", 23, "hs-s-tsui"),
        Calls,
        k("hs-k3", 19, "hs-s-tsui"),
        Calls,
        k("hs-j3k", 15, "hs-s-tobi-rin"),
        Calls,
        k("hs-kaza", 20, "hs-s-kaza"),
        Calls,
        SickleTo(Sickle::In),
        k("hs-j1", 9, "hs-s-sen"),
        Calls,
        k("hs-j3", 10, "hs-s-rin"),
        Calls,
        k("hs-k3", 24, "hs-s-kari"),
        Calls,
        Charge(40),
        k("hs-kaza-j", 30, "hs-s-kaza"),
        Calls,
        k("hs-k1", 19, "hs-s-nagi"),
        Scaled("hs-k1", 40),
        Calls,
        k("hs-k3", 24, "hs-s-tsui"),
        Scaled("hs-k3", 40),
        Calls,
        Charge(0),
        k("hs-shibari", 30, "hs-s-shibari"),
        Touch(Some(Contact::Hit)),
        Calls,
        Touch(ct),
        k("hs-breaker", 9, "hs-s-kubikake"),
        Calls,
        // the Bankai's look, a bind
        Idle("hs-k-stance"),
        FormTo(Form::Bankai),
        Calls,
        Bound(true),
        Calls,
        Bound(false),
        k("hs-r-j3", 14, "hs-k-sensa"),
        Calls,
        k("hs-r-k2", 28, "hs-k-g-k2"),
        Touch(Some(Contact::Hit)),
        Calls,
        Touch(ct),
        k("hs-r-kubikake", 12, "hs-k-kubikake"),
        Calls,
        k("hs-r-l", 23, "hs-k-saharai"),
        Calls,
        k("hs-r-sp1", 21, "hs-k-raiden"),
        Calls,
        k("hs-r-sp2", 31, "hs-k-ame"),
        Calls,
        k("hs-r-kikon", 21, "hs-k-kosa"),
        Calls,
        k("hs-r-l", 34, "hs-k-saharai"),
        Calls,
        // A2: the route links, the bundle
        k("hs-r-k1", 17, "hs-k-hosoku"),
        Calls,
        k("hs-r-k1", 24, "hs-k-hosoku"),
        Calls,
        k("hs-r-k2s", 21, "hs-k-s-k2"),
        Calls,
        k("hs-r-k3", 22, "hs-k-s-k3"),
        Calls,
        k("hs-r-k2", 34, "hs-k-g-k2"),
        Calls,
        k("hs-r-k3g", 28, "hs-k-g-k3"),
        Calls,
        k("hs-r-j2s", 12, "hs-k-g-j2"),
        Calls,
        k("hs-r-j3g", 14, "hs-k-g-j3"),
        Calls,
        // the bind's clips
        Bound(true),
        FormTo(Form::BankaiBind),
        k("hs-b-k2", 21, "hs-kb-makigiri"),
        Calls,
        k("hs-b-k3", 23, "hs-kb-shibori"),
        Calls,
        k("hs-b-sp1", 15, "hs-kb-raiden"),
        Calls,
        k("hs-b-kikon", 9, "hs-kb-koshu"),
        Calls,
        k("hs-b-l", 12, "hs-kb-kojo"),
        Calls,
        k("hs-b-l", 31, "hs-kb-kojo"),
        Calls,
        k("hs-b-sp2", 10, "hs-kb-kaibaku"),
        Calls,
        k("hs-b-sp2", 22, "hs-kb-kaibaku"),
        Calls,
        Idle("hs-kb-stance"),
        Calls,
        Bound(false),
        k("hs-b-unwind", 10, "hs-kb-unwind"),
        Calls,
        // batch 2b: the core bind's own
        Bound(true),
        FormTo(Form::BankaiBind),
        k("hs-b-n1a", 20, "hs-kb-kagiyose"),
        Calls,
        k("hs-b-as1", 20, "hs-kb-kagiyose-giri"),
        Calls,
        k("hs-b-as1", 28, "hs-kb-kagiyose-giri"),
        Calls,
        k("hs-b-n1c", 15, "hs-kb-juji"),
        Calls,
        k("hs-b-n2a", 24, "hs-kb-matoi"),
        Touch(Some(Contact::Hit)),
        Calls,
        Touch(ct),
        k("hs-b-n2b", 21, "hs-kb-shime"),
        Calls,
        k("hs-b-as2b", 23, "hs-kb-tsuri"),
        Touch(Some(Contact::Hit)),
        Calls,
        Touch(ct),
        k("hs-b-as3b", 10, "hs-kb-san"),
        Calls,
        Touch(ct),
        Idle("hs-kb-st-shibori"),
        Calls,
        // §26: the core
        FormTo(Form::Base),
        k("hs-j1", 15, "hs-na1"),
        Calls,
        Idle("hs-st-bind"),
        Calls,
        Clip("hs-st-raiden"),
        Calls,
        // §27.5 / §27.6 / §27.10
        Clip("hs-st-kari"),
        Calls,
        k("hs-n2a", 17, "hs-kr-tan"),
        Calls,
        k("hs-n2b", 13, "hs-kr-ren"),
        Calls,
        k("hs-n2c", 17, "hs-kr-sen"),
        Calls,
        k("hs-as2", 9, "hs-kr-ko"),
        Calls,
        k("hs-as2b", 10, "hs-kr-age"),
        Calls,
        k("hs-n3b", 22, "hs-chikuden"),
        Calls,
        k("hs-sa-hoden", 12, "hs-hoden"),
        Touch(Some(Contact::Hit)),
        Calls,
        Touch(ct),
        Idle("hs-st-kari"),
        Zan(400),
        Calls,
        Zan(30),
        Calls,
        Zan(0),
        k("hs-n3b", 15, "hs-chikuden"),
        Calls,
        k("hs-sa-hoden", 6, "hs-hoden"),
        Calls,
        k("hs-n3a", 30, "hs-s-shibari"),
        Calls,
        k("hs-as1", 8, "hs-tsumuji"),
        Calls,
        k("hs-as1", 19, "hs-tsumuji"),
        Calls,
        k("hs-as1", 34, "hs-tsumuji"),
        Calls,
        // §29: the cancel's burst, its glints, in the Bankai
        Idle("hs-s-stance"),
        Kin(5),
        Calls,
        Kin(40),
        Calls,
        FormTo(Form::Bankai),
        Clip("hs-k-stance"),
        Calls,
    ];
    let r2a: &[Row] = &[
        FormTo(Form::Bankai),
        Bound(false),
        Idle("hs-k-st-shu"),
        Calls,
        k("hs-r-sa", 11, "hs-k-uchi"),
        Calls,
        k("hs-r-sa-g", 14, "hs-k-g-sa"),
        Calls,
        k("hs-r-n1b", 22, "hs-k-ogi"),
        Calls,
        k("hs-r-n1c", 22, "hs-k-issei"),
        Calls,
        k("hs-r-as1", 21, "hs-k-ransa"),
        Calls,
        k("hs-r-as1", 23, "hs-k-ransa"),
        Calls,
        k("hs-r-as1", 25, "hs-k-ransa"),
        Calls,
        k("hs-r-n2b", 31, "hs-k-tataki"),
        Calls,
        k("hs-r-as2", 31, "hs-k-sweep"),
        Calls,
        k("hs-r-as2b", 38, "hs-k-jibashiri"),
        Calls,
        k("hs-r-as3b", 29, "hs-k-maki"),
        Calls,
        k("hs-r-as3c", 25, "hs-k-kake"),
        Touch(Some(Contact::Hit)),
        Calls,
        Touch(ct),
        k("hs-r-na3", 11, "hs-k-na3"),
        Calls,
        k("hs-r-na4", 11, "hs-k-na4"),
        Calls,
        k("hs-r-j2s", 21, "hs-k-g-j2"),
        Calls,
        k("hs-r-j3g", 20, "hs-k-g-j3"),
        Calls,
    ];
    let r4a: &[Row] = &[
        FormTo(Form::Bankai),
        Bound(false),
        Touch(None),
        k("hs-r-j2", 7, "hs-k-kaeshi"),
        Calls,
        k("hs-r-j2", 11, "hs-k-kaeshi"),
        Calls,
        k("hs-r-na3", 6, "hs-k-na3"),
        Calls,
        k("hs-r-na3", 11, "hs-k-na3"),
        Calls,
        k("hs-r-na4", 5, "hs-k-na4"),
        Calls,
        k("hs-r-na4", 10, "hs-k-na4"),
        Calls,
        k("hs-r-j3", 6, "hs-k-sensa"),
        Calls,
        k("hs-r-j3", 11, "hs-k-sensa"),
        Calls,
    ];
    // each check starts from the state the command found (the Lisp restores it after each); the sim half's writes that stay
    // (`kin` NIL, the charge 0) are the live match's already
    for rows in [check, r2a, r4a] {
        let mut mc = m.clone();
        hs(&mut mc, e);
        for &r in rows {
            match r {
                At(n, f, clip) => {
                    let id = find(&mc, n);
                    let x = mc.fighter.get_mut(e).unwrap();
                    (x.state, x.mv, x.phase, x.sf) = (State::Move, Some(id), Some(Phase::Main), f);
                    if let Some(c) = clip {
                        set_clip(sc, e, c, Some(f as f32 / 60.0));
                    }
                }
                Idle(c) => {
                    let x = mc.fighter.get_mut(e).unwrap();
                    (x.state, x.mv) = (State::Idle, None);
                    set_clip(sc, e, c, None);
                }
                Clip(c) => set_clip(sc, e, c, None),
                SickleTo(s) => hs(&mut mc, e).state = s,
                Charge(n) => {
                    let st = hs(&mut mc, e);
                    (st.charge, st.kstr) = (n, n > 0);
                }
                Scaled(n, c) => mc.fighter.get_mut(e).unwrap().mv = Some(duel_sim::hisagi::hooks::scaled(&mc, n, c)),
                Touch(c) => mc.fighter.get_mut(e).unwrap().contact = c,
                FormTo(f) => mc.fighter.get_mut(e).unwrap().form = f,
                Bound(b) => hs(&mut mc, e).bound = b,
                Zan(z) => hs(&mut mc, e).zan = z,
                Kin(ago) => {
                    let t = mc.match_tick;
                    let st = hs(&mut mc, e);
                    (st.kin, st.kin_t) = (true, t - ago);
                }
                Calls => {
                    for _ in 0..10 {
                        pose_draw(sc, &mc, e, at, pre);
                    }
                }
            }
        }
        restore(sc);
    }
}

/// `(setf (anim-clip an) (find-clip c))`, and its time when T.
fn set_clip<'d>(sc: &mut Scene<'d>, e: Entity, c: &str, t: Option<f32>) {
    let data: &'d duel_data::Data = sc.data;
    let clip = data.clips.get(c).unwrap_or_else(|| panic!("no clip {c}"));
    let md = sc.models.iter_mut().find(|md| md.e == e).expect("P1's model");
    md.anim.clip = Some(clip);
    if let Some(t) = t {
        md.anim.time = t;
    }
}
