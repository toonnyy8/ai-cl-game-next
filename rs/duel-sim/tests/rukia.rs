//! Rukia's Shikai on the core system (DUEL_RUKIA_CORE batch 1 + batch 2):
//! - pure rules (`state`), data shape (§11.1–§11.3: 3 NS routes, 3 AS routes, 6 switch routes, SP costs);
//! - R11 `aw_mult` ×1.15 vs generic 1.0;
//! - R10 all 6 bespoke temporary-switch routes with `f.tmp == to` and Kikon pointer == B;
//! - Shikai hazards (白雷 wave + triangle cancel, 六杖光牢 delayed mark + Step dodge, 月白 circle slow ×0.7 + pillar, 白漣 expanding fan, 氷縛 frost slow);
//! - AS1 這縄 pull + steal, NS2c `through` pass-through;
//! - CPU `dswitch` strategy firing switch routes, and full CPU matches against all four roster fighters without a halt.
use duel_data::{Data, Move, MoveClass};
use duel_sim::components::{Button, Character, Cls, Form, HazardKind, Phase, Queued, State};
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

    assert!((opp_slow_mult(0, false, 0) - 1.0).abs() < 1e-6);
    assert!((opp_slow_mult(10, false, 0) - SLOW_MULT).abs() < 1e-6);
    assert!((opp_slow_mult(0, true, 0) - SLOW_MULT).abs() < 1e-6);

    let mut r = Rus { circle: Some([1.0, 2.0]), circle_t: 2, slow_t: 1, ..Default::default() };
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
    assert_eq!(k.awaken_form.as_deref(), Some("zero"));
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
    // (the circle landing built a frost layer, R30: clear it so the circle's own slow is what the next line reads)
    duel_sim::rukia::state::ru_mut(&mut m, p1).frost = 0;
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

/// The awakened forms (DUEL_RUKIA_CORE §17.2): the same five-link NA as the Shikai, the stagger on J5 only.
#[test]
fn awakened_na_strings_are_five_links() {
    for form in ["zero", "bankai"] {
        let k = find_kit(data(), "rukia", form);
        let pre = if form == "zero" { "ru-z" } else { "ru-b" };
        let chain: Vec<String> = (1..=5).map(|i| format!("{pre}-j{i}")).collect();
        for w in chain.windows(2) {
            assert!(k.strings.iter().any(|s| s[0] == w[0] && s[1] == "q" && s[2] == w[1]), "{form}: {} > {}", w[0], w[1]);
        }
        assert!(!k.strings.iter().any(|s| s[0] == chain[4]), "{form}: J5 ends the string");
        assert!(k.core.as_by_press.as_deref() == Some(&[1, 1, 2, 2, 3][..]), "{form}: as-by-press");
        for n in &chain {
            let id = format!("rukia/{form}/{n}");
            let m = kit_move(data(), k, n).unwrap_or_else(|| panic!("{id} missing"));
            assert_eq!(m.id, id);
            assert_eq!(kit_class(k, Some(m)), Some(MoveClass::Na), "{n}");
            assert_eq!(m.hits[0].react == "stagger", n == &chain[4], "{n}");
            assert_eq!(m.flags.iter().any(|f| f == "ender"), n == &chain[4], "{n} move ender");
            assert_eq!(m.hits[0].flags.iter().any(|f| f == "ender"), n == &chain[4], "{n} hit ender");
        }
    }
}

// ---------------------------------------------------------------- the awakening: absolute zero and the Bankai (§15, §16)

fn zero_match() -> (Match, Search) {
    let (mut m, mut s) = setup_shikai(4.0);
    let p1 = m.p1;
    let skip = std::mem::replace(&mut m.skip_cines, true); // (the form, without RU-ZERO-CINE)
    duel_sim::gauges::awaken(&mut m, p1);
    m.skip_cines = skip;
    duel_sim::fighter::to_idle(&mut m, p1, 0.0);
    step_n(&mut m, &mut s, 90); // the awakening's repel settles
    duel_sim::debug::place(&mut m, 4.0);
    (m, s)
}

fn cold(m: &Match) -> f32 {
    m.gauges.get(m.p1).unwrap().meter
}

fn form(m: &Match) -> Form {
    m.fighter.get(m.p1).unwrap().form
}

#[test]
fn pure_cold_rules() {
    use duel_sim::rukia::state::*;
    assert_eq!(cold_after(0.0, 0.0, true), 0.0); // warming floors at 0
    assert_eq!(cold_after(0.0, COOL_SWITCH, true), 51.0); // a switch nets +51 (R30: warming 12 -> 4)
    assert_eq!(cold_after(10.0, COOL_AS, true), 51.0);
    assert_eq!(cold_after(270.0, COOL_AS, false), COLD_MAX);
    assert_eq!([17.9, 18.0, 49.9, 50.0, 149.9, 150.0].map(rung), [0, 1, 1, 2, 2, 3]);
    assert_eq!([0.0, 18.0, 50.0, 150.0].map(|c| sp_mult(false, c)), [1.0, 1.10, 1.20, 1.35]);
    assert_eq!(sp_mult(true, 0.0), 1.5);
    assert_eq!((kikon_n_for(false, 49.9, 2), kikon_n_for(false, 50.0, 2), kikon_n_for(false, 273.0, 5), kikon_n_for(true, 273.0, 4)), (2, 3, 5, 4));
}

/// Mod+P on a full gauge awakens her now: absolute zero, cold 0 (it was refused while she had no awakened form).
#[test]
fn awakening_enters_zero_at_cold_0() {
    let (mut m, mut s) = setup_shikai(4.0);
    let p1 = m.p1;
    assert!(duel_sim::fighter::awaken_ready_p(&m, p1));
    duel_sim::gauges::awaken(&mut m, p1);
    assert_eq!((form(&m), cold(&m)), (Form::Zero, 0.0));
    assert!(m.gauges.get(p1).unwrap().awakened);
    step_n(&mut m, &mut s, 5);
    assert_eq!((form(&m), cold(&m)), (Form::Zero, 0.0));
    let k = find_kit(data(), "rukia", "zero");
    assert_eq!((k.meter.max, k.kikon_konpaku), (Some(273), 2));
}

/// R6: an AS writing a new pointer cools 45 (and warms 4); the same pointer cools nothing; a switch nets +51; an SP at 0 stays 0.
#[test]
fn pointer_changes_cool_and_sp_warms() {
    // AS to a new pointer: AS2 writes pointer 2 over 1
    let (mut m, mut s) = zero_match();
    let p1 = m.p1;
    step_n(&mut m, &mut s, 2);
    m.fighter.get_mut(p1).unwrap().presses = 3; // as-by-press [1,1,2,2,3]: press 3 writes pointer 2
    assert!(duel_sim::core_sim::core_as_start(&mut m, p1));
    assert_eq!(m.fighter.get(p1).unwrap().ptr, 2);
    step_n(&mut m, &mut s, 1);
    assert!((cold(&m) - 41.0).abs() < 0.2, "{}", cold(&m)); // +45 -4
    // the same pointer again: AS2 over 2, only the warming (41 -> 37)
    duel_sim::fighter::to_idle(&mut m, p1, 0.0);
    m.fighter.get_mut(p1).unwrap().presses = 3;
    step_n(&mut m, &mut s, 1);
    assert!(duel_sim::core_sim::core_as_start(&mut m, p1));
    step_n(&mut m, &mut s, 1);
    assert!((cold(&m) - 37.0).abs() < 0.3, "{}", cold(&m));
    // an SP at cold 0 stays at 0
    let (mut m, mut s) = zero_match();
    let p1 = m.p1;
    step_n(&mut m, &mut s, 2);
    assert!(duel_sim::core_sim::core_sp_start(&mut m, p1));
    step_n(&mut m, &mut s, 1);
    assert_eq!(cold(&m), 0.0);
}

/// R6 / R14: a temporary switch cools 55 and its segment warms 4 (+51); in zero it plays the plain target route.
#[test]
fn switch_in_zero_plays_the_plain_route_and_nets_51() {
    let (mut m, mut s) = zero_match();
    let p1 = m.p1;
    step_n(&mut m, &mut s, 2);
    assert!(duel_sim::core_sim::core_sp_start(&mut m, p1));
    let id = m.fighter.get(p1).unwrap().mv.unwrap();
    let sf = (mv(&m, id).s + mv(&m, id).a) as i64;
    {
        let f = m.fighter.get_mut(p1).unwrap();
        (f.sf, f.sw, f.queued) = (sf, 2, Some(Queued::Sw));
    }
    step_n(&mut m, &mut s, 1); // the first segment's own warming (0 stays 0); the latch may fire in the step
    let f = m.fighter.get(p1).unwrap();
    if f.tmp == 0 {
        assert!(duel_sim::core_sim::core_latch_step(&mut m, p1, id, sf));
        step_n(&mut m, &mut s, 1);
    }
    let f = m.fighter.get(p1).unwrap();
    assert_eq!((f.tmp, mv(&m, f.mv.unwrap()).name.as_str()), (2, "ru-z-n2a"));
    assert!((cold(&m) - 51.0).abs() < 0.3, "{}", cold(&m));
}

/// §15.1: the Kikon takes one more Konpaku from cold 50; the SP's damage grows by rung (the hit, in the sim).
#[test]
fn rungs_raise_the_kikon_and_the_damage() {
    let (mut m, _) = zero_match();
    let p1 = m.p1;
    let h = duel_sim::fighter::hooks_of(&m, p1).kikon_n.expect("her kikon-n hook");
    m.gauges.get_mut(p1).unwrap().meter = 49.0;
    assert_eq!(h(&mut m, p1, 2), 2);
    m.gauges.get_mut(p1).unwrap().meter = 50.0;
    assert_eq!(h(&mut m, p1, 2), 3);
    assert!(duel_sim::fighter::hooks_of(&m, p1).aw_mult.is_none() && duel_sim::fighter::hooks_of(&m, p1).switch_route.is_none());
    // damage: the same NS1a at cold 0 and at cold 150 (rung 3, x1.35 over the 45 base), the foe frozen idle
    let mut lost = Vec::new();
    for c in [0.0f32, 150.0] {
        let (mut m, mut s) = zero_match();
        let (p1, p2) = (m.p1, m.p2);
        duel_sim::debug::place(&mut m, 1.5);
        m.fighter.get_mut(p2).unwrap().brain = None; // a still foe
        m.gauges.get_mut(p1).unwrap().meter = c;
        step_n(&mut m, &mut s, 2);
        let r0 = m.gauges.get(p2).unwrap().reishi;
        assert!(duel_sim::core_sim::core_sp_start(&mut m, p1));
        step_n(&mut m, &mut s, 40);
        let r1 = m.gauges.get(p2).unwrap().reishi;
        lost.push((reishi_f(r0) - reishi_f(r1)) as i64);
    }
    assert!(lost[0] > 0, "the NS hits: {lost:?}");
    assert!(lost[1] > lost[0], "rung 3 hits harder: {lost:?}");
}

fn reishi_f(n: duel_sim::cl::Num) -> f32 {
    match n {
        duel_sim::cl::Num::I(i) => i as f32,
        duel_sim::cl::Num::F(f) => f,
    }
}

/// §15.1 / R21: cold 273 with both free -> the Bankai through RU-HAKKA-CINE (192 f, the match paused inside, cold pinned); the 10 s
/// starts after it; 10 s later: zero at cold 0 (R12: no cost).
#[test]
fn full_cold_enters_the_bankai_through_the_cine_and_it_times_out() {
    let (mut m, mut s) = zero_match();
    let p1 = m.p1;
    m.gauges.get_mut(p1).unwrap().meter = 273.0;
    step_n(&mut m, &mut s, 1);
    assert_eq!(form(&m), Form::Bankai);
    assert_eq!(m.cine.as_ref().map(|c| (c.name, c.len)), Some((duel_sim::cine::CineName::Rukia(duel_sim::rukia::cine::RuCine::Hakka), 192)));
    assert_eq!(m.cine.as_ref().unwrap().name.lisp(), "RU-HAKKA-CINE");
    assert_eq!(cold(&m), 273.0);
    let (clock, left) = (m.timer, m.gauges.get(p1).unwrap().form_left);
    step_n(&mut m, &mut s, 100);
    assert!(m.cine.is_some(), "still inside it");
    assert_eq!((m.timer, m.gauges.get(p1).unwrap().form_left), (clock, left), "the round clock and the Bankai's timer wait");
    let mut n = 0;
    while m.cine.is_some() {
        step_n(&mut m, &mut s, 1);
        n += 1;
        assert!(n < 200);
    }
    assert!(m.gauges.get(p1).unwrap().form_left >= 599, "the 10 s starts after it");
    assert_eq!((form(&m), cold(&m)), (Form::Bankai, 273.0));
    assert_eq!(m.fighter.get(p1).unwrap().state, State::Idle);
    step_n(&mut m, &mut s, 610);
    assert_eq!((form(&m), cold(&m)), (Form::Zero, 0.0));
}

/// R22: a second Bankai in the same match keeps the 23 f entry pose (invulnerable), no cinematic; the first one's flag survives the
/// reset.
#[test]
fn a_second_bankai_plays_the_entry_pose() {
    let (mut m, mut s) = zero_match();
    let p1 = m.p1;
    m.gauges.get_mut(p1).unwrap().meter = 273.0;
    step_n(&mut m, &mut s, 1);
    while m.cine.is_some() {
        step_n(&mut m, &mut s, 1);
    }
    duel_sim::gauges::set_form(&mut m, p1, Form::Zero);
    m.gauges.get_mut(p1).unwrap().meter = 273.0;
    step_n(&mut m, &mut s, 2);
    assert_eq!(form(&m), Form::Bankai);
    assert!(m.cine.is_none());
    let f = m.fighter.get(p1).unwrap();
    assert_eq!(mv(&m, f.mv.unwrap()).name, "ru-hakka-in");
    assert!(f.invuln > 0);
}

/// R21: the release waits while he is in hitstun (her combo's launch / knockdown is never erased), cold stays full; then it starts.
#[test]
fn the_release_waits_for_him_to_be_free() {
    let (mut m, mut s) = zero_match();
    let (p1, p2) = (m.p1, m.p2);
    m.gauges.get_mut(p1).unwrap().meter = 273.0;
    // (set again each step: he stays in hitstun for these 20 steps)
    for _ in 0..20 {
        let f = m.fighter.get_mut(p2).unwrap();
        (f.state, f.stun, f.state_t) = (State::Stun, 100, 0);
        step_n(&mut m, &mut s, 1);
        assert_eq!((form(&m), m.cine.is_none(), cold(&m)), (Form::Zero, true, 273.0));
    }
    duel_sim::fighter::to_idle(&mut m, p2, 0.0);
    step_n(&mut m, &mut s, 1);
    assert_eq!(form(&m), Form::Bankai);
    assert!(m.cine.is_some());
    // staged at 6.5 m for the shots, given back at the end
    let (a, b) = (duel_sim::fighter::pos_of(&m, p1), duel_sim::fighter::pos_of(&m, p2));
    assert!(((a[0] - b[0]).hypot(a[2] - b[2]) - 6.5).abs() < 0.01);
    while m.cine.is_some() {
        step_n(&mut m, &mut s, 1);
    }
    let (a, b) = (duel_sim::fighter::pos_of(&m, p1), duel_sim::fighter::pos_of(&m, p2));
    assert!(((a[0] - b[0]).hypot(a[2] - b[2]) - 4.0).abs() < 0.01, "back at 4 m");
}

/// The release is deterministic: two runs give the same hash line at every step through it, and the debug 85009 plays it.
#[test]
fn the_release_is_deterministic() {
    let run = || {
        let (mut m, mut s) = zero_match();
        let p1 = m.p1;
        m.gauges.get_mut(p1).unwrap().meter = 273.0;
        let mut lines = Vec::new();
        for _ in 0..200 {
            step_n(&mut m, &mut s, 1);
            lines.push(duel_sim::hashline::state_hash_line(&m));
        }
        (lines, m.cine.is_none())
    };
    let (a, done) = run();
    assert!(done);
    assert_eq!(a, run().0);
    let mut m = Match::new(data());
    let mut s = Search::new();
    duel_sim::flow::go_title(&mut m);
    for c in [85000, 85006, 85009] {
        duel_sim::debug::ranges::dispatch(&mut m, &mut s, c);
    }
    assert_eq!((form(&m), m.cine.as_ref().map(|c| c.name.lisp())), (Form::Bankai, Some("RU-HAKKA-CINE")));
}

/// R7: her own Kikon in the Bankai ends it at the reset (zero, cold 0); the opponent's does not.
#[test]
fn her_kikon_ends_the_bankai_but_his_does_not() {
    for hers in [false, true] {
        let (mut m, mut s) = zero_match();
        let (p1, p2) = (m.p1, m.p2);
        m.gauges.get_mut(p1).unwrap().meter = 273.0;
        step_n(&mut m, &mut s, 1);
        assert_eq!(form(&m), Form::Bankai);
        m.gauges.get_mut(if hers { p1 } else { p2 }).unwrap().kikons += 1;
        duel_sim::round::reset_round(&mut m, if hers { p1 } else { p2 }, if hers { p2 } else { p1 });
        if hers {
            assert_eq!((form(&m), cold(&m)), (Form::Zero, 0.0));
        } else {
            assert_eq!((form(&m), cold(&m)), (Form::Bankai, 273.0));
        }
    }
}

/// §15.2 / §16: every hazard row wired: a row with no hit window fires a hazard (or carries one) and its slow rows chill.
#[test]
fn awakened_hazard_rows_are_wired() {
    for f in ["zero", "bankai"] {
        let k = find_kit(data(), "rukia", f);
        for id in &k.moves {
            let name = id.rsplit('/').next().unwrap();
            let x = kit_move(data(), k, name).unwrap_or_else(|| panic!("{f}: {name}"));
            if x.hits.is_empty() && x.name != "ru-hakka-in" {
                assert!(!x.on_frame.is_empty(), "{name} fires a hazard");
            }
        }
    }
    for n in ["ru-z-as1", "ru-b-as1"] {
        let x = kit_move(data(), find_kit(data(), "rukia", if n.starts_with("ru-z") { "zero" } else { "bankai" }), n).unwrap();
        assert!(x.hits[0].flags.is_empty(), "{n} is melee");
    }
}

/// A CPU match where she awakens plays to the end without a halt (and reaches zero; the Bankai is counted, not required).
#[test]
fn cpu_matches_reach_zero_without_a_halt() {
    let (mut zeros, mut bankais) = (0, 0);
    for (seed, foe) in [(7u64, Character::Ichigo), (11, Character::Kenpachi), (3, Character::Hisagi)] {
        let mut m = Match::new(data());
        duel_sim::flow::go_title(&mut m);
        let s = &mut Search::new();
        duel_sim::gate::start_cvc(&mut m, s, seed as _, Some([Character::Rukia, foe]));
        let mut seen = [false; 2];
        for _ in 0..120_000 {
            duel_sim::flow::sim_step(&mut m, s, &mut Null, &mut duel_sim::look::NoLook);
            match m.fighter.get(m.p1).map(|f| f.form) {
                Some(Form::Zero) => seen[0] = true,
                Some(Form::Bankai) => seen[1] = true,
                _ => {}
            }
            if m.fatal.is_some() || m.flow == duel_sim::components::Flow::Results {
                break;
            }
        }
        assert_eq!(m.fatal, None, "Rukia vs {foe:?}");
        zeros += i32::from(seen[0]);
        bankais += i32::from(seen[1]);
        println!("Rukia vs {foe:?} seed {seed}: zero {} bankai {}", seen[0], seen[1]);
    }
    assert!(zeros > 0, "her CPU never awakened (zero {zeros}, bankai {bankais})");
}

/// Each awakened hazard row fires a hazard of her own, and the frost melee rows chill the foe.
#[test]
fn awakened_hazards_fire_and_frost_melee_chills() {
    let rows = ["ru-z-n2a", "ru-z-n2b", "ru-z-n2c", "ru-z-n3c", "ru-b-n1a", "ru-b-n1b", "ru-b-n1c", "ru-b-n2a", "ru-b-n2b", "ru-b-n2c"];
    for n in rows {
        let (mut m, mut s) = zero_match();
        let (p1, p2) = (m.p1, m.p2);
        if n.starts_with("ru-b") {
            duel_sim::rukia::hooks::bankai_in(&mut m, p1);
            while m.cine.is_some() {
                step_n(&mut m, &mut s, 1);
            }
            step_n(&mut m, &mut s, 30);
            duel_sim::fighter::to_idle(&mut m, p1, 0.0);
        }
        m.fighter.get_mut(p2).unwrap().brain = None;
        duel_sim::debug::place(&mut m, 3.0);
        let id = id_of(&m, find_move(data(), n).unwrap());
        assert!(duel_sim::core_sim::core_start(&mut m, p1, id, Some(Button::Quick)), "{n}");
        let mut seen = 0;
        for _ in 0..40 {
            step_n(&mut m, &mut s, 1);
            let mut c = 0;
            m.do_entities(|m, h| m.hazard.get(h).is_some_and(|z| z.owner == p1), |_, _| c += 1);
            seen = seen.max(c);
        }
        assert!(seen > 0, "{n} fires a hazard");
    }
    for n in ["ru-z-n1a", "ru-z-as1", "ru-b-n3a"] {
        let (mut m, mut s) = zero_match();
        let (p1, p2) = (m.p1, m.p2);
        if n.starts_with("ru-b") {
            duel_sim::rukia::hooks::bankai_in(&mut m, p1);
            while m.cine.is_some() {
                step_n(&mut m, &mut s, 1);
            }
            step_n(&mut m, &mut s, 30);
            duel_sim::fighter::to_idle(&mut m, p1, 0.0);
        }
        m.fighter.get_mut(p2).unwrap().brain = None;
        duel_sim::debug::place(&mut m, 1.5);
        let id = id_of(&m, find_move(data(), n).unwrap());
        assert!(duel_sim::core_sim::core_start(&mut m, p1, id, Some(Button::Quick)), "{n}");
        step_n(&mut m, &mut s, 30);
        assert!(ru_ref(&m, p1).is_some_and(|r| r.slow_t > 0), "{n} chills");
    }
}

/// The Bankai runs out inside its J string with the next J already latched: the string ends and the match goes on (it halted the game:
/// absolute zero has no link from ru-b-j1; DEVLOG §959).
#[test]
fn the_bankai_runs_out_with_a_link_latched() {
    let (mut m, mut s) = zero_match();
    let (p1, p2) = (m.p1, m.p2);
    duel_sim::gauges::set_form(&mut m, p1, Form::Bankai);
    m.transform.get_mut(p2).unwrap().pos = [m.transform.get(p1).unwrap().pos[0] + 1.0, 0.0, m.transform.get(p1).unwrap().pos[2]];
    let j1 = m.data.moves.iter().position(|x| x.name == "ru-b-j1").unwrap() as u16;
    duel_sim::fighter::start_move(&mut m, p1, duel_sim::components::MoveId(j1), None);
    step_n(&mut m, &mut s, 3);
    m.fighter.get_mut(p1).unwrap().queued = Some(duel_sim::components::Queued::Q);
    duel_sim::gauges::set_form(&mut m, p1, Form::Zero);
    step_n(&mut m, &mut s, 60);
    assert!(m.fatal.is_none() && form(&m) == Form::Zero);
    assert_eq!(m.fighter.get(p1).unwrap().queued, None);
}

/// The debug script 85000 -> 85006 -> 85007 -> 85008 (and the probe line): awaken now, cold 260, the Bankai now.
#[test]
fn debug_script_awakens_and_enters_the_bankai() {
    let mut m = Match::new(data());
    let mut s = Search::new();
    duel_sim::flow::go_title(&mut m);
    m.log_on = true;
    for c in [85000, 85006] {
        duel_sim::debug::ranges::dispatch(&mut m, &mut s, c);
    }
    assert_eq!((form(&m), cold(&m)), (Form::Zero, 0.0));
    duel_sim::debug::ranges::dispatch(&mut m, &mut s, 85007);
    assert_eq!(cold(&m), 260.0);
    duel_sim::debug::ranges::dispatch(&mut m, &mut s, 85008);
    assert_eq!((form(&m), cold(&m)), (Form::Bankai, 273.0));
    assert!(m.log.iter().any(|l| l.contains("form=BANKAI cold=273.0")), "{:?}", m.log);
}

// ---------------------------------------------------------------- R19 / R20: the J hold and the 0.3 m link (§18)

fn quick(m: &mut Match, down: bool) {
    m.pilot.get_mut(m.p1).unwrap().vpad.set(Button::Quick as usize, down);
}

/// Zero, a still foe 1.5 m away, J pressed now and held for `held` steps (None: held to the end of the run). Returns (the step her J1
/// first hits, the most `hold` seen, the sf seen while frozen).
fn j1_run(held: usize, steps: usize, step_at: Option<usize>) -> (Option<usize>, i64, Option<i64>, bool) {
    let (mut m, mut s) = zero_match();
    let (p1, p2) = (m.p1, m.p2);
    m.fighter.get_mut(p2).unwrap().brain = None;
    duel_sim::debug::place(&mut m, 1.5);
    step_n(&mut m, &mut s, 2);
    quick(&mut m, true);
    let (mut hit, mut top, mut frozen_sf, mut stepped) = (None, 0, None, false);
    for i in 0..steps {
        if i == held {
            quick(&mut m, false);
        }
        if step_at == Some(i) {
            m.pilot.get_mut(p1).unwrap().vpad.set(Button::Step as usize, true);
        }
        step_n(&mut m, &mut s, 1);
        let f = m.fighter.get(p1).unwrap();
        top = top.max(f.hold);
        stepped |= f.state == State::Step;
        if f.hold > 3 && frozen_sf.is_none() {
            frozen_sf = Some(f.sf);
        }
        if hit.is_none() && f.contact == Some(duel_sim::components::Contact::Hit) {
            hit = Some(i);
        }
    }
    (hit, top, frozen_sf, stepped)
}

/// R19: a tap strikes at S; a hold freezes J1 at its tell frame (S - 3) and strikes `hold` frames later; the cap is 60; J is held
/// for no reward (the same hit); Step cancels the hold (R25).
#[test]
fn j_hold_freezes_at_the_tell_then_strikes() {
    let (tap, top, _, _) = j1_run(3, 60, None);
    let tap = tap.expect("a tap hits at S");
    assert_eq!(top, 0, "a tap never freezes");
    let (held, top, frozen_sf, _) = j1_run(40, 120, None);
    let held = held.expect("the hold strikes on release");
    assert!((26..=40).contains(&top), "held 40 steps from a press: the freeze is the rest after the tell frame: {top}");
    assert_eq!(held, tap + top as usize, "hit frame = the tap's + the frames held");
    assert_eq!(frozen_sf, Some(10), "J1 (S 14) waits at its tell frame 11 (the counter put back to 10 after the step)");
    let (auto, top, _, _) = j1_run(1000, 200, None);
    assert_eq!(top, 60, "the cap");
    assert_eq!(auto, Some(tap + 60), "still held at the cap: it strikes");
    let (hit, _, _, stepped) = j1_run(1000, 60, Some(20));
    assert!(hit.is_none() && stepped, "Step cancels the hold");
}

/// R20: each zero J link slides her 0.3 m over its startup (less one frame) from a distance, none inside the lunge stop; the data says it.
#[test]
fn zero_j_links_move_her_03_m() {
    let k = find_kit(data(), "rukia", "zero");
    for (n, reach) in [("ru-z-j1", 1.3), ("ru-z-j2", 1.3), ("ru-z-j3", 1.3), ("ru-z-j4", 1.3), ("ru-z-j5", 1.5)] {
        let x = kit_move(data(), k, n).unwrap();
        assert_eq!((x.slide, x.reach, x.hits[0].vols[0][1], x.tick.as_deref()), (0.3, reach, reach, Some("RU-TELL")), "{n}");
        for (dist, want) in [(3.0f32, 0.3 * (x.s as f32 - 1.0) / x.s as f32), (0.9, 0.0)] {
            let (mut m, mut s) = zero_match();
            let (p1, p2) = (m.p1, m.p2);
            m.fighter.get_mut(p2).unwrap().brain = None;
            duel_sim::debug::place(&mut m, dist);
            step_n(&mut m, &mut s, 2);
            let x0 = pos_of(&m, p1)[0];
            let id = id_of(&m, x);
            assert!(duel_sim::core_sim::core_start(&mut m, p1, id, Some(Button::Quick)), "{n}");
            step_n(&mut m, &mut s, x.s as usize);
            let moved = pos_of(&m, p1)[0] - x0;
            assert!((moved - want).abs() < 0.02, "{n} from {dist} m: moved {moved}, want {want}");
        }
    }
}

/// R27: the Bankai J links move her 0.3 m like the zero ones (R20): ru-b-j1..j5 slide 0.3, reach -0.3.
#[test]
fn bankai_j_links_move_her_03_m() {
    let k = find_kit(data(), "rukia", "bankai");
    for (n, reach) in [("ru-b-j1", 1.5), ("ru-b-j2", 1.5), ("ru-b-j3", 1.5), ("ru-b-j4", 1.5), ("ru-b-j5", 1.9)] {
        let x = kit_move(data(), k, n).unwrap();
        assert_eq!((x.slide, x.reach, x.hits[0].vols[0][1], x.tick.as_deref()), (0.3, reach, reach, None), "{n}");
        for (dist, want) in [(3.0f32, 0.3 * (x.s as f32 - 1.0) / x.s as f32), (0.9, 0.0)] {
            let (mut m, mut s) = zero_match();
            let (p1, p2) = (m.p1, m.p2);
            duel_sim::rukia::hooks::bankai_in(&mut m, p1);
            while m.cine.is_some() {
                step_n(&mut m, &mut s, 1);
            }
            step_n(&mut m, &mut s, 30);
            duel_sim::fighter::to_idle(&mut m, p1, 0.0);
            m.fighter.get_mut(p2).unwrap().brain = None;
            duel_sim::debug::place(&mut m, dist);
            step_n(&mut m, &mut s, 2);
            let x0 = pos_of(&m, p1)[0];
            let id = id_of(&m, x);
            assert!(duel_sim::core_sim::core_start(&mut m, p1, id, Some(Button::Quick)), "{n}");
            step_n(&mut m, &mut s, x.s as usize);
            let moved = pos_of(&m, p1)[0] - x0;
            assert!((moved - want).abs() < 0.02, "{n} from {dist} m: moved {moved}, want {want}");
        }
    }
}

/// R19 CPU: in zero her neutral J is sometimes held on (the press outlasts the tell frame by 15..44), and never held in the Shikai.
#[test]
fn cpu_holds_j_only_in_zero() {
    let longest = |zero: bool| {
        let mut best = 0;
        for seed in [7u64, 11, 3, 5, 9, 13, 17, 21] {
            let mut m = Match::new(data());
            duel_sim::flow::go_title(&mut m);
            let s = &mut Search::new();
            duel_sim::gate::start_cvc(&mut m, s, seed as _, Some([Character::Rukia, Character::Ichigo]));
            let p1 = m.p1;
            if zero {
                // (the form alone: the awakening's cinematic would take the place of the intro this match opens with)
                m.gauges.get_mut(p1).unwrap().awakened = true;
                duel_sim::gauges::set_form(&mut m, p1, Form::Zero);
            }
            let mut run = 0;
            for _ in 0..4000 {
                duel_sim::flow::sim_step(&mut m, s, &mut Null, &mut duel_sim::look::NoLook);
                let vp = &m.pilot.get(p1).unwrap().vpad;
                run = if vp.down(Button::Quick as usize) && !vp.modded_p(Button::Quick as usize) { run + 1 } else { 0 };
                best = best.max(run);
            }
        }
        best
    };
    let (z, b) = (longest(true), longest(false));
    println!("longest plain J press: zero {z}, Shikai {b}");
    assert!(z >= 25, "zero holds J now and then: {z}");
    assert!(b <= 12, "the Shikai's presses stay taps: {b}");
}

/// R19 on the phone: the tap pulse (J down one step) with a finger still resting in the attack zone (`Thumb.atk`) holds the tell; the
/// lift strikes.
#[test]
fn phone_finger_holds_the_tell() {
    let (mut m, mut s) = zero_match();
    let (p1, p2) = (m.p1, m.p2);
    m.fighter.get_mut(p2).unwrap().brain = None;
    m.settings.one_hand = true;
    duel_sim::debug::place(&mut m, 1.5);
    step_n(&mut m, &mut s, 2);
    quick(&mut m, true);
    m.thumb.atk = true;
    step_n(&mut m, &mut s, 1);
    quick(&mut m, false); // the pad's pulse is one step; the finger stays
    step_n(&mut m, &mut s, 40);
    assert!(m.fighter.get(p1).unwrap().hold >= 20, "the finger holds the tell");
    m.thumb.atk = false;
    step_n(&mut m, &mut s, 2);
    assert_eq!(m.fighter.get(p1).unwrap().hold, 0, "the lift lets it go");
}

// ---------------------------------------------------------------- R30-R32 (DUEL_RUKIA_CORE §19.2): the cold wager and the frost layers

fn set_cold(m: &mut Match, v: f32) {
    let p1 = m.p1;
    m.gauges.get_mut(p1).unwrap().meter = v;
}

#[test]
fn pure_wager_rules() {
    use duel_sim::rukia::state::*;
    assert_eq!((COOL_CANCEL, COOL_HOHO, COOL_HOLD, COOL_HOLD_MAX, WARM_SP, WARM_PASSIVE, WARM_HIT), (30.0, 20.0, 0.7, 42.0, 4.0, 3.0, 0.1));
    assert_eq!([hold_cool(1), hold_cool(2), hold_cool(60), hold_cool(61)], [0.7, 0.7, 0.7, 0.0]);
    let total: f32 = (1..=100).map(hold_cool).sum();
    assert!((total - 42.0).abs() < 1e-3, "{total}");
    assert_eq!([0.0, 18.0, 50.0, 150.0].map(self_slow), [1.0, 0.95, 0.88, 0.80]);
    assert_eq!(retreat_slow(150.0, 4.0, true), 0.65);
    assert_eq!(retreat_slow(50.0, 4.1, true), 1.0); // past 4 m
    assert_eq!(retreat_slow(50.0, 2.0, false), 1.0); // not retreating
    assert_eq!([0.0, 18.0, 50.0].map(|c| retreat_slow(c, 3.0, true)), [1.0, 0.85, 0.75]);
    assert_eq!(cold_add(272.0, 30.0), COLD_MAX);
    assert_eq!(cold_add(1.0, -5.0), 0.0);
}

/// R30: time warms 3 a second in absolute zero only: not in the Shikai, not in the Bankai.
#[test]
fn passive_warming_only_in_zero() {
    let (mut m, mut s) = zero_match();
    m.fighter.get_mut(m.p2).unwrap().brain = None;
    set_cold(&mut m, 100.0);
    step_n(&mut m, &mut s, 60);
    assert!((cold(&m) - 97.0).abs() < 0.05, "{}", cold(&m));
    let (mut m, mut s) = setup_shikai(4.0);
    m.fighter.get_mut(m.p2).unwrap().brain = None;
    set_cold(&mut m, 100.0);
    step_n(&mut m, &mut s, 60);
    assert_eq!(cold(&m), 100.0, "no passive warming in the Shikai");
    let (mut m, mut s) = zero_match();
    let p1 = m.p1;
    duel_sim::gauges::set_form(&mut m, p1, Form::Bankai);
    set_cold(&mut m, 273.0);
    step_n(&mut m, &mut s, 60);
    assert_eq!(cold(&m), 273.0, "no passive warming in the Bankai");
}

/// R30: a hit she takes warms 0.1 x its damage.
#[test]
fn a_hit_taken_warms() {
    let (mut m, mut s) = zero_match();
    let (p1, p2) = (m.p1, m.p2);
    m.fighter.get_mut(p2).unwrap().brain = None;
    set_cold(&mut m, 100.0);
    step_n(&mut m, &mut s, 1);
    duel_sim::combat::deal_damage(&mut m, p2, p1, 100, 1);
    step_n(&mut m, &mut s, 1);
    assert!((cold(&m) - (100.0 - 10.0 - 0.1)).abs() < 0.2, "{}", cold(&m));
}

/// R30: a cancel she takes part in cools +30 once an exchange (a second cancel of the same exchange nothing); a new exchange again.
#[test]
fn a_cancel_cools_once_an_exchange() {
    let (mut m, mut s) = zero_match();
    let (p1, p2) = (m.p1, m.p2);
    m.fighter.get_mut(p2).unwrap().brain = None;
    step_n(&mut m, &mut s, 2);
    let c0 = cold(&m);
    duel_sim::core_sim::core_xch_open(&mut m, p1, p2);
    duel_sim::core_sim::core_cancel_hook(&mut m, p1, p2, None, None);
    duel_sim::core_sim::core_cancel_hook(&mut m, p1, p2, None, None);
    assert_eq!(cold(&m), c0 + 30.0);
    step_n(&mut m, &mut s, 3);
    duel_sim::core_sim::core_xch_open(&mut m, p1, p2);
    duel_sim::core_sim::core_cancel_hook(&mut m, p1, p2, None, None);
    assert!((cold(&m) - (c0 + 60.0)).abs() < 0.3, "{}", cold(&m));
    let (mut m, _) = setup_shikai(4.0);
    let (p1, p2) = (m.p1, m.p2);
    duel_sim::core_sim::core_xch_open(&mut m, p1, p2);
    duel_sim::core_sim::core_cancel_hook(&mut m, p1, p2, None, None);
    assert_eq!(cold(&m), 0.0, "the Shikai has no cold");
}

/// R30: a Hoho she makes cools +20.
#[test]
fn a_hoho_cools() {
    let (mut m, mut s) = zero_match();
    let p1 = m.p1;
    m.fighter.get_mut(m.p2).unwrap().brain = None;
    m.gauges.get_mut(p1).unwrap().fs = m.knobs.fs_max;
    set_cold(&mut m, 100.0);
    step_n(&mut m, &mut s, 2);
    duel_sim::fighter::try_command(&mut m, p1, duel_sim::fighter::Cmd::Hoho, Some(Button::Step));
    step_n(&mut m, &mut s, 3);
    assert_eq!(m.fighter.get(p1).unwrap().state, State::Hoho);
    assert!((cold(&m) - 119.8).abs() < 0.4, "{}", cold(&m)); // +20, a few steps of passive warming
}

/// R32: J held past its tell cools 0.7 a step (42 at most a hold); a tap (up before the tell) cools nothing.
#[test]
fn a_held_j_cools_and_a_tap_does_not() {
    let run = |held: usize| {
        let (mut m, mut s) = zero_match();
        m.fighter.get_mut(m.p2).unwrap().brain = None;
        duel_sim::debug::place(&mut m, 1.5);
        set_cold(&mut m, 100.0);
        step_n(&mut m, &mut s, 2);
        quick(&mut m, true);
        let mut top = 0;
        for i in 0..100 {
            if i == held {
                quick(&mut m, false);
            }
            step_n(&mut m, &mut s, 1);
            top = top.max(m.fighter.get(m.p1).unwrap().hold);
        }
        (cold(&m), top)
    };
    let (tap, top) = run(3);
    assert_eq!(top, 0);
    assert!((tap - 100.0).abs() < 6.0, "a tap only warms by time: {tap}");
    let (held, top) = run(40);
    assert!(top > 20, "{top}");
    assert!((held - (100.0 - 5.1 + 0.7 * top as f32)).abs() < 1.5, "held {held} top {top}");
    let (long, top) = run(1000);
    assert_eq!(top, 60);
    assert!((long - (100.0 - 5.1 + 42.0)).abs() < 2.0, "the cap, 42: {long}");
}

/// R30: her own walk / run and the slowed retreat, by rung.
#[test]
fn cold_slows_her_and_the_retreat() {
    let (mut m, _) = zero_match();
    let (p1, p2) = (m.p1, m.p2);
    let base = move_speed_mult(&m, p1);
    set_cold(&mut m, 150.0);
    assert!((move_speed_mult(&m, p1) / base - 0.80).abs() < 1e-4);
    let (a, b) = (pos_of(&m, p1), pos_of(&m, p2));
    let (dx, dz) = (b[0] - a[0], b[2] - a[2]);
    let free = move_speed_mult(&m, p2);
    m.motion.get_mut(p2).unwrap().vel = [dx, 0.0, dz];
    assert!((move_speed_mult(&m, p2) / free - 0.65).abs() < 1e-4);
    m.motion.get_mut(p2).unwrap().vel = [-dx, 0.0, -dz];
    assert_eq!(move_speed_mult(&m, p2), free);
    duel_sim::debug::place(&mut m, 5.0);
    m.motion.get_mut(p2).unwrap().vel = [dx, 0.0, dz];
    assert_eq!(move_speed_mult(&m, p2), free, "past 4 m");
    let (mut m, _) = setup_shikai(3.0);
    set_cold(&mut m, 150.0);
    assert_eq!(move_speed_mult(&m, m.p1), 1.0, "the Shikai has no such rule");
}

fn start(m: &mut Match, e: duel_sim::ecs::Entity, name: &str) {
    let id = id_of(m, find_move(data(), name).expect("a move"));
    assert!(duel_sim::core_sim::core_start(m, e, id, Some(Button::Quick)), "{name} starts");
}

fn layers(m: &Match) -> i64 {
    ru_ref(m, m.p1).map_or(0, |r| r.frost)
}

fn run_move(dist: f32, frost: i64, name: &str, steps: usize) -> (Match, i64) {
    run_move_fs(dist, frost, name, steps, 0.0)
}

fn run_move_fs(dist: f32, frost: i64, name: &str, steps: usize, fs: f32) -> (Match, i64) {
    let (mut m, mut s) = setup_shikai(dist);
    let (p1, p2) = (m.p1, m.p2);
    m.fighter.get_mut(p2).unwrap().brain = None;
    m.gauges.get_mut(p1).unwrap().fs = fs;
    duel_sim::rukia::state::ru_mut(&mut m, p1).frost = frost;
    duel_sim::rukia::state::ru_mut(&mut m, p1).frost_t = 150;
    step_n(&mut m, &mut s, 2);
    let r0 = reishi_f(m.gauges.get(p2).unwrap().reishi) as i64;
    start(&mut m, p1, name);
    step_n(&mut m, &mut s, steps);
    let lost = r0 - reishi_f(m.gauges.get(p2).unwrap().reishi) as i64;
    (m, lost)
}

/// §19.2: the frost layers' numbers and the pure rules.
#[test]
fn pure_frost_rules() {
    use duel_sim::rukia::state::*;
    assert_eq!([0, 1, 2, 3].map(frost_slow), [1.0, 0.85, 0.70, 0.55]);
    assert_eq!((frost_add(3, 2), frost_add(0, 2), FROST_THAW), (3, 2, 150));
    assert_eq!(burst_mult(40.0, 2, 35.0), 110.0 / 40.0);
    assert_eq!(burst_mult(40.0, 0, 35.0), 1.0);
    assert_eq!(opp_slow_mult(0, true, 1), 0.7); // the slowest counts
    assert_eq!(opp_slow_mult(0, true, 3), 0.55);
    assert_eq!(opp_slow_mult(5, false, 2), 0.7);
    let mut r = Rus { frost: 3, frost_t: 150, ..Default::default() };
    for _ in 0..150 {
        tick_rus(&mut r);
    }
    assert_eq!((r.frost, r.frost_t), (2, 150));
    for _ in 0..300 {
        tick_rus(&mut r);
    }
    assert_eq!((r.frost, r.frost_t), (0, 0));
}

/// R30: a landed NS segment builds one layer; a whiff none; the pillar of 月白 two; a J hit none but it restarts the thaw.
#[test]
fn ns_segments_build_layers() {
    assert_eq!(layers(&run_move(3.0, 0, "ru-n1a", 40).0), 1, "a landed NS segment");
    assert_eq!(layers(&run_move(12.0, 0, "ru-n1a", 40).0), 0, "a whiff builds nothing");
    assert_eq!(layers(&run_move(1.5, 0, "ru-j1", 40).0), 0, "a J hit builds none");
    let (m, _) = run_move(1.5, 1, "ru-j1", 20);
    let r = ru_ref(&m, m.p1).unwrap();
    assert_eq!(r.frost, 1);
    assert!(r.frost_t > 100, "the J hit restarted the thaw: {}", r.frost_t);
    // the pillar: n3a, then its latched n3b
    let (mut m, mut s) = setup_shikai(3.0);
    let p1 = m.p1;
    m.fighter.get_mut(m.p2).unwrap().brain = None;
    start(&mut m, p1, "ru-n3a");
    m.fighter.get_mut(p1).unwrap().queued = Some(Queued::Ns);
    step_n(&mut m, &mut s, 90);
    assert!(layers(&m) >= 2, "the pillar of 月白 builds two: {}", layers(&m));
}

/// R30: his walk / run x0.85 / 0.70 / 0.55 by layers.
#[test]
fn layers_slow_him() {
    let (mut m, _) = setup_shikai(3.0);
    let p2 = m.p2;
    let free = move_speed_mult(&m, p2);
    for (n, x) in [(1, 0.85), (2, 0.70), (3, 0.55)] {
        let p1 = m.p1;
        duel_sim::rukia::state::ru_mut(&mut m, p1).frost = n;
        assert!((move_speed_mult(&m, p2) / free - x).abs() < 1e-4, "{n}");
    }
}

/// R30: AS1 with a layer: +20 in the hit that lands, one layer spent, she leaps back instead of the rope; with none, as before.
#[test]
fn as1_bursts_one_layer() {
    let (m0, l0) = run_move_fs(3.0, 0, "ru-as1", 40, 300.0);
    let (m2, l2) = run_move_fs(3.0, 2, "ru-as1", 40, 300.0);
    assert_eq!((layers(&m0), layers(&m2)), (0, 1));
    assert!(((l2 as f32 / l0 as f32) - 65.0 / 45.0).abs() < 0.1, "+20 on 45, scaled like the hit: {l0} -> {l2}");
    let d = |m: &Match| m.fighter.get(m.p1).unwrap().dist;
    assert!(d(&m2) > d(&m0) + 2.0, "the leap back {} vs the rope {}", d(&m2), d(&m0));
    assert!(d(&m0) < 3.0, "no layer: the rope still pulls");
}

/// R30: AS2 spends up to two layers, +10 flash step each.
#[test]
fn as2_bursts_up_to_two() {
    let (m0, _) = run_move(2.0, 0, "ru-as2", 30);
    let (m3, _) = run_move(2.0, 3, "ru-as2", 30);
    let (m1, _) = run_move(2.0, 1, "ru-as2", 30);
    assert_eq!((layers(&m0), layers(&m1), layers(&m3)), (0, 0, 1));
    let fs = |m: &Match| m.gauges.get(m.p1).unwrap().fs;
    assert!(fs(&m3) - fs(&m0) > 15.0 && fs(&m1) - fs(&m0) > 5.0 && fs(&m3) > fs(&m1), "{} {} {}", fs(&m0), fs(&m1), fs(&m3));
}

/// R30: AS3's second hit bursts every layer for +35 each; the first hit spends none.
#[test]
fn as3_second_hit_bursts_all() {
    let (m0, l0) = run_move_fs(2.0, 0, "ru-as3b", 40, 300.0);
    let (m3, l3) = run_move_fs(2.0, 3, "ru-as3b", 40, 300.0);
    assert_eq!((layers(&m0), layers(&m3)), (0, 0));
    assert!(((l3 as f32 / l0 as f32) - 215.0 / 110.0).abs() < 0.1, "+105 on 110, scaled like the hit: {l0} -> {l3}");
    assert_eq!(layers(&run_move(2.0, 3, "ru-as3", 30).0), 3, "the first hit spends none");
}

/// R31: with a layer on him the temporary switch is open in the Shikai without a full gauge (flash step still needed); not in zero.
#[test]
fn a_layer_opens_the_switch() {
    let (mut m, _) = setup_shikai(3.0);
    let p1 = m.p1;
    {
        let g = m.gauges.get_mut(p1).unwrap();
        (g.awaken, g.aw_full, g.fs) = (0.0, false, 100.0);
    }
    assert!(!duel_sim::core_sim::core_switch_open_p(&m, p1));
    duel_sim::rukia::state::ru_mut(&mut m, p1).frost = 1;
    assert!(duel_sim::core_sim::core_switch_open_p(&m, p1));
    m.gauges.get_mut(p1).unwrap().fs = 0.0;
    assert!(!duel_sim::core_sim::core_switch_open_p(&m, p1), "no flash step: still shut");
    let (mut m, _) = zero_match();
    let p1 = m.p1;
    duel_sim::rukia::state::ru_mut(&mut m, p1).frost = 1;
    assert!(!duel_sim::rukia::hooks::switch_open(&m, p1), "not in zero");
}

/// Mod+P plays her awakening: RU-ZERO-CINE over the zero form, the pair set down 4.5 m apart, their places given back, both idle after it.
#[test]
fn the_awakening_plays_its_cinematic() {
    use duel_sim::rukia::cine::RuCine;
    let (mut m, mut s) = setup_shikai(4.0);
    let p1 = m.p1;
    m.skip_cines = false;
    let at = duel_sim::fighter::pos_of(&m, p1);
    duel_sim::gauges::awaken(&mut m, p1);
    assert_eq!(m.cine.as_ref().map(|c| (c.name, c.len)), Some((duel_sim::cine::CineName::Rukia(RuCine::Zero), 156)));
    step_n(&mut m, &mut s, 157);
    assert!(m.cine.is_none(), "over after its 156 frames");
    let (f, now) = (m.fighter.get(p1).unwrap(), duel_sim::fighter::pos_of(&m, p1));
    assert_eq!((f.form, f.state), (Form::Zero, State::Idle));
    assert!((0..3).all(|i| (now[i] - at[i]).abs() < 0.2), "her place given back: {at:?} -> {now:?}");
}
