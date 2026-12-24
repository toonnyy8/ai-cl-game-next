//! Lille Barro's debug commands (82000–82099, DUEL_GAMEPLAY "Debug commands"):
//! - 82000: human P1 Lille (base) vs idle Kenpachi at 3 m, full flash step, 0 pips, pointer 1
//! - 82001: the same at 8 m
//! - 82002 / 82003 / 82004: set P1 pointer 1 / 2 / 3 (a scene first when none)
//! - 82005: the probe line only
//! - 82010..=82013: 0..3 pips
//! - 82020..=82023: the left eye's openings 0..3 (closed)
//! - 82030: 100 of P1's Reishi become white
use super::hooks::{eyes, pips, white};
use crate::cl::fmt_fixed_f32 as f2;
use crate::components::Character;
use crate::cpu::Search;
use crate::debug::{ensure_battle, full_gauges, place};
use crate::state::Match;

fn scene(m: &mut Match, s: &mut Search, dist: f32) {
    ensure_battle(m, s, Character::Barro, Character::Kenpachi, false);
    place(m, dist);
    let (p1, p2) = (m.p1, m.p2);
    full_gauges(m, p1, None);
    full_gauges(m, p2, None);
}

fn probe(m: &mut Match) {
    let p1 = m.p1;
    let Some(f) = m.fighter.get(p1) else { return };
    let g = m.gauges.get(p1).unwrap();
    m.log.push(format!(
        "duel barro ptr={} pips={} fs={} form={} dist={} eyes={} white={}",
        f.ptr,
        pips(m, p1),
        f2(g.fs, 1),
        f.form,
        f2(f.dist, 1),
        eyes(m, p1),
        white(m, p1)
    ));
}

pub fn barro_debug(m: &mut Match, s: &mut Search, c: i64) {
    if c != 82000 && c != 82001 && m.fighter.get(m.p1).is_none() {
        scene(m, s, 3.0);
    }
    match c {
        82000 => scene(m, s, 3.0),
        82001 => scene(m, s, 8.0),
        82002..=82004 => {
            let p1 = m.p1;
            m.fighter.get_mut(p1).unwrap().ptr = c - 82001;
        }
        82005 => {}
        82010..=82013 => {
            let p1 = m.p1;
            m.gauges.get_mut(p1).unwrap().meter = (c - 82010) as f32;
        }
        82020..=82023 => {
            let p1 = m.p1;
            super::hooks::set_eyes(m, p1, c - 82020);
        }
        82030 => {
            let p1 = m.p1;
            super::hooks::give_white(m, p1, 100);
        }
        _ => {
            m.log.push(format!("no debug command {c}"));
            return;
        }
    }
    probe(m);
}
