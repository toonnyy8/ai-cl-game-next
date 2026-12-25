//! Rukia's debug commands (85000–85099, DUEL_RUKIA_CORE §6, DUEL_GAMEPLAY "Debug commands"):
//! - 85000: human P1 Rukia vs idle Ichigo at 2.5 m, full FS + awakening full (switch unlocked), pointer 1
//! - 85001 / 85002 / 85003: set P1 pointer 1 / 2 / 3 (with switch unlocked & full FS)
//! - 85004: set distance to 5.0 m (for ranged / hazard checks)
//! - 85005: probe line (awaken, ptr, tmp, circle_t, slow_t)
//! - 85010–85013: 0–3 frost layers on P2 now (85010 also draws a full burst)
//! - 85006: awaken P1 now (absolute zero, cold 0); 85007: cold 260 (zero); 85008: the Bankai now (the first of a match plays its release cinematic);
//!   85009: the release cinematic RU-HAKKA-CINE now (any time, any count); 85040: awaken P1 with its cinematic RU-ZERO-CINE (85006: without)
use super::state::ru_ref;
use crate::cl::fmt_fixed_f32 as f2;
use crate::components::{Character, Form};
use crate::cpu::Search;
use crate::debug::{ensure_battle, full_gauges, place};
use crate::fighter::fighter;
use crate::state::Match;

fn scene(m: &mut Match, s: &mut Search, foe: Character, dist: f32) {
    ensure_battle(m, s, Character::Rukia, foe, false);
    place(m, dist);
    let (p1, p2) = (m.p1, m.p2);
    full_gauges(m, p1, None);
    full_gauges(m, p2, None);
    let g = m.gauges.get_mut(p1).expect("P1 gauges");
    g.awaken = m.knobs.awaken_max;
    g.aw_full = true;
}

fn probe(m: &mut Match) {
    let p1 = m.p1;
    let Some(f) = m.fighter.get(p1) else { return };
    let g = m.gauges.get(p1).unwrap();
    let (ct, st) = ru_ref(m, p1).map_or((0, 0), |r| (r.circle_t, r.slow_t));
    m.log.push(format!(
        "duel rukia ptr={} tmp={} aw={} fs={} circle={} slow={} form={} cold={}",
        f.ptr,
        f.tmp,
        f2(g.awaken, 1),
        f2(g.fs, 1),
        ct,
        st,
        f.form,
        f2(g.meter, 1)
    ));
}

pub fn rukia_debug(m: &mut Match, s: &mut Search, c: i64) {
    match c {
        85000 => scene(m, s, Character::Ichigo, 2.5),
        85001..=85003 => {
            if m.fighter.get(m.p1).is_none() {
                scene(m, s, Character::Ichigo, 2.5);
            }
            let p1 = m.p1;
            m.fighter.get_mut(p1).unwrap().ptr = c - 85000;
            let g = m.gauges.get_mut(p1).unwrap();
            g.awaken = m.knobs.awaken_max;
            g.aw_full = true;
            g.fs = m.knobs.fs_max;
        }
        85004 => {
            if m.fighter.get(m.p1).is_none() {
                scene(m, s, Character::Ichigo, 5.0);
            } else {
                place(m, 5.0);
            }
        }
        85005 => {}
        85010..=85013 => {
            let t = m.match_tick;
            let r = super::state::ru_mut(m, m.p1);
            (r.frost, r.frost_t) = (c - 85010, super::state::FROST_THAW);
            if c == 85010 {
                (r.burst_t, r.burst_n) = (t, 3); // (the look of a full burst)
            }
        }
        85006..=85009 | 85040 => {
            if m.fighter.get(m.p1).is_none() {
                scene(m, s, Character::Ichigo, 2.5);
            }
            let p1 = m.p1;
            if fighter(m, p1).form == Form::Base {
                // (85006 is the form at once; 85040 the awakening as Mod+P plays it)
                let skip = std::mem::replace(&mut m.skip_cines, c != 85040);
                crate::gauges::awaken(m, p1);
                m.skip_cines = skip;
                if c != 85040 {
                    crate::fighter::to_idle(m, p1, 0.0);
                }
            }
            if c == 85007 {
                m.gauges.get_mut(p1).unwrap().meter = 260.0;
            } else if c == 85008 && fighter(m, p1).form == Form::Zero {
                super::hooks::bankai_in(m, p1);
            } else if c == 85009 {
                super::hooks::release_cine(m, p1);
            }
        }
        _ => {
            m.log.push(format!("no debug command {c}"));
            return;
        }
    }
    if m.fighter.get(m.p1).is_some() {
        let _ = fighter(m, m.p1);
        probe(m);
    }
}
