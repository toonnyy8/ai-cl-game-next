//! Lille Barro's base form on the core system (DUEL_LILLE_CORE §12, batch 1): the data table (classes, tells, frames, damage, SP prices,
//! knockdowns), Mod+P refused, the instant lines and their dodge, the pips (load, spend, miss, zero), pointer 2's flash-step restore,
//! the snipe's hold (tap vs hold, 29 / 30 / 59 / 60 / 90 f, the 42 f whiff), the back-slides, the debug scene, a CPU match.
use duel_data::{Data, MoveClass};
use duel_sim::barro::hooks::pips;
use duel_sim::barro::state::{snipe_level, snipe_move};
use duel_sim::components::{Button, Character, Phase, State};
use duel_sim::cpu::Search;
use duel_sim::fighter::{id_of, mv, pos_of};
use duel_sim::flow::PilotInput;
use duel_sim::kit::*;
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

fn step_n(m: &mut Match, s: &mut Search, n: usize) {
    for _ in 0..n {
        duel_sim::flow::sim_step(m, s, &mut Null, &mut duel_sim::look::NoLook);
    }
}

/// P1 Lille (base) vs an idle Kenpachi DIST m away on his line, full flash step, 0 pips, both brains off.
fn scene(dist: f32) -> (Match, Search) {
    let mut m = Match::new(data());
    let mut s = Search::new();
    duel_sim::flow::go_title(&mut m);
    duel_sim::debug::ensure_battle(&mut m, &mut s, Character::Barro, Character::Kenpachi, false);
    duel_sim::debug::place(&mut m, dist);
    let (p1, p2) = (m.p1, m.p2);
    m.fighter.get_mut(p2).unwrap().brain = None;
    m.pilot.get_mut(p2).unwrap().cam_relative = false; // (its stick is the CPU's: strafe, toward)
    duel_sim::debug::full_gauges(&mut m, p1, Some(0.0));
    duel_sim::debug::full_gauges(&mut m, p2, None);
    step_n(&mut m, &mut s, 2);
    (m, s)
}

fn start(m: &mut Match, name: &str) -> bool {
    let p1 = m.p1;
    let k = find_kit(data(), "barro", "base");
    let id = id_of(m, kit_move(data(), k, name).expect("a move"));
    duel_sim::core_sim::core_start(m, p1, id, Some(Button::Quick))
}

fn reishi(m: &Match) -> f32 {
    m.gauges.get(m.p2).unwrap().reishi.f()
}

fn name(m: &Match) -> String {
    m.fighter.get(m.p1).unwrap().mv.map_or(String::new(), |id| mv(m, id).name.clone())
}

/// SP (Mod + J) down or up. The press itself is consumed (a test starts the segment by hand): only the hold is read.
fn quick(m: &mut Match, down: bool) {
    let vp = &mut m.pilot.get_mut(m.p1).unwrap().vpad;
    if down {
        vp.set(Button::Mod as usize, true);
        vp.set(Button::Quick as usize, true);
        vp.consume(Button::Quick as usize);
    } else {
        vp.set(Button::Quick as usize, false);
        vp.set(Button::Mod as usize, false);
    }
}

// ---------------------------------------------------------------- the data

/// §12.1 / §12.2: name, class, S / A / R, damage (the windows' sum), reaction of the last window.
const TABLE: [(&str, MoveClass, i32, i32, i32, i32, &str); 18] = [
    ("lb-j1", MoveClass::Na, 14, 3, 12, 26, "flinch"),
    ("lb-j2", MoveClass::Na, 7, 3, 13, 22, "flinch"),
    ("lb-j3", MoveClass::Na, 12, 3, 20, 28, "stagger"),
    ("lb-sa", MoveClass::Sa, 10, 2, 20, 30, "stagger"),
    ("lb-n1a", MoveClass::Ns, 18, 2, 22, 30, "flinch"),
    ("lb-n1b", MoveClass::Ns, 16, 2, 22, 60, "stagger"),
    ("lb-n1c", MoveClass::Ns, 12, 2, 30, 90, "knockdown"),
    ("lb-as1", MoveClass::As, 10, 2, 24, 30, "flinch"),
    ("lb-n2a", MoveClass::Ns, 18, 10, 16, 48, "flinch"),
    ("lb-n2b", MoveClass::Ns, 16, 2, 24, 60, "stagger"),
    ("lb-n2c", MoveClass::Ns, 12, 22, 24, 90, "knockdown"),
    ("lb-as2", MoveClass::As, 20, 2, 30, 70, "launch"),
    ("lb-n3a", MoveClass::Ns, 18, 4, 21, 48, "stagger"),
    ("lb-n3b", MoveClass::Ns, 20, 4, 24, 52, "stagger"),
    ("lb-n3c", MoveClass::Ns, 21, 5, 34, 100, "knockdown"),
    ("lb-as3", MoveClass::As, 10, 3, 14, 60, "stagger"),
    ("lb-as3b", MoveClass::As, 20, 5, 34, 110, "knockdown"),
    ("lb-n1b3", MoveClass::Ns, 16, 2, 22, 120, "knockdown"),
];

#[test]
fn the_tables_class_frames_and_damage() {
    let k = find_kit(data(), "barro", "base");
    let kn = duel_sim::knobs::Knobs::from(data()).unwrap();
    assert_eq!((k.core.ns.len(), k.core.as_segs.len(), k.core.stances.len(), k.core.kikon_cines.len()), (3, 3, 3, 3));
    assert_eq!(k.core.as_by_press.as_deref(), Some(&[1, 2, 3][..]), "NA is three links");
    assert_eq!((k.awaken_form.as_deref(), k.awakening), (None, false));
    assert!(data().kits.retired.iter().any(|x| x == "lille"), "the first Lille stays retired");
    assert_eq!(k.moves.len(), 19, "the table's 17 moves + the snipe's two levels");
    for (n, cls, s, a, r, dmg, last) in TABLE {
        let x = kit_move(data(), k, n).unwrap_or_else(|| panic!("{n}"));
        assert_eq!(kit_class(k, Some(x)), Some(cls), "{n} class");
        assert_eq!((x.s, x.a, x.r, x.dmg), (s, a, r, dmg), "{n} S / A / R / damage");
        assert_eq!(x.hits.last().unwrap().react, last, "{n}");
        assert_eq!(x.hits.iter().map(|w| w.dmg).sum::<i32>(), dmg, "{n}");
        if matches!(cls, MoveClass::Ns | MoveClass::As) && n != "lb-n1b3" {
            assert_eq!(kit_sp_cost(k, Some(x)), Some(sp_cost(&kn, dmg as f32, 1.0, None)), "{n} SP price");
        }
    }
    // the tells: the openers (J1 and each NS route's first segment) show S >= 14
    for n in ["lb-j1", "lb-n1a", "lb-n2a", "lb-n3a"] {
        assert!(kit_move(data(), k, n).unwrap().s >= 14, "{n}: an opener's tell");
    }
    // each route: three segments (AS3: two), only the last knocks down; the snipe's held 60 f shot is the one exception
    for (head, len) in [("lb-n1a", 3), ("lb-n2a", 3), ("lb-n3a", 3), ("lb-as3", 2), ("lb-as1", 1), ("lb-as2", 1)] {
        let seg = core_segments(data(), head);
        assert_eq!(seg.len(), len, "{head}'s route");
        for (i, s) in seg.iter().enumerate() {
            let x = kit_move(data(), k, s).unwrap();
            let kd = x.hits.iter().any(|w| w.react == "knockdown" || w.react == "launch");
            if seg.len() > 1 {
                assert_eq!(kd, i + 1 == seg.len(), "{s}: only a route's last segment knocks down");
            }
        }
    }
    let b3 = kit_move(data(), k, "lb-n1b3").unwrap();
    assert!(b3.hits[0].react == "knockdown" && b3.params.ns_next.as_deref() == Some("lb-n1c"), "the held shot: the documented exception");
    // the lines are `ranged` windows of the table's reach; AS3's second shot and the melee segments are not
    for n in ["lb-sa", "lb-n1a", "lb-n1b", "lb-n1c", "lb-as1", "lb-n2a", "lb-n2b", "lb-n2c", "lb-as2"] {
        let x = kit_move(data(), k, n).unwrap();
        assert!(x.hits.iter().all(|w| w.flags.iter().any(|f| f == "ranged") && w.vols[0][0] == 1.0), "{n}: an instant line");
    }
    for n in ["lb-j1", "lb-n3a", "lb-n3b", "lb-n3c", "lb-as3", "lb-as3b"] {
        assert!(kit_move(data(), k, n).unwrap().hits.iter().all(|w| w.vols[0][0] == 0.0), "{n}: melee");
    }
}

/// Mod+P is refused: a full awakening gauge and the press stamped, and he has no `awaken_form`; the same press awakens Kenpachi.
#[test]
fn awakening_is_refused() {
    for (who, awakens) in [(Character::Barro, false), (Character::Kenpachi, true)] {
        let mut m = Match::new(data());
        let mut s = Search::new();
        duel_sim::flow::go_title(&mut m);
        duel_sim::debug::ensure_battle(&mut m, &mut s, who, Character::Ichigo, false);
        duel_sim::debug::place(&mut m, 3.0);
        let p1 = m.p1;
        let g = m.gauges.get_mut(p1).unwrap();
        g.awaken = m.knobs.awaken_max;
        g.aw_full = true;
        let vp = &mut m.pilot.get_mut(p1).unwrap().vpad;
        vp.set(Button::Mod as usize, true);
        vp.set(Button::Awaken as usize, true); // (Mod + P)
        step_n(&mut m, &mut s, 3);
        assert_eq!(m.gauges.get(p1).unwrap().awakened, awakens, "{who:?}: Mod + P");
        assert_eq!(m.fighter.get(p1).unwrap().form == duel_sim::components::Form::Base, !awakens, "{who:?}");
    }
}

// ---------------------------------------------------------------- the instant lines (R3)

/// P2's Step, sideways (the CPU's stick: strafe, toward), pressed now.
fn step_aside(m: &mut Match, right: bool) {
    let vp = &mut m.pilot.get_mut(m.p2).unwrap().vpad;
    vp.stick(if right { 1.0 } else { -1.0 }, 0.0);
    vp.set(Button::Step as usize, true);
}

/// Lille starts `seg` against a still Kenpachi 5 m away; P2 steps aside (a real Step, stick sideways) at step STEP_AT (None: stands).
/// Returns the step index of the first drop of P2's Reishi (None: never) and P1's `sf` then.
fn line_run(seg: &str, dist: f32, step_at: Option<usize>) -> Option<(usize, i64)> {
    let (mut m, mut s) = scene(dist);
    let p1 = m.p1;
    assert!(start(&mut m, seg));
    for i in 0..40 {
        if step_at == Some(i) {
            step_aside(&mut m, true);
        }
        if step_at == Some(i + 3) {
            m.pilot.get_mut(m.p2).unwrap().vpad.set(Button::Step as usize, false);
        }
        step_n(&mut m, &mut s, 1);
        if reishi(&m) < 1300.0 {
            return Some((i, m.fighter.get(p1).unwrap().sf));
        }
    }
    None
}

/// R3: the shot lands on its first active frame along the aim, nothing travels (S 18: the step that brings `sf` to 18); standing in
/// the line hits at any range under its length; a Step off the line before that frame misses; stepping straight back stays on it.
#[test]
fn the_line_is_instant_and_a_step_off_it_misses() {
    for d in [3.0, 5.0, 7.5] {
        assert_eq!(line_run("lb-n1a", d, None), Some((17, 18)), "standing at {d} m: the first active frame");
    }
    assert_eq!(line_run("lb-n1a", 9.6, None), None, "past the line's 8 m");
    for at in [3, 8, 12] {
        assert_eq!(line_run("lb-n1a", 5.0, Some(at)), None, "a Step pressed at step {at} (before the line) is off it");
    }
    // pressed too late (the shot lands the very next frames): the Step's own first frames are still on the line, but its iframes
    // are the dodge: this one is the Step's, not the line's, so it is not pinned; only a Step after the frame is: it is hit already
    assert_eq!(line_run("lb-n1a", 5.0, Some(17)).map(|x| x.0), Some(17), "a Step on the hit frame is too late");
}

/// The snipe's line is the whole arena's (40 m): a standing foe at the arena's far wall is hit; a Step aside misses.
#[test]
fn the_snipe_line_crosses_the_arena() {
    assert_eq!(line_run("lb-n1b", 9.5, None).map(|x| x.0), Some(17));
    assert_eq!(line_run("lb-n1b", 9.5, Some(4)), None);
}

/// R5 (amending R3): his line is judged by the triangle as its segment's class: against the foe's J (NA) it cancels, nobody is hurt,
/// and a cancel loads no pip (it is no hit).
#[test]
fn a_line_is_a_triangle_class_and_a_cancel_loads_nothing() {
    let (mut m, mut s) = scene(1.5);
    m.log_on = true;
    let (p1, p2) = (m.p1, m.p2);
    assert!(start(&mut m, "lb-n1a"));
    let kk = find_kit(data(), "kenpachi", "base");
    let j1 = id_of(&m, kit_command_move(data(), kk, "q").expect("his J1"));
    duel_sim::fighter::start_move(&mut m, p2, j1, Some(Button::Quick));
    step_n(&mut m, &mut s, 40);
    assert!(m.log.iter().any(|l| l.contains("CANCEL")), "{:?}", m.log);
    assert_eq!((reishi(&m), m.gauges.get(p1).unwrap().reishi.f(), pips(&m, p1)), (1300.0, 1300.0, 0));
}

// ---------------------------------------------------------------- the pips (§12.2)

/// Pips: +1 for a landed shot, a miss loads nothing, the snipe within 3 m +2, the cap is 3.
#[test]
fn pips_load_on_a_hit_and_not_on_a_miss() {
    let run = |seg: &str, dist: f32, start_pips: f32, aside: bool| {
        let (mut m, mut s) = scene(dist);
        let p1 = m.p1;
        m.gauges.get_mut(p1).unwrap().meter = start_pips;
        if aside {
            m.transform.get_mut(m.p2).unwrap().pos[2] = 3.0;
        }
        assert!(start(&mut m, seg));
        if seg == "lb-n1b" {
            quick(&mut m, true);
            step_n(&mut m, &mut s, 1);
            quick(&mut m, false); // (a tap)
        }
        step_n(&mut m, &mut s, 40);
        pips(&m, p1)
    };
    assert_eq!(run("lb-n1a", 5.0, 0.0, false), 1);
    assert_eq!(run("lb-n1a", 5.0, 0.0, true), 0, "a miss loads nothing");
    assert_eq!(run("lb-n1a", 5.0, 3.0, false), 3, "the cap");
    assert_eq!(run("lb-sa", 5.0, 1.0, false), 2, "the SA loads one");
    assert_eq!(run("lb-as1", 5.0, 0.0, false), 1);
    assert_eq!(run("lb-n1b", 6.0, 0.0, false), 1, "the snipe from afar: +1");
    assert_eq!(run("lb-n1b", 2.5, 0.0, false), 2, "the snipe within 3 m: +2");
    assert_eq!(run("lb-n1b", 2.5, 2.0, false), 3, "... capped");
    assert_eq!(run("lb-n2c", 5.0, 0.0, false), 0, "pointer 2 loads none");
    assert_eq!(run("lb-n3a", 1.8, 0.0, false), 0, "pointer 3 loads none");
}

/// Pointer 3 b: a pip spent at its frame 1 for +40 % damage; at 0 pips no bonus and no cost.
#[test]
fn a_spent_pip_adds_40_percent_and_zero_pips_cost_nothing() {
    let run = |seg: &str, p: f32| {
        let (mut m, mut s) = scene(1.8);
        let p1 = m.p1;
        m.gauges.get_mut(p1).unwrap().meter = p;
        assert!(start(&mut m, seg));
        step_n(&mut m, &mut s, 40);
        (1300.0 - reishi(&m), pips(&m, p1))
    };
    for seg in ["lb-n3b", "lb-n3c"] {
        let (d0, p0) = run(seg, 0.0);
        let (d1, p1) = run(seg, 1.0);
        let (d3, p3) = run(seg, 3.0);
        assert!(d0 > 0.0, "{seg} lands");
        assert_eq!((p0, p1, p3), (0, 0, 2), "{seg}: one pip a segment, none at 0");
        assert!((d1 / d0 - 1.4).abs() < 0.06 && (d3 / d0 - 1.4).abs() < 0.06, "{seg}: +40 % ({d0} -> {d1}, {d3})");
    }
    let (d0, _) = run("lb-n3a", 0.0);
    let (d1, p) = run("lb-n3a", 2.0);
    assert_eq!((d0, p), (d1, 2), "JUSHIN-NAGI neither spends nor gains");
    // TAISHA and SANREN spend too; AS3's second segment (reached by its own start here)
    for seg in ["lb-n2b", "lb-n2c", "lb-as3b"] {
        let (d0, _) = run(seg, 0.0);
        let (d1, p) = run(seg, 1.0);
        assert_eq!(p, 0, "{seg} spends");
        assert!(d1 > d0, "{seg}: {d0} -> {d1}");
    }
}

/// Pointer 2 restores flash step: +10 a landed hit of HOSHA (three) and of AS2, and TAISHA's spent pip +20; a miss gives none.
#[test]
fn pointer_2_restores_flash_step() {
    let run = |seg: &str, pips_: f32, dist: f32, aside: bool| {
        let (mut m, mut s) = scene(dist);
        let p1 = m.p1;
        m.gauges.get_mut(p1).unwrap().meter = pips_;
        m.gauges.get_mut(p1).unwrap().fs = 150.0;
        if aside {
            m.transform.get_mut(m.p2).unwrap().pos[2] = 3.0;
        }
        assert!(start(&mut m, seg));
        let paid = 150.0 - m.gauges.get(p1).unwrap().fs;
        step_n(&mut m, &mut s, 70);
        m.gauges.get(p1).unwrap().fs - (150.0 - paid)
    };
    assert_eq!(run("lb-n2a", 0.0, 6.0, false), 30.0, "HOSHA: three hits");
    assert_eq!(run("lb-n2a", 0.0, 6.0, true), 0.0, "a miss");
    assert_eq!(run("lb-as2", 0.0, 5.0, false), 10.0, "AS2");
    assert_eq!(run("lb-n2b", 1.0, 2.5, false), 20.0, "TAISHA with a pip spent");
    assert_eq!(run("lb-n2b", 0.0, 2.5, false), 0.0, "TAISHA with none");
}

// ---------------------------------------------------------------- the snipe's hold (R2)

/// The level by the frames SP was held (the sim's hold phase): a tap and 29 f are level 1 (60), 30 and 59 level 2 (90), 60 level 3 (120,
/// it knocks down), and the hold ends by itself at 90; each fires its `S` 16 after the release.
#[test]
fn snipe_levels_by_the_hold() {
    assert_eq!([0, 29, 30, 59, 60, 90].map(snipe_level), [1, 1, 2, 2, 3, 3]);
    assert_eq!([1, 2, 3].map(snipe_move), ["lb-n1b", "lb-n1b2", "lb-n1b3"]);
    let k = find_kit(data(), "barro", "base");
    let dmg = |n: &str| kit_move(data(), k, n).unwrap().dmg;
    assert_eq!((dmg("lb-n1b"), dmg("lb-n1b2"), dmg("lb-n1b3")), (60, 90, 120));
    let run = |held: usize| {
        let (mut m, mut s) = scene(6.0);
        let p1 = m.p1;
        quick(&mut m, true);
        assert!(start(&mut m, "lb-n1b"));
        let (mut lvl, mut hit) = (String::new(), None);
        for i in 0..200 {
            if i == held {
                quick(&mut m, false);
            }
            step_n(&mut m, &mut s, 1);
            let f = m.fighter.get(p1).unwrap();
            if lvl.is_empty() && f.phase == Some(Phase::Main) {
                lvl = name(&m);
            }
            if hit.is_none() && reishi(&m) < 1300.0 {
                hit = Some((i, 1300.0 - reishi(&m), m.fighter.get(m.p2).unwrap().state));
            }
        }
        (lvl, hit.expect("it lands"))
    };
    let (n, (_, d1, _)) = run(0);
    assert_eq!(n, "lb-n1b");
    let (n, (t_tap, d_tap, _)) = run(1);
    assert_eq!((n.as_str(), d_tap), ("lb-n1b", d1), "a tap is level 1");
    for (held, want) in [(29, "lb-n1b"), (30, "lb-n1b2"), (59, "lb-n1b2"), (60, "lb-n1b3"), (89, "lb-n1b3"), (90, "lb-n1b3")] {
        let (n, (t, d, st)) = run(held);
        assert_eq!(n, want, "held {held}");
        let ratio = d / d1;
        let wr = match want { "lb-n1b" => 1.0, "lb-n1b2" => 1.5, _ => 2.0 };
        assert!((ratio - wr).abs() < 0.05, "held {held}: {d} vs {d1}");
        assert_eq!(st == State::Air || st == State::Down, want == "lb-n1b3", "held {held}: only level 3 knocks down ({st:?})");
        if held < 90 {
            assert_eq!(t, held.max(1) + 16, "held {held}: S 16 after the release (the tap's hold phase is 2 f)");
        }
    }
    assert_eq!(t_tap, 17);
    // the Hold phase has no class: a hit on him in the charge is a plain hit, and it stops the charge
    let (mut m, mut s) = scene(6.0);
    quick(&mut m, true);
    assert!(start(&mut m, "lb-n1b"));
    step_n(&mut m, &mut s, 10);
    let f = m.fighter.get(m.p1).unwrap();
    assert_eq!((f.phase, duel_sim::core_sim::core_window_class(&m, f)), (Some(Phase::Hold), None));
}

/// A whiffed snipe recovers 42 f (the data's whiff + `*WHIFF-ADD*` flash); a hit recovers by its R.
#[test]
fn a_whiffed_snipe_recovers_42_frames() {
    let k = find_kit(data(), "barro", "base");
    let kn = duel_sim::knobs::Knobs::from(data()).unwrap();
    for n in ["lb-n1b", "lb-n1b2", "lb-n1b3"] {
        let x = kit_move(data(), k, n).unwrap();
        assert_eq!(duel_sim::rules::recovery_frames(&kn, x.r as i64, None, Some(x.whiff as i64), Some(&x.kind)), 42, "{n}");
    }
    let end = |aside: bool| {
        let (mut m, mut s) = scene(6.0);
        let (p1, p2) = (m.p1, m.p2);
        if aside {
            m.transform.get_mut(p2).unwrap().pos[2] = 3.0;
        }
        quick(&mut m, true);
        assert!(start(&mut m, "lb-n1b"));
        step_n(&mut m, &mut s, 1);
        quick(&mut m, false);
        for i in 0..200 {
            step_n(&mut m, &mut s, 1);
            if m.fighter.get(p1).unwrap().state != State::Move {
                return i;
            }
        }
        panic!("never ended");
    };
    // counted from the release (step 1, the hold's 2nd frame): S 16, A 2, then the recovery 42
    assert_eq!(end(true), 16 + 2 + 42);
    assert!(end(false) < end(true), "a hit recovers by its R 22, not the whiff's 42");
}

// ---------------------------------------------------------------- the back-slides, the aim, the debug scene, the CPU

#[test]
fn taisha_and_hirenkyaku_slide_back_and_sanren_turns_the_muzzle() {
    for (seg, back) in [("lb-n2b", 3.0f32), ("lb-as2", 6.0)] {
        let (mut m, mut s) = scene(4.0);
        let p1 = m.p1;
        m.transform.get_mut(m.p2).unwrap().pos[2] = 0.0;
        let x0 = pos_of(&m, p1)[0];
        assert!(start(&mut m, seg));
        step_n(&mut m, &mut s, 18);
        let moved = x0 - pos_of(&m, p1)[0];
        assert!((moved - back).abs() < 0.2, "{seg}: slid back {moved} m, wanted {back}");
    }
    // SANREN turns the muzzle on the foe one frame before each shot: moved to the side after the first, he is still hit by the next two
    let (mut m, mut s) = scene(5.0);
    assert!(start(&mut m, "lb-n2c"));
    step_n(&mut m, &mut s, 14);
    let d1 = 1300.0 - reishi(&m);
    assert!(d1 > 0.0, "the first shot lands");
    m.transform.get_mut(m.p2).unwrap().pos = [2.0, 0.0, 3.0]; // (a 70 degree turn from his facing; he is in hitstun: no dodge of his own)
    step_n(&mut m, &mut s, 30);
    let d3 = 1300.0 - reishi(&m);
    assert!(d3 > 2.0 * d1 * 0.8, "the later shots turned to him (BR-AIM): {d1} then {d3}");
}

#[test]
fn debug_82000_sets_the_scene_and_a_cpu_match_runs() {
    let mut m = Match::new(data());
    let mut s = Search::new();
    duel_sim::flow::go_title(&mut m);
    m.log_on = true;
    for c in [82000, 82013, 82003] {
        duel_sim::debug::ranges::dispatch(&mut m, &mut s, c);
    }
    let f = m.fighter.get(m.p1).unwrap();
    assert_eq!((f.character, f.ptr, pips(&m, m.p1)), (Some(Character::Barro), 2, 3));
    assert!(m.log.iter().any(|l| l.starts_with("duel barro ptr=2 pips=3")), "{:?}", m.log);
    duel_sim::debug::ranges::dispatch(&mut m, &mut s, 82001);
    assert!((pos_of(&m, m.p2)[0] - pos_of(&m, m.p1)[0]).abs() > 7.9);
    for foe in [Character::Kenpachi, Character::Barro] {
        let mut m = Match::new(data());
        let s = &mut Search::new();
        duel_sim::flow::go_title(&mut m);
        duel_sim::gate::start_cvc(&mut m, s, 7, Some([Character::Barro, foe]));
        let mut named = std::collections::BTreeSet::new();
        for _ in 0..40_000 {
            duel_sim::flow::sim_step(&mut m, s, &mut Null, &mut duel_sim::look::NoLook);
            if let Some(id) = m.fighter.get(m.p1).and_then(|f| f.mv) {
                named.insert(mv(&m, id).name.clone());
            }
            if m.fatal.is_some() || m.flow == duel_sim::components::Flow::Results {
                break;
            }
        }
        assert_eq!(m.fatal, None, "Lille vs {foe:?}");
        assert!(named.len() >= 4, "the generic core CPU plays him: {named:?}");
        println!("Lille vs {foe:?}: {} steps, {named:?}", m.match_tick);
    }
}

// ---------------------------------------------------------------- the real input path, the Kikon, the Step, the pips at rest

/// Scripted input: SP (Mod + J) from neutral starts route 1 (the snap); a second SP pressed inside it latches the snipe; held from
/// the snipe's start for HELD frames (None: the second press is let go at once, a tap). Returns the move in play when the hold ends.
fn input_run(held: Option<usize>) -> (String, i64) {
    let (mut m, mut s) = scene(6.0);
    let p1 = m.p1;
    let set = |m: &mut Match, down: bool| {
        let vp = &mut m.pilot.get_mut(m.p1).unwrap().vpad;
        vp.set(Button::Mod as usize, down);
        vp.set(Button::Quick as usize, down);
    };
    set(&mut m, true);
    step_n(&mut m, &mut s, 1);
    assert_eq!(name(&m), "lb-n1a", "SP from neutral at pointer 1");
    set(&mut m, false);
    step_n(&mut m, &mut s, 6);
    set(&mut m, true); // (the second SP, inside the snap)
    if held.is_none() {
        step_n(&mut m, &mut s, 1);
        set(&mut m, false);
    }
    let mut seen = None;
    for _ in 0..200 {
        step_n(&mut m, &mut s, 1);
        let (phase, charge) = {
            let f = m.fighter.get(p1).unwrap();
            (f.phase, f.charge)
        };
        if phase == Some(Phase::Hold) && seen.is_none() {
            seen = Some(0);
        }
        if let (Some(n), Some(h)) = (seen, held)
            && phase == Some(Phase::Hold)
        {
            seen = Some(n + 1);
            if n + 1 == h {
                set(&mut m, false);
            }
        }
        if seen.is_some() && phase == Some(Phase::Main) {
            return (name(&m), charge);
        }
    }
    panic!("the snipe never started: {}", name(&m));
}

/// R2 on the real path (Mod + J, a second Mod + J inside the snap, the latch): a tap is level 1, a hold of 30 / 60 f the levels 2 / 3.
#[test]
fn the_snipe_by_the_players_input() {
    assert_eq!(input_run(None).0, "lb-n1b", "a tap");
    // (HELD counts the observed hold-phase steps; the sim's hold counter reads one less at the let-go: `f.charge`)
    for (held, want) in [(10, "lb-n1b"), (30, "lb-n1b"), (31, "lb-n1b2"), (60, "lb-n1b2"), (61, "lb-n1b3"), (80, "lb-n1b3")] {
        let (n, charge) = input_run(Some(held));
        assert_eq!((n.as_str(), charge), (want, held as i64), "held {held}");
        assert_eq!(snipe_move(snipe_level(charge - 1)), want);
    }
}

/// Held through the 90 f cap the shot fires by itself with SP still down: that is the Kikon's hold (DUEL_CORE §4), a KIKON FOLLOW-UP
/// instead of the level 3 knockdown (the one way to a Kikon off the snipe; a let-go at any time before gives the plain shot).
/// A Step pressed in the charge is ignored: the hold phase reads no command, and the press is gone when it ends.
#[test]
fn held_through_the_cap_is_the_kikon_and_a_step_in_the_charge_is_ignored() {
    let (mut m, mut s) = scene(6.0);
    m.log_on = true;
    quick(&mut m, true);
    assert!(start(&mut m, "lb-n1b"));
    step_n(&mut m, &mut s, 160);
    assert!(m.log.iter().any(|l| l.contains("snipe level 3 (held 90)")) && m.log.iter().any(|l| l.contains("KIKON FOLLOW-UP")), "{:?}", m.log);
    let (mut m, mut s) = scene(6.0);
    let p1 = m.p1;
    quick(&mut m, true);
    assert!(start(&mut m, "lb-n1b"));
    step_n(&mut m, &mut s, 10);
    m.pilot.get_mut(p1).unwrap().vpad.set(Button::Step as usize, true);
    step_n(&mut m, &mut s, 1);
    m.pilot.get_mut(p1).unwrap().vpad.set(Button::Step as usize, false);
    step_n(&mut m, &mut s, 25);
    let f = m.fighter.get(p1).unwrap();
    assert_eq!((f.state, f.phase), (State::Move, Some(Phase::Hold)), "still charging");
    quick(&mut m, false);
    step_n(&mut m, &mut s, 3);
    assert_eq!(name(&m), "lb-n1b2", "and the Step press never fires after the release");
    assert_eq!(m.fighter.get(p1).unwrap().state, State::Move);
}

/// Nothing generic drains the pips: 3 pips at rest for 600 steps are 3 (and survive a Kikon reset's `reset` hook: he has none).
#[test]
fn pips_do_not_drain_at_rest() {
    let (mut m, mut s) = scene(3.0);
    let p1 = m.p1;
    m.gauges.get_mut(p1).unwrap().meter = 3.0;
    step_n(&mut m, &mut s, 600);
    assert_eq!(pips(&m, p1), 3);
}
