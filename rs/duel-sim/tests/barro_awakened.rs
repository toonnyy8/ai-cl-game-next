//! Lille Barro's awakened forms (DUEL_LILLE_CORE §13, batches 2-3): Jilliel's and the owl's tables, the entry (the eye's gate), the wings
//! (carry, cap, load, spend), the 4-wing armour, the owl's turn and wing, Trompete's reflect and seal, the full volley's tiers, SANREN's
//! five lines, white Reishi on an awakened line, a CPU match that awakens.
use duel_data::{Data, MoveClass};
use duel_sim::barro::hooks::{as_pick, cancel, pips, set_eyes, set_wings, white};
use duel_sim::barro::state::br_ref;
use duel_sim::components::{Burst, Button, Character, Form, State};
use duel_sim::cpu::Search;
use duel_sim::fighter::{defender_state, id_of, mv};
use duel_sim::flow::PilotInput;
use duel_sim::kit::*;
use duel_sim::rules::DefState;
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
fn step_n(m: &mut Match, s: &mut Search, n: usize) {
    for _ in 0..n {
        duel_sim::flow::sim_step(m, s, &mut Null, &mut duel_sim::look::NoLook);
    }
}
/// P1 Lille in FORM (Jilliel or the owl) vs an idle Kenpachi DIST m away, WINGS wings, both brains off.
fn scene(form: Form, dist: f32, wings: i64) -> (Match, Search) {
    let mut m = Match::new(data());
    let mut s = Search::new();
    duel_sim::flow::go_title(&mut m);
    duel_sim::debug::ensure_battle(&mut m, &mut s, Character::Barro, Character::Kenpachi, false);
    duel_sim::debug::place(&mut m, dist);
    let (p1, p2) = (m.p1, m.p2);
    m.fighter.get_mut(p2).unwrap().brain = None;
    duel_sim::debug::full_gauges(&mut m, p1, Some(0.0));
    duel_sim::debug::full_gauges(&mut m, p2, None);
    set_eyes(&mut m, p1, 3);
    m.gauges.get_mut(p1).unwrap().awakened = true;
    duel_sim::gauges::set_form(&mut m, p1, Form::Jilliel);
    if form == Form::Shin {
        duel_sim::gauges::set_form(&mut m, p1, Form::Shin);
    }
    set_wings(&mut m, p1, wings);
    step_n(&mut m, &mut s, 2);
    (m, s)
}
fn start(m: &mut Match, name: &str) {
    let p1 = m.p1;
    let k = duel_sim::fighter::kit_of(m, p1);
    let id = id_of(m, kit_move(data(), k, name).unwrap_or_else(|| panic!("no move {name}")));
    assert!(duel_sim::core_sim::core_start(m, p1, id, Some(Button::Quick)));
}
fn name(m: &Match) -> String {
    m.fighter.get(m.p1).unwrap().mv.map_or(String::new(), |id| mv(m, id).name.clone())
}
fn m_p1(m: &Match) -> duel_sim::ecs::Entity {
    m.p1
}
fn p2_reishi(m: &Match) -> f32 {
    m.gauges.get(m.p2).unwrap().reishi.f()
}

/// §13: (form, move, S, A, R, the windows' total damage, the last window's reaction, class).
const ROWS: &[(&str, &str, i64, i64, i64, i64, &str, &str)] = &[
    ("jilliel", "lbw-j1", 14, 3, 12, 26, "flinch", "na"),
    ("jilliel", "lbw-j2", 7, 3, 13, 26, "flinch", "na"),
    ("jilliel", "lbw-j3", 12, 3, 20, 32, "stagger", "na"),
    ("jilliel", "lbw-sa", 10, 2, 20, 30, "stagger", "sa"),
    ("jilliel", "lbw-n1a", 18, 2, 16, 30, "flinch", "ns"),
    ("jilliel", "lbw-n1b", 14, 2, 16, 30, "flinch", "ns"),
    ("jilliel", "lbw-n1c", 16, 4, 30, 90, "knockdown", "ns"),
    ("jilliel", "lbw-as1", 10, 10 * 3 - 8, 24, 90, "flinch", "as"),
    ("jilliel", "lbw-as1x", 10, 10 * 5 - 8, 24, 150, "flinch", "as"),
    ("jilliel", "lbw-n2a", 17, 4, 21, 46, "stagger", "ns"),
    ("jilliel", "lbw-n2b", 20, 4, 24, 46, "stagger", "ns"),
    ("jilliel", "lbw-n2c", 21, 5, 34, 100, "knockdown", "ns"),
    ("jilliel", "lbw-as2", 12, 3, 24, 60, "launch", "as"),
    ("jilliel", "lbw-n3a", 24, 1, 16, 0, "", "ns"),
    ("jilliel", "lbw-n3b", 16, 6, 30, 90, "knockdown", "ns"),
    ("jilliel", "lbw-as3", 10, 3, 14, 60, "stagger", "as"),
    ("jilliel", "lbw-as3b", 20, 6, 34, 110, "knockdown", "as"),
    ("shin", "lbo-j1", 14, 3, 12, 22, "flinch", "na"),
    ("shin", "lbo-j3", 12, 3, 20, 27, "stagger", "na"),
    ("shin", "lbo-n1a", 18, 2, 22, 40, "flinch", "ns"),
    ("shin", "lbo-n1c", 16, 3, 32, 66, "knockdown", "ns"),
    ("shin", "lbo-as1", 16, 3, 24, 100, "stagger", "as"),
    ("shin", "lbo-n2c", 21, 5, 34, 66, "knockdown", "ns"),
    ("shin", "lbo-n3b", 30, 30, 40, 120, "knockdown", "ns"),
    ("shin", "lbo-as3-0", 6, 8, 44, 30, "knockdown", "as"),
    ("shin", "lbo-as3-1", 6, 17, 46, 70, "knockdown", "as"),
    ("shin", "lbo-as3-2", 6, 26, 47, 160, "knockdown", "as"),
    ("shin", "lbo-as3-3", 6, 35, 48, 300, "knockdown", "as"),
    ("shin", "lbo-as3-4", 6, 44, 50, 480, "knockdown", "as"),
];

#[test]
fn the_forms_tables() {
    for &(form, n, s, a, r, dmg, react, cls) in ROWS {
        let k = find_kit(data(), "barro", form);
        let x = kit_move(data(), k, n).unwrap_or_else(|| panic!("{n}"));
        let tot: i64 = x.hits.iter().map(|h| h.dmg as i64).sum();
        assert_eq!((x.s as i64, x.a as i64, x.r as i64, tot), (s, a, r, dmg), "{n}");
        assert_eq!(x.hits.last().map_or("", |h| h.react.as_str()), react, "{n}");
        let c = match cls { "na" => MoveClass::Na, "sa" => MoveClass::Sa, "as" => MoveClass::As, _ => MoveClass::Ns };
        assert_eq!(kit_class(k, Some(x)), Some(c), "{n} class");
    }
    let (j, o) = (find_kit(data(), "barro", "jilliel"), find_kit(data(), "barro", "shin"));
    assert_eq!((j.mult, o.mult, o.taken, j.kikon_konpaku), (1.0, 1.5, 1.1, 3));
    assert_eq!((j.body.as_str(), o.body.as_str()), ("lille-jilliel-kin", "lille-shin"));
}

#[test]
fn the_entry_needs_three_eyes_and_the_pips_carry_in() {
    for (eyes, awakens) in [(2, false), (3, true)] {
        let (mut m, mut s) = scene(Form::Jilliel, 3.0, 0);
        let p1 = m.p1;
        duel_sim::gauges::set_form(&mut m, p1, Form::Base);
        let g = m.gauges.get_mut(p1).unwrap();
        (g.awakened, g.awaken, g.aw_full, g.meter) = (false, m.knobs.awaken_max, true, 3.0);
        set_eyes(&mut m, p1, eyes);
        let vp = &mut m.pilot.get_mut(p1).unwrap().vpad;
        vp.set(Button::Mod as usize, true);
        vp.set(Button::Awaken as usize, true);
        step_n(&mut m, &mut s, 3);
        assert_eq!(m.fighter.get(p1).unwrap().form == Form::Jilliel, awakens, "{eyes} eyes");
        if awakens {
            assert_eq!(pips(&m, p1), 3, "the pips carry in as wings");
        }
    }
}

#[test]
fn wings_cap_at_eight_load_and_spend() {
    let (mut m, mut s) = scene(Form::Jilliel, 3.0, 8);
    let p1 = m.p1;
    assert_eq!(pips(&m, p1), 8);
    set_wings(&mut m, p1, 7);
    start(&mut m, "lbw-sa");
    step_n(&mut m, &mut s, 14);
    assert_eq!(pips(&m, p1), 8, "a landed line loads one, capped at 8");
    // a spend: NIJUSHI-KO's beam takes one wing
    let (mut m, mut s) = scene(Form::Jilliel, 3.0, 5);
    start(&mut m, "lbw-n3b");
    step_n(&mut m, &mut s, 3);
    assert_eq!(pips(&m, m.p1), 4);
    // the base form is capped at 3
    duel_sim::gauges::set_form(&mut m, p1, Form::Base);
    set_wings(&mut m, p1, 8);
    assert_eq!(pips(&m, p1), 3);
}

#[test]
fn the_wing_armour_pays_and_pointer_2_is_half_price() {
    for (form, mvn, wings, armor) in [
        (Form::Jilliel, "lbw-n1a", 4, true),
        (Form::Jilliel, "lbw-n1a", 3, false),
        (Form::Jilliel, "lbw-n2a", 2, true),
        (Form::Jilliel, "lbw-n2a", 1, false),
        (Form::Shin, "lbo-n1a", 2, true),
        (Form::Shin, "lbo-n1a", 1, false),
        (Form::Shin, "lbo-n2b", 1, true),
        (Form::Shin, "lbo-n2b", 0, false),
    ] {
        let (mut m, mut s) = scene(form, 3.0, wings);
        start(&mut m, mvn);
        step_n(&mut m, &mut s, 3);
        let p1 = m.p1;
        assert_eq!(defender_state(&mut m, p1) == DefState::Armor, armor, "{mvn} with {wings} wings");
    }
    // a hit lands for its damage, no stagger, and takes the wings (Kenpachi's quick link at point blank)
    let (mut m, mut s) = scene(Form::Jilliel, 1.4, 8);
    let (p1, p2) = (m.p1, m.p2);
    start(&mut m, "lbw-j3");
    let k = duel_sim::fighter::kit_of(&m, p2);
    let atk = k.moves.iter().find(|x| x.ends_with("-j1")).expect("his J1").rsplit('/').next().unwrap().to_string();
    let id = id_of(&m, kit_move(data(), k, &atk).unwrap());
    duel_sim::core_sim::core_start(&mut m, p2, id, Some(Button::Quick));
    let hp = m.gauges.get(p1).unwrap().reishi.f();
    m.log_on = true;
    step_n(&mut m, &mut s, 30);
    println!("{} | {:?} | {:?}", atk, m.log.iter().rev().take(8).collect::<Vec<_>>(), m.fighter.get(p2).unwrap().state);
    assert!(m.gauges.get(p1).unwrap().reishi.f() < hp, "he took the damage");
    assert_eq!(pips(&m, p1), 4, "the armour took 4 wings");
    assert_eq!(m.fighter.get(p1).unwrap().state, State::Move, "no stagger: the move goes on");
}

#[test]
fn the_burst_makes_the_owl_and_the_move_finishes_first() {
    let (mut m, mut s) = scene(Form::Jilliel, 3.0, 5);
    let p1 = m.p1;
    duel_sim::gauges::burst(&mut m, p1, Burst::White);
    assert_eq!(m.fighter.get(p1).unwrap().form, Form::Shin);
    assert_eq!(pips(&m, p1), 5, "the wings stay");
    start(&mut m, "lbo-n2a");
    duel_sim::gauges::burst_end(&mut m, p1);
    step_n(&mut m, &mut s, 5);
    assert_eq!(m.fighter.get(p1).unwrap().form, Form::Shin, "the move in play finishes first");
    step_n(&mut m, &mut s, 80);
    assert_eq!(m.fighter.get(p1).unwrap().form, Form::Jilliel, "then back to Jilliel");
    assert_eq!(pips(&m, p1), 5);
    // the owl regains a wing every 120 frames
    let (mut m, mut s) = scene(Form::Shin, 3.0, 2);
    let p1 = m.p1;
    step_n(&mut m, &mut s, 121);
    assert_eq!(pips(&m, p1), 3);
}

#[test]
fn trompete_reflect_seals_it() {
    let (mut m, mut s) = scene(Form::Shin, 3.0, 0);
    let (p1, p2) = (m.p1, m.p2);
    start(&mut m, "lbo-n3b");
    step_n(&mut m, &mut s, 2);
    let hp = m.gauges.get(p1).unwrap().reishi.f();
    let id = m.fighter.get(p1).unwrap().mv;
    cancel(&mut m, p1, p2, id, None);
    assert!(br_ref(&m, p1).unwrap().sealed);
    assert!(m.gauges.get(p1).unwrap().reishi.f() < hp, "half its damage returned");
    assert_eq!(white(&m, p1), 0, "no white for Trompete");
    step_n(&mut m, &mut s, 100);
    start(&mut m, "lbo-n3a");
    step_n(&mut m, &mut s, 3);
    assert!(name(&m).is_empty(), "a sealed press plays nothing");
}

#[test]
fn the_volley_tiers_and_damage() {
    for (w, tier) in [(0, 0), (1, 1), (2, 1), (3, 2), (4, 2), (5, 3), (7, 3), (8, 4)] {
        let (mut m, _) = scene(Form::Shin, 3.0, w);
        let p1 = m.p1;
        let (id, ptr) = as_pick(&mut m, p1, 3).expect("the owl's AS3");
        assert_eq!((mv(&m, id).name.clone(), ptr), (format!("lbo-as3-{tier}"), Some(3)), "{w} wings");
    }
    let (mut m, mut s) = scene(Form::Shin, 3.0, 8);
    let p1 = m.p1;
    let before = p2_reishi(&m);
    let (id, _) = as_pick(&mut m, p1, 3).unwrap();
    duel_sim::core_sim::core_start(&mut m, p1, id, Some(Button::Quick));
    let f = m.fighter.get_mut(p1).unwrap();
    (f.sp_paid, f.sp_cost) = (30.0, 30.0); // (a started-by-hand SP paid nothing: its damage scales by the price)
    step_n(&mut m, &mut s, 70);
    assert_eq!(pips(&m, p1), 0, "every wing spent");
    let lost = before - p2_reishi(&m);
    let taken = m.knobs.core_damage; // (every core hit is scaled by the knob)
    assert!((lost - 720.0 * taken).abs() < 12.0, "480 x 1.5 = 720 at 8 wings, x the core damage knob {taken}: lost {lost}");
}

#[test]
fn sanren_fires_five_lines_at_eight_wings() {
    for (w, five) in [(7, false), (8, true)] {
        let (mut m, _) = scene(Form::Jilliel, 3.0, w);
        let p1 = m.p1;
        assert_eq!(as_pick(&mut m, p1, 1).map(|(id, _)| mv(&m, id).name.clone()), five.then(|| "lbw-as1x".to_string()), "{w}");
    }
}

#[test]
fn a_cancelled_wing_line_costs_white_but_a_cut_does_not() {
    let (mut m, mut s) = scene(Form::Jilliel, 3.0, 0);
    let (p1, p2) = (m.p1, m.p2);
    start(&mut m, "lbw-n1a");
    step_n(&mut m, &mut s, 3);
    let id = m.fighter.get(p1).unwrap().mv;
    cancel(&mut m, p1, p2, id, None);
    assert!(white(&m, p1) > 0, "the line's cancel takes white");
    let (mut m, mut s) = scene(Form::Jilliel, 3.0, 0);
    start(&mut m, "lbw-n2a");
    step_n(&mut m, &mut s, 3);
    let id = m.fighter.get(m.p1).unwrap().mv;
    let (a, b) = (m.p1, m.p2);
    cancel(&mut m, a, b, id, None);
    assert_eq!(white(&m, m.p1), 0, "a wing cut is melee: no white");
}

#[test]
fn debug_scenes_and_a_cpu_match_that_awakens() {
    let mut m = Match::new(data());
    let mut s = Search::new();
    duel_sim::flow::go_title(&mut m);
    for (c, form) in [(82040, Form::Jilliel), (82041, Form::Jilliel), (82042, Form::Shin)] {
        duel_sim::debug::ranges::dispatch(&mut m, &mut s, c);
        assert_eq!(m.fighter.get(m.p1).unwrap().form, form, "{c}");
    }
    duel_sim::debug::ranges::dispatch(&mut m, &mut s, 82058);
    assert_eq!(pips(&m, m.p1), 8);
    let mut m = Match::new(data());
    let s = &mut Search::new();
    duel_sim::flow::go_title(&mut m);
    duel_sim::gate::start_cvc(&mut m, s, 7, Some([Character::Barro, Character::Kenpachi]));
    let a = m.p1;
    set_eyes(&mut m, a, 3);
    let mut seen = std::collections::BTreeSet::new();
    for _ in 0..30_000 {
        let p1 = m.p1;
        if let Some(g) = m.gauges.get_mut(p1)
            && !g.awakened
        {
            g.awaken = m.knobs.awaken_max; // (reach the awakening: the gauge full, his CPU presses Mod+P by itself)
        }
        duel_sim::flow::sim_step(&mut m, s, &mut Null, &mut duel_sim::look::NoLook);
        if let Some(f) = m.fighter.get(m.p1) {
            seen.insert(f.form.name().to_string());
        }
        if m.fatal.is_some() || m.flow == duel_sim::components::Flow::Results {
            break;
        }
    }
    assert_eq!(m.fatal, None);
    println!("forms seen: {seen:?}");
}
