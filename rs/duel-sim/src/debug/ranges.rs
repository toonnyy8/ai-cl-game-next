//! port: engine/lisp/debug-ranges.lisp — the debug command registry as data (M5-R1): one row per DEFINE-DEBUG-RANGE of the frozen
//! build (duel-data's `debug_ranges.json`, extracted from the image), the narrowest claimed range holding a command wins
//! (DEBUG-RANGE-FIND), a command no range claims does nothing (DEBUG-DISPATCH's NIL). The sim's rows are `RANGES`; the rows whose whole
//! handler is a look (an overlay, a look knob, a consing probe of the drawer) are `LOOK_RANGES`, the look side's (M5 Task 5); together
//! they are the registry, row for row (`registry_matches_the_frozen_ranges`). A row with a sim half and a look half is a sim row whose handler queues its look half.
use super::scenes as sc;
use crate::cpu::Search;
use crate::state::Match;

/// A handler: the command's number, as DEFINE-DEBUG-RANGE's `(c)`.
pub type DebugFn = fn(&mut Match, &mut Search, i64);

/// One claimed range LO..HI (inclusive) and its handler.
pub struct Range {
    pub lo: i64,
    pub hi: i64,
    pub f: DebugFn,
}

const fn r(lo: i64, hi: i64, f: DebugFn) -> Range {
    Range { lo, hi, f }
}

/// The sim's ranges, in the registry's order (low, then high), each with the Lisp handler it ports.
pub static RANGES: &[Range] = &[
    r(2000, 2099, |m, s, c| crate::gate::start_cvc(m, s, c - 2000, None)),
    r(2100, 2100, |m, _, _| {
        // (setf *skip-cines* (not *skip-cines*)) (when *skip-cines* (skip-cine)): two in a row release a held cinematic
        m.skip_cines = !m.skip_cines;
        if m.skip_cines {
            crate::cine::skip_cine(m);
        }
    }),
    r(2101, 2101, |m, _, _| m.konpaku_start = Some(2)), // (setf *konpaku-start* 2): the next START-MATCH's Konpaku
    r(2102, 2102, |m, _, _| m.turbo = !m.turbo),
    // (do-entities (e (b brain)) (setf (brain-off b) (not (brain-off b)))): only a CPU side has a brain (SPAWN-FIGHTER); after 2501 it
    // turns the idle Ichigo into a thinking one (the keyboard parity check, tools/port/page-log-check.sh row 3)
    r(2105, 2105, |m, _, _| {
        for e in [m.p1, m.p2] {
            if let Some(b) = m.fighter.get_mut(e).and_then(|f| f.brain.as_mut()) {
                b.off = !b.off;
            }
        }
    }),
    // (`*perf-log*`'s toggle: render.c r_timing's `perf:` line every 5 s, no state the sim or the draw reads. The Rust page prints its own
    // `perf:` line every 2 s always (M3A_NOTES §10), so there is nothing to switch: M3B_NOTES §9a)
    r(2106, 2106, |_, _, _| {}),
    r(2107, 2107, |m, _, _| {
        if m.ents.alive(m.p1) {
            let l = crate::hashline::state_hash_line(m); // log-msg: the state hash line
            m.log.push(l);
        }
    }),
    r(2108, 2108, |_, _, _| {}), // (a no-op: it filled the Reiatsu, which left 2026-11-13; scripts still send it)
    r(2109, 2109, |m, s, _| crate::screens::toggle_cam(m, s)),
    r(2110, 2113, |m, s, c| sc::start_gate(m, s, c - 2110)),
    r(2114, 2117, |m, s, c| {
        sc::start_gate(m, s, c - 2114);
        (m.log_on, m.gate_log) = (true, true); // (*gate-log* t: HASH-LOG's pace lines, gate.rs `pace_line`)
    }),
    // (setf (svref *no-draw* k) (not …)): skip drawing part k (0 the HUD, 1 the fighters, 2 the stage, 3 the hazards and CINE-DRAW, whose
    // DURING forms write sim state: so the flag is the match's, read by the draw and `flow::frame_headless`)
    r(2120, 2123, |m, _, c| m.no_draw[(c - 2120) as usize] ^= true),
    r(2125, 2139, |m, s, c| sc::start_gate(m, s, 10 + (c - 2125))),
    r(2140, 2149, |m, s, c| sc::start_gate(m, s, 100 + (c - 2136))),
    r(2150, 2199, |m, s, c| sc::start_gate(m, s, 10 + (c - 2135))),
    r(2200, 2299, |m, s, c| super::force_cine(m, s, c - 2200)),
    r(2209, 2209, |m, s, _| super::match_over_scene(m, s)),
    r(2300, 2399, |m, s, c| sc::force_special(m, s, c - 2300)),
    r(2320, 2320, |m, s, _| sc::probe_mash(m, s)),
    r(2321, 2321, |m, s, _| sc::force_burst(m, s)),
    r(2322, 2325, sc::deck_scene),
    r(2326, 2326, sc::clash_scene),
    r(2387, 2388, crate::ken::debug::ken_debug),
    r(2393, 2393, sc::place_2393),
    r(2394, 2397, |m, s, c| super::string_test(m, s, (c - 2394) as usize)),
    r(2400, 2400, |m, _, _| m.god = !m.god),
    r(2401, 2404, |m, s, c| super::lm_results_scene(m, s, c - 2401)),
    r(2440, 2449, |m, _, c| super::lhud_review(m, c - 2440)),
    r(2495, 2495, |m, s, _| super::lhud_scene(m, s, true, [crate::components::Character::Ichigo, crate::components::Character::Kenpachi])),
    r(2496, 2496, sc::lhud_scene_kenpachi),
    // (when (and *p1* (eq *flow* :battle)) (match-over *p1*)): P2 K.O.'d now (PRACTICE: the reset, practice-ko)
    r(2497, 2497, |m, _, _| {
        if m.fighter.get(m.p1).is_some() && m.flow == crate::components::Flow::Battle {
            let p1 = m.p1;
            crate::flow::match_over(m, Some(p1));
        }
    }),
    r(2500, 2503, |m, s, c| super::debug_vs_idle(m, s, (c - 2500) as usize)),
    r(2504, 2504, |m, s, _| super::debug_vs_learner(m, s)),
    r(2505, 2506, sc::lhud_phone_scene),
    // (setf *hand* (if (eq *hand* :left) :right :left)): for the run, until the next APPLY-SETTINGS (a SETTINGS write)
    r(2507, 2507, |m, _, _| m.settings.left = !m.settings.left),
    r(2508, 2508, |m, _, _| super::lhud_p2_form(m)),
    r(2510, 2512, sc::p1_pointer),
    r(2513, 2513, |m, _, _| m.time.slowmo(m.knobs.core_clash_slowmo_scale, 3.0, false)),
    r(2516, 2516, sc::knockdown_p1),
    r(2600, 2699, |m, _, c| std::sync::Arc::make_mut(&mut m.knobs).red_threshold = (c - 2600) as f32 / 100.0),
    r(2610, 2612, |m, s, c| sc::burst_burn_test(m, s, c - 2610)),
    r(2700, 2709, |m, _, c| super::portrait_test(m, c - 2700)),
    r(2800, 2815, crate::practice::debug_scene),
    r(2820, 2822, sc::sp_victim_fs),
    r(2823, 2826, |m, _, c| {
        if let Some((p1, _)) = sc::sides(m, "debug 2823-2826 without fighters") {
            m.gauges.get_mut(p1).expect("P1's gauges").fs = [300.0, 100.0, 10.0, 0.0][(c - 2823) as usize];
        }
    }),
    r(2827, 2828, sc::sp_breakthrough),
    r(2829, 2833, sc::cpu_control_scene),
    r(3000, 3999, |m, s, c| crate::gate::start_cvc(m, s, c - 3000, Some([crate::components::Character::Ichigo; 2]))),
    r(4000, 4999, |m, s, c| {
        crate::gate::start_cvc(m, s, c - 4000, Some([crate::components::Character::Ichigo, crate::components::Character::Kenpachi]))
    }),
    r(5000, 5999, |m, s, c| crate::gate::start_cvc(m, s, c - 5000, Some([crate::components::Character::Kenpachi; 2]))),
    r(10000, 19999, |m, s, c| super::cine_at(m, s, (c - 10000) / 1000, c % 1000)),
    r(22000, 22999, |m, _, c| std::sync::Arc::make_mut(&mut m.knobs).gg_regen = (c - 22000) as f32 / 10.0),
    r(23000, 23999, |m, _, c| std::sync::Arc::make_mut(&mut m.knobs).gg_regen_guardless = (c - 23000) as f32 / 10.0),
    r(30000, 30999, |m, _, c| m.gate_seed0 = c - 30000),
    r(31101, 31199, |m, _, c| m.gate_seeds = c - 31100),
    r(35000, 35999, |m, s, c| super::cine_at(m, s, 9 + (c - 35000) / 1000, c % 1000)),
    r(71000, 71004, crate::ken::debug::ken_debug),
    r(74000, 75599, crate::ichigo::debug::ichigo_debug),
    r(81020, 81022, |m, _, c| {
        use crate::components::Difficulty::*;
        m.gate_difficulty = [Easy, Normal, Hard][(c - 81020) as usize]
    }),
    r(81030, 81033, crate::cpu::masher::debug),
    r(82000, 82099, crate::barro::debug::barro_debug), // (DUEL_LILLE_CORE batch 1: Lille Barro's scenes, 82100-82999 stay free)
    // hisagi.lisp HISAGI-DEBUG and hisagi-stills.lisp's ten narrower ranges inside it: HISAGI-DEBUG's port routes each of those spans to
    // the same handler their DEFINE-DEBUG-RANGE names (its first arm), so each row points at it
    r(83000, 83999, crate::hisagi::debug::hisagi_debug),
    r(83500, 83549, crate::hisagi::debug::hisagi_debug),
    r(83560, 83579, crate::hisagi::debug::hisagi_debug),
    r(83580, 83589, crate::hisagi::debug::hisagi_debug),
    r(83901, 83904, crate::hisagi::debug::hisagi_debug),
    r(83910, 83964, crate::hisagi::debug::hisagi_debug),
    r(83965, 83978, crate::hisagi::debug::hisagi_debug),
    r(83980, 83985, crate::hisagi::debug::hisagi_debug),
    r(83986, 83994, crate::hisagi::debug::hisagi_debug),
    r(83995, 83996, crate::hisagi::debug::hisagi_debug),
    r(83997, 83998, crate::hisagi::debug::hisagi_debug),
    r(84000, 84099, crate::ken::debug::ken_core_debug),
    r(85000, 85099, crate::rukia::debug::rukia_debug),
    r(86100, 86199, crate::ichigo::debug::ichigo_sub_debug),
    r(87000, 87999, crate::yama::debug::yama_debug),
    r(200000, 209999, |m, s, c| crate::gate::start_pair_gate(m, s, c / 100 % 10, c / 10 % 10)),
];

/// The ranges whose handler is all look (debug.lisp's overlays 2103 `*hitboxes*` / 2104 `*intents*`, the consing probes 2328 / 2329 /
/// 2390 / 2391 / 2515 / 2519, 2392 GRIP-DRIFT-CHECK (ken.lisp: anim FK on P1's body), 2509 `*lhud-shapes*`, 2514 `*scene-transparent*`,
/// 2518 `*lhud-still*`, 2520-2599 the lens shift, 88000-88003 `*soft-flame*`, 88010-88020 `*flame-alpha*`): the sim does nothing for
/// them but queue `LookEvent::DebugLook` (`dispatch`), which the look side's debug route handles (M5 Task 5: duel-look `draw::debug`).
/// (2120-2123 `*no-draw*` and 2507 `*hand*` are sim rows since Task 5: CINE-DRAW's flag gates sim writes, `*hand*` lives until
/// APPLY-SETTINGS.)
pub static LOOK_RANGES: &[(i64, i64)] = &[
    (2103, 2103),
    (2104, 2104),
    (2328, 2328),
    (2329, 2329),
    (2390, 2390),
    (2391, 2391),
    (2392, 2392),
    (2509, 2509),
    (2514, 2514),
    (2515, 2515),
    (2518, 2518),
    (2519, 2519),
    (2520, 2599),
    (88000, 88003),
    (88010, 88020),
];

/// port: DEBUG-RANGE-FIND — the narrowest claimed range holding C (the first of equal widths: none, a span is claimed once), over every
/// row of the registry: `Some(f)` a sim row's handler, `Some(None)` a look row, `None` unclaimed.
pub fn find(c: i64) -> Option<Option<DebugFn>> {
    find_row(c).map(|x| x.2)
}

/// The winning row itself: (lo, hi, its handler if a sim row).
fn find_row(c: i64) -> Option<(i64, i64, Option<DebugFn>)> {
    let rows = RANGES.iter().map(|x| (x.lo, x.hi, Some(x.f)));
    let other = LOOK_RANGES.iter().map(|&(lo, hi)| (lo, hi, None));
    rows.chain(other).filter(|&(lo, hi, _)| lo <= c && c <= hi).min_by_key(|&(lo, hi, _)| hi - lo)
}

/// port: DEBUG-DISPATCH — C to its range's handler; a look row's to the look (`LookEvent::DebugLook`, in program order with the
/// frame's other looks); nothing for a pending row or an unclaimed command.
pub fn dispatch(m: &mut Match, s: &mut Search, c: i64) {
    match find_row(c) {
        Some((_, _, Some(f))) => f(m, s, c),
        Some((lo, hi, None)) if LOOK_RANGES.contains(&(lo, hi)) => m.look(crate::look::LookEvent::DebugLook { code: c }),
        _ => {}
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn all_rows() -> Vec<(i64, i64)> {
        let mut v: Vec<(i64, i64)> = RANGES.iter().map(|x| (x.lo, x.hi)).collect();
        v.extend(LOOK_RANGES);
        v
    }

    /// M5-R1: the sim's rows and the look side's are the frozen registry (`debug_ranges.json`, every
    /// DEFINE-DEBUG-RANGE after load) row for row, each span once (the two tables disjoint); the sim's table is in the registry's order.
    #[test]
    fn registry_matches_the_frozen_ranges() {
        let data = duel_data::Data::embedded();
        let mut want: Vec<(i64, i64)> = data.debug_ranges.iter().map(|r| (r.0, r.1)).collect();
        let mut have = all_rows();
        let n = have.len();
        have.sort();
        have.dedup();
        assert_eq!(have.len(), n, "a span in two tables");
        want.sort();
        assert_eq!(have, want);
        let sim: Vec<(i64, i64)> = RANGES.iter().map(|x| (x.lo, x.hi)).collect();
        assert!(sim.windows(2).all(|w| w[0] < w[1]), "RANGES out of the registry's order");
        // (the registry's own rules, DEBUG-RANGES-ADD (tests/debug-ranges-test.lisp 26-31): lo <= hi; two rows nest or are apart, never
        // overlap in part; a span claimed once (the dedup above))
        assert!(want.iter().all(|&(lo, hi)| lo <= hi), "lo > hi");
        for (i, a) in want.iter().enumerate() {
            for b in &want[i + 1..] {
                let apart = a.1 < b.0 || b.1 < a.0;
                let nested = (a.0 <= b.0 && b.1 <= a.1) || (b.0 <= a.0 && a.1 <= b.1);
                assert!(apart || nested, "{a:?} overlaps {b:?}");
            }
        }
    }

    /// DEBUG-RANGE-FIND: the narrowest range holding C wins, whatever the order (2209 inside FORCE-CINE's 2200-2299, 2320 inside
    /// FORCE-SPECIAL's 2300-2399, 2610 inside 2600-2699, Hisagi's strips inside his 83000-83999, 2392 a look row inside 2300-2399).
    #[test]
    fn narrowest_range_wins() {
        let span = |c: i64| find_row(c).map(|x| (x.0, x.1));
        // (tests/debug-ranges-test.lisp 22-25: the narrowest wins in either order, the ends belong to the range)
        for (c, want) in [(2209, (2209, 2209)), (2250, (2200, 2299)), (2200, (2200, 2299)), (2299, (2200, 2299)), (2210, (2200, 2299)), (2320, (2320, 2320)), (2305, (2300, 2399)), (2392, (2392, 2392)),
            (2611, (2610, 2612)), (2650, (2600, 2699)), (83520, (83500, 83549)), (83000, (83000, 83999)), (83990, (83986, 83994))]
        {
            assert_eq!(span(c), Some(want), "{c}");
        }
        let f = |c| find(c).map(|x| x.map(|f| f as usize));
        assert_eq!(f(2209), Some(Some(RANGES.iter().find(|x| x.lo == 2209).unwrap().f as usize)));
        assert_eq!(f(2320), Some(Some(RANGES.iter().find(|x| x.lo == 2320).unwrap().f as usize)));
        assert_eq!(f(2392), Some(None), "a look row inside a sim row: the sim does nothing");
        assert_eq!(f(81031), Some(Some(RANGES.iter().find(|x| x.lo == 81030).unwrap().f as usize)), "the masher's row (M5 Task 3)");
        assert_eq!(f(36008), None);
    }
}
