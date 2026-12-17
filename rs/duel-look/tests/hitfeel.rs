//! DUEL_HITFEEL batch 1's model effects in the sink (the final review's M1, M2, M7, M14): a Hit in the step a cinematic starts adds no
//! vibration, brush or splat over the placing; PLACE clears the brush; the vibration runs as long as the global hitstop; reduced
//! motion turns the vibration off. Batch 2's damage pose (B) the same: started by a plain hit, none over a placing, cleared by PLACE,
//! held as long as the running hitstop. Needs no key.
use duel_look::{Scene, SceneInputs};
use duel_sim::cine::CineName;
use duel_sim::components::{Character, Flow};
use duel_sim::cpu::Search;
use duel_sim::ecs::Entity;
use duel_sim::flow::{self, NoInput};
use duel_sim::look::{Event, LookEvent, LookSink};
use duel_sim::state::{Match, Mode};

fn data() -> &'static duel_data::Data {
    static D: std::sync::OnceLock<&'static duel_data::Data> = std::sync::OnceLock::new();
    D.get_or_init(|| Box::leak(Box::new(duel_data::Data::embedded())))
}

fn inputs() -> SceneInputs {
    SceneInputs { width: 640, height: 360, density: 1.0, msaa: 1, render_scale: 1.0, pixel_lights: 8, coarse: false, scene_scale_cap: 1.0, safe_top: 0.0, safe_bottom: 0.0 }
}

/// A battle 10 frames in (both models built), Ichigo against Kenpachi.
fn battle() -> (Scene<'static>, Match) {
    battle_in(Mode::VsCpu)
}

/// The same in MODE (`Mode::VsPlayer` with no input: both sides stand still).
fn battle_in(mode: Mode) -> (Scene<'static>, Match) {
    let (mut sc, mut m, mut s, mut out) = (Scene::new(data(), inputs()), Match::new(data()), Search::new(), duel_look::FrameOut::default());
    flow::go_title(&mut m);
    (m.picks, m.mode, m.match_seed, m.skip_cines) = ([Character::Ichigo, Character::Kenpachi], mode, 1, true);
    flow::start_match(&mut m, &mut s);
    for _ in 0..10 {
        assert!(flow::frame(&mut m, &mut s, &mut NoInput, &mut sc, 1.0 / 60.0), "{:?}", m.fatal);
        duel_look::draw_frame(&mut sc, &mut m, 1.0 / 60.0, &mut out);
        flow::frame_end(&mut m, &mut s);
    }
    assert_eq!(m.flow, Flow::Battle);
    m.skip_cines = false;
    (sc, m)
}

/// A heavy 200-damage hit from P1 on P2 at P2's chest, HS frames of hitstop.
fn hit(m: &mut Match, hs: i64) {
    let (att, def) = (m.p1, m.p2);
    let p = duel_sim::fighter::pos_of(m, def);
    m.emit(Event::Hit { att, def, x: p[0], y: p[1] + 1.0, z: p[2], hs, counter: false, dmg: 200, kind: "heavy" });
}

fn md<'a, 'd>(sc: &'a Scene<'d>, e: Entity) -> &'a duel_look::scene::Model<'d> {
    sc.models.iter().find(|md| md.e == e).expect("a model")
}

/// The splats alive: the shards `fx::splat::on_hit` flings (its wobble, 0.3-0.45, sits in the R lane; every other shard has 0.05).
fn splats(sc: &Scene) -> usize {
    sc.fx.parts.as_chunks::<{ duel_look::fx::PSTRIDE }>().0.iter().filter(|p| p[6] > 0.0 && p[13] == duel_look::fx::P_T_SHARD && p[10] >= 0.3).count()
}

#[test]
fn a_hit_as_a_cinematic_starts_adds_no_vibration_brush_or_splat() {
    // the control: the same hit in a plain step shakes both models, pends the brush, flings splats and leaves a stain
    let (mut sc, mut m) = battle();
    let stains = sc.fx.stage.stains.live();
    hit(&mut m, 8);
    sc.step(&mut m);
    let (att, def) = (m.p1, m.p2);
    assert!(md(&sc, def).vib.t > 0.0 && md(&sc, att).vib.t > 0.0, "the control vibrates");
    assert_eq!(md(&sc, att).brush[11], -1.0, "the control pends the brush");
    assert!(splats(&sc) > 0 && sc.fx.stage.stains.live() > stains, "the control splats and stains");
    assert!(md(&sc, def).dmg.hold > 0.0 && md(&sc, att).dmg.hold == 0.0, "the control starts the victim's damage pose (B)");

    // the Soul Break's own hit: the cinematic starts in the same step, and its placing must hold
    let (mut sc, mut m) = battle();
    let stains = sc.fx.stage.stains.live();
    let (a, v) = (m.p1, m.p2);
    duel_sim::cine::start_cine(&mut m, CineName::SoulBreak, a, v, None);
    m.look(LookEvent::Place);
    hit(&mut m, 8);
    sc.step(&mut m);
    assert!(m.cine.is_some());
    assert_eq!(md(&sc, v).vib, Default::default(), "no vibration on the staged victim");
    assert_eq!(md(&sc, a).vib, Default::default(), "no vibration on the staged attacker");
    assert_eq!(md(&sc, a).brush, [0.0; 13], "no brush at the old hit point");
    assert_eq!(splats(&sc), 0, "no splats at the old hit point");
    assert_eq!(sc.fx.stage.stains.live(), stains, "no stain at the old hit point");
    assert_eq!(md(&sc, v).dmg, Default::default(), "no damage pose over the placing (B)");
    assert!(md(&sc, v).hit_flash > 0.0, "the hit flash (today's, before the batch) still shows");
}

#[test]
fn a_pending_brush_never_captures_a_stale_trail() {
    // the attacker stands idle (no swing: the trail takes no sample) with an old swing's samples still in its trail at the hit
    let (mut sc, mut m) = battle();
    let a = m.p1;
    let p = duel_sim::fighter::pos_of(&m, a);
    let mo = sc.models.iter_mut().find(|md| md.e == a).unwrap();
    mo.trail = [0.0; 6 * duel_look::fx::vfx::TRAIL_N + 1];
    for i in 0..9 {
        let u = 0.3 * i as f32;
        duel_look::fx::vfx::trail_push(&mut mo.trail, [p[0], p[1] + 1.0, p[2]], [p[0] + u.cos(), p[1] + 1.0, p[2] + u.sin()]);
    }
    mo.brush = [p[0] + 1.0, p[1] + 1.0, p[2], 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, -1.0, 0.0];
    duel_look::draw_frame(&mut sc, &mut m, 1.0 / 60.0, &mut duel_look::FrameOut::default());
    assert_eq!(md(&sc, a).brush, [0.0; 13], "dropped, not captured from the stale trail");
}

#[test]
fn place_clears_the_brush() {
    let (mut sc, mut m) = battle();
    let a = m.p1;
    sc.models.iter_mut().find(|md| md.e == a).unwrap().brush = [0.0, 1.0, 0.0, 1.0, 1.0, 0.0, 0.5, 1.2, 0.0, 0.3, 1300.0, 0.12, 0.0];
    hit(&mut m, 8);
    sc.step(&mut m);
    assert!(md(&sc, m.p2).dmg.hold > 0.0);
    m.look(LookEvent::Place);
    sc.step(&mut m);
    assert_eq!(md(&sc, a).brush, [0.0; 13]);
    assert_eq!(md(&sc, m.p2).dmg, Default::default(), "and the damage pose (B)");
}

#[test]
fn the_vibration_lasts_the_running_hitstop() {
    let (mut sc, mut m) = battle();
    m.time.hitstop = 12; // (a kit hook lengthened the global freeze past the event's 8)
    hit(&mut m, 8);
    sc.step(&mut m);
    let v = md(&sc, m.p2).vib;
    assert!((v.dur - 0.2).abs() < 1e-6 && v.t == v.dur, "{v:?}");
    let d = md(&sc, m.p2).dmg;
    assert!((d.hold - 0.2).abs() < 1e-6 && d.tier == duel_look::draw::hurt::Tier::Big && d.t == d.out, "B holds as long, 200 damage is big: {d:?}");
    // and the event's own when it is the longer
    let (mut sc, mut m) = battle();
    m.time.hitstop = 3;
    hit(&mut m, 8);
    sc.step(&mut m);
    assert!((md(&sc, m.p2).vib.dur - 8.0 / 60.0).abs() < 1e-6);
}

#[test]
fn reduced_motion_turns_the_vibration_off() {
    let (mut sc, mut m) = battle();
    sc.page.reduced_motion = true;
    hit(&mut m, 8);
    sc.step(&mut m);
    assert_eq!(md(&sc, m.p2).vib, Default::default());
    assert_eq!(md(&sc, m.p1).vib, Default::default());
    assert!(md(&sc, m.p2).hit_flash > 0.0, "the flash stays (plain white: `draw::fighter::hit_flash_inked`)");
}

/// The distance from P to the segment A B.
fn seg_dist(p: [f32; 3], a: [f32; 3], b: [f32; 3]) -> f32 {
    let (ab, ap) = ([b[0] - a[0], b[1] - a[1], b[2] - a[2]], [p[0] - a[0], p[1] - a[1], p[2] - a[2]]);
    let l2 = ab.iter().map(|v| v * v).sum::<f32>();
    let u = if l2 > 1e-8 { ((ap[0] * ab[0] + ap[1] * ab[1] + ap[2] * ab[2]) / l2).clamp(0.0, 1.0) } else { 0.0 };
    (0..3).map(|k| (ap[k] - u * ab[k]).powi(2)).sum::<f32>().sqrt()
}

#[test]
fn a_heavy_swing_landing_on_its_first_active_frame_captures_a_brush() {
    // Ichigo's AS1 (an SP: the heavy look; window from frame 21) on Kenpachi standing 1.5 m in front, nobody pressing anything
    let (mut sc, mut m) = battle_in(Mode::VsPlayer);
    let (a, b) = (m.p1, m.p2);
    m.transform.get_mut(a).unwrap().pos = [0.0, 0.0, 0.0];
    m.transform.get_mut(b).unwrap().pos = [1.5, 0.0, 0.0];
    duel_sim::cine::face_each_other(&mut m, a, b, None);
    let kit = duel_sim::kit::find_kit(m.data, "ichigo", "base");
    let id = duel_sim::fighter::id_of(&m, duel_sim::kit::kit_move(m.data, kit, "ic-as1").unwrap());
    let s0 = m.data.moves.iter().find(|mv| mv.id == "ichigo/base/ic-as1").unwrap().s as i64;
    duel_sim::fighter::start_move(&mut m, a, id, None);
    let (mut s, mut out) = (Search::new(), duel_look::FrameOut::default());
    for _ in 0..60 {
        assert!(flow::frame(&mut m, &mut s, &mut NoInput, &mut sc, 1.0 / 60.0), "{:?}", m.fatal);
        let pend = md(&sc, a).brush;
        if pend[11] == -1.0 {
            assert_eq!(m.fighter.get(a).unwrap().sf, s0, "the hit lands on the first active frame");
            assert_eq!(pend[12], 0.0, "an AS keeps the heavy brush (STYLE_INKWASH §8)");
            assert!(md(&sc, b).dmg.hold > 0.0, "the victim's damage pose starts (B)");
            duel_look::draw_frame(&mut sc, &mut m, 1.0 / 60.0, &mut out);
            let (mo, hit) = (md(&sc, a), [pend[0], pend[1], pend[2]]);
            assert!(mo.brush[11] > 0.0, "captured: {:?}", mo.brush);
            let n = mo.trail[6 * duel_look::fx::vfx::TRAIL_N] as usize;
            let near = (0..n).filter(|&i| {
                let t = &mo.trail[6 * i..6 * i + 6];
                seg_dist(hit, [t[0], t[1], t[2]], [t[3], t[4], t[5]]) <= 1.2
            });
            assert!(near.count() >= 3, "at least 3 samples within 1.2 m of the hit ({n} in the trail)");
            let t = &mo.trail[6 * (n - 1)..6 * n]; // (the newest: this drawing's, the contact pose)
            let tip07: Vec<f32> = (0..3).map(|k| t[k] + 0.7 * (t[k + 3] - t[k])).collect();
            assert_eq!(mo.brush[3..6], tip07[..], "the brush ends on the contact pose's sample");
            return;
        }
        duel_look::draw_frame(&mut sc, &mut m, 1.0 / 60.0, &mut out);
        flow::frame_end(&mut m, &mut s);
    }
    panic!("the swing never landed");
}
