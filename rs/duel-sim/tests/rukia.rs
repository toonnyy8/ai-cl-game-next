//! Rukia's Shikai on the core system (DUEL_RUKIA_CORE batch 1): her data's shape (the §11 table's rows) and a CPU match against every
//! playable fighter that runs to its end without a halt. Rust against Rust: the frozen build has no Rukia, so there is no key.
use duel_data::{Data, MoveClass};
use duel_sim::components::Character;
use duel_sim::cpu::Search;
use duel_sim::kit::*;
use duel_sim::flow::PilotInput;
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

/// §10.1 / §11.2: three NS routes of three segments, three AS routes, one SA, three stances and Kikons, no awakening yet.
#[test]
fn shikai_core_matches_the_tables() {
    let k = find_kit(data(), "rukia", "base");
    assert_eq!((k.core.ns.len(), k.core.as_segs.len(), k.core.stances.len(), k.core.kikon_cines.len()), (3, 3, 3, 3));
    assert_eq!(k.awaken_form, None);
    for n in &k.core.ns {
        assert_eq!(core_segments(data(), n).len(), 3, "{n}'s route");
    }
    assert_eq!(core_segments(data(), "ru-as3"), ["ru-as3", "ru-as3b"]);
    let c = |n: &str| kit_class(k, kit_move(data(), k, n));
    assert_eq!((c("ru-j1"), c("ru-sa"), c("ru-n1a"), c("ru-as1")), (Some(MoveClass::Na), Some(MoveClass::Sa), Some(MoveClass::Ns), Some(MoveClass::As)));
    // only a route's last segment knocks down (DUEL_CORE)
    for r in &k.core.ns {
        let seg = core_segments(data(), r);
        for (i, n) in seg.iter().enumerate() {
            let big = kit_move(data(), k, n).unwrap().hits.iter().any(|w| w.react == "knockdown");
            assert_eq!(big, i == seg.len() - 1, "{n}");
        }
    }
    // §11.2's numbers
    let m = |n: &str| kit_move(data(), k, n).unwrap();
    assert_eq!((m("ru-n1a").s, m("ru-n1a").dmg, m("ru-n1c").dmg, m("ru-n2c").dmg, m("ru-n3c").dmg, m("ru-as3b").dmg), (20, 50, 90, 100, 100, 110));
}

/// Her CPU plays every fighter to the end of a match; a halt (`fatal`) or a panic fails (the awakening press is refused: no form).
#[test]
fn cpu_matches_run_without_a_halt() {
    for foe in [Character::Kenpachi, Character::Ichigo, Character::Hisagi, Character::Yamamoto] {
        let mut m = Match::new(data());
        duel_sim::flow::go_title(&mut m);
        duel_sim::gate::start_cvc(&mut m, &mut Search::new(), 7, Some([Character::Rukia, foe]));
        let s = &mut Search::new();
        let (r0, r1) = (m.gauges.get(m.p1).unwrap().konpaku, m.gauges.get(m.p2).unwrap().konpaku);
        for _ in 0..120_000 {
            duel_sim::flow::sim_step(&mut m, s, &mut Null, &mut duel_sim::look::NoLook);
            if m.fatal.is_some() || m.flow == duel_sim::components::Flow::Results {
                break;
            }
        }
        assert_eq!(m.fatal, None, "Rukia vs {foe:?}");
        let (k0, k1) = (m.gauges.get(m.p1).unwrap().konpaku, m.gauges.get(m.p2).unwrap().konpaku);
        assert!(m.flow == duel_sim::components::Flow::Results, "Rukia vs {foe:?}: no result in 2000 s");
        assert!(k0 != r0 || k1 != r1, "Rukia vs {foe:?}: nobody lost a Konpaku");
        println!("Rukia vs {foe:?}: {} steps, Konpaku {r0}-{r1} -> {k0}-{k1}", m.match_tick);
    }
}
