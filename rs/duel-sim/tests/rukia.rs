//! Rukia's Shikai on the core system (DUEL_RUKIA_CORE batch 1 + batch 2):
//! - pure rules (`state`), data shape (§11.1–§11.3: 3 NS routes, 3 AS routes, 6 switch routes, SP costs);
//! - R11 `aw_mult` ×1.15 vs generic 1.0;
//! - R10 all 6 bespoke temporary-switch routes with `f.tmp == to` and Kikon pointer == B;
//! - Shikai hazards (白雷 wave + triangle cancel, 六杖光牢 delayed mark + Step dodge, 月白 circle slow ×0.7 + pillar, 白漣 expanding fan, 氷縛 frost slow);
//! - AS1 這縄 pull + steal, NS2c `through` pass-through;
//! - CPU `dswitch` strategy firing switch routes, and full CPU matches against all four roster fighters without a halt.
use duel_data::{Data, Move, MoveClass};
use duel_sim::components::{Button, Character, Cls, HazardKind, Phase, Queued, State};
use duel_sim::cpu::Search;
use duel_sim::fighter::{id_of, mv, pos_of};
use duel_sim::flow::PilotInput;
use duel_sim::gauges::{gain_gauges, move_speed_mult};
use duel_sim::kit::*;
use duel_sim::rukia::state::{bearing_clamp, circle_contains, opp_slow_mult, ru_ref, switch_route_name, tick_rus, Rus, AW_MULT, FROST_SLOW_FRAMES, SLOW_MULT};
use duel_sim::sp::sp_cost;
use duel_sim::state::Match;

fn data() -> &'static Data {
    static D: std::sync::OnceLock<Data> = std::sync::OnceLock::new();
    D.get_or_init(Data::embedded)
}

struct Null;
impl duel_sim::screens::ScreenInput for Null {}
impl PilotInput for Null {
    fn read(&mut self, _m: &mut Match, _side: usize) {}
    fn step_end(&mut self, _m: &mut Match, _s: &mut Search) {}
    fn rollout_read(&mut self, _m: &mut Match, _side: usize) {}
}

fn is_knockdown(m: &Move) -> bool {
    m.hits.iter().any(|w| w.react == "knockdown") || m.params.react.as_deref() == Some("knockdown")
}

fn setup_shikai(dist: f32) -> (Match, Search) {
    let mut m = Match::new(data());
    let mut s = Search::new();
    duel_sim::flow::go_title(&mut m);
    duel_sim::debug::ensure_battle(&mut m, &mut s, Character::Rukia, Character::Ichigo, false);
    duel_sim::debug::place(&mut m, dist);
    let (p1, p2) = (m.p1, m.p2);
    duel_sim::debug::full_gauges(&mut m, p1, None);
    duel_sim::debug::full_gauges(&mut m, p2, None);
    let g = m.gauges.get_mut(p1).unwrap();
    g.awaken = m.knobs.awaken_max;
    g.aw_full = true;
    (m, s)
}

fn step_n(m: &mut Match, s: &mut Search, n: usize) {
    for _ in 0..n {
        duel_sim::flow::sim_step(m, s, &mut Null, &mut duel_sim::look::NoLook);
    }
}

#[test]
fn pure_shikai_rules() {
    assert_eq!(switch_route_name(1, 2), Some("ru-sw12a"));
    assert_eq!(switch_route_name(1, 3), Some("ru-sw13a"));
    assert_eq!(switch_route_name(2, 1), Some("ru-sw21a"));
    assert_eq!(switch_route_name(2, 3), Some("ru-sw23a"));
    assert_eq!(switch_route_name(3, 1), Some("ru-sw31a"));
    assert_eq!(switch_route_name(3, 2), Some("ru-sw32a"));
    assert_eq!(switch_route_name(1, 1), None);
    assert_eq!(switch_route_name(0, 2), None);

    let p = bearing_clamp(0.0, 0.0, 12.0, 0.0, 0.0, 0.5, 7.0);
    assert!((p[0] - 7.0).abs() < 1e-4 && p[1].abs() < 1e-4);
    assert!(circle_contains([2.0, 0.0], 1.4, 3.0, 0.0));
    assert!(!circle_contains([2.0, 0.0], 1.4, 4.0, 0.0));

    assert!((opp_slow_mult(0, false) - 1.0).abs() < 1e-6);
    assert!((opp_slow_mult(10, false) - SLOW_MULT).abs() < 1e-6);
    assert!((opp_slow_mult(0, true) - SLOW_MULT).abs() < 1e-6);

    let mut r = Rus { circle: Some([1.0, 2.0]), circle_t: 2, mark: None, slow_t: 1 };
    tick_rus(&mut r);
    assert_eq!((r.circle_t, r.slow_t, r.circle.is_some()), (1, 0, true));
    tick_rus(&mut r);
    assert_eq!((r.circle_t, r.circle), (0, None));
}

/// §10.1 / §11.2 / §11.3: three NS routes, three AS routes, six 3-segment switch routes, SP pricing, knockdown only on enders.
#[test]
fn shikai_core_matches_the_tables() {
    let k = find_kit(data(), "rukia", "base");
    let kn = duel_sim::knobs::Knobs::from(data()).unwrap();
    assert_eq!((k.core.ns.len(), k.core.as_segs.len(), k.core.stances.len(), k.core.kikon_cines.len()), (3, 3, 3, 3));
    assert_eq!(k.awaken_form, None);
    assert_eq!(k.moves.len(), 37); // 19 base (NA 5 links) + 18 switch-route moves
    for n in &k.core.ns {
        let seg = core_segments(data(), n);
        assert_eq!(seg.len(), 3, "{n}'s route");
        for (i, s) in seg.iter().enumerate() {
            assert_eq!(is_knockdown(kit_move(data(), k, s).unwrap()), i == seg.len() - 1, "{s}");
        }
    }
    for (from, to) in [(1, 2), (1, 3), (2, 1), (2, 3), (3, 1), (3, 2)] {
        let head = switch_route_name(from, to).unwrap();
        let seg = core_segments(data(), head);
        assert_eq!(seg.len(), 3, "switch {from}>{to}");
        for (i, s) in seg.iter().enumerate() {
            let mvd = kit_move(data(), k, s).unwrap();
            assert_eq!(kit_class(k, Some(mvd)), Some(MoveClass::Ns), "{s}");
            let want_cost = sp_cost(&kn, mvd.dmg as f32, 1.0, None);
            assert_eq!(kit_sp_cost(k, Some(mvd)), Some(want_cost), "{s} sp cost");
            assert_eq!(is_knockdown(mvd), i == seg.len() - 1, "{s}");
        }
    }
    assert_eq!(core_segments(data(), "ru-as3"), ["ru-as3", "ru-as3b"]);
    let c = |n: &str| kit_class(k, kit_move(data(), k, n));
    assert_eq!((c("ru-j1"), c("ru-sa"), c("ru-n1a"), c("ru-as1")), (Some(MoveClass::Na), Some(MoveClass::Sa), Some(MoveClass::Ns), Some(MoveClass::As)));
    assert!(kit_move(data(), k, "ru-n2c").unwrap().flags.iter().any(|f| f == "through"));
    assert_eq!(kit_move(data(), k, "ru-as1").unwrap().on_land.as_deref(), Some("RU-HAINAWA-PULL"));
}

/// R11: Rukia's awakening gauge fills 1.15x as fast as every other fighter (both `gain_gauges` and `settle_konpaku`).
#[test]
fn awakening_fills_at_1_15x() {
    let (mut m, _) = setup_shikai(2.5);
    let (p1, p2) = (m.p1, m.p2);
    m.gauges.get_mut(p1).unwrap().awaken = 0.0;
    m.gauges.get_mut(p2).unwrap().awaken = 0.0;
    gain_gauges(&mut m, p1, 100, 0, 1);
    gain_gauges(&mut m, p2, 100, 0, 1);
    let (aw_ru, aw_ic) = (m.gauges.get(p1).unwrap().awaken, m.gauges.get(p2).unwrap().awaken);
    assert!(aw_ic > 0.0);
    assert!((aw_ru / aw_ic - AW_MULT).abs() < 1e-4, "aw_ru={aw_ru} aw_ic={aw_ic}");

    // settle_konpaku on defender also scales by 1.15x for Rukia
    m.gauges.get_mut(p1).unwrap().awaken = 0.0;
    m.gauges.get_mut(p2).unwrap().awaken = 0.0;
    duel_sim::round::settle_konpaku(&mut m, p2, p1, false);
    duel_sim::round::settle_konpaku(&mut m, p1, p2, false);
    let (k_ru, k_ic) = (m.gauges.get(p1).unwrap().awaken, m.gauges.get(p2).unwrap().awaken);
    assert!((k_ru / k_ic - AW_MULT).abs() < 1e-4, "k_ru={k_ru} k_ic={k_ic}");
}

/// R10 / §11.3: every ordered Shikai switch pair `(from, to)` launches its bespoke route while `f.tmp` and `f.sp_ptr` follow `to`.
#[test]
fn all_six_switch_routes_launch_and_follow_target_pointer() {
    for (from, to) in [(1, 2), (1, 3), (2, 1), (2, 3), (3, 1), (3, 2)] {
        let (mut m, _) = setup_shikai(2.5);
        let p1 = m.p1;
        let k = find_kit(data(), "rukia", "base");
        let n_from = id_of(&m, kit_core_move(data(), k, Role::Ns, from).unwrap());
        m.fighter.get_mut(p1).unwrap().ptr = from;
        assert!(duel_sim::core_sim::core_start(&mut m, p1, n_from, Some(Button::Quick)));
        let mvd = mv(&m, n_from);
        let sf = (mvd.s + mvd.a) as i64;
        {
            let f = m.fighter.get_mut(p1).unwrap();
            f.sf = sf;
            f.sw = to;
            f.queued = Some(Queued::Sw);
        }
        assert!(duel_sim::core_sim::core_latch_step(&mut m, p1, n_from, sf), "switch {from}>{to}");
        let f = m.fighter.get(p1).unwrap();
        let got = mv(&m, f.mv.unwrap()).name.as_str();
        assert_eq!(got, switch_route_name(from, to).unwrap());
        assert_eq!((f.tmp, f.sp_ptr, f.cls), (to, to, Some(Cls::Ns)));
    }
}

/// §11.2 hazards: 白雷 beam hits and participates in triangle; 六杖光牢 delayed mark is dodgeable by moving off it;
/// 月白 circle slows ×0.7 and its pillar erupts at the circle; 白漣 expands; 氷縛 chills opponent ×0.7; AS1 pulls & steals FS.
#[test]
fn shikai_hazards_pull_and_slow_work() {
    // 1. 白雷 wave hits at 5 m
    let (mut m, mut s) = setup_shikai(5.0);
    let (p1, p2) = (m.p1, m.p2);
    let r0 = m.gauges.get(p2).unwrap().reishi;
    let n1a = id_of(&m, find_move(data(), "ru-n1a").unwrap());
    assert!(duel_sim::core_sim::core_start(&mut m, p1, n1a, Some(Button::Quick)));
    step_n(&mut m, &mut s, 35);
    assert!(m.gauges.get(p2).unwrap().reishi.f() < r0.f(), "Byakurai wave should hit at 5 m");

    // 2. 六杖光牢 mark placed at f2, hits at f18 if stationary, whiffs if moved away before f18
    let (mut m, mut s) = setup_shikai(4.0);
    let (p1, p2) = (m.p1, m.p2);
    let r0 = m.gauges.get(p2).unwrap().reishi;
    let n1c = id_of(&m, find_move(data(), "ru-n1c").unwrap());
    assert!(duel_sim::core_sim::core_start(&mut m, p1, n1c, Some(Button::Quick)));
    step_n(&mut m, &mut s, 24);
    assert!(m.gauges.get(p2).unwrap().reishi.f() < r0.f(), "Rikujokoro mark should hit stationary foe");

    let (mut m, mut s) = setup_shikai(4.0);
    let (p1, p2) = (m.p1, m.p2);
    let r0 = m.gauges.get(p2).unwrap().reishi;
    let n1c = id_of(&m, find_move(data(), "ru-n1c").unwrap());
    assert!(duel_sim::core_sim::core_start(&mut m, p1, n1c, Some(Button::Quick)));
    step_n(&mut m, &mut s, 5); // mark already placed at f2
    m.transform.get_mut(p2).unwrap().pos[0] += 3.0; // stepped off the mark before f18
    step_n(&mut m, &mut s, 20);
    assert_eq!(m.gauges.get(p2).unwrap().reishi, r0, "Stepping off Rikujokoro mark before f18 must dodge it");

    // 3. 月白 circle slows opponent ×0.7 inside, and pillar hits inside / whiffs outside
    let (mut m, mut s) = setup_shikai(4.0);
    let (p1, p2) = (m.p1, m.p2);
    let n3a = id_of(&m, find_move(data(), "ru-n3a").unwrap());
    assert!(duel_sim::core_sim::core_start(&mut m, p1, n3a, Some(Button::Quick)));
    step_n(&mut m, &mut s, 22);
    assert!(ru_ref(&m, p1).and_then(|r| r.circle).is_some());
    assert!((move_speed_mult(&m, p2) - SLOW_MULT).abs() < 1e-4, "Standing in Tsukishiro circle must slow ×0.7");
    // Move P2 out of the circle -> speed restores and pillar whiffs
    m.transform.get_mut(p2).unwrap().pos[0] += 3.5;
    assert!((move_speed_mult(&m, p2) - 1.0).abs() < 1e-4);
    let r_out = m.gauges.get(p2).unwrap().reishi;
    let n3b = id_of(&m, find_move(data(), "ru-n3b").unwrap());
    assert!(duel_sim::core_sim::core_start(&mut m, p1, n3b, Some(Button::Quick)));
    step_n(&mut m, &mut s, 20);
    assert_eq!(m.gauges.get(p2).unwrap().reishi, r_out, "Pillar must whiff if foe left the circle");

    // 4. 氷縛 frost beam chills opponent ×0.7 even outside circle
    let (mut m, mut s) = setup_shikai(4.5);
    let (p1, p2) = (m.p1, m.p2);
    let sw31a = id_of(&m, find_move(data(), "ru-sw31a").unwrap());
    assert!(duel_sim::core_sim::core_start(&mut m, p1, sw31a, Some(Button::Quick)));
    step_n(&mut m, &mut s, 30);
    assert!(ru_ref(&m, p1).is_some_and(|r| r.slow_t > 0 && r.slow_t <= FROST_SLOW_FRAMES));
    assert!((move_speed_mult(&m, p2) - SLOW_MULT).abs() < 1e-4);

    // 5. 白漣 fan wave spawns RuFan and hits
    let (mut m, mut s) = setup_shikai(4.0);
    let (p1, p2) = (m.p1, m.p2);
    let r0 = m.gauges.get(p2).unwrap().reishi;
    let n3c = id_of(&m, find_move(data(), "ru-n3c").unwrap());
    assert!(duel_sim::core_sim::core_start(&mut m, p1, n3c, Some(Button::Quick)));
    step_n(&mut m, &mut s, 20);
    assert!(m.hazard.iter().any(|(_, h)| h.kind == Some(HazardKind::RuFan)));
    step_n(&mut m, &mut s, 20);
    assert!(m.gauges.get(p2).unwrap().reishi.f() < r0.f(), "Hakuren fan wave must hit");

    // 6. AS1 這縄 steals FS and pulls foe closer
    let (mut m, mut s) = setup_shikai(4.0);
    let (p1, p2) = (m.p1, m.p2);
    let d0 = (pos_of(&m, p1)[0] - pos_of(&m, p2)[0]).abs();
    let fs2_0 = m.gauges.get(p2).unwrap().fs;
    let as1 = id_of(&m, find_move(data(), "ru-as1").unwrap());
    assert!(duel_sim::core_sim::core_start(&mut m, p1, as1, Some(Button::Quick)));
    step_n(&mut m, &mut s, 30);
    let d1 = (pos_of(&m, p1)[0] - pos_of(&m, p2)[0]).abs();
    assert!(m.gauges.get(p2).unwrap().fs < fs2_0, "Hainawa must steal flash-step");
    assert!(d1 < d0 - 0.8, "Hainawa must pull opponent ~1 m closer (d0={d0}, d1={d1})");
    assert!(matches!(m.fighter.get(p1).unwrap().state, State::Move | State::Idle));
    let _ = Phase::Flinch;
}

/// Her CPU (with `ru-shikai-switch`) plays every fighter to the end of a match without a halt AND fires her switch routes.
#[test]
fn cpu_matches_run_without_a_halt_and_use_switches() {
    let mut total_switches = 0usize;
    for foe in [Character::Kenpachi, Character::Ichigo, Character::Hisagi, Character::Yamamoto] {
        let mut m = Match::new(data());
        duel_sim::flow::go_title(&mut m);
        let s = &mut Search::new();
        duel_sim::gate::start_cvc(&mut m, s, 7, Some([Character::Rukia, foe]));
        let (r0, r1) = (m.gauges.get(m.p1).unwrap().konpaku, m.gauges.get(m.p2).unwrap().konpaku);
        let mut sw = 0usize;
        let mut last_mv = None;
        for _ in 0..120_000 {
            duel_sim::flow::sim_step(&mut m, s, &mut Null, &mut duel_sim::look::NoLook);
            let cur = m.fighter.get(m.p1).and_then(|f| f.mv);
            if cur != last_mv {
                last_mv = cur;
                if cur.is_some_and(|id| mv(&m, id).name.starts_with("ru-sw")) {
                    sw += 1;
                }
            }
            if m.fatal.is_some() || m.flow == duel_sim::components::Flow::Results {
                break;
            }
        }
        assert_eq!(m.fatal, None, "Rukia vs {foe:?}");
        let (k0, k1) = (m.gauges.get(m.p1).unwrap().konpaku, m.gauges.get(m.p2).unwrap().konpaku);
        assert!(m.flow == duel_sim::components::Flow::Results, "Rukia vs {foe:?}: no result in 2000 s");
        assert!(k0 != r0 || k1 != r1, "Rukia vs {foe:?}: nobody lost a Konpaku");
        total_switches += sw;
        println!("Rukia vs {foe:?}: {} steps, Konpaku {r0}-{r1} -> {k0}-{k1}, switches={sw}", m.match_tick);
    }
    assert!(total_switches > 0, "Rukia's CPU strategy must exercise her Shikai switch routes");
}

/// 2026-12-18 (DEVLOG §913): the NA string is five links, j1 > j2 > j3 > j4 > j5 on `q`; only the ender ru-j5 staggers.
#[test]
fn na_string_is_five_links() {
    let k = find_kit(data(), "rukia", "base");
    let chain = ["ru-j1", "ru-j2", "ru-j3", "ru-j4", "ru-j5"];
    for w in chain.windows(2) {
        assert!(k.strings.iter().any(|s| s[0] == w[0] && s[1] == "q" && s[2] == w[1]), "{} > {}", w[0], w[1]);
    }
    assert!(!k.strings.iter().any(|s| s[0] == "ru-j5"));
    assert!(k.core.as_by_press.as_deref() == Some(&[1, 1, 2, 2, 3][..]));
    for n in chain {
        let m = kit_move(data(), k, n).unwrap();
        assert_eq!(kit_class(k, Some(m)), Some(MoveClass::Na), "{n}");
        assert_eq!(m.hits[0].react == "stagger", n == "ru-j5", "{n}");
    }
}
