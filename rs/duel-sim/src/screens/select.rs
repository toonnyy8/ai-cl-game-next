//! port: flow.lisp's SELECT screen (SELECT-ROWS, SELECT-UPDATE) with ruling M3b-R1's refusal of an unported pick. Split from
//! screens/mod.rs by screen.
use super::{back_p, confirm_p, cycle, down_p, go_mode, left_p, log, new_seed, playable_roster, ported, right_p, select_respawn, sfx, toggle_cam};
use super::{up_p, vs_cpu_p};
use super::{Msg, ScreenInput};
use crate::components::{Character, Difficulty};
use crate::cpu::Search;
use crate::flow::start_match;
use crate::state::{Match, Mode};

/// port: SELECT-ROWS — the last page's rows: the difficulty, VS CPU's camera (two hands).
fn select_rows(m: &Match) -> (bool, bool) {
    (true, vs_cpu_p(m) && !m.settings.one_hand)
}

/// port: SELECT-UPDATE — P1 picks, then P2 / the CPU, then the difficulty (and the camera); ruling M3b-R1 refuses an unported pick.
pub(super) fn select_update(m: &mut Match, s: &mut Search, i: &dyn ScreenInput) {
    let side = m.scr.select_phase.min(1) as usize;
    match m.scr.select_phase {
        0 | 1 => {
            if left_p(m, i) || right_p(m, i) {
                let mut pr = [Character::Kenpachi; 8];
                let n = playable_roster(m, &mut pr);
                m.picks[side] = cycle(m.picks[side], &pr[..n], if left_p(m, i) { -1 } else { 1 });
                sfx(m, "select");
                select_respawn(m);
            }
            if confirm_p(m, i) {
                let c = m.picks[side];
                if !ported(c) {
                    sfx(m, "back");
                    log(m, Msg::Refused { name: c.name(), milestone: "M4" });
                } else {
                    sfx(m, "confirm");
                    let e = if side == 0 { m.p1 } else { m.p2 };
                    let kit = crate::fighter::kit_of(m, e);
                    let clip = if kit.intro.is_empty() { kit.stance.as_str() } else { kit.intro.as_str() };
                    crate::fighter::play_clip(m, e, clip, 4.0);
                    m.scr.select_phase = if m.scr.select_phase == 1 && m.mode == Mode::VsPlayer { 3 } else { m.scr.select_phase + 1 };
                    m.scr.menu = 0;
                }
            }
        }
        2 => {
            let (_, cam) = select_rows(m);
            let n = 1 + cam as i64;
            let (row, dir) = (m.scr.menu.rem_euclid(n), if left_p(m, i) { -1 } else { 1 }); // (bound before the cursor moves)
            if n > 1 && up_p(m, i) {
                m.scr.menu = (m.scr.menu - 1).rem_euclid(n);
                sfx(m, "select");
            }
            if n > 1 && down_p(m, i) {
                m.scr.menu = (m.scr.menu + 1).rem_euclid(n);
                sfx(m, "select");
            }
            if left_p(m, i) || right_p(m, i) {
                if row == 1 {
                    toggle_cam(m, s);
                } else {
                    m.difficulty = cycle(m.difficulty, Difficulty::ALL, dir);
                }
                sfx(m, "select");
            }
            if confirm_p(m, i) {
                sfx(m, "confirm");
                m.scr.select_phase = 3;
            }
        }
        _ => {}
    }
    if m.scr.select_phase >= 3 {
        new_seed(m, i);
        start_match(m, s);
    }
    if back_p(m, i) {
        sfx(m, "back");
        if m.scr.select_phase == 0 { go_mode(m, 0) } else { m.scr.select_phase -= 1 }
    }
}
