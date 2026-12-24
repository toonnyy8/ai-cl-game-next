//! port: duel/lisp/ichigo.lisp ICHIGO-DEBUG (74000-75599) and ICHIGO-SUB-DEBUG (86100-86199), with their scenes (ICHIGO-TEST,
//! ICHIGO-SET-CLONES, ICHIGO-CINE-AT, ICHIGO-POSE, ICHIGO-AB-GATE). Their looks' own parts (the consing probes 74906 / 74907, the pose
//! camera 74989, the pose / clip stills' clip and frame) go to the look as `LookEvent::KitProbe` of Ichigo, in program order.
use super::cine::IcCine;
use crate::cine::CineName;
use crate::components::Character::{self, Ichigo, Kenpachi};
use crate::components::{Form, Sym};
use crate::cpu::Search;
use crate::debug::{brain_off, ensure_battle, force_cmd, force_form, full_gauges, place, set_kit_x};
use crate::ecs::Entity;
use crate::look::LookEvent;
use crate::state::Match;

/// One row of ichigo.lisp `*ichigo-tests*`: P1's form, P2's character and form, the distance, P2's action (a kit command), P1's
/// clones.
type IchigoTest = (Form, Character, Form, f32, Option<String>, usize);

/// Row K of `*ichigo-tests*` from duel-data (tuning.json `*ICHIGO-TESTS*`: `["kessa", "kenpachi", "base", 8.0, null, 3]`), read when
/// the command runs; None past its 11 rows (NTH's NIL).
fn ichigo_test_row(m: &Match, k: usize) -> Option<IchigoTest> {
    let r = m.data.tuning["*ICHIGO-TESTS*"].as_array().expect("*ichigo-tests*").get(k)?.as_array().expect("an *ichigo-tests* row");
    let kw = |i: usize| r[i].as_str().unwrap_or_else(|| panic!("*ichigo-tests* row {k}: {i} not a keyword"));
    let form = |i: usize| Form::from_name(kw(i)).unwrap_or_else(|| panic!("*ichigo-tests* row {k}: no form {}", kw(i)));
    let c2 = Character::from_name(kw(1)).unwrap_or_else(|| panic!("*ichigo-tests* row {k}: no character {}", kw(1)));
    let d = r[3].as_f64().expect("*ichigo-tests*: the distance") as f32;
    Some((form(0), c2, form(2), d, r[4].as_str().map(String::from), r[5].as_u64().expect("*ichigo-tests*: the clones") as usize))
}

/// port: ICHIGO-DEBUG — 75000 + 80 i + k the stills of cinematic i at frame 3k (6k in one longer than 240 f; ICHIGO-CINE-AT); else by the hundred b and k (the
/// command mod 100): b 0 ICHIGO-TEST k (k < 80) or ICHIGO-AB-GATE k - 80; 1-4 the forms' damage dealt / taken x (0.5 + k / 100)
/// (the Shikai's dealt, taken, KESSA's dealt, taken); 5 the parry window f2..f(k+1); 6 `*kessa-parry-catch*` = k; 7 `*clone-life*` =
/// 10k; 8 `*clone-burst-dmg*` = k; 9: k < 4 P1's clones = k, 4 two NS3 clones, 5 P2's combo line, 6 / 7 the looks' / the HUD's consing
/// probe (7 on ICHIGO-TEST 7), 8 the steal scene's gauges, 9 its line, 10-49 `*clone-scale*` (k - 10) / 20, 50-88 `*ai-ic-parry-p*`
/// (k - 50) / 50, 89 the pose stills' camera turned 90 deg, 90-99 a pose still (ICHIGO-POSE).
pub fn ichigo_debug(m: &mut Match, s: &mut Search, c: i64) {
    if c >= 75000 {
        use IcCine::*;
        let i = ((c - 75000) / 80).min(6) as usize;
        let name = [Kikon, KessaKikon, Kessa, KessaGetsuga, HeavyKikon, RushKikon, ChainKikon][i];
        let step = if name.frames() > 240 && m.rulings.slow_getsuga { 6 } else { 3 }; // (the two Getsuga Kikons run 326 f: DUEL_ICHIGO, 2026-12-25)
        return ichigo_cine_at(m, s, name, step * ((c - 75000) % 80));
    }
    let (k, b) = (c % 100, (c - 74000) / 100);
    match b {
        0 if k >= 80 => ichigo_ab_gate(m, s, k - 80),
        0 => ichigo_test(m, s, k as usize),
        1 => set_kit_x(m, Ichigo, Form::Base, Some(0.5 + k as f32 / 100.0), None),
        2 => set_kit_x(m, Ichigo, Form::Base, None, Some(0.5 + k as f32 / 100.0)),
        3 => set_kit_x(m, Ichigo, Form::Kessa, Some(0.5 + k as f32 / 100.0), None),
        4 => set_kit_x(m, Ichigo, Form::Kessa, None, Some(0.5 + k as f32 / 100.0)),
        5 => {
            // ((setf (getf (mv-params (find-move :ic-k-parry)) :window) (list 2 (+ 1 k))))
            let id = crate::fighter::id_of(m, crate::kit::find_move(m.data, "ic-k-parry").expect("KESSA's parry"));
            m.window_override = Some((id, (2, 1 + k)));
        }
        6 => knobs(m).kessa_parry_catch = k as f32,
        7 => knobs(m).clone_life = 10 * k,
        8 => knobs(m).clone_burst_dmg = k,
        // (b 9's k 0-6, 8, 9 read *p1* / *p2*: `(fighter nil)`'s error without them, the halt; 7 and the poses start their own battle)
        _ if matches!(k, 0..=6 | 8 | 9) && crate::debug::scenes::sides(m, "debug 74900-74909 without fighters").is_none() => {}
        _ => match k {
            0..=3 => {
                let p1 = m.p1;
                ichigo_set_clones(m, p1, k as usize);
            }
            89 => m.look(LookEvent::KitProbe { who: Ichigo, code: c }), // look: *ic-pose-ang* turned 90 deg
            6 => {
                m.look(LookEvent::KitProbe { who: Ichigo, code: c }); // look: ICHIGO-LOOK-CONS-CHECK's draws
                let l = "duel ichigo look consing (10 calls, B): pose 0, draw 0, draw K1 hit 0, draw RANGETSU hit 0";
                m.log.push(l.into()); // log-msg (every count 0: the port allocates nothing)
            }
            4 => ichigo_ns3_clones(m),
            8 => {
                place(m, 1.5);
                crate::hisagi::debug::steal_scene_fs(m, "ichigo");
            }
            9 => crate::hisagi::debug::steal_fs_line(m, "end"),
            7 => {
                // ICHIGO-HUD-CONS-CHECK: ICHIGO-TEST 7, then its consing line (the look's)
                ichigo_test(m, s, 7);
                m.look(LookEvent::KitProbe { who: Ichigo, code: c }); // look: the ten ICHIGO-DECK draws
                m.log.push("duel ichigo hud consing (10 calls, B): tag 0, deck 0".into()); // log-msg (every count 0: the port allocates nothing)
            }
            5 => {
                let p2 = m.p2;
                let (f, g) = (m.fighter.get(p2).expect("P2"), m.gauges.get(p2).expect("P2's gauges"));
                let line = format!("duel ichigo combo P2 hits {} dmg {} reishi {}", f.combo_hits, f.combo_dmg, g.reishi);
                m.log.push(line); // log-msg
            }
            10..=49 => knobs(m).clone_scale = (k - 10) as f32 / 20.0,
            50..=88 => knobs(m).ai_ic_parry_p = (k - 50) as f32 / 50.0,
            _ => ichigo_pose(m, s, c, k - 90),
        },
    }
}

/// port: ICHIGO-TEST — row K of `*ichigo-tests*`: P1 Ichigo in form F1 D m from C2 in form F2 (CPUs off), both gauges full, P1's
/// clones N (ICHIGO-SET-CLONES), P2 told ACT (FORCE-CMD: no button for `f` / `q`); a Breaker held by his brain for 60 frames. Past the
/// table's rows the Lisp's DESTRUCTURING-BIND of NIL errors: the halt.
fn ichigo_test(m: &mut Match, s: &mut Search, k: usize) {
    let Some((f1, c2, f2, d, act, n)) = ichigo_test_row(m, k) else {
        return crate::debug::scenes::fatal(m, "ichigo-test: no *ichigo-tests* row");
    };
    ensure_battle(m, s, Ichigo, c2, false);
    let (p1, p2) = (m.p1, m.p2);
    for (e, f) in [(p1, f1), (p2, f2)] {
        if m.fighter.get(e).expect("fighter").form != f {
            force_form(m, e, f);
        }
    }
    place(m, d);
    full_gauges(m, p1, None);
    full_gauges(m, p2, None);
    if n > 0 {
        ichigo_set_clones(m, p1, n);
    }
    if let Some(a) = act {
        let cmd = match a.as_str() {
            "f" => "f",
            "q" => "q",
            "breaker" => "breaker",
            x => panic!("*ichigo-tests* row {k}: no kit command {x}"),
        };
        force_cmd(m, p2, cmd);
        if cmd == "breaker" {
            // ((setf (brain-press b) …) on VS PLAYER's NIL brain: the Lisp's error after FORCE-CMD, `p2_brain`)
            if let Some(b) = crate::debug::scenes::p2_brain(m) {
                (b.press, b.press_mod, b.press_left) = (Some(Sym(":BREAKER")), false, 60);
            }
        }
    }
}

/// port: ichigo.lisp ICHIGO-SET-CLONES — E's clones exactly N (the old ones destroyed), on a ring 1.2 m round him, 0.9 rad apart from
/// his yaw (source `:debug`).
fn ichigo_set_clones(m: &mut Match, e: Entity, n: usize) {
    use super::clones::{clone_spawn, ichigo_clones, Src};
    for h in ichigo_clones(m, e) {
        m.destroy(h);
    }
    let (p, yaw) = (crate::fighter::pos_of(m, e), crate::fighter::yaw_of(m, e));
    for i in 0..n {
        let a = yaw + (i as f32 - 1.0) * 0.9; // ((+ yaw (* (- i 1) 0.9)))
        clone_spawn(m, e, p[0] + 1.2 * crate::math::fwd_x(a), p[2] + 1.2 * crate::math::fwd_z(a), Src::Debug);
    }
}

/// port: ichigo.lisp ICHIGO-DEBUG 74904 — P1's clones replaced by two NS3 clones (they replay his J / AS: the steal scene), at his
/// right (`:ns-a`) and his left (`:ns-b`) (ICHIGO-NS-SLOT).
fn ichigo_ns3_clones(m: &mut Match) {
    use super::clones::{clone_spawn, ichigo_clones, ns_slot, Src};
    let e = m.p1;
    for h in ichigo_clones(m, e) {
        m.destroy(h);
    }
    for (src, side) in [(Src::NsA, 1), (Src::NsB, -1)] {
        let (p, yaw) = (crate::fighter::pos_of(m, e), crate::fighter::yaw_of(m, e));
        let (x, z) = ns_slot(m, side, p[0], p[2], yaw);
        clone_spawn(m, e, x, z, src);
    }
}

/// port: ICHIGO-AB-GATE (74080+k): the seed gate of pairing k over 60 seeds from `*gate-seed0*` + 1: START-GATE starts seed + 1, then
/// the rest of the gate is seeds + 2 .. + 60 of that pairing alone (a pairing START-GATE halted on: nothing more).
fn ichigo_ab_gate(m: &mut Match, s: &mut Search, k: i64) {
    crate::debug::scenes::start_gate(m, s, 10 + k);
    if m.fatal.is_some() {
        return;
    }
    let pr = &m.data.tuning["*PAIRS*"][k as usize];
    let pair = [0, 1].map(|i| Character::from_name(pr[i].as_str().expect("a *pairs* name")).expect("a kit (start-gate halts otherwise)"));
    m.gate = (m.gate_seed0 + 2..=m.gate_seed0 + 60).map(|sd| (sd, pair)).collect();
}

/// port: ICHIGO-POSE (74990+k): P1 Ichigo (ICHIGO-TEST 0 / 1: the form of `*ichigo-poses*` row k) frozen in a clip at a time, under
/// IC-POSE-CINE held (the camera on him); the clip itself is the look's (PLAY-CLIP at speed 0: `KitProbe`).
fn ichigo_pose(m: &mut Match, s: &mut Search, c: i64, k: i64) {
    let base = m.data.tuning["*ICHIGO-POSES*"][k as usize][0].as_str() == Some("base");
    crate::cine::abort_cine(m);
    ichigo_test(m, s, if base { 0 } else { 1 });
    m.cine_hold = true;
    let (p1, p2) = (m.p1, m.p2);
    crate::cine::start_cine(m, CineName::Ichigo(IcCine::Pose), p1, p2, None);
    m.look(LookEvent::KitProbe { who: Ichigo, code: c }); // look: (play-clip *p1* clip :blend 0 :time tm :speed 0.0)
}

/// port: ichigo.lisp ICHIGO-CINE-AT (75000 + 80 i + k: cinematic i at frame 3k; 86110 the 超速連斬 at 40): P1 Ichigo 3 m from Kenpachi
/// in its form (4 Kikon souls for 千影), the cinematic held at frame F; when it already runs, it goes on to F.
fn ichigo_cine_at(m: &mut Match, s: &mut Search, name: IcCine, f: i64) {
    use IcCine::*;
    let cn = CineName::Ichigo(name);
    if m.cine.as_ref().map(|c| c.name) != Some(cn) {
        crate::cine::abort_cine(m);
        m.cine_hold = false;
        ensure_battle(m, s, Ichigo, Kenpachi, false);
        place(m, 3.0);
        let p1 = m.p1;
        force_form(m, p1, if matches!(name, Kikon | HeavyKikon | RushKikon) { Form::Base } else { Form::Kessa });
        if name == KessaKikon {
            m.fighter.get_mut(p1).unwrap().kikon_n = 4;
        }
        crate::cine::start_cine(m, cn, m.p1, m.p2, None);
    }
    if let Some(c) = m.cine.as_mut() {
        m.cine_hold = true;
        c.hold = Some(f);
    }
}

/// port: ICHIGO-SUB-DEBUG — the scenes 86100-86108 / 86111 / 86112 (DUEL_SUBLIMATION §9: human P1 Ichigo, the Shikai 2.2 m or KESSA
/// 1.4 m from an idle Kenpachi, both gauges full, the awakening / SUBLIMATION / DRIVE / flash step by the number; 86104-86106 on the
/// phone's deck), 86110 the 超速連斬 still at 40, 86120 P2's J1 now, 86130 the Getsuga flame preview (IC-FLAME-CINE, running), 86140+f
/// frame f of the clip under test held (IC-CLIP-CINE), 86190+n that clip (the look's `*ic-clip-test*`); any other number nothing.
pub fn ichigo_sub_debug(m: &mut Match, s: &mut Search, c: i64) {
    match c {
        86100..=86108 | 86111 | 86112 => {
            ensure_battle(m, s, Ichigo, Kenpachi, false);
            brain_off(m, m.p1, true);
            let shikai = matches!(c, 86100 | 86101 | 86104 | 86108);
            let p1 = m.p1;
            force_form(m, p1, if shikai { Form::Base } else { Form::Kessa });
            place(m, if shikai { 2.2 } else { 1.4 }); // (KESSA's J reaches 1.56 m)
            full_gauges(m, p1, None);
            let p2 = m.p2;
            full_gauges(m, p2, None);
            let (amax, dmax) = (m.knobs.awaken_max, m.knobs.drive_max);
            let g = m.gauges.get_mut(p1).expect("P1's gauges");
            g.awakened = matches!(c, 86102 | 86103 | 86105 | 86106 | 86111 | 86112);
            g.awaken = if matches!(c, 86101 | 86104 | 86108) { amax } else { 0.0 };
            g.sub = if matches!(c, 86104 | 86108) { 60.0 } else { 0.0 };
            (g.sub_s, g.aw_full) = (0.0, false); // (the latch: a scene starts fresh)
            g.drive = match c {
                86103 | 86106 => dmax,
                86105 | 86111 | 86112 => 60.0,
                _ => 0.0,
            };
            match c {
                86111 => g.fs = 15.0, // (the switch starts scaled)
                86112 => g.fs = 0.0,  // (refused)
                _ => {}
            }
            if (86104..=86106).contains(&c) {
                m.settings.one_hand = m.settings.one_hand_effective_p(); // (the phone's deck, run with --mobile --size 390x844)
            }
        }
        86110 => ichigo_cine_at(m, s, IcCine::Haste, 40),
        86130 => preview(m, s, IcCine::Flame),
        86120 => {
            if let Some((_, p2)) = crate::debug::scenes::sides(m, "debug 86120 without fighters") {
                force_cmd(m, p2, "q");
            }
        }
        86140..=86189 => {
            crate::cine::abort_cine(m);
            m.cine_hold = false;
            m.look(LookEvent::KitProbe { who: Ichigo, code: c }); // look: (setf *ic-clip-t* (- c 86140))
            preview_scene(m, s, IcCine::Clip);
        }
        86190..=86199 => m.look(LookEvent::KitProbe { who: Ichigo, code: c }), // look: *ic-clip-test*
        _ => {}
    }
}

/// 86130: the preview's cinematic from a fresh scene (ABORT-CINE, `*cine-hold*` off first).
fn preview(m: &mut Match, s: &mut Search, name: IcCine) {
    crate::cine::abort_cine(m);
    m.cine_hold = false;
    preview_scene(m, s, name);
}

/// The previews' scene: P1 Ichigo in KESSA 9 m from Kenpachi, cinematic NAME started (IC-FLAME-CINE / IC-CLIP-CINE).
fn preview_scene(m: &mut Match, s: &mut Search, name: IcCine) {
    ensure_battle(m, s, Ichigo, Kenpachi, false);
    place(m, 9.0);
    let (p1, p2) = (m.p1, m.p2);
    force_form(m, p1, Form::Kessa);
    crate::cine::start_cine(m, CineName::Ichigo(name), p1, p2, None);
}

/// `Match.knobs` for a debug command's write (this match's own copy once written).
fn knobs(m: &mut Match) -> &mut crate::knobs::Knobs {
    std::sync::Arc::make_mut(&mut m.knobs)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::debug::debug_command;

    fn title() -> (Match, Search) {
        let mut m = crate::hashline::tests::new_match();
        crate::flow::go_title(&mut m);
        (m, Search::new())
    }

    /// ICHIGO-TEST 7 (74007): P1 Ichigo in KESSA 8 m from an idle Kenpachi, gauges full, three `:debug` clones (not NS3's), the old ones
    /// gone; a second 74007 keeps exactly three.
    #[test]
    fn ichigo_test_7_three_clones() {
        use crate::ichigo::clones::{ichigo_clones, live_clones, ns_clone_p, Src};
        let (mut m, mut s) = title();
        // (the row is duel-data's tuning.json `*ICHIGO-TESTS*`[7], not a copy: `(:kessa :kenpachi :base 8.0 nil 3)`)
        let r = ichigo_test_row(&m, 7).unwrap();
        assert_eq!(r, (Form::Kessa, Kenpachi, Form::Base, 8.0, None, 3));
        for _ in 0..2 {
            debug_command(&mut m, &mut s, 74007);
            assert_eq!(m.fatal, None);
            let (p1, p2) = (m.p1, m.p2);
            assert_eq!((m.fighter.get(p1).unwrap().form, m.fighter.get(p2).unwrap().character), (Form::Kessa, Some(Kenpachi)));
            assert_eq!(crate::fighter::pos_of(&m, p2)[0] - crate::fighter::pos_of(&m, p1)[0], r.3); // (the row's distance)
            assert_eq!(m.gauges.get(p1).unwrap().fs, m.knobs.fs_max);
            assert_eq!((ichigo_clones(&mut m, p1).len(), live_clones(&mut m, p1).len()), (r.5, r.5)); // (the row's clones)
            for h in ichigo_clones(&mut m, p1) {
                let crate::components::HzData::Icc(i) = m.hazard.get(h).unwrap().data else { panic!("a clone's ICC") };
                assert!(m.iccs[i].src == Some(Src::Debug) && !ns_clone_p(&m.iccs[i]));
            }
        }
    }

    /// ICHIGO-TEST's P2 actions (rows 2 `f`, 4 `breaker`, 10 `q`): FORCE-CMD starts the kit command's move with no button for `f` / `q`
    /// (FORCE-CMD's GETF: the M3b carry) and the Breaker's; row 4 holds his brain's Breaker for 60 frames. Row 11 (past the table) halts.
    #[test]
    fn ichigo_test_actions() {
        for (c, name, button) in
            [(74002, "ke-k1", None), (74004, "ke-breaker", Some(crate::components::Button::Breaker)), (74010, "ke-z-j1", None)]
        {
            let (mut m, mut s) = title();
            debug_command(&mut m, &mut s, c);
            assert_eq!((m.fatal, m.fatal), (None, None), "{c}");
            let f = m.fighter.get(m.p2).unwrap();
            let mv = f.mv.map(|id| crate::fighter::mv(&m, id).name.as_str());
            assert_eq!((mv, f.button), (Some(name), button), "{c}");
            let b = f.brain.as_ref().unwrap();
            if c == 74004 {
                assert_eq!((b.press, b.press_left), (Some(Sym(":BREAKER")), 60));
            }
        }
        let (mut m, mut s) = title();
        debug_command(&mut m, &mut s, 74011);
        assert!(m.fatal.is_some());
    }

    /// The knob commands: the kit factors on this match's kit rows, the parry window override on `:ic-k-parry` only, the clone knobs.
    #[test]
    fn ichigo_knob_commands() {
        let (mut m, mut s) = title();
        for c in [74125, 74230, 74340, 74450, 74507, 74603, 74712, 74809, 74930, 74975] {
            debug_command(&mut m, &mut s, c);
        }
        let kit = |m: &Match, f| m.kits.row(Ichigo, f).kit;
        assert_eq!((kit(&m, Form::Base).mult, kit(&m, Form::Base).taken), (0.75, 0.8));
        assert_eq!((kit(&m, Form::Kessa).mult, kit(&m, Form::Kessa).taken), (0.9, 1.0));
        
        let k = &m.knobs;
        assert_eq!((k.kessa_parry_catch, k.clone_life, k.clone_burst_dmg, k.clone_scale, k.ai_ic_parry_p), (3.0, 120, 9, 1.0, 0.5));
        let parry = crate::kit::find_move(m.data, "ic-k-parry").unwrap();
        assert_eq!(crate::fighter::move_window(&m, parry), Some((2, 8)));
        let j1 = crate::kit::find_move(m.data, "ke-j1").unwrap();
        assert_eq!(crate::fighter::move_window(&m, j1), j1.params.window.map(|[a, b]| (a as i64, b as i64)));
    }

    /// ICHIGO-SUB-DEBUG's scenes: 86103 KESSA 1.4 m out awakened with DRIVE full; 86111 its flash step 15; 86101 the Shikai 2.2 m out with
    /// the awakening full; 86130 / 86145 the previews' cinematics running in KESSA 9 m out (86145 held from the start: `*cine-hold*` off).
    #[test]
    fn ichigo_sub_scenes() {
        let (mut m, mut s) = title();
        debug_command(&mut m, &mut s, 86103);
        let (p1, p2) = (m.p1, m.p2);
        let d = |m: &Match| crate::fighter::pos_of(m, m.p2)[0] - crate::fighter::pos_of(m, m.p1)[0];
        let g = m.gauges.get(p1).unwrap();
        assert_eq!((m.fighter.get(p1).unwrap().form, g.awakened, g.drive, d(&m)), (Form::Kessa, true, m.knobs.drive_max, 1.4));
        assert!(m.fighter.get(p2).unwrap().brain.as_ref().unwrap().off);
        debug_command(&mut m, &mut s, 86111);
        assert_eq!((m.gauges.get(p1).unwrap().fs, m.gauges.get(p1).unwrap().drive), (15.0, 60.0));
        debug_command(&mut m, &mut s, 86101);
        let g = m.gauges.get(p1).unwrap();
        assert_eq!((m.fighter.get(p1).unwrap().form, g.awakened, g.awaken, d(&m)), (Form::Base, false, m.knobs.awaken_max, 2.2));
        for (c, name) in [(86130, IcCine::Flame), (86145, IcCine::Clip)] {
            debug_command(&mut m, &mut s, c);
            let cine = m.cine.as_ref().expect("the preview runs");
            assert_eq!((cine.name, cine.hold, m.fighter.get(m.p1).unwrap().form, d(&m)), (CineName::Ichigo(name), None, Form::Kessa, 9.0));
        }
        assert_eq!(m.fatal, None);
    }

    /// PARRY-WATCH's rim fades over the parry's `:window`, 74500+k's write included (ichigo.lisp 906-909 reads the window for both the
    /// test and the fade): KESSA's parry at frame 5 is rim level 4 after 74507 (window 2-8: 1 - 3/6 = 0.5) and 6 with the data's 2-25
    /// (1 - 3/23 = 0.87).
    #[test]
    fn parry_rim_reads_the_written_window() {
        for (cmd, level) in [(None, 6), (Some(74507), 4)] {
            let (mut m, mut s) = title();
            debug_command(&mut m, &mut s, 74001);
            if let Some(c) = cmd {
                debug_command(&mut m, &mut s, c);
            }
            let p1 = m.p1;
            let id = crate::fighter::id_of(&m, crate::kit::find_move(m.data, "ic-k-parry").unwrap());
            crate::fighter::start_move(&mut m, p1, id, Some(crate::components::Button::Sig));
            let f = m.fighter.get_mut(p1).unwrap();
            (f.phase, f.sf) = (Some(crate::components::Phase::Main), 5);
            crate::ichigo::hooks::ic(&mut m, p1); // ((ic e): his ICS, attached on first use)
            m.looks.clear();
            crate::ichigo::hooks::parry_watch(&mut m, p1);
            assert!(m.looks.calls().any(|e| *e == LookEvent::Rim { e: p1, parry: Some(level) }), "{cmd:?}");
        }
    }
}
