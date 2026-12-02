//! port: duel/lisp/ken.lisp KEN-DEBUG (2387-2388, 71000-71004; its 2392 GRIP-DRIFT-CHECK is a look row: `debug::ranges::LOOK_RANGES`)
//! and KEN-CORE-DEBUG (84000-84099).
use crate::cl::fmt_fixed_f32 as fx;
use crate::components::Character::{Ichigo, Kenpachi};
use crate::components::Form;
use crate::cpu::Search;
use crate::debug::{brain_off, ensure_battle, force_cmd, force_form, full_gauges, place};
use crate::look::{KitRef, LookEvent};
use crate::state::Match;

/// port: KEN-DEBUG — 2387 / 2388 BANKAI-TEST 1 / 2; 71000 his reiatsu opaque / see-through (`*reiatsu-glass*`, the look's: `KitProbe`);
/// 71001 / 71004 the Shikai / the Bankai stills scene (Kenpachi 3 m from Ichigo, the kit meter 0 / 4); 71002 / 71003 nothing.
pub fn ken_debug(m: &mut Match, s: &mut Search, c: i64) {
    match c {
        2387 | 2388 => bankai_test(m, s, c - 2386),
        71000 => m.look(LookEvent::KitProbe { who: Kenpachi, code: c }),
        71001 | 71004 => {
            ensure_battle(m, s, Kenpachi, Ichigo, false);
            place(m, 3.0);
            let p1 = m.p1;
            force_form(m, p1, if c == 71001 { Form::Nozarashi } else { Form::Bankai });
            let g = m.gauges.get_mut(p1).expect("P1's gauges");
            (g.meter, g.meter_idle) = (if c == 71001 { 0.0 } else { 4.0 }, 0);
        }
        _ => {}
    }
}

/// port: BANKAI-TEST (2386+K, K 1 / 2): human P1 Kenpachi in the Shikai 2.2 m from an idle Ichigo, gauges full (the kit meter 100),
/// Reishi 300, Konpaku at most `*bankai-konpaku*`, awakened with SPIRIT DRIVE full, P2's Reishi full; then the Bankai (KYORAN) at once,
/// its cinematic skipped, 2.2 m apart again. The mash probe off.
fn bankai_test(m: &mut Match, s: &mut Search, k: i64) {
    m.probe.set(None);
    ensure_battle(m, s, Kenpachi, Ichigo, false);
    let (p1, p2) = (m.p1, m.p2);
    force_form(m, p1, Form::Nozarashi);
    place(m, if k == 0 { 3.0 } else { 2.2 });
    full_gauges(m, p1, Some(100.0));
    let (cap, drive) = (m.knobs.bankai_konpaku, m.knobs.drive_max);
    let g = m.gauges.get_mut(p1).expect("P1's gauges");
    (g.reishi, g.konpaku, g.awakened, g.drive) = (crate::cl::Num::I(300), g.konpaku.min(cap), true, drive);
    let g2 = m.gauges.get_mut(p2).expect("P2's gauges");
    g2.reishi = crate::cl::Num::I(g2.reishi_max);
    if matches!(k, 1 | 2) {
        let skip = std::mem::replace(&mut m.skip_cines, true); // (let ((*skip-cines* t)) (bankai! *p1* :bankai))
        crate::gauges::bankai(m, p1, Form::Bankai, true, true);
        m.skip_cines = skip;
        place(m, 2.2);
    }
}

/// port: KEN-CORE-DEBUG — the scenes 84000 / 84001 / 84004 / 84005 (`ken_core_scene`), the played Kikon cinematics 84094-84097 and
/// 84006-84008 (`ken_core_cine`); on the running scene 84010 P2's NS now, 84011 his J1 now; on P1's gauges (DUEL_SUBLIMATION §7)
/// 84020+k the awakening gauge full with SUBLIMATION 10k %, 84040+k awakened (s 0.4 frozen) with SPIRIT DRIVE 10k %, 84060 the real
/// awakening at SUBLIMATION 50 %, 84070 the `duel sub` probe lines, 84080+k the Bankai's arm at k pips, 84090+k the Shikai's L = k; any
/// other number nothing (but `(gauges *p1*)`'s error without P1).
pub fn ken_core_debug(m: &mut Match, s: &mut Search, c: i64) {
    match c {
        84000 | 84001 | 84004 | 84005 => ken_core_scene(m, s, c),
        84094..=84097 | 84006..=84008 => ken_core_cine(m, s, c),
        84010 | 84011 => {
            let Some((_, p2)) = crate::debug::scenes::sides(m, "debug 84010 / 84011 without fighters") else { return };
            if c == 84010 {
                crate::core_sim::core_sp_start(m, p2);
            } else {
                force_cmd(m, p2, "q");
            }
        }
        _ => {
            let p1 = m.p1;
            if m.gauges.get(p1).is_none() {
                return crate::debug::scenes::fatal(m, "debug 84000-84099 without P1");
            }
            let amax = m.knobs.awaken_max;
            let g = m.gauges.get_mut(p1).unwrap();
            match c {
                84020..=84030 => (g.awakened, g.awaken, g.sub) = (false, amax, (10 * (c - 84020)) as f32),
                84040..=84050 => (g.awakened, g.awaken, g.sub_s, g.drive) = (true, 0.0, 0.4, (10 * (c - 84040)) as f32),
                84090..=84093 => g.meter = (c - 84090) as f32,
                84080..=84084 => {
                    g.meter = (c - 84080) as f32;
                    let kit = KitRef(crate::fighter::kit_of(m, p1));
                    m.look(LookEvent::RefreshLook { e: p1, kit }); // look: (refresh-look *p1*)
                }
                84060 => {
                    (g.awakened, g.awaken, g.sub) = (false, amax, 50.0);
                    crate::gauges::awaken(m, p1);
                }
                84070 => {
                    for e in [m.p1, m.p2] {
                        let g = m.gauges.get(e).expect("gauges");
                        let line = format!(
                            "duel sub {} awakened {} awaken {} sub {} s {} drive {} frac {} fs {} speed x{}",
                            crate::fighter::side_name(m, e),
                            if g.awakened { "T" } else { "NIL" },
                            fx(g.awaken, 1),
                            fx(g.sub, 1),
                            fx(g.sub_s, 2),
                            fx(g.drive, 1),
                            fx(crate::gauges::sub_of(m, e), 3),
                            fx(g.fs, 1),
                            fx(crate::gauges::sub_speed_mult(m, e), 3)
                        );
                        m.log.push(line); // log-msg
                    }
                }
                _ => {}
            }
        }
    }
}

/// port: KEN-CORE-DEBUG's scene (84000 / 84001 / 84004 / 84005): human P1 Kenpachi and an idle Ichigo P2 2.2 m apart, both CPUs off,
/// gauges full, P1's awakening / SUBLIMATION / DRIVE cleared; 84001 in the Shikai (awakened, L 0), 84004 / 84005 in the Bankai KYORAN /
/// ZANKAI (awakened).
fn ken_core_scene(m: &mut Match, s: &mut Search, c: i64) {
    ensure_battle(m, s, Kenpachi, Ichigo, false);
    brain_off(m, m.p1, true);
    place(m, 2.2);
    let (p1, p2) = (m.p1, m.p2);
    full_gauges(m, p1, None);
    full_gauges(m, p2, None);
    let g = m.gauges.get_mut(p1).expect("gauges");
    (g.awakened, g.aw_full, g.awaken, g.sub, g.sub_s, g.drive) = (false, false, 0.0, 0.0, 0.0, 0.0);
    match c {
        84001 => {
            force_form(m, p1, Form::Nozarashi);
            let g = m.gauges.get_mut(p1).unwrap();
            (g.awakened, g.meter) = (true, 0.0);
        }
        84004 | 84005 => {
            force_form(m, p1, if c == 84004 { Form::Bankai } else { Form::Bankai2 });
            m.gauges.get_mut(p1).unwrap().awakened = true;
            let kit = KitRef(crate::fighter::kit_of(m, p1));
            m.look(LookEvent::RefreshLook { e: p1, kit }); // look: (refresh-look *p1*)
        }
        _ => {}
    }
}

/// port: KEN-CORE-DEBUG's played Kikon cinematics, each on its scene 3 m apart: 84094 / 84095 the Shikai's pointer 1 / 2 (on 84001),
/// 84096 / 84097 the Bankai's 狂嵐 / 斬壞 (on 84004 / 84005, 4 souls, CINE-STAGE), 84006-84008 the sealed form's 鈴 / 斬ってみろよ / 両断
/// (on 84000, 3 souls, CINE-STAGE).
fn ken_core_cine(m: &mut Match, s: &mut Search, c: i64) {
    use crate::cine::{cine_stage, start_cine, CineName};
    use crate::ken::cine::KenCine::*;
    let (scene, name, souls) = match c {
        84094 => (84001, SKikon1, None),
        84095 => (84001, SKikon2, None),
        84096 => (84004, KrKikon, Some(4)),
        84097 => (84005, ZhKikon, Some(4)),
        84006 => (84000, ZKikon1, Some(3)),
        84007 => (84000, ZKikon2, Some(3)),
        _ => (84000, ZKikon3, Some(3)),
    };
    ken_core_scene(m, s, scene);
    place(m, 3.0);
    m.cine_hold = false;
    let (p1, p2) = (m.p1, m.p2);
    if let Some(n) = souls {
        m.fighter.get_mut(p1).unwrap().kikon_n = n;
        cine_stage(m, p1, p2);
    }
    start_cine(m, CineName::Ken(name), p1, p2, None);
}
