//! The one brain (cpu/one.rs, DUEL_AI_ONE): who plays it, that it never sees past his reaction time, that its rollouts leave the match alone.
use duel_data::Data;
use duel_sim::components::{Button, Character, Difficulty, Flow};
use duel_sim::cpu::{one, Search};
use duel_sim::flow::{sim_step, PilotInput};
use duel_sim::state::{Match, Rulings};
use std::sync::OnceLock;

fn data() -> &'static Data {
    static D: OnceLock<Data> = OnceLock::new();
    D.get_or_init(Data::embedded)
}

/// P1's hand: J on and off, and from tick FROM on another hand (Hoho and SP).
struct Hand {
    from: i64,
}
impl PilotInput for Hand {
    fn read(&mut self, m: &mut Match, side: usize) {
        if side != 0 {
            return;
        }
        let (t, p1) = (m.match_tick, m.p1);
        let other = t >= self.from;
        let on = |b: Button, d: bool, vp: &mut duel_sim::vpad::Vpad| vp.set(b as usize, d);
        let vp = &mut m.pilot.get_mut(p1).unwrap().vpad;
        on(Button::Quick, if other { t % 7 < 3 } else { t % 50 < 3 }, vp);
        on(Button::Mod, other, vp);
        on(Button::Step, other && t % 11 < 2, vp);
        vp.stick(if other { 1.0 } else { 0.0 }, 0.2);
    }
    fn rollout_read(&mut self, _m: &mut Match, _side: usize) {}
    fn step_end(&mut self, _m: &mut Match, _s: &mut Search) {}
}

/// Yamamoto (the one brain, P2, HARD: he thinks at every question) against a hand, from the battle's first step.
fn battle(s: &mut Search, rulings: Rulings) -> Match {
    let mut m = Match::new(data());
    m.rulings = rulings;
    (m.skip_cines, m.gate_difficulty) = (true, Difficulty::Hard);
    duel_sim::flow::go_title(&mut m);
    duel_sim::gate::start_cvc(&mut m, s, 3, Some([Character::Kenpachi, Character::Yamamoto]));
    let p1 = m.p1;
    m.fighter.get_mut(p1).unwrap().brain = None;
    m
}

fn go(m: &mut Match, s: &mut Search, h: &mut Hand) {
    sim_step(m, s, h, &mut duel_sim::look::NoLook);
}

#[test]
fn every_cpu_on_the_page_plays_it() {
    let s = &mut Search::new();
    assert_eq!(battle(s, Rulings::ALL).one, [true, true]);
    assert_eq!(battle(s, Rulings::default()).one, [false, false], "the answer key's CPU is the Lisp's");
}

/// Two matches alike until P1 plays another hand from tick T: what the CPU presses is the same until its reaction time is over (as long
/// as his own body was not touched differently), and somewhere later it is not.
#[test]
fn it_never_sees_past_its_reaction_time() {
    let s = &mut Search::new();
    let mut m = battle(s, Rulings::ALL);
    let h = &mut Hand { from: i64::MAX };
    let (mut checked, mut later) = (0, 0);
    for t in 0..1500 {
        if t % 25 == 24 && m.flow == Flow::Battle {
            // (each branch starts a fresh Search: the same question at the same tick in both)
            let run = |from: i64| {
                let (mut a, mut sa, mut h) = (m.clone(), Search::new(), Hand { from });
                a.one_plan = Default::default();
                let p2 = a.p2;
                (0..60)
                    .map(|_| {
                        let due = a.one_plan[1].left == 1; // (the search's answer is pressed this step)
                        go(&mut a, &mut sa, &mut h);
                        let f = a.fighter.get(p2).unwrap();
                        (a.pilot.get(p2).unwrap().vpad.downs.clone(), (f.state, f.sf, f.contact, f.hits), due)
                    })
                    .collect::<Vec<_>>()
            };
            let (x, y) = (run(i64::MAX), run(m.match_tick));
            let delay = m.fighter.get(m.p2).unwrap().brain.as_ref().unwrap().delay as usize;
            let touched = (0..60).find(|&i| x[i].1 != y[i].1).unwrap_or(60);
            if let Some(i) = (0..60).find(|&i| x[i].0 != y[i].0) {
                // (an earlier press is the generic CPU's own: its walk reads the live distance, as the Lisp's did)
                assert!(i >= delay || i > touched || !(x[i].2 || y[i].2), "tick {t}: a press moved {i} steps after his hand did (delay {delay}, touched at {touched})");
                later += (i >= delay) as i64;
            }
            checked += 1;
        }
        go(&mut m, s, h);
    }
    assert!(checked > 30 && later > 5, "checked {checked}, reacted later {later}");
}

/// The rollouts write nothing into the match but the plan: the state a step leaves is the same however many a question gets.
#[test]
fn rollouts_leave_the_match_alone() {
    let state = |rolls: i64| {
        let s = &mut Search::new();
        s.one_cfg = one::Cfg { rolls: [rolls; 3], margin: f32::MAX, ..Default::default() }; // (no answer is ever good enough)
        let mut m = battle(s, Rulings::ALL);
        for _ in 0..900 {
            go(&mut m, s, &mut Hand { from: i64::MAX });
        }
        assert!(m.fatal.is_none());
        duel_sim::hashline::bits_line(&m)
    };
    assert_eq!(state(0), state(17));
}
