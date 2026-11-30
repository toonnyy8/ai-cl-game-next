//! port: duel/lisp/hisagi.lisp HISAGI-DEBUG (83000-83999): HISAGI-TEST's scenes 83000-83099 (the Shikai's 0-9 and 19; the Bankai's
//! 10-18, 22-24; the scripted clashes 30 / 31; §29's 40-47; §30's 48 and 50-99 with `*hs-trace*`'s per-tick line; any other k the
//! probe lines only), 83100+k / 83200+k / 83300+k / 83400+k (the Shikai's / the ranged mode's damage dealt / taken x), the switch
//! routes 83550-83559 and 83590-83799 (DUEL_SUBLIMATION §17.7), the steal scene 83815 / 83816 and 83900's probe lines; any other
//! command its log line. The CPU's range scenes 83800-83810 are cpu/hisagi_range.rs's (cpu-hisagi-range.lisp); PRACTICE's 83811-83814
//! HS-J1-CANCEL-SCENE (M5 Task 2). hisagi-stills.lisp's narrower ranges inside this one go to their own modules first, each claiming exactly
//! its registry ranges: the strips, the art probes and the model sheets to `stills`, the cinematics' stills
//! 83965-83978 / 83995-83998 to `cine_stills`.
use super::hooks;
use super::state::{hs, hs_ref, Sickle};
use crate::components::{Character, Form, Queued};
use crate::cpu::Search;
use crate::debug::{brain_off, ensure_battle, force_cmd, full_gauges, place};
use crate::state::Match;

/// The command's scene.
pub fn hisagi_debug(m: &mut Match, s: &mut Search, c: i64) {
    match c {
        // hisagi-stills.lisp's narrower ranges, exactly as its DEFINE-DEBUG-RANGEs claim them (no arm order matters)
        83901..=83904 | 83910..=83964 | 83500..=83549 | 83560..=83579 | 83580..=83589 | 83980..=83985 | 83986..=83994 => super::stills::stills_debug(m, s, c),
        83000..=83099 => test(m, s, c - 83000),
        83100..=83199 => set_kit_x(m, Form::Base, Some(0.5 + (c - 83100) as f32 / 100.0), None),
        83200..=83299 => set_kit_x(m, Form::Base, None, Some(0.5 + (c - 83200) as f32 / 100.0)),
        83300..=83399 => set_kit_x(m, Form::Bankai, Some(0.5 + (c - 83300) as f32 / 100.0), None),
        83400..=83499 => set_kit_x(m, Form::Bankai, None, Some(0.5 + (c - 83400) as f32 / 100.0)),
        83550..=83559 | 83590..=83799 => switch_route(m, s, c),
        83800..=83810 => crate::cpu::hisagi_range::range_scene(m, s, c - 83800), // (HISAGI-RANGE-SCENE, cpu/hisagi_range.rs)
        83811..=83814 => j1_cancel_scene(m, s, c - 83811),
        83815 => {
            test(m, s, 0);
            steal_scene_fs(m, "tsumuji");
        }
        83816 => steal_fs_line(m, "end"),
        83900 => probe_line(m, "probe"),
        83965..=83978 | 83995..=83998 => super::cine_stills::cine_debug(m, s, c), // (HISAGI-CINE-DEBUG: its narrower ranges win)
        _ => m.log.push(format!("duel hisagi: no debug command {c}")), // log-msg
    }
}

/// port: the switch routes (83600+d the Shikai with SUBLIMATION 60, 83700+d the ranged mode with DRIVE 60): HISAGI-TEST 1, then
/// (* 0.1 (mod (- c 83600) 100)) m from the idle Kenpachi, pointer 1, the probe lines.
fn switch_route(m: &mut Match, s: &mut Search, c: i64) {
    test(m, s, 1);
    place(m, 0.1 * (c - 83600).rem_euclid(100) as f32);
    let p1 = m.p1;
    if c < 83700 {
        let a = m.knobs.awaken_max;
        let g = m.gauges.get_mut(p1).expect("gauges");
        (g.awaken, g.sub) = (a, 60.0);
    } else {
        awaken_now(m, p1);
        m.gauges.get_mut(p1).expect("gauges").drive = 60.0;
    }
    m.fighter.get_mut(p1).expect("P1").ptr = 1;
    probe_line(m, &format!("switch {c}"));
}

/// port: core-sim.lisp STEAL-SCENE-FS! — the steal scene's gauges: P1 flash-step 100, P2's full; the `duel steal` line.
pub(crate) fn steal_scene_fs(m: &mut Match, tag: &str) {
    let (p1, p2, max) = (m.p1, m.p2, m.knobs.fs_max);
    m.gauges.get_mut(p1).expect("gauges").fs = 100.0;
    m.gauges.get_mut(p2).expect("gauges").fs = max;
    steal_fs_line(m, tag);
}

/// port: core-sim.lisp STEAL-FS-LINE — a `duel steal` line, both sides' flash-step now (log-msg).
pub(crate) fn steal_fs_line(m: &mut Match, tag: &str) {
    use crate::cl::fmt_fixed_f32 as f1;
    let (a, b) = (m.gauges.get(m.p1).expect("gauges").fs, m.gauges.get(m.p2).expect("gauges").fs);
    let line = format!("duel steal {tag} t {} fs p1 {} p2 {}", m.match_tick, f1(a, 1), f1(b, 1));
    m.log.push(line);
}

/// port: HS-J1-CANCEL-SCENE (83811-83814) — PRACTICE vs Kenpachi, P1 in the ranged mode, idle; K 0 / 1 the dummy on GUARD ALL 2.2 /
/// 4.5 m apart, 2 / 3 on STAND 2.2 / 4.5 m.
fn j1_cancel_scene(m: &mut Match, s: &mut Search, k: i64) {
    use crate::practice::Dummy;
    (m.picks, m.mode, m.match_seed) = ([Character::Hisagi, Character::Kenpachi], crate::state::Mode::Practice, 1);
    m.practice.update(|o| o.dummy = if k >= 2 { Dummy::Stand } else { Dummy::GuardAll });
    let skip = std::mem::replace(&mut m.skip_cines, true); // (let ((*skip-cines* t)) …)
    crate::flow::start_match(m, s);
    m.skip_cines = skip;
    brain_off(m, m.p1, true); // ((when (brain *p1*) …))
    crate::practice::dummy_apply(m);
    place(m, if k % 2 == 0 { 2.2 } else { 4.5 });
    let (p1, p2) = (m.p1, m.p2);
    hooks::reset(m, p1);
    full_gauges(m, p1, None);
    full_gauges(m, p2, None);
    awaken_now(m, p1);
}

/// port: HS-AWAKEN-NOW! — a scene's awakening (no cinematic, no heal): E in the Bankai's ranged mode, the gauge spent.
pub fn awaken_now(m: &mut Match, e: crate::ecs::Entity) {
    let g = m.gauges.get_mut(e).expect("gauges");
    (g.awakened, g.awaken, g.evolution) = (true, 0.0, false);
    crate::gauges::set_form(m, e, Form::Bankai);
    crate::fighter::to_idle(m, e, 0.0);
}

/// `(setf (kit-mult / kit-taken (find-kit :hisagi FORM)) X)`: this match's kit row points at a copy with the new factor (the data is
/// shared; the match's KitTable is its own once written, so a snapshot keeps the old one).
/// ponytail: leaks one Kit per command (debug only).
fn set_kit_x(m: &mut Match, form: Form, mult: Option<f32>, taken: Option<f32>) {
    let row = std::sync::Arc::make_mut(&mut m.kits).row_mut(Character::Hisagi, form).expect("his kit");
    let mut k = row.kit.clone();
    if let Some(x) = mult {
        k.mult = x;
    }
    if let Some(x) = taken {
        k.taken = x;
    }
    row.kit = Box::leak(Box::new(k));
}

/// HISAGI-TEST's SETUP: a battle of Hisagi (P1, human unless CPU) and C2 DIST m apart, his state reset, unbound, in the Shikai, both
/// gauges full.
fn setup(m: &mut Match, s: &mut Search, c2: Character, dist: f32, cpu: bool) {
    ensure_battle(m, s, Character::Hisagi, c2, cpu);
    let p1 = m.p1;
    brain_off(m, p1, !cpu);
    place(m, dist);
    hooks::reset(m, p1);
    let st = hs(m, p1);
    (st.bound, st.bind_arm, st.unbind) = (false, false, false);
    if m.fighter.get(p1).expect("P1").form != Form::Base {
        crate::gauges::set_form(m, p1, Form::Base);
        m.gauges.get_mut(p1).unwrap().awakened = false;
    }
    let p2 = m.p2;
    full_gauges(m, p1, None);
    full_gauges(m, p2, None);
}

/// The move named N (FIND-MOVE), as an id.
fn find(m: &Match, n: &str) -> crate::components::MoveId {
    crate::fighter::id_of(m, crate::kit::find_move(m.data, n).unwrap_or_else(|| panic!("unknown move {n}")))
}

/// port: HISAGI-TEST (83000+k): the Shikai's 0 / 1 / 2 2 / 6 / 4 m from an idle Kenpachi (2: the sickle out, anchored 3 m ahead); 3 8 m
/// from Ichigo, his L then the windmill started; 4 5 m, NAGI started; 5 the mirror, both CPUs, 6 m; 6 2 m, J1 started; 7 2 m, J1
/// started with L latched (the bridge); 8 8 m, the windmill started; 9 / 19 5 m, K1 started with J / K latched. The Bankai (P1 awakened,
/// HS-AWAKEN-NOW!): 10 / 11 the ranged mode 6 / 4.5 m from Kenpachi; 12 / 13 a bind 1.6 m from him (P1's Reishi 400; 13 his Reishi 10
/// and one Konpaku, else 9); 14 a bind 6.5 m from him, the bind AS3 started; 15 the Bankai mirror, both CPUs; 16 / 17 the ranged mode
/// 2.5 / 3.5 m; 18 4 m from a CPU Ichigo, P1's CPU on; 22 / 23 4.25 / 5.75 m; 24 the Bankai mirror 4.25 m, CPUs off; 30 / 31 (no setup)
/// P2 starts his NS1 / J1; §29: 40-47 the cancel's unlock; §30: 48 3.0 m from an idle Ichigo and 50+k 2.0 + k / 10 m from Kenpachi, the
/// ranged mode at pointer 2 with the per-tick trace on. Any other k: the probe lines only. `*hs-trace*` off first, whatever k.
fn test(m: &mut Match, s: &mut Search, k: i64) {
    let ken = Character::Kenpachi;
    m.hs_trace = false;
    match k {
        0 => setup(m, s, ken, 2.0, false),
        1 => setup(m, s, ken, 6.0, false),
        2 => {
            setup(m, s, ken, 4.0, false);
            let (p1, t) = (m.p1, m.match_tick);
            let st = hs(m, p1);
            (st.state, st.out_t, st.throw_t) = (Sickle::Out, 0, t);
            let (p, yaw) = (crate::fighter::pos_of(m, p1), crate::fighter::yaw_of(m, p1));
            let (x, z) = super::chain::anchor_point(&m.knobs, p[0], p[2], yaw, 3.0);
            super::chain::set_anchor(m, p1, x, z);
        }
        3 => {
            setup(m, s, Character::Ichigo, 8.0, false);
            force_cmd(m, m.p2, "sig");
            force_cmd(m, m.p1, "sig");
        }
        4 => {
            setup(m, s, ken, 5.0, false);
            force_cmd(m, m.p1, "f");
        }
        5 => setup(m, s, Character::Hisagi, 6.0, true),
        6 => {
            setup(m, s, ken, 2.0, false);
            force_cmd(m, m.p1, "q");
        }
        7 => {
            setup(m, s, ken, 2.0, false);
            force_cmd(m, m.p1, "q");
            let p1 = m.p1;
            m.fighter.get_mut(p1).unwrap().queued = Some(Queued::Sig);
        }
        8 => {
            setup(m, s, ken, 8.0, false);
            force_cmd(m, m.p1, "sig");
        }
        9 | 19 => {
            setup(m, s, ken, 5.0, false);
            force_cmd(m, m.p1, "f");
            let p1 = m.p1;
            m.fighter.get_mut(p1).unwrap().queued = Some(if k == 9 { Queued::Q } else { Queued::F });
        }
        10 | 11 | 16 | 17 | 22 | 23 => {
            let d = match k {
                10 => 6.0,
                11 => 4.5,
                16 => 2.5,
                17 => 3.5,
                22 => 4.25,
                _ => 5.75,
            };
            setup(m, s, ken, d, false);
            awaken_now(m, m.p1);
        }
        12..=14 => {
            setup(m, s, ken, if k == 14 { 6.5 } else { 1.6 }, false);
            let (p1, p2) = (m.p1, m.p2);
            awaken_now(m, p1);
            super::bankai::bind_start(m, p1);
            crate::gauges::set_form(m, p1, Form::BankaiBind);
            m.gauges.get_mut(p1).unwrap().reishi = crate::cl::Num::I(400);
            m.gauges.get_mut(p2).unwrap().konpaku = if k == 13 { 1 } else { 9 };
            match k {
                13 => m.gauges.get_mut(p2).unwrap().reishi = crate::cl::Num::I(10),
                14 => {
                    let id = find(m, "hs-b-as3");
                    crate::fighter::start_move(m, p1, id, None);
                }
                _ => {}
            }
        }
        30 => {
            let p2 = m.p2;
            crate::core_sim::core_sp_start(m, p2);
        }
        31 => force_cmd(m, m.p2, "q"),
        15 => {
            setup(m, s, Character::Hisagi, 6.0, true);
            awaken_now(m, m.p1);
            awaken_now(m, m.p2);
        }
        18 => {
            setup(m, s, Character::Ichigo, 4.0, true);
            awaken_now(m, m.p1);
        }
        24 => {
            setup(m, s, Character::Hisagi, 4.25, false);
            awaken_now(m, m.p1);
            awaken_now(m, m.p2);
        }
        40..=44 | 47 => {
            setup(m, s, ken, 2.0, false);
            let p1 = m.p1;
            if matches!(k, 42..=44 | 47) {
                awaken_now(m, p1);
            }
            m.fighter.get_mut(p1).unwrap().ptr = if matches!(k, 43 | 44) { 2 } else { 1 };
            if matches!(k, 42 | 47) {
                let id = find(m, "hs-r-n1b");
                crate::core_sim::core_start(m, p1, id, None);
            } else {
                crate::core_sim::core_sp_start(m, p1);
            }
            if matches!(k, 40 | 42 | 43) {
                force_cmd(m, m.p2, "q");
            }
        }
        45 => {
            setup(m, s, ken, 1.5, false);
            m.fighter.get_mut(m.p1).unwrap().ptr = 1;
            force_cmd(m, m.p1, "q");
            force_cmd(m, m.p2, "q");
            let mv_s = |m: &Match, e| crate::fighter::mv(m, m.fighter.get(e).unwrap().mv.expect("a J1")).s as i64;
            let sf = mv_s(m, m.p1) - mv_s(m, m.p2);
            m.fighter.get_mut(m.p1).unwrap().sf = sf;
        }
        46 => place(m, 2.0),
        48 => {
            setup(m, s, Character::Ichigo, 3.0, false);
            awaken_now(m, m.p1);
            m.fighter.get_mut(m.p1).unwrap().ptr = 2;
            m.hs_trace = true;
        }
        50..=99 => {
            setup(m, s, ken, 2.0 + (k - 50) as f32 / 10.0, false);
            awaken_now(m, m.p1);
            m.fighter.get_mut(m.p1).unwrap().ptr = 2;
            m.hs_trace = true;
        }
        _ => {} // (the probe lines only)
    }
    probe_line(m, &format!("test {k}"));
}

/// A Reishi as `~d` prints it (a trial's float Reishi as `~a`).
fn num(n: crate::cl::Num) -> String {
    n.to_string()
}

/// port: HISAGI-PROBE-LINE — the two `duel probe hisagi` lines (log-msg) of TAG.
pub fn probe_line(m: &mut Match, tag: &str) {
    use crate::cl::fmt_fixed_f32 as f2;
    let (p1, p2) = (m.p1, m.p2);
    let st = hs_ref(m, p1);
    let (f1, f2_) = (m.fighter.get(p1).expect("P1"), m.fighter.get(p2).expect("P2"));
    let (g1, g2) = (m.gauges.get(p1).expect("gauges"), m.gauges.get(p2).expect("gauges"));
    let a = format!(
        "duel probe hisagi {tag} t {} p1 {} {} sickle {} anchor {} {} out {} ret {} charge {}{} | p2 {} r{} gg {} | d {}",
        m.match_tick,
        f1.form,
        f1.state,
        st.state.name(),
        f2(st.anchor[0], 2),
        f2(st.anchor[1], 2),
        st.out_t,
        st.ret_t,
        st.charge,
        if st.kstr { " K" } else { "" },
        f2_.state,
        num(g2.reishi),
        crate::cl::round_f32(g2.gg),
        f2(f1.dist, 2)
    );
    let b = |x: bool| if x { "T" } else { "NIL" };
    let l = format!(
        "duel probe hisagi-bind {tag} t {} form {} bound {} arm {} unbind {} gather {} ptr {} kin {} | p1 rei {} k {} | p2 rei {} k {} {}",
        m.match_tick,
        f1.form,
        b(st.bound),
        b(st.bind_arm),
        b(st.unbind),
        b(st.gather),
        f1.ptr,
        b(st.kin),
        num(g1.reishi),
        g1.konpaku,
        num(g2.reishi),
        g2.konpaku,
        f2_.state
    );
    m.log.push(a); // log-msg
    m.log.push(l);
}
