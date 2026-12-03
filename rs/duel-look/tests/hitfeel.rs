//! DUEL_HITFEEL batch 1's model effects in the sink (the final review's M1, M2, M7, M14): a Hit in the step a cinematic starts adds no
//! vibration, brush or splat over the placing; PLACE clears the brush; the vibration runs as long as the global hitstop; reduced
//! motion turns the vibration off. Needs no key.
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
    let (mut sc, mut m, mut s, mut out) = (Scene::new(data(), inputs()), Match::new(data()), Search::new(), duel_look::FrameOut::default());
    flow::go_title(&mut m);
    (m.picks, m.mode, m.match_seed, m.skip_cines) = ([Character::Ichigo, Character::Kenpachi], Mode::VsCpu, 1, true);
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
    assert_eq!(md(&sc, a).brush, [0.0; 12], "no brush at the old hit point");
    assert_eq!(splats(&sc), 0, "no splats at the old hit point");
    assert_eq!(sc.fx.stage.stains.live(), stains, "no stain at the old hit point");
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
    mo.brush = [p[0] + 1.0, p[1] + 1.0, p[2], 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, -1.0];
    duel_look::draw_frame(&mut sc, &mut m, 1.0 / 60.0, &mut duel_look::FrameOut::default());
    assert_eq!(md(&sc, a).brush, [0.0; 12], "dropped, not captured from the stale trail");
}

#[test]
fn place_clears_the_brush() {
    let (mut sc, mut m) = battle();
    let a = m.p1;
    sc.models.iter_mut().find(|md| md.e == a).unwrap().brush = [0.0, 1.0, 0.0, 1.0, 1.0, 0.0, 0.5, 1.2, 0.0, 0.3, 1300.0, 0.12];
    m.look(LookEvent::Place);
    sc.step(&mut m);
    assert_eq!(md(&sc, a).brush, [0.0; 12]);
}

#[test]
fn the_vibration_lasts_the_running_hitstop() {
    let (mut sc, mut m) = battle();
    m.time.hitstop = 12; // (a kit hook lengthened the global freeze past the event's 8)
    hit(&mut m, 8);
    sc.step(&mut m);
    let v = md(&sc, m.p2).vib;
    assert!((v.dur - 0.2).abs() < 1e-6 && v.t == v.dur, "{v:?}");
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
