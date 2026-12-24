//! 0 heap allocations per battle step with Lille Barro's base form (AGENTS.md: the 0-allocation rule; DUEL_LILLE_CORE batch 1): every one
//! of his moves, the snipe at its three levels, the pips' hooks, the back-slides, counted by a global allocator after one warm-up pass.
//! (The log is off: its lines allocate by design. The look side is `NoLook`; the drawn frame needs his meshes, the art lane's.)
use duel_data::Data;
use duel_sim::components::{Button, Character};
use duel_sim::cpu::Search;
use duel_sim::fighter::id_of;
use duel_sim::flow::PilotInput;
use duel_sim::kit::{find_kit, kit_move};
use duel_sim::state::Match;
use std::alloc::{GlobalAlloc, Layout, System};
use std::cell::Cell;

thread_local! { static N: Cell<u64> = const { Cell::new(0) }; }
struct Counting;
unsafe impl GlobalAlloc for Counting {
    unsafe fn alloc(&self, l: Layout) -> *mut u8 {
        let _ = N.try_with(|n| n.set(n.get() + 1));
        unsafe { System.alloc(l) }
    }
    unsafe fn realloc(&self, p: *mut u8, l: Layout, size: usize) -> *mut u8 {
        let _ = N.try_with(|n| n.set(n.get() + 1));
        unsafe { System.realloc(p, l, size) }
    }
    unsafe fn dealloc(&self, p: *mut u8, l: Layout) {
        unsafe { System.dealloc(p, l) }
    }
}
#[global_allocator]
static A: Counting = Counting;
fn count() -> u64 {
    N.with(Cell::get)
}

struct Null;
impl duel_sim::screens::ScreenInput for Null {}
impl PilotInput for Null {
    fn read(&mut self, _m: &mut Match, _side: usize) {}
    fn step_end(&mut self, _m: &mut Match, _s: &mut Search) {}
    fn rollout_read(&mut self, _m: &mut Match, _side: usize) {}
}

#[test]
fn his_steps_allocate_nothing() {
    let d: &'static Data = Box::leak(Box::new(Data::embedded()));
    let mut m = Match::new(d);
    let mut s = Search::new();
    duel_sim::flow::go_title(&mut m);
    duel_sim::debug::ensure_battle(&mut m, &mut s, Character::Barro, Character::Kenpachi, false);
    let k = find_kit(d, "barro", "base");
    let mut total = 0;
    for pass in 0..2 {
        for name in [
            "lb-j1", "lb-j2", "lb-j3", "lb-sa", "lb-n1a", "lb-n1b", "lb-n1c", "lb-as1", "lb-n2a", "lb-n2b", "lb-n2c", "lb-as2", "lb-n3a",
            "lb-n3b", "lb-n3c", "lb-as3", "lb-as3b",
        ] {
            for (dist, held) in [(3.0f32, 0usize), (6.0, 45), (2.0, 95)] {
                if name != "lb-n1b" && held > 0 {
                    continue;
                }
                duel_sim::debug::place(&mut m, dist);
                let (p1, p2) = (m.p1, m.p2);
                m.fighter.get_mut(p2).unwrap().brain = None;
                duel_sim::debug::full_gauges(&mut m, p1, Some(3.0));
                duel_sim::debug::full_gauges(&mut m, p2, None);
                let vp = &mut m.pilot.get_mut(p1).unwrap().vpad;
                vp.set(Button::Mod as usize, true);
                vp.set(Button::Quick as usize, true);
                vp.consume(Button::Quick as usize);
                let id = id_of(&m, kit_move(d, k, name).unwrap());
                duel_sim::core_sim::core_start(&mut m, p1, id, Some(Button::Quick));
                for i in 0..120 {
                    if i == held {
                        let vp = &mut m.pilot.get_mut(p1).unwrap().vpad;
                        vp.set(Button::Quick as usize, false);
                        vp.set(Button::Mod as usize, false);
                    }
                    let before = count();
                    duel_sim::flow::sim_step(&mut m, &mut s, &mut Null, &mut duel_sim::look::NoLook);
                    if pass == 1 {
                        total += count() - before;
                    }
                }
                let vp = &mut m.pilot.get_mut(p1).unwrap().vpad;
                vp.set(Button::Quick as usize, false);
                vp.set(Button::Mod as usize, false);
            }
        }
    }
    assert!(count() > 1000, "the counter is live (the setup allocated)");
    assert_eq!(total, 0, "allocations in his steps after the warm-up pass");
}
